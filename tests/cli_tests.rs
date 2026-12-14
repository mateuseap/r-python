use assert_cmd::Command;
use predicates::prelude::*;
use predicates::str::contains;

fn cli() -> Command {
    Command::cargo_bin("r-python").expect("binary should build")
}

#[test]
fn well_typed_class_program_runs() {
    cli()
        .arg("examples/classes/point_full.rpy")
        .assert()
        .success();
}

#[test]
fn ill_typed_program_is_rejected_before_execution() {
    // The assert would fail at runtime; type checking must stop the program first.
    let dir = std::env::temp_dir().join("rpython_cli_reject.rpy");
    std::fs::write(&dir, "val x = 1 + \"a\"; assert(False, \"must not run\");").unwrap();
    cli()
        .arg(&dir)
        .assert()
        .failure()
        .stderr(contains("Erro de tipo"))
        .stderr(contains("must not run").not());
}

#[test]
fn class_type_errors_are_rejected() {
    cli()
        .arg("examples/classes/type_errors/wrong_argument.rpy")
        .assert()
        .failure()
        .stderr(contains("Erro de tipo"));
}

#[test]
fn unparsed_input_is_rejected() {
    let path = std::env::temp_dir().join("rpython_cli_unparsed.rpy");
    std::fs::write(&path, "val x = 1; @@@").unwrap();
    cli()
        .arg(&path)
        .assert()
        .failure()
        .stderr(contains("Erro de parsing"));
}

#[test]
fn equality_between_unrelated_types_is_rejected() {
    let path = std::env::temp_dir().join("rpython_cli_eq.rpy");
    std::fs::write(&path, "val b = \"a\" == 1;").unwrap();
    cli()
        .arg(&path)
        .assert()
        .failure()
        .stderr(contains("cannot compare String with Int"));
}
