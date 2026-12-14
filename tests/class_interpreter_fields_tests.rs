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

#[test]
fn instantiation_uses_field_defaults() {
    let env = run("class Point: var x: Int = 3; var y: Int = 4; end; val p = Point(); val x = p.x")
        .unwrap();
    assert_eq!(value(&env, "x"), Expression::CInt(3));
}

#[test]
fn each_instantiation_has_fresh_fields() {
    let env = run("class Counter: var n: Int = 0; end;
         val a = Counter(); val b = Counter();
         a.n = 7;
         val an = a.n; val bn = b.n")
    .unwrap();
    assert_eq!(value(&env, "an"), Expression::CInt(7));
    assert_eq!(value(&env, "bn"), Expression::CInt(0));
}

#[test]
fn field_assignment_is_visible_through_aliases() {
    let env = run("class Counter: var n: Int = 0; end;
         val a = Counter(); val b = a;
         b.n = 9;
         val n = a.n")
    .unwrap();
    assert_eq!(value(&env, "n"), Expression::CInt(9));
}

#[test]
fn defaults_can_create_earlier_classes_and_nested_fields_update() {
    let env = run("class Inner: var v: Int = 1; end;
         class Outer: var inner: Inner = Inner(); end;
         val a = Outer(); val b = Outer();
         a.inner.v = 5;
         val av = a.inner.v; val bv = b.inner.v")
    .unwrap();
    assert_eq!(value(&env, "av"), Expression::CInt(5));
    assert_eq!(value(&env, "bv"), Expression::CInt(1));
}

#[test]
fn missing_runtime_field_reports_error() {
    let Err(err) = run("class Point: var x: Int = 0; end; val p = Point(); val z = p.z") else {
        panic!("expected runtime error");
    };
    assert!(err.contains("class 'Point' has no field 'z'"), "{err}");
}

#[test]
fn field_access_on_non_instance_reports_error() {
    let Err(err) = run("val x = 1; val y = x.value") else {
        panic!("expected runtime error");
    };
    assert!(err.contains("only class instances have fields"), "{err}");
}
