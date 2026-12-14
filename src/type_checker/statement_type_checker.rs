use std::collections::HashSet;

use crate::environment::environment::Environment;
use crate::ir::ast::{
    Class, Expression, FormalArgument, FuncSignature, Function, Name, Statement, Type,
    ValueConstructor,
};
use crate::type_checker::expression_type_checker::{
    check_expr, check_type_is_known, lookup_field, type_fits,
};

type ErrorMessage = String;

pub fn check_stmt(
    stmt: Statement,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    match stmt {
        Statement::VarDeclaration(var, expr) => check_var_declaration_stmt(var, expr, env),
        Statement::ValDeclaration(var, expr) => check_val_declaration_stmt(var, expr, env),
        Statement::Sequence(stmt1, stmt2) => check_squence_stmt(stmt1, stmt2, env),
        Statement::Assignment(name, exp) => check_assignment_stmt(name, exp, env),
        Statement::IfThenElse(cond, stmt_then, stmt_else_opt) => {
            check_if_then_else_stmt(cond, stmt_then, stmt_else_opt, env)
        }
        Statement::IfChain {
            branches,
            else_branch,
        } => check_if_chain_stmt(branches, else_branch, env),
        Statement::While(cond, stmt) => check_while_stmt(cond, stmt, env),
        Statement::For(var, expr, stmt) => check_for_stmt(var, expr, stmt, env),
        Statement::FuncDef(function) => check_func_def_stmt(function, env),
        Statement::TypeDeclaration(name, cons) => check_adt_declarations_stmt(name, cons, env),
        // Classes are parsed only; type checking them is future work.
        Statement::FieldAssignment(obj, field, exp) => {
            check_field_assignment_stmt(*obj, field, *exp, env)
        }
        Statement::ClassDef(class) => check_class_def_stmt(class, env),
        Statement::Block(statements_vector) => check_block_statement(statements_vector, env),
        Statement::Return(exp) => check_return_stmt(exp, env),
        Statement::Break => Ok(env.clone()),
        Statement::Continue => Ok(env.clone()),

        Statement::Assert(expr1, errmsg) => check_assert(expr1, errmsg, env),
        Statement::AssertTrue(expr1, errmsg) => check_assert_true(expr1, errmsg, env),
        Statement::AssertFalse(expr1, errmsg) => check_assert_false(expr1, errmsg, env),
        Statement::AssertEQ(lhs, rhs, errmsg) => check_assert_eq(lhs, rhs, errmsg, env),
        Statement::AssertNEQ(lhs, rhs, errmsg) => check_assert_neq(lhs, rhs, errmsg, env),
        Statement::TestDef(function) => check_test_function_stmt(function, env),

        // Statement de expressão: só garante que a expressão é bem-tipada.
        Statement::ExprStmt(exp) => {
            let _ = check_expr(*exp, env)?;
            Ok(env.clone())
        }

        // Metabuiltins são tratados apenas em tempo de execução; do ponto de vista
        // de tipos, não alteram o ambiente.
        Statement::MetaStmt(_) => Ok(env.clone()),

        // AssertFails carrega apenas uma mensagem literal; não há expressão a checar.
        Statement::AssertFails(_) => Ok(env.clone()),

        // ModTestDef agrupa um statement de teste por módulo; checamos o corpo,
        // mas não expomos nada novo no ambiente global.
        Statement::ModTestDef(_, stmt) => {
            let _ = check_stmt(*stmt, env)?;
            Ok(env.clone())
        }
    }
}

pub fn check_block(
    stmt: Statement,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    match stmt {
        Statement::Block(stmts) => {
            let mut block_env = env.clone();
            block_env.push();

            for s in stmts {
                block_env = check_stmt(s, &block_env)?;
            }
            block_env.pop();
            Ok(block_env)
        }
        _ => Err("Expected a block statement".to_string()),
    }
}

fn check_squence_stmt(
    stmt1: Box<Statement>,
    stmt2: Box<Statement>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let new_env = check_stmt(*stmt1, &env)?;
    check_stmt(*stmt2, &new_env)
}

fn check_block_statement(
    statements_vector: Vec<Statement>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let mut new_env = env.clone();
    new_env.push();
    for statement in &statements_vector {
        new_env = check_stmt(statement.clone(), &new_env)?;
    }
    new_env.pop();
    return Ok(new_env);
}

fn check_assignment_stmt(
    name: Name,
    exp: Box<Expression>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let mut new_env = env.clone();
    let exp_type = check_expr(*exp.clone(), &new_env)?;

    match *exp {
        Expression::Lambda(mut func) => {
            func.name = name;
            new_env = check_func_def_stmt(func, env)?;
            Ok(new_env)
        }
        _ => match new_env.lookup(&name) {
            Some((mutable, var_type)) => {
                if !mutable {
                    Err(format!(
                        "[Type Error] cannot reassign '{:?}' variable, since it was declared as a constant value.",
                        name
                    ))
                } else if var_type == Type::TAny {
                    new_env.map_variable(name.clone(), true, exp_type);
                    Ok(new_env)
                } else if var_type == exp_type {
                    Ok(new_env)
                } else {
                    Err(format!(
                        "[Type Error] expected '{:?}', found '{:?}'.",
                        var_type, exp_type
                    ))
                }
            }
            None => Err(format!("[Type Error] variable '{:?}' not declared.", name)),
        },
    }
}

fn check_var_declaration_stmt(
    name: Name,
    exp: Box<Expression>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let mut new_env = env.clone();
    let var_type = new_env.lookup(&name);
    if new_env.lookup_class(&name).is_some() {
        return Err(format!(
            "[Type Error] variable '{}' conflicts with class '{}'.",
            name, name
        ));
    }
    let exp_type = check_expr(*exp, &new_env)?;

    // `_` is a discard name and may be declared repeatedly.
    if var_type.is_none() || name == "_" {
        new_env.map_variable(name.clone(), true, exp_type);
        Ok(new_env)
    } else {
        Err(format!(
            "[Type Error] variable '{:?}' already declared",
            name
        ))
    }
}

