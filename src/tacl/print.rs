use super::ir::{Instruction, Program};
use crate::pretty_print::{concat, hardline, nest, nil, pretty, text, Doc, ToDoc};
use std::rc::Rc;

/// Layout: each block starts with `name:`, labels stay flush left, instructions
/// are indented by 4 spaces, and blocks are separated by a blank line.
/// No `group` is used, so output never depends on the page width.
impl ToDoc for Program {
    fn to_doc(&self) -> Rc<Doc> {
        self.functions
            .iter()
            .map(|f| {
                f.body.iter().fold(text(format!("{}:", f.name)), |acc, i| {
                    let line = match i {
                        Instruction::Label(_) => concat(hardline(), text(i.to_string())),
                        _ => nest(4, concat(hardline(), text(i.to_string()))),
                    };
                    concat(acc, line)
                })
            })
            .reduce(|acc, block| concat(acc, concat(hardline(), concat(hardline(), block))))
            .unwrap_or_else(nil)
    }
}

/// Renders a program as TAC text, ending with a newline.
pub fn print_program(program: &Program) -> String {
    format!("{}\n", pretty(80, &program.to_doc()))
}
