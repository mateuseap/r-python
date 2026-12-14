use super::ir::{BinaryOp, FunctionCode, Instruction, Operand, Program, UnaryOp};
use crate::ir::ast::{Expression, Function, Statement, Type};

type Code = Vec<Instruction>;

/// Lowers a parsed, type-checked program. User functions come first, in
/// definition order; top-level statements become `main`.
pub fn lower_program(stmts: &[Statement]) -> Result<Program, String> {
    let mut lowerer = Lowerer::default();
    let mut main = Code::new();
    for stmt in stmts {
        main.extend(lowerer.stmt(stmt)?);
    }
    let mut functions = lowerer.functions;
    functions.push(FunctionCode {
        name: "main".to_string(),
        body: main,
    });
    Ok(Program { functions })
}

/// Owns the monotonic `tempN` / `LN` counters, so output is deterministic.
#[derive(Default)]
struct Lowerer {
    temps: usize,
    labels: usize,
    /// (continue target, break target) for each enclosing loop.
    loops: Vec<(String, String)>,
    functions: Vec<FunctionCode>,
    function_names: std::collections::HashSet<String>,
}

fn unsupported<T: std::fmt::Debug>(node: &T) -> String {
    let debug = format!("{node:?}");
    let name = debug
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .next()
        .unwrap_or("");
    format!("[TAC Error] unsupported construct: {name}")
}

/// Rejects user names that would print like a temporary (`temp3`), a label
/// (`L2`), or, for functions, the top-level `main` block.
fn user_name(name: &str, is_function: bool) -> Result<Operand, String> {
    let numbered = |prefix: &str| {
        name.strip_prefix(prefix)
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    };
    if numbered("temp") || numbered("L") || (is_function && name == "main") {
        return Err(format!("[TAC Error] name '{name}' is reserved in TAC"));
    }
    Ok(Operand::Var(name.to_string()))
}

impl Lowerer {
    fn temp(&mut self) -> Operand {
        self.temps += 1;
        Operand::Temp(self.temps)
    }

    fn label(&mut self) -> String {
        self.labels += 1;
        format!("L{}", self.labels)
    }

    fn expr(&mut self, exp: &Expression) -> Result<(Operand, Code), String> {
        let (l, r, op) = match exp {
            Expression::CInt(n) => return Ok((Operand::Int(*n), vec![])),
            Expression::CReal(x) => return Ok((Operand::Real(*x), vec![])),
            Expression::CString(s) => return Ok((Operand::Str(s.clone()), vec![])),
            Expression::CTrue => return Ok((Operand::Bool(true), vec![])),
            Expression::CFalse => return Ok((Operand::Bool(false), vec![])),
            Expression::Var(name) => return Ok((user_name(name, false)?, vec![])),
            Expression::Not(e) => {
                let (x, mut code) = self.expr(e)?;
                let t = self.temp();
                code.push(Instruction::Unary(t.clone(), UnaryOp::Not, x));
                return Ok((t, code));
            }
            Expression::FuncCall(name, args) => {
                let (t, code) = self.call(name, args, true)?;
                return Ok((t.expect("call with result"), code));
            }
            Expression::And(l, r) => return self.short_circuit(l, r, false),
            Expression::Or(l, r) => return self.short_circuit(l, r, true),
            Expression::Add(l, r) => (l, r, BinaryOp::Add),
            Expression::Sub(l, r) => (l, r, BinaryOp::Sub),
            Expression::Mul(l, r) => (l, r, BinaryOp::Mul),
            Expression::Div(l, r) => (l, r, BinaryOp::Div),
            Expression::EQ(l, r) => (l, r, BinaryOp::Eq),
            Expression::NEQ(l, r) => (l, r, BinaryOp::Neq),
            Expression::LT(l, r) => (l, r, BinaryOp::Lt),
            Expression::GT(l, r) => (l, r, BinaryOp::Gt),
            Expression::LTE(l, r) => (l, r, BinaryOp::Le),
            Expression::GTE(l, r) => (l, r, BinaryOp::Ge),
            other => return Err(unsupported(other)),
        };
        let (a, mut code) = self.expr(l)?;
        let (b, right) = self.expr(r)?;
        code.extend(right);
        let t = self.temp();
        code.push(Instruction::Binary(t.clone(), a, op, b));
        Ok((t, code))
    }

    /// `&&` jumps to a shared false label, `||` to a shared true label,
    /// before the right operand is evaluated.
    fn short_circuit(
        &mut self,
        l: &Expression,
        r: &Expression,
        is_or: bool,
    ) -> Result<(Operand, Code), String> {
        let (a, mut code) = self.expr(l)?;
        let (b, right) = self.expr(r)?;
        let t = self.temp();
        let exit = self.label();
        let end = self.label();
        let jump = |x| {
            if is_or {
                Instruction::If(x, exit.clone())
            } else {
                Instruction::IfFalse(x, exit.clone())
            }
        };
        code.push(jump(a));
        code.extend(right);
        code.push(jump(b));
        code.extend([
            Instruction::Assign(t.clone(), Operand::Bool(!is_or)),
            Instruction::Goto(end.clone()),
            Instruction::Label(exit),
            Instruction::Assign(t.clone(), Operand::Bool(is_or)),
            Instruction::Label(end),
        ]);
        Ok((t, code))
    }

