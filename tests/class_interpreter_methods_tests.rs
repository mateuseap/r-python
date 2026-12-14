use r_python::environment::environment::Environment;
use r_python::interpreter::statement_execute::{execute_block, Computation};
use r_python::ir::ast::Expression;
use r_python::parser::parse;

fn run(src: &str) -> Result<Environment<Expression>, String> {
    let (rest, stmts) = parse(src).expect("program should parse");
    assert_eq!(rest.trim(), "", "program was not fully parsed");
    match execute_block(stmts, &Environment::new())? {
        Computation::Continue(env) => Ok(env),
        _ => Err("program did not complete normally".into()),
    }
}

fn value(env: &Environment<Expression>, name: &str) -> Expression {
    env.lookup(&name.to_string())
        .expect("variable should exist")
        .1
}

const POINT: &str = "class Point:
    var x: Int = 0;
    var y: Int = 0;
    def init(self: Point, x: Int, y: Int) -> Unit:
        self.x = x;
        self.y = y;
    end;
    def get_x(self: Point) -> Int:
        return self.x;
    end;
    def sum(self: Point) -> Int:
        return self.get_x() + self.y;
    end;
end;
";

#[test]
fn unit_method_mutates_receiver_without_return() {
    let env = run(&format!(
        "{POINT} val p = Point(); p.init(3, 4); val px = p.get_x()"
    ))
    .unwrap();
    assert_eq!(value(&env, "px"), Expression::CInt(3));
}

#[test]
fn method_calls_other_methods_through_self() {
    let env = run(&format!(
        "{POINT} val p = Point(); p.init(3, 4); val s = p.sum()"
    ))
    .unwrap();
    assert_eq!(value(&env, "s"), Expression::CInt(7));
}

#[test]
fn methods_mutate_shared_aliases_and_arguments() {
    let env = run(&format!(
        "{POINT}
         def reset(p: Point) -> Unit:
             p.init(0, 9);
         end;
         val a = Point(); val b = a;
         b.init(5, 6);
         val ax = a.x;
         reset(a);
         val by = b.y"
    ))
    .unwrap();
    assert_eq!(value(&env, "ax"), Expression::CInt(5));
    assert_eq!(value(&env, "by"), Expression::CInt(9));
}

#[test]
fn methods_see_global_functions_classes_and_recursion() {
    let env = run("def double(n: Int) -> Int:
             return n * 2;
         end;
         class Box: var v: Int = 1; end;
         class Math:
             var unused: Int = 0;
             def fact(self: Math, n: Int) -> Int:
                 if n <= 1:
                     return 1;
                 end;
                 return n * self.fact(n - 1);
             end;
             def boxed(self: Math) -> Int:
                 val b = Box();
                 return double(b.v);
             end;
         end;
         val m = Math();
         val f = m.fact(5);
         val d = m.boxed()")
    .unwrap();
    assert_eq!(value(&env, "f"), Expression::CInt(120));
    assert_eq!(value(&env, "d"), Expression::CInt(2));
}

#[test]
fn nested_receivers_call_methods() {
    let env = run(&format!(
        "{POINT}
         class Line: var start: Point = Point(); end;
         val l = Line();
         l.start.init(8, 1);
         val s = l.start.sum()"
    ))
    .unwrap();
    assert_eq!(value(&env, "s"), Expression::CInt(9));
}

#[test]
fn missing_method_reports_error() {
    let Err(err) = run(&format!("{POINT} val p = Point(); p.nope()")) else {
        panic!("expected runtime error");
    };
    assert!(err.contains("has no method 'nope'"), "{err}");
}

#[test]
fn method_on_non_instance_reports_error() {
    let Err(err) = run("val n = 1; n.get_x()") else {
        panic!("expected runtime error");
    };
    assert!(err.contains("only class instances"), "{err}");
}

#[test]
fn instances_compare_by_identity() {
    let env = run("class P: var x: Int = 0; end;
         val a = P(); val b = a; val c = P();
         val same = a == b; val diff = a != c")
    .unwrap();
    assert_eq!(value(&env, "same"), Expression::CTrue);
    assert_eq!(value(&env, "diff"), Expression::CTrue);
}

#[test]
fn builtin_arguments_are_evaluated_once() {
    let env = run("class C:
    var n: Int = 0;
    def bump(self: C) -> Int:
        self.n = self.n + 1;
        return self.n;
    end;
end;
val c = C();
val s = to_string(c.bump());
val n = c.n")
    .unwrap();
    assert_eq!(value(&env, "n"), Expression::CInt(1));
}
