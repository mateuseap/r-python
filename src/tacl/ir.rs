use crate::ir::ast::Name;
use std::fmt;

/// An address: a source variable, a compiler temporary, or a constant.
#[derive(Clone, Debug, PartialEq)]
pub enum Operand {
    Var(Name),
    Temp(usize),
    Int(i32),
    Real(f64),
    Bool(bool),
    Str(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Neq,
    Lt,
    Gt,
    Le,
    Ge,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UnaryOp {
    Not,
}

/// One TAC instruction: at most one operator, labels and jumps glue blocks together.
#[derive(Clone, Debug, PartialEq)]
pub enum Instruction {
    Assign(Operand, Operand),
    Binary(Operand, Operand, BinaryOp, Operand),
    Unary(Operand, UnaryOp, Operand),
    Label(String),
    Goto(String),
    If(Operand, String),
    IfFalse(Operand, String),
    Param(Operand),
    Call {
        destination: Option<Operand>,
        function: Name,
        arity: usize,
    },
    LoadParameter {
        destination: Operand,
        index: usize,
    },
    Return(Option<Operand>),
}

/// A named block of code: a user function or the top-level `main`.
#[derive(Clone, Debug, PartialEq)]
pub struct FunctionCode {
    pub name: Name,
    pub body: Vec<Instruction>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub functions: Vec<FunctionCode>,
}

impl fmt::Display for Operand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Operand::Var(name) => write!(f, "{name}"),
            Operand::Temp(n) => write!(f, "temp{n}"),
            Operand::Int(n) => write!(f, "{n}"),
            Operand::Real(x) => write!(f, "{x:?}"),
            Operand::Bool(b) => write!(f, "{b}"),
            Operand::Str(s) => write!(f, "{s:?}"),
        }
    }
}

impl fmt::Display for BinaryOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::Eq => "==",
            BinaryOp::Neq => "!=",
            BinaryOp::Lt => "<",
            BinaryOp::Gt => ">",
            BinaryOp::Le => "<=",
            BinaryOp::Ge => ">=",
        })
    }
}

impl fmt::Display for UnaryOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnaryOp::Not => f.write_str("!"),
        }
    }
}

/// Renders one instruction without indentation; layout belongs to the printer.
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Instruction::Assign(dst, src) => write!(f, "{dst} = {src}"),
            Instruction::Binary(dst, l, op, r) => write!(f, "{dst} = {l} {op} {r}"),
            Instruction::Unary(dst, op, x) => write!(f, "{dst} = {op}{x}"),
            Instruction::Label(l) => write!(f, "{l}:"),
            Instruction::Goto(l) => write!(f, "goto {l}"),
            Instruction::If(c, l) => write!(f, "if {c} goto {l}"),
            Instruction::IfFalse(c, l) => write!(f, "ifFalse {c} goto {l}"),
            Instruction::Param(x) => write!(f, "param {x}"),
            Instruction::Call {
                destination: Some(dst),
                function,
                arity,
            } => write!(f, "{dst} = call {function}, {arity}"),
            Instruction::Call {
                destination: None,
                function,
                arity,
            } => write!(f, "call {function}, {arity}"),
            Instruction::LoadParameter { destination, index } => {
                write!(f, "{destination} = @parameter{index}")
            }
            Instruction::Return(Some(x)) => write!(f, "return {x}"),
            Instruction::Return(None) => f.write_str("return"),
        }
    }
}
