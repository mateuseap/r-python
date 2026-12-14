# Progress

CURRENT OBJECTIVE: Finish project part 3 (class interpreter), then deliver TACL generation and file pretty printing as bonus.
CURRENT PHASE: DONE
CURRENT TASK: none; part 3 and the TAC bonus are released and the showcase is live.
CURRENT BRANCH: develop
BASE BRANCH: develop

COMPLETED:
- Parser class work released to `main` through PRs #1-#5.
- Type checker class work merged to `develop` through PRs #6-#9 on 2026-12-14.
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
- P3-01 implemented in open PR #14: shared runtime instance identity, finite debug output, identity equality, and three focused tests.
- P3-02 and P3-03 implemented on #15 branch: class registration, fresh defaults, nested field reads/writes, aliases, and runtime errors (open PR #15).
- P3-04 and P3-05 implemented on #16 branch: method calls bind `self`, implicit `Unit` return, call environments see global functions and classes, recursion, nested receivers, and `examples/classes/point_full.rpy` type checks and runs (open PR #16).
- P3-06 and P3-07 implemented on #17 branch: CLI rejects unparsed input and type errors before execution; type checker accepts `_` redeclaration, same-type `==`/`!=`, and `tuple_get` so existing beecrowd programs still run; classes and `def` signatures pretty print as parseable source; `pp-flatten-cache` no longer reuses stale entries (open PR #17).
- B1-03 and B2-01 to B2-03 implemented on #18 branch: `src/tacl/` IR, deterministic temps/labels, expressions, short circuit, `if`/`elif`/`else`, `while`, `break`/`continue`, explicit unsupported-construct errors (open PR #18).
- B2-04 to B2-09 implemented on #19 branch: functions, `@parameterN`, `param`/`call`, `return`, TAC pretty printer on the project `Doc` combinators, `--tac <file>` CLI, golden examples in `examples/tacl/`, and `docs/TACL_GUIDE.md`. B2-10 final review runs with #20 (open PR #19).
- P3-08 to P3-13 and B2-10 done on #20 branch: independent review of #14 to #19 found 5 issues; fixed equality typing and instance identity at runtime, reserved TAC names (`tempN`, `LN`, function `main`), printer `end;` and `if x:` spacing; `tuple_get` out-of-range documented as limitation. README, `docs/INTERPRETER_GUIDE.md`, `docs/presentation/interpreter-tacl.html` (21 slides), status notes in earlier guides, CI on `develop` with current actions.

IN PROGRESS:
- None.

REMAINING:
- None for the delivery scope.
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
- `cargo test --all-targets --all-features` (743 test executions passed with all features)
- `cargo test --test class_runtime_values_tests` (3 passed)
- `cargo test --test class_interpreter_fields_tests` (6 passed)
- `cargo test --test class_interpreter_methods_tests` (7 passed)
- `cargo run -- examples/classes/point_full.rpy` (exit 0)
- `cargo test --test pretty_print_tests` (20 passed, class round trips included)
- `cargo test --test tac_lowering_tests` (12 passed, golden files included)
- `cargo test --test cli_tests` (7 passed)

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
- Use 8 grouped PRs, from #14 through release #21, stacked in order so shared files (`main.rs`, SDD) never conflict.
- Never merge PRs or add AI attribution without explicit user command.
- Final showcase deploys to `compilers.lab.mateuseap.com`, replacing `fj.lab.mateuseap.com` only after replacement is verified.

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

PR TO DEVELOP: #14 to #20 merged in order
DEVELOP MERGE STATUS: PRs #6-#20 merged
RELEASE PR: #22 merged (`release: class type checker, interpreter, typed CLI and TAC generation`)
MAIN RELEASE STATUS: `main` at ee57451 contains phases 1 to 3 and the TAC bonus; 742 test executions pass
DEPLOYMENT STATE: homelab showcase deployed (ArgoCD `compilers-showcase` Synced, Healthy)
LIVE VERIFICATION STATE: all six showcase paths return 200 over valid TLS; `fj.lab` returns 404
BRANCH CLEANUP STATUS: every merged topic branch and `release/class-interpreter-tac` deleted; active branches are `main` and `develop`

CLOSED RELEASE PR: #21 closed as premature because `develop` did not yet contain #14 to #20; replaced by #22
HOMELAB: mateuseap/homelab#346/#347 published `compilers.lab.mateuseap.com`; #348/#349 moved it to Halora, added the study guide page (`/guia.html`, rendered from `docs/PRESENTATION_STUDY_GUIDE.md`) and pinned `RP_SHA` to `main` ee57451. homelab-landing #47/#48 list the showcase and Rabisco; the portfolio lists Rabisco (#100/#101).
FOLLOW-UP: branch `docs/technical-guide-and-demo-script` rewrites `docs/PRESENTATION_STUDY_GUIDE.md` as technical documentation plus presentation script (phases 1 to 3 and bonus), fixes builtin arguments being evaluated twice, and adds `examples/classes/runtime_demo.rpy` plus two type error examples (743 test executions).
EXACT NEXT ACTION: none. If the guide or decks change, merge to `main`, then bump `RP_SHA` in homelab `apps/compilers-showcase/deployment.yaml`.
