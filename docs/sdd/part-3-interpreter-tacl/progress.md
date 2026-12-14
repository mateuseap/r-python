# Progress

CURRENT OBJECTIVE: Finish project part 3 (class interpreter), then deliver TACL generation and file pretty printing as bonus.
CURRENT PHASE: PLAN
CURRENT TASK: P3-01 pending; B1-03 defining RPython-specific TACL scope.
CURRENT BRANCH: docs/tacl-reference-contract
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

IN PROGRESS:
- B1-03: define behavior for RPython-specific constructs and classes.

REMAINING:
- P3-01 through P3-08.
- B1-03 and B2-01 through B2-10.
- Release accumulated `develop` work to `main` when part 3 release boundary is chosen.

FILES CHANGED:
- docs/sdd/part-3-interpreter-tacl/requirements.md
- docs/sdd/part-3-interpreter-tacl/architecture.md
- docs/sdd/part-3-interpreter-tacl/tasks.md
- docs/sdd/part-3-interpreter-tacl/progress.md

TESTS PASSED:
- `cargo fmt --all -- --check`
- `cargo check --all-targets` (2 existing unused-dependency warnings)
- `cargo test --all-targets --all-features` (694 passed)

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

OPEN RISKS:
- Lists, tuples, ADTs, error propagation, tests, metabuiltins, and classes have no supplied TAC lowering contract.
- Runtime values remain represented in `Expression`, following current architecture and proposal, but this couples AST and runtime.
- Current GitHub Actions workflow only targets `main`, so PRs into `develop` have no hosted CI checks.

BLOCKERS:
- None for core TAC generation.
- Class and advanced RPython lowering wait for B1-03 scope decision, but do not block core subset implementation.

PR TO DEVELOP: not opened for reference update
DEVELOP MERGE STATUS: PRs #6-#10 merged
RELEASE PR: not opened
MAIN RELEASE STATUS: parser phase only
DEPLOYMENT STATE: not applicable, academic compiler repository
LIVE VERIFICATION STATE: not applicable
BRANCH CLEANUP STATUS: old merged remote branches still exist

EXACT NEXT ACTION: deliver TAC reference update, then implement P3-01 and B2-01 on separate feature branches; keep unsupported RPython constructs as explicit lowering errors pending B1-03.
