# Tasks

## Phase 3A: interpreter foundation

- [ ] P3-01 Add shared runtime class-instance representation and focused identity test.
- [ ] P3-02 Execute class declarations and instantiate fresh field defaults.
- [ ] P3-03 Evaluate field access and field assignment.
- [ ] P3-04 Evaluate method calls with implicit `self`, arguments, returns, recursion visibility, and class visibility.
- [ ] P3-05 Add interpreter integration tests for valid examples and runtime errors.
- [ ] P3-06 Complete class source pretty printing and round-trip tests.
- [ ] P3-07 Run formatting, check, full tests, and independent review.
- [ ] P3-08 Update README, implementation guide, presentation, and known limitations.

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

## Dependency order

`P3-01 -> P3-02 -> P3-03 -> P3-04 -> P3-05 -> P3-06 -> P3-07 -> P3-08`

`B1-01 -> B1-02 -> B1-03 -> B2-01 -> (B2-02, B2-03, B2-04) -> B2-05 -> B2-06 -> B2-07 -> B2-08 -> B2-09 -> B2-10`

Core TACL implementation is unblocked. Interpreter and B1-03 can proceed independently. B2-02 through B2-04 may implement the confirmed core subset while class and other RPython-specific constructs remain explicit lowering errors until B1-03 resolves them.