fn check_val_declaration_stmt(
    name: Name,
    exp: Box<Expression>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let mut new_env = env.clone();
    let var_type = new_env.lookup(&name);
    if new_env.lookup_class(&name).is_some() {
        return Err(format!(
            "[Type Error] variable '{}' conflicts with class '{}'.",
            name, name
        ));
    }
    let exp_type = check_expr(*exp, &new_env)?;

    // `_` is a discard name and may be declared repeatedly.
    if var_type.is_none() || name == "_" {
        new_env.map_variable(name.clone(), false, exp_type);
        Ok(new_env)
    } else {
        Err(format!(
            "[Type Error] variable '{:?}' already declared",
            name
        ))
    }
}

fn check_if_then_else_stmt(
    cond: Box<Expression>,
    stmt_then: Box<Statement>,
    stmt_else_opt: Option<Box<Statement>>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let mut new_env = env.clone();
    let cond_type = check_expr(*cond, &new_env)?;
    if cond_type != Type::TBool {
        return Err(
            "[Type Error] a condition in a 'if' statement must be of type boolean.".to_string(),
        );
    }
    let then_env = check_stmt(*stmt_then, &new_env)?;
    if let Some(stmt_else) = stmt_else_opt {
        let else_env = check_stmt(*stmt_else, &new_env)?;
        new_env = merge_environments(&then_env, &else_env)?;
    } else {
        new_env = merge_environments(&new_env, &then_env)?;
    }
    Ok(new_env)
}

fn check_if_chain_stmt(
    branches: Vec<(Box<Expression>, Box<Statement>)>,
    else_branch: Option<Box<Statement>>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    if branches.is_empty() {
        return Err("[Type Error] if-chain must have at least one branch.".to_string());
    }

    let mut branch_envs: Vec<Environment<Type>> = Vec::new();

    for (cond, stmt) in branches {
        let mut local_env = env.clone();
        let cond_type = check_expr(*cond, &local_env)?;
        if cond_type != Type::TBool {
            return Err(
                "[Type Error] a condition in an 'if/elif' branch must be of type boolean."
                    .to_string(),
            );
        }
        local_env = check_stmt(*stmt, &local_env)?;
        branch_envs.push(local_env);
    }

    if let Some(stmt) = else_branch {
        let else_env = check_stmt(*stmt, env)?;
        branch_envs.push(else_env);
    }

    // Mescla progressivamente todos os ambientes resultantes,
    // começando do ambiente original.
    let mut acc_env = env.clone();
    for branch_env in branch_envs {
        acc_env = merge_environments(&acc_env, &branch_env)?;
    }

    Ok(acc_env)
}

fn check_while_stmt(
    cond: Box<Expression>,
    stmt: Box<Statement>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let mut new_env = env.clone();
    let cond_type = check_expr(*cond, &new_env)?;
    if cond_type != Type::TBool {
        return Err(
            "[Type Error] a condition in a 'while' statement must be of type boolean.".to_string(),
        );
    }
    new_env = check_stmt(*stmt, &new_env)?;
    Ok(new_env)
}

// Função auxiliar para determinar o tipo do elemento iterável
fn get_iterable_element_type(expr_type: &Type) -> Result<Type, ErrorMessage> {
    match expr_type {
        Type::TList(base_type) => Ok((**base_type).clone()),
        Type::TString => Ok(Type::TString), // Caracteres como strings
        Type::TTuple(types) => {
            if types.is_empty() {
                return Err("[Type Error] Cannot iterate over empty tuple type".to_string());
            }

            // Verificar se todos os tipos são iguais (tupla homogênea)
            let first_type = &types[0];
            if types.iter().all(|t| t == first_type) {
                Ok(first_type.clone())
            } else {
                Err("[Type Error] Can only iterate over homogeneous tuples (all elements same type)".to_string())
            }
        }
        _ => Err(format!("[Type Error] Type {:?} is not iterable", expr_type)),
    }
}

fn check_for_stmt(
    var: Name,
    expr: Box<Expression>,
    stmt: Box<Statement>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let mut new_env = env.clone();
    // Avaliar o tipo da expressão iterável
    let expr_type = check_expr(*expr, &new_env)?;

    // Determinar o tipo do elemento
    let element_type = get_iterable_element_type(&expr_type)?;

    // Regra híbrida:
    // - Se a variável já existe, não cria novo escopo e só checa o corpo.
    // - Se não existe, mapeia a variável no escopo atual (imutável) e checa o corpo.
    if let Some((_mutable, existing_type)) = new_env.lookup(&var) {
        // Permitir TAny e igualdade de tipos
        if existing_type == element_type
            || element_type == Type::TAny
            || existing_type == Type::TAny
        {
            check_stmt(*stmt, &new_env)
        } else {
            Err(format!(
                "[Type Error] Type mismatch for iterator '{:?}': expected {:?}, found {:?}",
                var, existing_type, element_type
            ))
        }
    } else {
        new_env.map_variable(var.clone(), false, element_type);
        check_stmt(*stmt, &new_env)
    }
}

fn check_func_def_stmt(
    function: Function,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    if env.lookup_class(&function.name).is_some() {
        return Err(format!(
            "[Type Error] function '{}' conflicts with class '{}'.",
            function.name, function.name
        ));
    }
    for arg in &function.params {
        check_type_is_known(&arg.argument_type, env)?;
    }
    check_type_is_known(&function.kind, env)?;

    let mut new_env = Environment::new();
    let func_signature = FuncSignature::from_func(&function);
    //new_env.push(); -> Push and pop will happen in check_block_statement
    new_env.set_current_func(&func_signature);
    // Previous environment functions and the formal parameters are regarded as global
    new_env.set_global_functions(env.get_all_functions());
    new_env.set_global_classes(env.get_all_classes());

    // Ensure that each function is defined only once in current scope
    let current_scope = env.get_current_scope();
    if current_scope.functions.contains_key(&func_signature) {
        return Err(format!(
            "Function {:?} is defined multiple times",
            func_signature
        ));
    }

    // Ensure that no parameter names are repeated in the function's argument list
    let mut seen_names = HashSet::new();
    for arg in &function.params {
        if !seen_names.insert(arg.argument_name.clone()) {
            return Err(format!(
                "Duplicate parameter name '{}' found in function '{:?}'",
                arg.argument_name, func_signature
            ));
        }
    }

    for formal_arg in function.params.iter() {
        match formal_arg.argument_type.clone() {
            Type::TFunction(arg_func_ret_type, arg_func_params_type) => {
                let mut params: Vec<FormalArgument> = Vec::new();
                let mut count: u64 = 0;
                for arg_type in &arg_func_params_type {
                    params.push(FormalArgument {
                        argument_name: count.to_string(),
                        argument_type: arg_type.clone(),
                    });
                    count += 1;
                }
                new_env.map_function(Function {
                    name: formal_arg.argument_name.clone(),
                    kind: *arg_func_ret_type,
                    params: params,
                    body: None,
                });
            }
            _ => {
                new_env.map_variable(
                    formal_arg.argument_name.clone(),
                    false,
                    formal_arg.argument_type.clone(),
                );
            }
        }
    }

    new_env.map_function(function.clone());
    if let Some(body) = function.body.clone() {
        check_stmt(*body.clone(), &new_env)?; //new_env is only used to check function body
        if function.kind != Type::TVoid && !statement_guarantees_return(&body) {
            return Err(format!(
                "[Type Error] function '{}' may finish without returning {}.",
                function.name, function.kind
            ));
        }
    } else if function.kind != Type::TVoid {
        return Err(format!(
            "[Type Error] function '{}' may finish without returning {}.",
            function.name, function.kind
        ));
    }

    let mut final_env = env.clone();
    final_env.map_function(function.clone());
    Ok(final_env) // if function body is ok, return original env with new function
}

