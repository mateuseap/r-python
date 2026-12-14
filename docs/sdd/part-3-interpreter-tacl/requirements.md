# Part 3: class interpreter and TACL bonus

## Problem

Parser and static type checking for classes are complete on `develop`. Part 3 must execute the class constructs already accepted by the parser and type checker. Professor also suggested a bonus that converts RPython source to TACL, formats the TACL, and saves it to a file.

## Scope

### Required: class interpreter

- INT-01: executing `ClassDef` registers the class for later instantiation.
- INT-02: evaluating `ClassName()` creates a fresh instance and evaluates every field default independently.
- INT-03: evaluating `obj.field` returns the current field value.
- INT-04: evaluating `obj.method(args)` binds the receiver as `self`, binds arguments, executes the method body, and returns its value.
- INT-05: executing `obj.field = value` updates a mutable field on the same instance.
- INT-06: instance identity is preserved across variable assignment, argument passing, method calls, and nested field access.
- INT-07: invalid runtime operations return descriptive errors instead of panicking.
- INT-08: existing non-class behavior and tests remain valid.
- INT-09: `examples/classes/point_full.rpy` type checks and executes successfully.
- INT-10: class source pretty printing is completed for declarations, fields, methods, member access, method calls, and field assignment.

### Bonus: TACL generation and pretty printing

- TACL-01: parse and type check RPython before lowering it.
- TACL-02: lower supported RPython constructs to a dedicated TACL IR, not formatted strings embedded in the AST.
- TACL-03: produce deterministic temporary names and labels.
- TACL-04: pretty print TACL with readable indentation, labels, one instruction per line, and stable output.
- TACL-05: expose a CLI that receives an input `.rpy` path and output path, then saves formatted TACL to the output file.
- TACL-06: report parse, type, lowering, and I/O failures with a non-zero exit status.
- TACL-07: include golden tests from RPython input to expected TACL text.
- TACL-08: document supported constructs and reject unsupported constructs explicitly.

## Acceptance criteria

1. Full existing test suite passes.
2. Interpreter tests cover construction, independent defaults, reads, writes, method calls, `self`, return values, nested access, aliasing, and runtime errors.
3. Source pretty printer round-trips representative class programs through parse, print, and parse.
4. TACL CLI creates exactly the expected file for representative arithmetic and control-flow programs.
5. TACL output is stable across repeated runs.

## Non-goals

- Inheritance, visibility, static methods, and method overriding.
- User-defined constructors with arguments.
- Native code generation or TACL execution.
- Optimizing generated TACL.

## TAC textual contract

References:

- *Compilers: Principles, Techniques, and Tools*, intermediate-representation and three-address-code material.
- `10-tac-essencial.md`, course reference supplied on 2026-12-13.

Canonical vocabulary and layout:

```text
temp1 = left op right
x = temp1
L1:
goto L2
if condition goto L1
ifFalse condition goto L2
param value
temp2 = call function_name, 2
call procedure_name, 1
formal = @parameter0
return value
```

Rules:

- Every non-trivial expression is recursively evaluated before use.
- Each TAC instruction has at most one operator.
- Temporaries use deterministic names `temp1`, `temp2`, and so on.
- Labels use deterministic names `L1`, `L2`, and so on.
- Structured control flow becomes labels plus conditional and unconditional jumps.
- `&&` and `||` preserve short-circuit behavior.
- Function arguments emit `param` in source order, followed by `call name, arity`.
- Function prologues copy `@parameterN` into formal parameter names.
- Labels are unindented; instructions are indented by four spaces.

## Remaining format decisions

The references define core TAC but not RPython-specific lowering for lists, tuples, ADTs, error propagation, tests, metabuiltins, or classes. Initial bonus may explicitly support the core expression, control-flow, and function subset and reject other constructs. Class lowering must be specified separately before TACL-08 can include classes.
