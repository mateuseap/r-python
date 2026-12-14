use r_python::parser::parse;
use r_python::tacl::{lower_program, Instruction};

/// Lowers `src` and renders `main` with labels flush left and instructions indented.
fn tac(src: &str) -> String {
    let (rest, stmts) = parse(src).expect("program should parse");
    assert_eq!(rest.trim(), "", "program was not fully parsed");
    let program = lower_program(&stmts).expect("program should lower");
    program.functions[0]
        .body
        .iter()
        .map(|i| match i {
            Instruction::Label(_) => i.to_string(),
            _ => format!("    {i}"),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn lower_err(src: &str) -> String {
    let (_, stmts) = parse(src).expect("program should parse");
    lower_program(&stmts).expect_err("lowering should fail")
}

#[test]
fn arithmetic_uses_one_operator_per_instruction() {
    assert_eq!(
        tac("val a = 1; val b = 2; val c = 3; var x = a + b * c;"),
        "    a = 1\n    b = 2\n    c = 3\n    temp1 = b * c\n    temp2 = a + temp1\n    x = temp2"
    );
}

#[test]
fn literals_and_unary_not() {
    assert_eq!(
        tac("val s = \"oi\"; val r = 2.5; val n = not True;"),
        "    s = \"oi\"\n    r = 2.5\n    temp1 = !true\n    n = temp1"
    );
}

#[test]
fn and_short_circuits_before_right_operand() {
    assert_eq!(
        tac("val a = 1; val x = a > 0 and a < 9;"),
        "    a = 1
    temp1 = a > 0
    ifFalse temp1 goto L1
    temp2 = a < 9
    ifFalse temp2 goto L1
    temp3 = true
    goto L2
L1:
    temp3 = false
L2:
    x = temp3"
    );
}

#[test]
fn or_short_circuits_to_true_label() {
    assert_eq!(
        tac("val a = True; val b = False; val x = a or b;"),
        "    a = true
    b = false
    if a goto L1
    if b goto L1
    temp1 = false
    goto L2
L1:
    temp1 = true
L2:
    x = temp1"
    );
}

#[test]
fn if_else_and_if_without_else() {
    assert_eq!(
        tac("var x = 0; if x == 0: x = 1; else: x = 2; end; if x > 1: x = 3; end;"),
        "    x = 0
    temp1 = x == 0
    ifFalse temp1 goto L1
    x = 1
    goto L2
L1:
    x = 2
L2:
    temp2 = x > 1
    ifFalse temp2 goto L3
    x = 3
L3:"
    );
}

#[test]
fn elif_chain_falls_through_each_branch() {
    assert_eq!(
        tac("var x = 0; if x == 1: x = 10; elif x == 2: x = 20; end;"),
        "    x = 0
    temp1 = x == 1
    ifFalse temp1 goto L1
    x = 10
    goto L2
L1:
    temp2 = x == 2
    ifFalse temp2 goto L2
    x = 20
L2:"
    );
}

#[test]
fn while_recomputes_condition_and_supports_break_continue() {
    assert_eq!(
        tac("var i = 0; while i < 10: i = i + 1; if i == 5: break; end; continue; end;"),
        "    i = 0
L1:
    temp1 = i < 10
    ifFalse temp1 goto L2
    temp2 = i + 1
    i = temp2
    temp3 = i == 5
    ifFalse temp3 goto L3
    goto L2
L3:
    goto L1
    goto L1
L2:"
    );
}

#[test]
fn nested_loops_get_fresh_labels() {
    let out =
        tac("var i = 0; while i < 2: var j = 0; while j < 2: j = j + 1; end; i = i + 1; end;");
    assert!(
        out.contains("L3:") && out.contains("goto L3") && out.contains("goto L1"),
        "{out}"
    );
}

#[test]
fn unsupported_constructs_report_explicit_errors() {
    assert_eq!(
        lower_err("val xs = [1, 2];"),
        "[TAC Error] unsupported construct: ListValue"
    );
    assert_eq!(
        lower_err("class P: var x: Int = 0; end;"),
        "[TAC Error] unsupported construct: ClassDef"
    );
    assert_eq!(
        lower_err("for x in [1]: val y = x; end;"),
        "[TAC Error] unsupported construct: For"
    );
}

#[test]
fn functions_load_parameters_and_calls_pass_params_in_order() {
    let (_, stmts) = parse(
        "def soma(x: Int, y: Int) -> Int: return x + y; end; \
         def nada() -> Unit: val z = 1; end; \
         val r = soma(1, 2 * 3); nada();",
    )
    .unwrap();
    let out = r_python::tacl::print_program(&lower_program(&stmts).unwrap());
    assert_eq!(
        out,
        "soma:
    x = @parameter0
    y = @parameter1
    temp1 = x + y
    return temp1

nada:
    z = 1
    return

main:
    temp2 = 2 * 3
    param 1
    param temp2
    temp3 = call soma, 2
    r = temp3
    call nada, 0
"
    );
}

#[test]
fn break_inside_function_does_not_see_outer_loop() {
    assert_eq!(
        lower_err("while True: def f() -> Unit: break; end; end;"),
        "[TAC Error] break/continue outside of a loop"
    );
}

#[test]
fn golden_examples_match_saved_tac() {
    for name in ["soma", "fatorial", "controle"] {
        let src = std::fs::read_to_string(format!("examples/tacl/{name}.rpy")).unwrap();
        let expected = std::fs::read_to_string(format!("examples/tacl/{name}.tac")).unwrap();
        let (_, stmts) = parse(&src).unwrap();
        let out = r_python::tacl::print_program(&lower_program(&stmts).unwrap());
        assert_eq!(out, expected, "golden mismatch for {name}");
    }
}

#[test]
fn names_that_look_like_temps_labels_or_main_are_rejected() {
    assert_eq!(
        lower_err("val temp1 = 10; val y = (1 + 2) + temp1;"),
        "[TAC Error] name 'temp1' is reserved in TAC"
    );
    assert_eq!(
        lower_err("def L1() -> Int: return 1; end;"),
        "[TAC Error] name 'L1' is reserved in TAC"
    );
    assert_eq!(
        lower_err("def main() -> Int: return 1; end;"),
        "[TAC Error] name 'main' is reserved in TAC"
    );
    // Similar names that cannot collide stay valid.
    tac("val temp = 1; val L = 2; val main = 3; val templ1 = 4;");
}

#[test]
fn overloaded_functions_are_rejected() {
    assert_eq!(
        lower_err(
            "def f(x: Int) -> Int: return x; end; \
             def f(x: Real) -> Real: return x; end; \
             val a = f(1); val b = f(1.0);",
        ),
        "[TAC Error] overloaded function 'f' is unsupported in TAC"
    );
}
