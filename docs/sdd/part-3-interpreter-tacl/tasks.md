# Tasks

## Phase 3A: interpreter foundation

- [ ] P3-01 Add shared runtime class-instance representation, safe debug/equality behavior, and focused identity test.
- [ ] P3-02 Execute class declarations and instantiate fresh field defaults, including defaults that instantiate earlier classes.
- [ ] P3-03 Evaluate field access and field assignment through direct and nested receivers.
- [ ] P3-04 Evaluate method calls with implicit `self`, arguments, explicit/implicit `Unit` returns, global function visibility, recursive method calls, and class visibility.
- [ ] P3-05 Add interpreter integration tests for valid examples, aliasing, nested access, fresh defaults, and runtime errors.
- [ ] P3-06 Integrate type checking into normal CLI before execution; add CLI success and rejection tests.
- [ ] P3-07 Complete class source pretty printing and parse-print-parse tests.
- [ ] P3-08 Run formatting, check, full tests, and independent review.

## Phase 3B: project delivery

- [ ] P3-09 Update README features, architecture, CLI usage, test counts, and limitations.
- [ ] P3-10 Add phase 3 implementation guide with requirement, design, code, test, limitation, and PR traceability.
- [ ] P3-11 Add phase 3 presentation matching existing parser and type-checker decks.
- [ ] P3-12 Update proposal and earlier guides with links/status notes without rewriting their historical phase context.
- [ ] P3-13 Run CI for pull requests into `develop` and modernize pinned action versions only where needed.

## Bonus B1: TACL contract

- [x] B1-01 Obtain professor's expected TAC grammar or representative output.
- [x] B1-02 Record core mappings for expressions, short-circuit booleans, branches, loops, functions, and calls.
- [ ] B1-03 Define supported RPython subset and class lowering contract: native object instructions, desugaring, or explicit exclusion.

## Bonus B2: TACL implementation

- [ ] B2-01 Define TACL IR and deterministic temp/label allocator.
- [ ] B2-02 Lower literals, variables, declarations, assignment, arithmetic, boolean, and relational expressions.
- [ ] B2-03 Lower `if`, `while`, `for`, `break`, and `continue`.
- [ ] B2-04 Lower functions, calls, returns, and expression statements.
- [ ] B2-05 Lower remaining agreed constructs, including classes only if contract requires them.
- [ ] B2-06 Implement stable TACL pretty printer.
- [ ] B2-07 Add file-writing CLI with input validation and explicit errors.
- [ ] B2-08 Add unit, golden, CLI, and unsupported-construct tests.
- [ ] B2-09 Document command, format, supported subset, and examples.
- [ ] B2-10 Run full verification and independent review.

## Release and cleanup

- [ ] REL-01 Verify complete `develop` against acceptance criteria and open release PR to `main` with source PR links.
- [ ] REL-02 Merge release when checks pass and verify released revision locally; production deployment is not applicable to this academic repository.
- [ ] REL-03 Prune merged topic branches after release verification.

## Dependency order

`P3-01 -> P3-02 -> P3-03 -> P3-04 -> P3-05 -> P3-06 -> P3-07 -> P3-08`

`(P3-08, B2-10) -> (P3-09, P3-10, P3-11, P3-12, P3-13) -> REL-01 -> REL-02 -> REL-03`

`B1-01 -> B1-02 -> B1-03 -> B2-01 -> (B2-02, B2-03, B2-04) -> B2-05 -> B2-06 -> B2-07 -> B2-08 -> B2-09 -> B2-10`

Core TACL implementation is unblocked. Interpreter and B1-03 can proceed independently. B2-02 through B2-04 may implement the confirmed core subset while class and other RPython-specific constructs remain explicit lowering errors until B1-03 resolves them.

## Planned pull request stack

Each PR targets the branch immediately above it while stacked. After its parent merges, retarget the next PR to `develop`, preserving the workflow used for phases 1 and 2.

### Class interpreter and source pretty printer

| PR | Branch | Parent | Tasks | Acceptance evidence |
|---|---|---|---|---|
| C1 | `feature/class-runtime-values` | `develop` | P3-01 | Shared instance identity, safe debug/equality, focused tests |
| C2 | `feature/class-instantiation` | C1 | P3-02 | `ClassDef`, fresh defaults, earlier-class defaults |
| C3 | `feature/class-field-runtime` | C2 | P3-03 | Direct/nested reads and writes, runtime errors |
| C4 | `feature/class-method-runtime` | C3 | P3-04 | `self`, args, calls, recursion, visibility, implicit `Unit` |
| C5 | `test/class-interpreter-integration` | C4 | P3-05 | Examples, aliases, nested access, fresh instances, failures |
| C6 | `feature/typechecked-execution-cli` | C5 | P3-06 | Normal CLI executes valid and rejects invalid programs |
| C7 | `feature/class-source-pretty-printer` | C6 | P3-07 | Full class formatting and parse-print-parse tests |
| C8 | `ci/develop-verification` | C7 | P3-08, P3-13 | CI on `develop`, full checks, independent review fixes |

### TAC IR and TAC pretty printer

| PR | Branch | Parent | Tasks | Acceptance evidence |
|---|---|---|---|---|
| T1 | `feature/tacl-ir` | `develop` | B1-03, B2-01 | Supported subset, typed TAC IR, deterministic allocators |
| T2 | `feature/tacl-expression-lowering` | T1 | B2-02 | Literals, variables, assignments, arithmetic, relational ops, short circuit |
| T3 | `feature/tacl-control-flow` | T2 | B2-03 | `if`, chains, loops, `break`, `continue`, golden tests |
| T4 | `feature/tacl-functions` | T3 | B2-04, B2-05 | Functions, params, calls, returns, explicit unsupported constructs |
| T5 | `feature/tacl-pretty-printer` | T4 | B2-06 | Stable line-oriented TAC rendering with golden tests |
| T6 | `feature/tacl-file-cli` | T5 | B2-07, B2-08 | `.rpy` input to saved TAC file, exit codes, CLI tests |
| T7 | `docs/tacl-guide` | T6 | B2-09, B2-10 | Usage, format, subset, examples, final review |

### Final documentation and release

Merge C8 and T7 into `develop` before final documentation so guide and slides describe verified commit state rather than planned behavior.

| PR | Branch | Parent | Tasks | Acceptance evidence |
|---|---|---|---|---|
| D1 | `docs/part-3-guide` | `develop` | P3-09, P3-10, P3-12 | README and implementation guide match released behavior |
| D2 | `docs/part-3-presentation` | D1 | P3-11 | Presentation deck, examples, architecture, demo, test totals, PR traceability |
| R1 | release PR `develop` to `main` | `develop` | REL-01, REL-02 | Required checks pass and release revision is verified |
| cleanup | no PR | after R1 | REL-03 | Merged topic branches pruned safely |

### Pretty-printer scope

- C7 is the existing RPython AST-to-source pretty printer: complete formatting of class declarations, fields, methods, accesses, calls, and assignments.
- T5 is the bonus TAC pretty printer: deterministic formatting of the dedicated TAC IR.
- T6 writes T5 output to the requested file. These are separate features and separate PRs.
