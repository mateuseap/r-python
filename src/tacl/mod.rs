//! Three-address code (TAC) generation for the RPython subset documented in
//! `docs/sdd/part-3-interpreter-tacl/architecture.md`.

pub mod ir;
pub mod lower;
pub mod print;

pub use ir::*;
pub use lower::lower_program;
pub use print::print_program;