/// True when every control-flow path through `stmt` returns a value.
/// ponytail: loops are conservative because proving termination needs control-flow analysis.
fn statement_guarantees_return(stmt: &Statement) -> bool {
    match stmt {
        Statement::Return(_) => true,
        Statement::Block(stmts) => stmts.iter().any(statement_guarantees_return),
        Statement::Sequence(first, second) => {
            statement_guarantees_return(first) || statement_guarantees_return(second)
        }
        Statement::IfThenElse(_, then_branch, Some(else_branch)) => {
            statement_guarantees_return(then_branch) && statement_guarantees_return(else_branch)
        }
        Statement::IfChain {
            branches,
            else_branch: Some(else_branch),
        } => {
            branches
                .iter()
                .all(|(_, branch)| statement_guarantees_return(branch))
                && statement_guarantees_return(else_branch)
        }
        _ => false,
    }
}

fn field_initializer_is_closed(exp: &Expression, env: &Environment<Type>) -> bool {
    match exp {
        Expression::Var(_) | Expression::Lambda(_) | Expression::ClassInstance(_) => false,
        Expression::FuncCall(name, args) => {
            env.lookup_class(name).is_some()
                && args.iter().all(|e| field_initializer_is_closed(e, env))
        }
        Expression::Add(l, r)
        | Expression::Sub(l, r)
        | Expression::Mul(l, r)
        | Expression::Div(l, r)
        | Expression::And(l, r)
        | Expression::Or(l, r)
        | Expression::EQ(l, r)
        | Expression::NEQ(l, r)
        | Expression::GT(l, r)
        | Expression::LT(l, r)
        | Expression::GTE(l, r)
        | Expression::LTE(l, r) => {
            field_initializer_is_closed(l, env) && field_initializer_is_closed(r, env)
        }
        Expression::Not(e)
        | Expression::COk(e)
        | Expression::CErr(e)
        | Expression::CJust(e)
        | Expression::Unwrap(e)
        | Expression::IsError(e)
        | Expression::IsNothing(e)
        | Expression::Propagate(e) => field_initializer_is_closed(e, env),
        Expression::FieldAccess(_, _) | Expression::MethodCall(_, _, _) => false,
        Expression::ListValue(items) | Expression::Tuple(items) => {
            items.iter().all(|e| field_initializer_is_closed(e, env))
        }
        Expression::Constructor(_, args) => {
            args.iter().all(|e| field_initializer_is_closed(e, env))
        }
        Expression::CTrue
        | Expression::CFalse
        | Expression::CInt(_)
        | Expression::CReal(_)
        | Expression::CString(_)
        | Expression::CVoid
        | Expression::CNothing => true,
    }
}

fn expression_constructs_class(exp: &Expression, class_name: &Name) -> bool {
    match exp {
        Expression::FuncCall(name, args) => {
            name == class_name
                || args
                    .iter()
                    .any(|e| expression_constructs_class(e, class_name))
        }
        Expression::Add(l, r)
        | Expression::Sub(l, r)
        | Expression::Mul(l, r)
        | Expression::Div(l, r)
        | Expression::And(l, r)
        | Expression::Or(l, r)
        | Expression::EQ(l, r)
        | Expression::NEQ(l, r)
        | Expression::GT(l, r)
        | Expression::LT(l, r)
        | Expression::GTE(l, r)
        | Expression::LTE(l, r) => {
            expression_constructs_class(l, class_name) || expression_constructs_class(r, class_name)
        }
        Expression::Not(e)
        | Expression::COk(e)
        | Expression::CErr(e)
        | Expression::CJust(e)
        | Expression::Unwrap(e)
        | Expression::IsError(e)
        | Expression::IsNothing(e)
        | Expression::Propagate(e)
        | Expression::FieldAccess(e, _) => expression_constructs_class(e, class_name),
        Expression::MethodCall(obj, _, args) => {
            expression_constructs_class(obj, class_name)
                || args
                    .iter()
                    .any(|e| expression_constructs_class(e, class_name))
        }
        Expression::ListValue(items) | Expression::Tuple(items) => items
            .iter()
            .any(|e| expression_constructs_class(e, class_name)),
        Expression::Constructor(_, args) => args
            .iter()
            .any(|e| expression_constructs_class(e, class_name)),
        Expression::Lambda(_) | Expression::ClassInstance(_) => false,
        Expression::CTrue
        | Expression::CFalse
        | Expression::CInt(_)
        | Expression::CReal(_)
        | Expression::CString(_)
        | Expression::CVoid
        | Expression::Var(_)
        | Expression::CNothing => false,
    }
}

/// `obj.field = exp`: the field must exist, be declared with `var`, and receive a
/// value of its declared type. Mutability belongs to the field, not to the binding
/// holding `obj`, so `val p = Point(); p.x = 1` is accepted when `x` is a var.
fn check_field_assignment_stmt(
    obj: Expression,
    field: Name,
    exp: Expression,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let (class, decl) = lookup_field(&obj, &field, env)?;
    if !decl.mutable {
        return Err(format!(
            "[Type Error] field '{}' of class '{}' is a val and cannot be reassigned.",
            field, class.name
        ));
    }
    let exp_type = check_expr(exp, env)?;
    if !type_fits(&decl.field_type, &exp_type) {
        return Err(format!(
            "[Type Error] field '{}' of class '{}' expects {}, found {}.",
            field, class.name, decl.field_type, exp_type
        ));
    }
    Ok(env.clone())
}

