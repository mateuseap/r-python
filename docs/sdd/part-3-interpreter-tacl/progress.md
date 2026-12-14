# Progress

CURRENT OBJECTIVE: Finish project part 3 (class interpreter), then deliver TACL generation and file pretty printing as bonus.
CURRENT PHASE: IMPLEMENT
CURRENT TASK: P3-02 pending; B1-03 defining RPython-specific TACL scope.
CURRENT BRANCH: feature/class-runtime-values
BASE BRANCH: develop

COMPLETED:
- Parser class work released to `main` through PRs #1-#5.
- Type checker class work merged to `develop` through PRs #6-#9 on 2026-12-14.
- Open PR queue is empty.
- Merged `develop` verified with formatting, compile checks, and 694 passing tests.
- Part 3 and TACL bonus requirements, architecture, and task order recorded.
- B1-01 completed from Dragon Book IR/TAC material and `10-tac-essencial.md`.
- B1-02 completed for core expressions, short-circuit booleans, branches, loops, functions, calls, and returns.
- Roadmap documentation delivered through PR #10.
- TAC contract delivered through PR #11.
- Gap audit completed against `PROPOSTA_CLASSES.md`, parser/type-checker guides, both presentations, README, examples, CI, and current runtime.
- Gap audit delivered through PR #12.
- Small stacked PR chain defined for class runtime, source pretty printer, TAC IR, TAC pretty printer, documentation, presentation, release, and cleanup.
- PR stack plan delivered through PR #13.
- P3-01 implemented: shared runtime instance identity, finite debug output, identity equality, and three focused tests.

IN PROGRESS:
- C1 delivery and B1-03 scope definition.

REMAINING:
- P3-02 through P3-13.
- B1-03 and B2-01 through B2-10.
- REL-01 through REL-03.

FILES CHANGED:
- docs/sdd/part-3-interpreter-tacl/requirements.md
- docs/sdd/part-3-interpreter-tacl/architecture.md
- docs/sdd/part-3-interpreter-tacl/tasks.md
- docs/sdd/part-3-interpreter-tacl/progress.md

TESTS PASSED:
- `cargo fmt --all -- --check`
- `cargo check --all-targets` (2 existing unused-dependency warnings)
- `cargo test --all-targets --all-features` (697 passed)
- `cargo test --test class_runtime_values_tests` (3 passed)

TESTS FAILED:
- None required by repository CI.
- Informational: `cargo clippy --all-targets -- -D warnings` reports 89 repository-wide errors, mostly pre-existing lint debt. Current CI does not run Clippy.

DECISIONS MADE:
- Preserve object identity with shared interior mutability, not cloned field maps.
- Complete existing source AST pretty printer as required part 3 work.
- Treat TACL as a separate structured IR and printer.
- Follow course TAC spelling: `tempN`, `LN`, `goto`, `if`, `ifFalse`, `param`, `call name, arity`, `@parameterN`, and `return`.
- Preserve short-circuit semantics by control flow, not eager boolean operators.
- Start with confirmed core subset; reject unsupported RPython constructs explicitly.
- Integrate static type checking into normal execution CLI before interpreting classes.
- Accept implicit completion for `Unit` methods because existing proposal example `init` has no explicit return.
- Treat phase 3 guide, presentation, README corrections, `develop` CI, release, and branch cleanup as completion work, not optional polish.

OPEN RISKS:
- Lists, tuples, ADTs, error propagation, tests, metabuiltins, and classes have no supplied TAC lowering contract.
- Runtime values remain represented in `Expression`, following current architecture and proposal, but this couples AST and runtime.
- Existing function-call runtime copies global functions but not classes, so method/class visibility needs deliberate propagation.
- Existing function execution treats body completion without `return` as an error, conflicting with `Unit` methods in examples.
- README still states that objects and methods do not exist and reports stale test counts.
- Current GitHub Actions workflow only targets `main`, so PRs into `develop` have no hosted CI checks.

BLOCKERS:
- None for core TAC generation.
- Class and advanced RPython lowering wait for B1-03 scope decision, but do not block core subset implementation.

PR TO DEVELOP: C1 pending creation
DEVELOP MERGE STATUS: PRs #6-#13 merged
RELEASE PR: not opened
MAIN RELEASE STATUS: parser phase only
DEPLOYMENT STATE: not applicable, academic compiler repository
LIVE VERIFICATION STATE: not applicable
BRANCH CLEANUP STATUS: old merged remote branches still exist

EXACT NEXT ACTION: open C1 to `develop`, then branch C2 `feature/class-instantiation` from C1 and implement P3-02.
