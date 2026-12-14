# Architecture

## Current pipeline

`source -> parser -> AST -> type checker -> tree-walking interpreter`

Part 2 added class metadata to `Environment<Type>`, but runtime dispatch still falls through to `Not implemented yet` for class expressions and statements.

## Class runtime

Keep the existing tree-walking interpreter and existing generic `Environment`. Add the minimum runtime representation required by the proposal: a class instance value carried by `Expression`.

An instance needs shared interior mutability, using Rust standard library ownership primitives, so all aliases observe field updates. A plain cloned `HashMap` is incorrect because `val b = a; b.x = 1` would leave `a.x` unchanged.

Proposed representation:

```rust
ClassInstance {
    class_name: Name,
    fields: Rc<RefCell<HashMap<Name, Expression>>>,
}
```

`Rc<RefCell<_>>` is intentionally single-threaded because interpreter is single-threaded. If runtime later becomes concurrent, replace it with a dedicated heap or `Arc<RwLock<_>>`.

### Dispatch

- `Statement::ClassDef`: call `Environment::map_class`.
- `Expression::FuncCall(name, args)`: if `name` resolves to class, instantiate; otherwise preserve existing function and stdlib dispatch.
- `Expression::FieldAccess`: evaluate receiver, borrow instance fields, clone requested value.
- `Expression::MethodCall`: evaluate receiver and arguments, resolve method from class metadata, build method environment, copy global functions/classes, bind `self` and parameters, execute body.
- `Statement::FieldAssignment`: evaluate receiver and value, mutably borrow fields, replace selected field.

Type checker remains source of mutability/type guarantees. Runtime still validates receiver, class, member, and arity to avoid panics when interpreter is called without prior type checking.

## Source pretty printer

Reuse existing `Doc` and `ToDoc` combinators. Replace only `ClassDef` placeholder. No new printer abstraction needed.

## TACL bonus

Add separate modules:

```text
src/tacl/
  mod.rs
  ir.rs       # operands, labels, instructions, functions, program
  lower.rs    # typed AST to TACL
  print.rs    # TACL IR to Doc/text
examples/tacl.rs or src/bin/tacl.rs
```

Pipeline:

`source -> parse -> type check -> lower to TACL IR -> pretty print -> fs::write`

Do not lower directly to strings. Structured IR makes labels, temporaries, validation, printing, and future optimization testable independently.

Use existing pretty-printer combinators where they improve layout. TACL mostly needs deterministic line-oriented output, so avoid width-dependent layouts that could change golden files.