fn check_class_def_stmt(
    class: Class,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    if env.lookup_class(&class.name).is_some() {
        return Err(format!(
            "[Type Error] class '{}' is already declared.",
            class.name
        ));
    }
    if let Some(existing) = env.lookup_var_or_func(&class.name) {
        let kind = match existing {
            crate::environment::environment::FuncOrVar::Var(_) => "variable",
            crate::environment::environment::FuncOrVar::Func(_) => "function",
        };
        return Err(format!(
            "[Type Error] class '{}' conflicts with {} '{}'.",
            class.name, kind, class.name
        ));
    }
    let mut new_env = env.clone();
    // Registered before its members, so fields and methods can mention the class itself.
    new_env.map_class(class.clone());

    let mut field_names = HashSet::new();
    for field in &class.fields {
        if !field_names.insert(field.name.clone()) {
            return Err(format!(
                "[Type Error] field '{}' is declared more than once in class '{}'.",
                field.name, class.name
            ));
        }
        check_type_is_known(&field.field_type, &new_env)?;
        if !field_initializer_is_closed(&field.initializer, &new_env) {
            return Err(format!(
                "[Type Error] field initializer for '{}.{}' must be closed.",
                class.name, field.name
            ));
        }
        if expression_constructs_class(&field.initializer, &class.name) {
            return Err(format!(
                "[Type Error] recursive field initializer for '{}.{}' cannot construct '{}'.",
                class.name, field.name, class.name
            ));
        }
        let init_type = check_expr(*field.initializer.clone(), &new_env)?;
        if !type_fits(&field.field_type, &init_type) {
            return Err(format!(
                "[Type Error] field '{}' of class '{}' expects {}, found {}.",
                field.name, class.name, field.field_type, init_type
            ));
        }
    }

    let self_type = Type::TClass(class.name.clone());
    let mut method_names = HashSet::new();
    for method in &class.methods {
        if !method_names.insert(method.name.clone()) {
            return Err(format!(
                "[Type Error] method '{}' is declared more than once in class '{}'.",
                method.name, class.name
            ));
        }
        match method.params.first() {
            Some(first) if first.argument_name == "self" && first.argument_type == self_type => {}
            _ => {
                return Err(format!(
                    "[Type Error] first parameter of method '{}' must be 'self: {}'.",
                    method.name, class.name
                ))
            }
        }
    }
    // Bodies are checked after every signature is known. Methods are not global
    // functions, so the environment returned by each check is discarded. The body is
    // checked under the qualified name `Class.method`, which no call site can spell,
    // so a method cannot call itself without a receiver.
    for method in &class.methods {
        let mut qualified = method.clone();
        qualified.name = format!("{}.{}", class.name, method.name);
        check_func_def_stmt(qualified, &new_env)?;
    }
    Ok(new_env)
}

fn check_adt_declarations_stmt(
    name: Name,
    cons: Vec<ValueConstructor>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let mut new_env = env.clone();
    new_env.map_adt(name.clone(), cons);
    Ok(new_env)
}

fn check_return_stmt(
    exp: Box<Expression>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let new_env = env.clone();

    if !new_env.scoped_function() {
        return Err("[Type Error] return outside function.".to_string());
    }

    let ret_type = check_expr(*exp, &new_env)?;

    let current_func = env.lookup_function(&env.current_func);

    if current_func.is_none() {
        return Err(format!("Type checker: No function to return from"));
    }

    let current_func = current_func.unwrap();

    if !type_fits(&current_func.kind, &ret_type) {
        return Err(format!(
            "[Type Error] return type of function '{}' expects {}, found {}.",
            current_func.name, current_func.kind, ret_type
        ));
    }
    return Ok(new_env);
}
//TODO: Apresentar Asserts
fn check_assert(
    expr1: Box<Expression>,
    expr2: Box<Expression>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let type1 = check_expr(*expr1, env)?;
    let type2 = check_expr(*expr2, env)?;

    if type1 != Type::TBool {
        Err("[Type Error] First Assert expression must be of type Boolean.".to_string())
    } else if type2 != Type::TString {
        Err("[Type Error] Second Assert expression must be of type String.".to_string())
    } else {
        Ok(env.clone())
    }
}

fn check_assert_true(
    expr1: Box<Expression>,
    expr2: Box<Expression>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let expr_type = check_expr(*expr1, env)?;
    let expr_type2 = check_expr(*expr2, env)?;
    if expr_type != Type::TBool {
        Err("[Type Error] AssertTrue expression must be of type Boolean.".to_string())
    } else if expr_type2 != Type::TString {
        Err("[Type Error] Second AssertTrue expression must be of type String.".to_string())
    } else {
        Ok(env.clone())
    }
}

fn check_assert_false(
    expr1: Box<Expression>,
    expr2: Box<Expression>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let expr_type = check_expr(*expr1, env)?;
    let expr_type2 = check_expr(*expr2, env)?;
    if expr_type != Type::TBool {
        Err("[Type Error] AssertFalse expression must be of type Boolean.".to_string())
    } else if expr_type2 != Type::TString {
        Err("[Type Error] Second AssertFalse expression must be of type String.".to_string())
    } else {
        Ok(env.clone())
    }
}

fn check_assert_eq(
    lhs: Box<Expression>,
    rhs: Box<Expression>,
    err: Box<Expression>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let lhs_type = check_expr(*lhs, env)?;
    let rhs_type = check_expr(*rhs, env)?;
    let err_type = check_expr(*err, env)?;
    if lhs_type != rhs_type {
        Err(format!(
            "[Type Error] AssertEQ expressions must have the same type. Found {:?} and {:?}.",
            lhs_type, rhs_type
        ))
    } else if err_type != Type::TString {
        Err("[Type Error] Third AssertEQ expression must be of type String.".to_string())
    } else {
        Ok(env.clone())
    }
}

