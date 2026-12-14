# Progress

CURRENT OBJECTIVE: Finish project part 3 (class interpreter), then deliver TACL generation and file pretty printing as bonus.
CURRENT PHASE: PLAN
CURRENT TASK: P3-01 pending; B1-01 blocked on external format confirmation.
CURRENT BRANCH: docs/part-3-roadmap
BASE BRANCH: develop

COMPLETED:
- Parser class work released to `main` through PRs #1-#5.
- Type checker class work merged to `develop` through PRs #6-#9 on 2026-12-14.
- Open PR queue is empty.
- Merged `develop` verified with formatting, compile checks, and 694 passing tests.
- Part 3 and TACL bonus requirements, architecture, and task order recorded.

IN PROGRESS:
- Roadmap documentation delivery.

REMAINING:
- P3-01 through P3-08.
- B1-01 through B2-10.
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
- Do not invent professor's TACL textual grammar.

OPEN RISKS:
- Exact TACL grammar and supported language subset are unknown.
- Runtime values remain represented in `Expression`, following current architecture and proposal, but this couples AST and runtime.
- Current GitHub Actions workflow only targets `main`, so PRs into `develop` have no hosted CI checks.

BLOCKERS:
- Bonus textual output blocked until expected TACL grammar or sample is obtained.

PR TO DEVELOP: not opened
DEVELOP MERGE STATUS: PRs #6-#9 merged; roadmap pending
RELEASE PR: not opened
MAIN RELEASE STATUS: parser phase only
DEPLOYMENT STATE: not applicable, academic compiler repository
LIVE VERIFICATION STATE: not applicable
BRANCH CLEANUP STATUS: old merged remote branches still exist

EXACT NEXT ACTION: commit roadmap, open and merge documentation PR to `develop`, then start P3-01 on a feature branch.