    fn stmt(&mut self, stmt: &Statement) -> Result<Code, String> {
        match stmt {
            Statement::VarDeclaration(name, e)
            | Statement::ValDeclaration(name, e)
            | Statement::Assignment(name, e) => {
                let target = user_name(name, false)?;
                let (x, mut code) = self.expr(e)?;
                code.push(Instruction::Assign(target, x));
                Ok(code)
            }
            Statement::Block(stmts) => {
                let mut code = Code::new();
                for s in stmts {
                    code.extend(self.stmt(s)?);
                }
                Ok(code)
            }
            Statement::Sequence(a, b) => {
                let mut code = self.stmt(a)?;
                code.extend(self.stmt(b)?);
                Ok(code)
            }
            Statement::IfThenElse(cond, then_b, else_b) => {
                let branches = [(cond.clone(), then_b.clone())];
                self.if_chain(&branches, else_b.as_deref())
            }
            Statement::IfChain {
                branches,
                else_branch,
            } => self.if_chain(branches, else_branch.as_deref()),
            Statement::While(cond, body) => {
                let start = self.label();
                let end = self.label();
                let (c, cond_code) = self.expr(cond)?;
                self.loops.push((start.clone(), end.clone()));
                let body_code = self.stmt(body);
                self.loops.pop();
                let mut code = vec![Instruction::Label(start.clone())];
                code.extend(cond_code);
                code.push(Instruction::IfFalse(c, end.clone()));
                code.extend(body_code?);
                code.push(Instruction::Goto(start));
                code.push(Instruction::Label(end));
                Ok(code)
            }
            Statement::Break | Statement::Continue => {
                let (cont, brk) = self
                    .loops
                    .last()
                    .ok_or("[TAC Error] break/continue outside of a loop")?;
                let target = if matches!(stmt, Statement::Break) {
                    brk
                } else {
                    cont
                };
                Ok(vec![Instruction::Goto(target.clone())])
            }
            Statement::FuncDef(func) => {
                self.function(func)?;
                Ok(vec![])
            }
            Statement::Return(e) => {
                let (x, mut code) = self.expr(e)?;
                code.push(Instruction::Return(Some(x)));
                Ok(code)
            }
            // A call used as a command omits the destination.
            Statement::ExprStmt(e) => match e.as_ref() {
                Expression::FuncCall(name, args) => Ok(self.call(name, args, false)?.1),
                other => Ok(self.expr(other)?.1),
            },
            other => Err(unsupported(other)),
        }
    }

    /// Arguments are computed left to right, then passed with one `param` each.
    /// The result temporary is allocated last so numbering follows reading order.
    fn call(
        &mut self,
        name: &str,
        args: &[Expression],
        with_result: bool,
    ) -> Result<(Option<Operand>, Code), String> {
        let mut code = Code::new();
        let mut params = Vec::new();
        for arg in args {
            let (x, arg_code) = self.expr(arg)?;
            code.extend(arg_code);
            params.push(Instruction::Param(x));
        }
        code.extend(params);
        let destination = with_result.then(|| self.temp());
        code.push(Instruction::Call {
            destination: destination.clone(),
            function: name.to_string(),
            arity: args.len(),
        });
        Ok((destination, code))
    }

    /// A function is a named block: copy each `@parameterN`, then the body.
    /// `Unit` functions get an explicit trailing `return`.
    fn function(&mut self, func: &Function) -> Result<(), String> {
        user_name(&func.name, true)?;
        if !self.function_names.insert(func.name.clone()) {
            return Err(format!(
                "[TAC Error] overloaded function '{}' is unsupported in TAC",
                func.name
            ));
        }
        let mut body = Code::new();
        for (index, p) in func.params.iter().enumerate() {
            body.push(Instruction::LoadParameter {
                destination: user_name(&p.argument_name, false)?,
                index,
            });
        }
        let outer_loops = std::mem::take(&mut self.loops);
        let lowered = match &func.body {
            Some(stmt) => self.stmt(stmt),
            None => Ok(vec![]),
        };
        self.loops = outer_loops;
        body.extend(lowered?);
        if func.kind == Type::TVoid && !matches!(body.last(), Some(Instruction::Return(_))) {
            body.push(Instruction::Return(None));
        }
        self.functions.push(FunctionCode {
            name: func.name.clone(),
            body,
        });
        Ok(())
    }

    /// Each branch tests its condition and jumps to the next one when false;
    /// a taken branch jumps to the shared end label.
    fn if_chain(
        &mut self,
        branches: &[(Box<Expression>, Box<Statement>)],
        else_branch: Option<&Statement>,
    ) -> Result<Code, String> {
        // Allocate labels in reading order: one per branch fall-through, then the end.
        let jumps = branches.len() - usize::from(else_branch.is_none());
        let nexts: Vec<String> = (0..jumps).map(|_| self.label()).collect();
        let end = self.label();
        let mut code = Code::new();
        for (i, (cond, body)) in branches.iter().enumerate() {
            let next = nexts.get(i).cloned();
            let (c, cond_code) = self.expr(cond)?;
            code.extend(cond_code);
            code.push(Instruction::IfFalse(c, next.clone().unwrap_or(end.clone())));
            code.extend(self.stmt(body)?);
            if let Some(next) = next {
                code.push(Instruction::Goto(end.clone()));
                code.push(Instruction::Label(next));
            }
        }
        if let Some(else_b) = else_branch {
            code.extend(self.stmt(else_b)?);
        }
        code.push(Instruction::Label(end));
        Ok(code)
    }
}