fn check_assert_neq(
    lhs: Box<Expression>,
    rhs: Box<Expression>,
    err: Box<Expression>,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let lhs_type = check_expr(*lhs, env)?;
    let rhs_type = check_expr(*rhs, env)?;
    let err_type = check_expr(*err, env)?;
    if lhs_type != rhs_type {
        Err(format!(
            "[Type Error] AssertNEQ expressions must have the same type. Found {:?} and {:?}.",
            lhs_type, rhs_type
        ))
    } else if err_type != Type::TString {
        Err("[Type Error] Third AssertNEQ expression must be of type String.".to_string())
    } else {
        Ok(env.clone())
    }
}

//TODO: Apresentar TestDef
fn check_test_function_stmt(
    function: Function,
    env: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    if env.lookup_test(&function.name).is_some() {
        return Err(format!(
            "[Type Error] Test function '{}' already exists.",
            function.name
        ));
    }
    if !function.params.is_empty() {
        return Err("[Type Error] Test functions must not have parameters.".into());
    }
    if function.kind != Type::TVoid {
        return Err("[Type Error] Test functions must return void.".into());
    }
    if let Some(ref body) = function.body {
        check_block((**body).clone(), env)?;
    }

    let mut final_env = env.clone();
    final_env.map_test(function);
    Ok(final_env)
}

fn merge_environments(
    env1: &Environment<Type>,
    env2: &Environment<Type>,
) -> Result<Environment<Type>, ErrorMessage> {
    let mut merged = env1.clone();

    // Get all variables defined in either environment
    for (name, (mutable2, type2)) in env2.get_all_variables() {
        match env1.lookup(&name) {
            Some((mutable1, type1)) => {
                // Variable exists in both branches
                // Check mutability first - if either is constant, result must be constant
                let final_mutable = mutable1 && mutable2;

                // Then check types
                if type1 == Type::TAny {
                    // If type1 is TAny, use type2
                    merged.map_variable(name.clone(), final_mutable, type2.clone());
                } else if type2 == Type::TAny {
                    // If type2 is TAny, keep type1
                    merged.map_variable(name.clone(), final_mutable, type1.clone());
                } else if type1 != type2 {
                    return Err(format!(
                        "[Type Error] Variable '{}' has inconsistent types in different branches: '{:?}' and '{:?}'",
                        name, type1, type2
                    ));
                } else {
                    // Types match, update with combined mutability
                    merged.map_variable(name.clone(), final_mutable, type1.clone());
                }
            }
            None => {
                // Variable only exists in else branch - it's conditionally defined
                merged.map_variable(name.clone(), mutable2, type2.clone());
            }
        }
    }

    //TODO: should we merge ADTs and functions?

    Ok(merged)
}

/*
#[cfg(test)]
mod tests {
    use super::*;
    use crate::environment::environment::Environment;
    use crate::ir::ast::Expression::*;
    use crate::ir::ast::FormalArgument;
    use crate::ir::ast::Function;
    use crate::ir::ast::Statement::*;
    use crate::ir::ast::Type;

    #[test]
    fn check_assignment() {
        let env: Environment<Type> = Environment::new();
        // Declare variable 'a' first
        let env = check_stmt(
            Statement::VarDeclaration("a".to_string(), Box::new(CTrue)),
            &env,
        )
        .unwrap();
        let assignment = Assignment("a".to_string(), Box::new(CTrue));

        match check_stmt(assignment, &env) {
            Ok(_) => assert!(true),
            Err(s) => assert!(false, "{}", s),
        }
    }

    #[test]
    fn check_assignment_error2() {
        let env: Environment<Type> = Environment::new();
        // Declare variable 'a' first
        let env = check_stmt(
            Statement::VarDeclaration("a".to_string(), Box::new(CTrue)),
            &env,
        )
        .unwrap();
        let assignment1 = Assignment("a".to_string(), Box::new(CTrue));
        let assignment2 = Assignment("a".to_string(), Box::new(CInt(1)));
        let program = Sequence(Box::new(assignment1), Box::new(assignment2));

        assert!(
            matches!(check_stmt(program, &env), Err(_)),
            "[Type Error on '__main__()'] 'a' has mismatched types: expected 'TBool', found 'TInteger'."
        );
    }

    #[test]
    fn check_if_then_else_error() {
        let env: Environment<Type> = Environment::new();

        let stmt = IfThenElse(
            Box::new(CInt(1)),
            Box::new(Assignment("a".to_string(), Box::new(CInt(1)))),
            Some(Box::new(Assignment("b".to_string(), Box::new(CReal(2.0))))),
        );

        assert!(
            matches!(check_stmt(stmt, &env), Err(_)),
            "[Type Error on '__main__()'] if expression must be boolean."
        );
    }

    #[test]
    fn check_while_error() {
        let env: Environment<Type> = Environment::new();

        let assignment1 = Assignment("a".to_string(), Box::new(CInt(3)));
        let assignment2 = Assignment("b".to_string(), Box::new(CInt(0)));
        let stmt = While(
            Box::new(CInt(1)),
            Box::new(Assignment(
                "b".to_string(),
                Box::new(Add(Box::new(Var("b".to_string())), Box::new(CInt(1)))),
            )),
        );
        let program = Sequence(
            Box::new(assignment1),
            Box::new(Sequence(Box::new(assignment2), Box::new(stmt))),
        );

        assert!(
            matches!(check_stmt(program, &env), Err(_)),
            "[Type Error on '__main__()'] while expression must be boolean."
        );
    }

    #[test]
    #[ignore = "not yet implemented"]
    fn check_func_def() {
        let env: Environment<Type> = Environment::new();

        let func = FuncDef(Function {
            name: "add".to_string(),
            kind: Type::TInteger,
            params: vec![
                FormalArgument::new("a".to_string(), Type::TInteger),
                FormalArgument::new("b".to_string(), Type::TInteger),
            ],
            body: Some(Box::new(Return(Box::new(Add(
                Box::new(Var("a".to_string())),
                Box::new(Var("b".to_string())),
            ))))),
        });
        match check_stmt(func, &env) {
            Ok(_) => assert!(true),
            Err(s) => assert!(false, "{}", s),
        }
    }

    #[test]
    fn test_if_else_consistent_types() {
        let env = Environment::new();
        // Declare variable 'x' first
        let env = check_stmt(
            Statement::VarDeclaration("x".to_string(), Box::new(Expression::CInt(0))),
            &env,
        )
        .unwrap();
        let stmt = Statement::IfThenElse(
            Box::new(Expression::CTrue),
            Box::new(Statement::Assignment(
                "x".to_string(),
                Box::new(Expression::CInt(1)),
            )),
            Some(Box::new(Statement::Assignment(
                "x".to_string(),
                Box::new(Expression::CInt(2)),
            ))),
        );

        // Should succeed - x is consistently an integer in both branches
        assert!(check_stmt(stmt, &env).is_ok());
    }

    #[test]
    fn test_if_else_inconsistent_types() {
        let env = Environment::new();
        let stmt = Statement::IfThenElse(
            Box::new(Expression::CTrue),
            Box::new(Statement::Assignment(
                "x".to_string(),
                Box::new(Expression::CInt(1)),
            )),
            Some(Box::new(Statement::Assignment(
                "x".to_string(),
                Box::new(Expression::CString("hello".to_string())),
            ))),
        );

        // Should fail - x has different types in different branches
        assert!(check_stmt(stmt, &env).is_err());
    }

    #[test]
    fn test_if_else_partial_definition() {
        let env = Environment::new();
        // Declare variable 'x' first
        let env = check_stmt(
            Statement::VarDeclaration("x".to_string(), Box::new(Expression::CInt(0))),
            &env,
        )
        .unwrap();
        let stmt = Statement::Sequence(
            Box::new(Statement::IfThenElse(
                Box::new(Expression::CTrue),
                Box::new(Statement::Assignment(
                    "x".to_string(),
                    Box::new(Expression::CInt(1)),
                )),
                None,
            )),
            Box::new(Statement::Assignment(
                "x".to_string(),
                Box::new(Expression::CInt(2)),
            )),
        );

        // Should succeed - x is conditionally defined in then branch
        // and later used consistently as an integer
        assert!(check_stmt(stmt, &env).is_ok());
    }

    #[test]
    fn test_variable_assignment() {
        let env = Environment::new();
        // Declare variable 'x' first
        let env = check_stmt(
            Statement::VarDeclaration("x".to_string(), Box::new(Expression::CInt(0))),
            &env,
        )
        .unwrap();
        let stmt = Statement::Assignment("x".to_string(), Box::new(Expression::CInt(42)));

        // Should succeed and add x:integer to environment
        let new_env = check_stmt(stmt, &env).unwrap();
        assert_eq!(
            new_env.lookup(&"x".to_string()),
            Some((true, Type::TInteger))
        );
    }

    #[test]
    fn test_variable_reassignment_same_type() {
        let mut env = Environment::new();
        env.map_variable("x".to_string(), true, Type::TInteger);

        let stmt = Statement::Assignment("x".to_string(), Box::new(Expression::CInt(100)));

        // Should succeed - reassigning same type
        assert!(check_stmt(stmt, &env).is_ok());
    }

    #[test]
    fn test_variable_reassignment_different_type() {
        let mut env = Environment::new();
        env.map_variable("x".to_string(), true, Type::TInteger);

        let stmt = Statement::Assignment(
            "x".to_string(),
            Box::new(Expression::CString("hello".to_string())),
        );

        // Should fail - trying to reassign different type
        assert!(check_stmt(stmt, &env).is_err());
    }

    #[test]
    fn test_function_scoping() {
        let mut env: Environment<i32> = Environment::new();

        let global_func = Function {
            name: "global".to_string(),
            kind: Type::TVoid,
            params: Vec::new(),
            body: None,
        };

        let _local_func = Function {
            name: "local".to_string(),
            kind: Type::TVoid,
            params: Vec::new(),
            body: None,
        };

        // Test function scoping
        env.map_function(global_func.clone());
        assert!(env.lookup_function(&"global".to_string()).is_some());
    }

    #[test]
    fn test_for_valid_integer_list() {
        let mut env = Environment::new();
        env.map_variable("sum".to_string(), true, Type::TInteger);
        let stmt = Statement::For(
            "x".to_string(),
            Box::new(Expression::ListValue(vec![
                Expression::CInt(1),
                Expression::CInt(2),
                Expression::CInt(3),
            ])),
            Box::new(Statement::Assignment(
                "sum".to_string(),
                Box::new(Expression::Add(
                    Box::new(Expression::Var("sum".to_string())),
                    Box::new(Expression::Var("x".to_string())),
                )),
            )),
        );
        assert!(check_stmt(stmt, &env).is_ok());
    }

    #[test]
    fn test_for_mixed_type_list() {
        let env = Environment::new();
        let stmt = Statement::For(
            "x".to_string(),
            Box::new(Expression::ListValue(vec![
                Expression::CInt(1),
                Expression::CString("hello".to_string()),
                Expression::CInt(3),
            ])),
            Box::new(Statement::Assignment(
                "x".to_string(),
                Box::new(Expression::CInt(1)),
            )),
        );
        // Should fail - list contains mixed types (integers and strings)
        assert!(check_stmt(stmt, &env).is_err());
    }

    #[test]
    fn test_for_empty_list() {
        let env = Environment::new();
        // Declare variable 'x' first
        let env = check_stmt(
            Statement::VarDeclaration("x".to_string(), Box::new(Expression::CInt(0))),
            &env,
        )
        .unwrap();
        let stmt = Statement::For(
            "x".to_string(),
            Box::new(Expression::ListValue(vec![])),
            Box::new(Statement::Assignment(
                "x".to_string(),
                Box::new(Expression::CInt(1)),
            )),
        );
        // Should succeed - empty list is valid, though no iterations will occur
        assert!(check_stmt(stmt, &env).is_ok());
    }

    #[test]
    fn test_for_iterator_variable_reassignment() {
        let env = Environment::new();
        let stmt = Statement::For(
            "x".to_string(),
            Box::new(Expression::ListValue(vec![
                Expression::CInt(1),
                Expression::CInt(2),
            ])),
            Box::new(Statement::Assignment(
                "x".to_string(),
                Box::new(Expression::CString("invalid".to_string())),
            )),
        );
        // Should fail - trying to assign string to iterator variable when iterating over integers
        assert!(check_stmt(stmt, &env).is_err());
    }

    #[test]
    fn test_for_nested_loops() {
        let env = Environment::new();
        // Declare variable 'sum' first
        let env = check_stmt(
            Statement::VarDeclaration("sum".to_string(), Box::new(Expression::CInt(0))),
            &env,
        )
        .unwrap();
        let stmt = Statement::For(
            "i".to_string(),
            Box::new(Expression::ListValue(vec![
                Expression::CInt(1),
                Expression::CInt(2),
            ])),
            Box::new(Statement::For(
                "j".to_string(),
                Box::new(Expression::ListValue(vec![
                    Expression::CInt(3),
                    Expression::CInt(4),
                ])),
                Box::new(Statement::Assignment(
                    "sum".to_string(),
                    Box::new(Expression::Add(
                        Box::new(Expression::Var("i".to_string())),
                        Box::new(Expression::Var("j".to_string())),
                    )),
                )),
            )),
        );

        // Should succeed - nested loops with proper variable usage
        assert!(check_stmt(stmt, &env).is_ok());
    }

    #[test]
    fn test_for_variable_scope() {
        let mut env = Environment::new();
        env.map_variable("x".to_string(), true, Type::TString); // x is defined as string in outer scope

        let stmt = Statement::For(
            "x".to_string(), // reusing name x as iterator
            Box::new(Expression::ListValue(vec![
                Expression::CInt(1),
                Expression::CInt(2),
            ])),
            Box::new(Statement::Assignment(
                "y".to_string(),
                Box::new(Expression::Var("x".to_string())),
            )),
        );

        // Should not succeed - for loop creates new scope, x is temporarily an integer
        // TODO: Let discuss this case here next class.
        assert!(check_stmt(stmt, &env).is_err());
    }

    #[test]
    fn test_assert_bool_ok() {
        let env: Environment<Type> = Environment::new();
        let stmt = Statement::Assert(
            Box::new(Expression::CTrue),
            Box::new(Expression::CString("msg".to_string())),
        );
        assert!(check_stmt(stmt, &env).is_ok());
    }

    //TODO: Apresentar TypeChecker de Asserts (Testes)
    mod assert_tests {
        use super::*;

        #[test]
        fn test_assert_bool_error() {
            let env: Environment<Type> = Environment::new();
            let stmt = Statement::Assert(
                Box::new(Expression::CInt(1)),                    // não booleano
                Box::new(Expression::CString("msg".to_string())), // segundo argumento pode ser qualquer um válido
            );
            assert!(check_stmt(stmt, &env).is_err());
        }

        #[test]
        fn test_assert_true_ok() {
            let env = Environment::new();
            let stmt = Statement::AssertTrue(
                Box::new(Expression::CTrue),
                Box::new(Expression::CString("ok".to_string())),
            );
            assert!(check_stmt(stmt, &env).is_ok());
        }

        #[test]
        fn test_assert_false_ok() {
            let env = Environment::new();
            let stmt = Statement::AssertFalse(
                Box::new(Expression::CFalse),
                Box::new(Expression::CString("false".to_string())),
            );
            assert!(check_stmt(stmt, &env).is_ok());
        }

        #[test]
        fn test_assert_eq_same_type() {
            let env = Environment::new();
            let stmt = Statement::AssertEQ(
                Box::new(Expression::CInt(1)),
                Box::new(Expression::CInt(2)),
                Box::new(Expression::CString("eq".to_string())),
            );
            assert!(check_stmt(stmt, &env).is_ok());
        }

        #[test]
        fn test_assert_eq_mismatch_type() {
            let env = Environment::new();
            let stmt = Statement::AssertEQ(
                Box::new(Expression::CInt(1)),
                Box::new(Expression::CString("x".to_string())),
                Box::new(Expression::CString("eq".to_string())),
            );
            assert!(check_stmt(stmt, &env).is_err());
        }

        #[test]
        fn test_assert_neq_same_type() {
            let env = Environment::new();
            let stmt = Statement::AssertNEQ(
                Box::new(Expression::CInt(1)),
                Box::new(Expression::CInt(2)),
                Box::new(Expression::CString("neq".to_string())),
            );
            assert!(check_stmt(stmt, &env).is_ok());
        }

        #[test]
        fn test_assert_neq_mismatch_type() {
            let env = Environment::new();
            let stmt = Statement::AssertNEQ(
                Box::new(Expression::CTrue),
                Box::new(Expression::CString("x".to_string())),
                Box::new(Expression::CString("neq".to_string())),
            );
            assert!(check_stmt(stmt, &env).is_err());
        }

        #[test]
        fn test_assert_error_msg_not_string() {
            let env = Environment::new();
            let stmt = Statement::Assert(
                Box::new(Expression::CTrue),
                Box::new(Expression::CTrue), // Error message must be a string
            );
            assert!(check_stmt(stmt, &env).is_err());
        }

        #[test]
        fn test_assert_true_error_msg_not_string() {
            let env = Environment::new();
            let stmt = Statement::AssertTrue(
                Box::new(Expression::CTrue),
                Box::new(Expression::CTrue), // Error message must be a string
            );
            assert!(check_stmt(stmt, &env).is_err());
        }

        #[test]
        fn test_assert_false_error_msg_not_string() {
            let env = Environment::new();
            let stmt = Statement::AssertFalse(
                Box::new(Expression::CFalse),
                Box::new(Expression::CTrue), // Error message must be a string
            );
            assert!(check_stmt(stmt, &env).is_err());
        }

        #[test]
        fn test_assert_eq_error_msg_not_string() {
            let env = Environment::new();
            let stmt = Statement::AssertEQ(
                Box::new(Expression::CTrue),
                Box::new(Expression::CTrue),
                Box::new(Expression::CTrue), // Error message must be a string
            );
            assert!(check_stmt(stmt, &env).is_err());
        }

        #[test]
        fn test_assert_neq_error_msg_not_string() {
            let env = Environment::new();
            let stmt = Statement::AssertNEQ(
                Box::new(Expression::CTrue),
                Box::new(Expression::CFalse),
                Box::new(Expression::CTrue), // Error message must be a string
            );
            assert!(check_stmt(stmt, &env).is_err());
        }

        #[test]
        fn test_assert_error_msg_string() {
            let env = Environment::new();
            let stmt = Statement::Assert(
                Box::new(Expression::CTrue),
                Box::new(Expression::CString("assert".to_string())), // Error message must be a string
            );
            assert!(check_stmt(stmt, &env).is_ok());
        }

        #[test]
        fn test_assert_true_error_msg_string() {
            let env = Environment::new();
            let stmt = Statement::AssertTrue(
                Box::new(Expression::CTrue),
                Box::new(Expression::CString("asserttrue".to_string())), // Error message must be a string
            );
            assert!(check_stmt(stmt, &env).is_ok());
        }

        #[test]
        fn test_assert_false_error_msg_string() {
            let env = Environment::new();
            let stmt = Statement::AssertFalse(
                Box::new(Expression::CFalse),
                Box::new(Expression::CString("assertfalse".to_string())), // Error message must be a string
            );
            assert!(check_stmt(stmt, &env).is_ok());
        }

        #[test]
        fn test_assert_eq_error_msg_string() {
            let env = Environment::new();
            let stmt = Statement::AssertEQ(
                Box::new(Expression::CTrue),
                Box::new(Expression::CTrue),
                Box::new(Expression::CString("eq".to_string())), // Error message must be a string
            );
            assert!(check_stmt(stmt, &env).is_ok());
        }

        #[test]
        fn test_assert_neq_error_msg_string() {
            let env = Environment::new();
            let stmt = Statement::AssertNEQ(
                Box::new(Expression::CTrue),
                Box::new(Expression::CFalse),
                Box::new(Expression::CString("neq".to_string())), // Error message must be a string
            );
            assert!(check_stmt(stmt, &env).is_ok());
        }
    }

    //TODO: Apresentar TypeChecker de TestDef (Testes)
    mod testdef_tests {
        use super::*;

        #[test]
        fn test_check_valid_test_function() {
            let env: Environment<Type> = Environment::new();
            let stmt = TestDef(Function {
                name: "valid_function".to_string(),
                kind: Type::TVoid,
                params: vec![],
                body: Some(Box::new(Block(vec![
                    Statement::VarDeclaration("a".to_string(), Box::new(Expression::CInt(10))),
                    Statement::VarDeclaration("b".to_string(), Box::new(Expression::CInt(5))),
                    Statement::AssertEQ(
                        Box::new(Expression::Add(
                            Box::new(Expression::Var("a".to_string())),
                            Box::new(Expression::Var("b".to_string())),
                        )),
                        Box::new(Expression::CInt(15)),
                        Box::new(Expression::CString("A soma deveria ser 15".to_string())),
                    ),
                ]))),
            });
            assert!(check_stmt(stmt, &env).is_ok());
        }

        #[test]
        fn test_check_test_function_with_params() {
            let env: Environment<Type> = Environment::new();
            let stmt = TestDef(Function {
                name: "invalid_function".to_string(),
                kind: Type::TVoid,
                params: vec![FormalArgument::new("param".to_string(), Type::TString)], // Must have no parameters
                body: None,
            });

            assert!(check_stmt(stmt.clone(), &env).is_err());

            let error = match check_stmt(stmt, &env) {
                Ok(_) => "Expected an error, but got Ok".to_string(),
                Err(error) => error,
            };

            assert_eq!(
                error,
                "[Type Error] Test functions must not have parameters.".to_string()
            );
        }

        #[test]
        fn test_check_test_function_with_non_void_return() {
            let env: Environment<Type> = Environment::new();
            let stmt = TestDef(Function {
                name: "invalid_function".to_string(),
                kind: Type::TInteger, // Must be TVoid!
                params: vec![],
                body: Some(Box::new(Block(vec![
                    Statement::VarDeclaration("a".to_string(), Box::new(Expression::CInt(10))),
                    Statement::VarDeclaration("b".to_string(), Box::new(Expression::CInt(5))),
                    Statement::AssertEQ(
                        Box::new(Expression::Add(
                            Box::new(Expression::Var("a".to_string())),
                            Box::new(Expression::Var("b".to_string())),
                        )),
                        Box::new(Expression::CInt(15)),
                        Box::new(Expression::CString("A soma deveria ser 15".to_string())),
                    ),
                ]))),
            });

            assert!(check_stmt(stmt.clone(), &env).is_err());

            let error = match check_stmt(stmt, &env) {
                Ok(_) => "Expected an error, but got Ok".to_string(),
                Err(error) => error,
            };

            assert_eq!(
                error,
                "[Type Error] Test functions must return void.".to_string()
            );
        }

        #[test]
        fn test_check_duplicate_test_function() {
            let mut env: Environment<Type> = Environment::new();
            let first_func = TestDef(Function {
                name: "duplicate".to_string(),
                kind: Type::TVoid,
                params: vec![],
                body: Some(Box::new(Block(vec![
                    Statement::VarDeclaration("a".to_string(), Box::new(Expression::CInt(10))),
                    Statement::VarDeclaration("b".to_string(), Box::new(Expression::CInt(5))),
                    Statement::AssertEQ(
                        Box::new(Expression::Add(
                            Box::new(Expression::Var("a".to_string())),
                            Box::new(Expression::Var("b".to_string())),
                        )),
                        Box::new(Expression::CInt(15)),
                        Box::new(Expression::CString("A soma deveria ser 15".to_string())),
                    ),
                ]))),
            });

            env = check_stmt(first_func, &env).unwrap();

            let stmt = TestDef(Function {
                name: "duplicate".to_string(),
                kind: Type::TVoid,
                params: vec![],
                body: Some(Box::new(Block(vec![
                    Statement::VarDeclaration("a".to_string(), Box::new(Expression::CInt(10))),
                    Statement::VarDeclaration("b".to_string(), Box::new(Expression::CInt(5))),
                    Statement::AssertEQ(
                        Box::new(Expression::Add(
                            Box::new(Expression::Var("a".to_string())),
                            Box::new(Expression::Var("b".to_string())),
                        )),
                        Box::new(Expression::CInt(15)),
                        Box::new(Expression::CString("A soma deveria ser 15".to_string())),
                    ),
                ]))),
            });

            assert!(check_stmt(stmt.clone(), &env).is_err());

            let error = match check_stmt(stmt, &env) {
                Ok(_) => "Expected an error, but got Ok".to_string(),
                Err(error) => error,
            };

            assert_eq!(
                error,
                "[Type Error] Test function 'duplicate' already exists.".to_string()
            );
        }
    }
}
*/
