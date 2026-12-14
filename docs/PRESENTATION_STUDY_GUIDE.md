# R-Python com classes: documentação técnica e roteiro de apresentação

Este documento apresenta a extensão do R-Python com classes, desenvolvida em três fases e um bônus:

| Etapa | Entrega | Situação |
|---|---|---|
| Fase 1 | Parser: sintaxe de classes, campos, métodos, acesso a membros e atribuição a campo | apresentada |
| Fase 2 | Type checker: regras de tipo para classes, membros, `self` e retornos | a apresentar |
| Fase 3 | Interpretador: objetos em execução, métodos, identidade e CLI tipado | a apresentar |
| Bônus | Geração de código de três endereços (TAC) com pretty printer e saída em arquivo | a apresentar |

Ele serve a dois públicos ao mesmo tempo:

- **quem quer entender o projeto**: as seções 1 a 8 explicam a proposta, a arquitetura, cada fase e a evolução entre elas, sempre com o código real;
- **quem vai apresentar**: a seção 9 é o roteiro prático, em seis passos cronológicos, com os comandos, os arquivos a abrir e o que dizer em cada momento.

As Fases 2 e 3 e o bônus seguem o mesmo formato para cada funcionalidade:

> **O que foi implementado**: a regra ou comportamento, em linguagem direta.
> **Código**: o arquivo, a função e o trecho real responsável.
> **Demonstração**: o comando que prova o funcionamento e a saída esperada.

Todos os comandos deste documento foram executados na `main` atual e as saídas mostradas são as reais. Os trechos de código são cópias do código-fonte; quando um trecho é longo, as linhas omitidas aparecem como `// ...`.

---

## 1. Visão geral do projeto

### 1.1 Proposta e objetivos

O R-Python é uma linguagem didática com sintaxe inspirada em Python, implementada em Rust. Antes deste trabalho, a linguagem já tinha parser, type checker, interpretador, biblioteca padrão e pretty printer para funções, variáveis `val`/`var`, controle de fluxo, listas, tuplas, ADTs, `Result`/`Maybe` e testes.

O objetivo do projeto foi acrescentar **classes** à linguagem em todas as camadas do compilador:

1. reconhecer a sintaxe de classes (Fase 1);
2. rejeitar programas com classes mal tipados antes de executar (Fase 2);
3. executar objetos com estado, métodos e identidade (Fase 3);
4. traduzir programas para código de três endereços, como no capítulo de representação intermediária do livro do Dragão (bônus).

O recorte de classes é deliberadamente pequeno:

```rpy
class Point:
    var x: Int = 0;
    var y: Int = 0;

    def init(self: Point, x: Int, y: Int) -> Unit:
        self.x = x;
        self.y = y;
    end;

    def get_x(self: Point) -> Int:
        return self.x;
    end;
end;

val p = Point();
p.init(3, 4);
val px = p.get_x();
assert(px == 3, "x deveria ser 3");
```

- campos tipados com valor padrão, `val` (imutável) ou `var` (mutável);
- métodos com `self` explícito na definição e implícito na chamada;
- instanciação sem argumentos (`Point()`), que usa os valores padrão;
- sem herança, construtores com argumentos ou visibilidade.

Esse programa está em `examples/classes/point_full.rpy`.

### 1.2 Pipeline do compilador

```text
arquivo .rpy
    |
    v
parser (nom) ............................ Fase 1: Vec<Statement>
    |
    v
type checker ............................ Fase 2: Environment<Type>
    |
    +--> interpretador .................. Fase 3: Environment<Expression>
    |
    +--> lowering TAC --> Program ....... Bônus: IR de três endereços
              |
              v
         pretty printer --> arquivo .tac
```

Desde a Fase 3, o CLI passa todo programa pelo type checker antes de executar ou gerar TAC. Um programa mal tipado nunca roda e nunca é traduzido.

### 1.3 Organização do código

| Caminho | Papel | Fases que mexeram |
|---|---|---|
| `src/ir/ast.rs` | AST: `Expression`, `Statement`, `Type`, `Class`, `FieldDeclaration`, `ClassInstance` | 1, 3 |
| `src/parser/` | parser em nom: `parser_stmt.rs`, `parser_expr.rs`, `parser_type.rs`, `keywords.rs` | 1 |
| `src/environment/environment.rs` | `Environment<A>`: escopos de variáveis, funções, ADTs e classes | 2 |
| `src/type_checker/` | `statement_type_checker.rs` e `expression_type_checker.rs` | 1 (stubs), 2, 3 |
| `src/interpreter/` | `statement_execute.rs` e `expression_eval.rs` | 3 |
| `src/pretty_print/` | pretty printer de código-fonte sobre combinadores `Doc` | 1, 3 |
| `src/tacl/` | bônus TAC: `ir.rs`, `lower.rs`, `print.rs` | bônus |
| `src/main.rs` | CLI: parse, type check, execução ou `--tac` | 3 |
| `examples/classes/` | programas de classe e `type_errors/` com um erro de tipo por arquivo | 1, 2, 3 |
| `examples/tacl/` | programas `.rpy` e o TAC esperado (`.tac`) | bônus |
| `examples/typecheck.rs` | runner que só faz o type check | 2 |
| `tests/` | testes de integração por fase | todas |

### 1.4 Como executar e testar

Requisito: Rust estável com `cargo` (o CI usa `dtolnay/rust-toolchain@stable`).

```bash
git clone https://github.com/mateuseap/r-python.git
cd r-python
cargo build
```

| Objetivo | Comando |
|---|---|
| executar um programa | `cargo run -- <arquivo.rpy>` |
| só checar tipos | `cargo run --example typecheck -- <arquivo.rpy>` |
| gerar TAC (imprime e salva) | `cargo run -- <arquivo.rpy> --tac <saida.tac>` |
| todos os testes, como no CI | `cargo test --all-targets --all-features` |
| testes de um arquivo | `cargo test --test <nome_do_arquivo_sem_rs>` |

Códigos de saída do CLI: `0` sucesso, `1` erro de leitura, parse, tipo, TAC ou execução, `2` uso inválido. Sem argumentos, o CLI executa um pequeno programa embutido.

### 1.5 Linha do tempo e PRs

| Fase | PR | Conteúdo |
|---|---|---|
| 1 | #1 | programas de exemplo (`hello`, `grades`, `math_demo`, `statistics`) |
| 1 | #2 | declaração de classes, campos e métodos no parser |
| 1 | #3 | acesso a membros, chamada de método e atribuição a campo no parser |
| 1 | #4 | guia e apresentação do parser |
| 1 | #5 | release da Fase 1 na `main` |
| 2 | #6 | type check de declarações de classe, métodos e instanciação |
| 2 | #7 | type check de acesso a campo, chamada de método e atribuição a campo |
| 2 | #8 | runner `examples/typecheck.rs` e programas com erro de tipo |
| 2 | #9 | guia e apresentação do type checker |
| 3 | #10 a #13 | planejamento da Fase 3 e contrato do TAC |
| 3 | #14 | valores de instância em runtime e identidade |
| 3 | #15 | instanciação e acesso a campos no interpretador |
| 3 | #16 | chamadas de método no interpretador |
| 3 | #17 | CLI tipado e pretty print de classes |
| Bônus | #18 | IR TAC, expressões e controle de fluxo |
| Bônus | #19 | funções, pretty printer TAC e arquivo `.tac` |
| 3 e bônus | #20 | revisão adversarial, correções e material final |
| 3 e bônus | #22 | release das Fases 2 e 3 e do bônus na `main` |

---

## 2. Fase 1: o parser de classes

A Fase 1 já foi apresentada. Esta seção resume o que ela entregou, porque as Fases 2 e 3 constroem diretamente sobre essas estruturas.

### 2.1 Ponto de partida

Antes da Fase 1, `class` não era palavra reservada e a AST não tinha nenhum nó de classe. O CLI (`src/main.rs`) fazia apenas parse e execução, sem type check, e só avisava quando sobrava entrada não consumida.

### 2.2 Novos nós na AST

Arquivo: `src/ir/ast.rs`.

```rust
// A field declared in a class body: `val x: Int = 0` or `var x: Int = 0`
#[derive(Clone, Debug, PartialEq)]
pub struct FieldDeclaration {
    pub name: Name,
    pub field_type: Type,
    pub mutable: bool,
    pub initializer: Box<Expression>,
}

// A class declaration: `class Name: <fields and methods> end`
#[derive(Clone, Debug, PartialEq)]
pub struct Class {
    pub name: Name,
    pub fields: Vec<FieldDeclaration>,
    pub methods: Vec<Function>,
}
```

Além das structs, a Fase 1 acrescentou:

- `Type::TClass(Name)`: o tipo de uma classe, como em `self: Point`;
- `Expression::FieldAccess(Box<Expression>, Name)`: `obj.campo`;
- `Expression::MethodCall(Box<Expression>, Name, Vec<Expression>)`: `obj.metodo(args)`;
- `Statement::ClassDef(Class)`: a declaração;
- `Statement::FieldAssignment(Box<Expression>, Name, Box<Expression>)`: `obj.campo = expr`.

Métodos reaproveitam o tipo `Function` que já existia para funções. Essa decisão é o que permite à Fase 3 executar métodos com o mesmo código das funções.

### 2.3 Declaração de classe

Arquivo: `src/parser/parser_stmt.rs`, função `parse_class_definition_statement`. Uma classe é `class Nome:` seguida de membros separados por `;` e terminada por `end`. Cada membro é um campo (`parse_class_field`) ou um método (`parse_class_method`):

```rust
fn parse_class_method(input: &str) -> IResult<&str, Function> {
    let (rest, stmt) = parse_function_definition_statement(input)?;
    match stmt {
        Statement::FuncDef(f) if f.params.first().is_some_and(|p| p.argument_name == "self") => {
            Ok((rest, f))
        }
        _ => Err(Err::Error(Error::new(input, ErrorKind::Verify))),
    }
}
```

O método é uma definição de função comum cujo primeiro parâmetro se chama `self`. O parser não verifica o **tipo** de `self`: isso ficou para a Fase 2.

### 2.4 Acesso a membros

Arquivo: `src/parser/parser_expr.rs`, função `parse_factor`. Uma expressão primária é seguida de zero ou mais `.nome` ou `.nome(args)`, com associatividade à esquerda:

```rust
pub fn parse_factor(input: &str) -> IResult<&str, Expression> {
    let (input, init) = parse_primary(input)?;
    fold_many0(
        preceded(
            char::<&str, Error<&str>>(DOT_CHAR),
            pair(identifier, opt(parse_actual_arguments)),
        ),
        move || init.clone(),
        |acc, (name, args)| match args {
            Some(args) => Expression::MethodCall(Box::new(acc), name.to_string(), args),
            None => Expression::FieldAccess(Box::new(acc), name.to_string()),
        },
    )(input)
}
```

Assim, `a.b.c()` vira `MethodCall(FieldAccess(a, b), c, [])`.

### 2.5 Atribuição a campo e tipo de classe

- `parse_field_assignment_statement` (`parser_stmt.rs`) lê um alvo com `parse_factor` e só aceita se ele terminar em `FieldAccess`. `x = 1` continua sendo `Assignment`; `obj.f() = 1` é rejeitado.
- `parse_class_type` (`parser_type.rs`) lê qualquer identificador em posição de tipo como `TClass`. Ela é tentada por último, para que `Int`, `String` e os demais tipos embutidos sempre vençam.

### 2.6 O que a Fase 1 deixou explicitamente para depois

A Fase 1 deixou o type checker e o interpretador **totais**, recusando classes com mensagens claras em vez de entrar em pânico:

```rust
// type checker (Fase 1)
Statement::ClassDef(class) => Err(format!(
    "[Type Error] classes are not supported yet (class '{}')",
    class.name
)),
```

No interpretador, os nós novos caíam no braço genérico e terminavam com `not implemented yet`. Esses pontos de extensão são exatamente onde as Fases 2 e 3 entram.

Testes da Fase 1: `cargo test --test parser_tests` (35 testes, dos quais 16 sobre classes, membros e atribuição a campo).

---

## 3. Ponte: da Fase 1 para a Fase 2

### 3.1 O que foi mantido, modificado e acrescentado

| Elemento | Fase 1 | Fase 2 |
|---|---|---|
| AST de classes (`Class`, `FieldDeclaration`, `TClass`, nós de membro) | criada | **mantida sem mudanças**: o checker consome exatamente esses nós |
| Parser | completo para a sintaxe | **mantido**: nenhuma regra nova de sintaxe |
| Stubs "not supported yet" no checker | recusavam classes | **substituídos** pelas regras reais (`check_class_def_stmt`, `lookup_field`, `check_method_call`, `check_field_assignment_stmt`) |
| `Environment<A>` | variáveis, funções, ADTs, testes | **estendido** com `classes: HashMap<Name, Class>` e `map_class`/`lookup_class`/`get_all_classes` |
| Verificação de `self` | só o nome | **acrescentada**: o tipo precisa ser `self: NomeDaClasse` |
| Tipos de classe em qualquer lugar | aceitos sem checagem | **acrescentado**: `check_type_is_known` rejeita classes inexistentes |
| Interpretador e CLI | sem classes, sem type check no CLI | inalterados nesta fase |
| Ferramenta para ver o veredito | nenhuma | **acrescentado** `examples/typecheck.rs` |

Mudança estrutural principal: o ambiente passou a ter um espaço de nomes de classes. Como `Environment` é genérico (`Environment<A>`), essa extensão vale ao mesmo tempo para `Environment<Type>` (checker) e `Environment<Expression>` (interpretador). A Fase 3 reaproveita esse código sem alterá-lo.

```rust
pub struct Scope<A> {
    pub variables: HashMap<Name, (bool, A)>,
    pub functions: HashMap<FuncSignature, Function>,
    pub adts: HashMap<Name, Vec<ValueConstructor>>,
    pub tests: IndexMap<Name, Function>,
    pub classes: HashMap<Name, Class>,
}
```

### 3.2 Como demonstrar a evolução na prática

O mesmo programa pode ser executado no código do fim de cada fase. Os commits são:

| Estado | Commit | Conteúdo |
|---|---|---|
| fim da Fase 1 | `9db19cc` | release #5 na `main` |
| fim da Fase 2 | `c45d5ae` | `develop` antes da Fase 3 (inclui #6 a #13) |
| Fase 3 e bônus | `main` atual | release #22 e seguintes |

```bash
# a partir da pasta r-python
git worktree add ../rpython-fase1 9db19cc
git worktree add ../rpython-fase2 c45d5ae

(cd ../rpython-fase1 && cargo run -q -- examples/classes/point_full.rpy)
# Erro em tempo de execução: not implemented yet

(cd ../rpython-fase2 && cargo run -q --example typecheck -- examples/classes/point_full.rpy)
# examples/classes/point_full.rpy: ok, the program is well typed
(cd ../rpython-fase2 && cargo run -q --example typecheck -- examples/classes/type_errors/missing_field.rpy)
# [Type Error] class 'Point' has no field 'z'.
(cd ../rpython-fase2 && cargo run -q -- examples/classes/type_errors/missing_field.rpy)
# Erro em tempo de execução: not implemented yet

cargo run -q -- examples/classes/type_errors/missing_field.rpy
# Erro de tipo: [Type Error] class 'Point' has no field 'z'.
cargo run -q -- examples/classes/point_full.rpy
# (sem saída, código 0: o assert passou)
```

Leitura da demonstração:

1. **Fase 1**: o programa é aceito pelo parser, mas não há semântica.
2. **Fase 2**: o runner de tipos dá o veredito e encontra o erro, mas o CLI ainda não chama o checker e o interpretador ainda não sabe executar classes.
3. **Fase 3**: o CLI rejeita o erro de tipo antes de executar e o programa correto roda.

A primeira compilação de cada worktree leva alguns segundos. Faça isso antes da apresentação (seção 9, passo 1). Para remover depois: `git worktree remove ../rpython-fase1` e `git worktree remove ../rpython-fase2`.

---

## 4. Fase 2: o type checker de classes

### 4.1 Visão geral

O type checker percorre a AST com um `Environment<Type>`: cada variável mapeia para seu tipo, cada função para sua assinatura e cada classe para sua declaração completa. Ele **não executa** nada: valores padrão são tipados, não avaliados.

Os pontos de entrada estão em `src/type_checker/statement_type_checker.rs`, na função `check_stmt`, que despacha cada `Statement`:

```rust
Statement::FuncDef(function) => check_func_def_stmt(function, env),
Statement::TypeDeclaration(name, cons) => check_adt_declarations_stmt(name, cons, env),
Statement::FieldAssignment(obj, field, exp) => {
    check_field_assignment_stmt(*obj, field, *exp, env)
}
Statement::ClassDef(class) => check_class_def_stmt(class, env),
```

e em `src/type_checker/expression_type_checker.rs`, na função `check_expr`:

```rust
Expression::FuncCall(func_name, exp_vec) => {
    check_func_call(func_name.clone(), exp_vec.clone(), env)
}
// ...
Expression::FieldAccess(obj, field) => Ok(lookup_field(&*obj, &field, env)?.1.field_type),
Expression::MethodCall(obj, method, args) => check_method_call(*obj, method, args, env),
```

As funcionalidades a seguir seguem a ordem em que aparecem num programa: declarar a classe, usar o tipo, instanciar, ler campo, chamar método, escrever campo e retornar.

### 4.2 F2.1: declaração de classe e espaço de nomes

**O que foi implementado.** Uma classe não pode ser declarada duas vezes nem ter o nome de uma variável ou função já existente. A classe é registrada **antes** de checar os membros, para que campos e métodos possam mencionar o próprio tipo (`self: Point`). Variáveis e funções continuam podendo compartilhar nomes entre si, como antes.

**Código.** `check_class_def_stmt`, em `statement_type_checker.rs`:

```rust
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
        // ...
        return Err(format!(
            "[Type Error] class '{}' conflicts with {} '{}'.",
            class.name, kind, class.name
        ));
    }
    let mut new_env = env.clone();
    // Registered before its members, so fields and methods can mention the class itself.
    new_env.map_class(class.clone());
    // ... campos, assinaturas e corpos (F2.2 e F2.3)
}
```

A ordem completa dentro da função é:

1. rejeita classe duplicada e colisão com variável ou função;
2. registra a classe inteira (campos e assinaturas de métodos);
3. checa cada campo (F2.2);
4. checa cada assinatura de método (F2.3);
5. checa o corpo de cada método (F2.3).

**Demonstração.**

```bash
cargo test --test type_checker_classes_tests class_declaration
# test result: ok. 11 passed
```

### 4.3 F2.2: campos

**O que foi implementado.** Para cada campo:

- o nome não pode se repetir na classe;
- o tipo declarado precisa existir (`check_type_is_known`);
- o inicializador precisa ser **fechado**: só literais, operadores e construção de outras classes, sem ler variáveis, chamar funções ou acessar membros;
- o inicializador não pode construir a própria classe, o que evitaria recursão infinita ao instanciar;
- o tipo do inicializador precisa caber no tipo declarado (`type_fits`).

**Código.** O laço de campos em `check_class_def_stmt`:

```rust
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
```

`field_initializer_is_closed` é uma função recursiva sobre `Expression`. Trecho:

```rust
fn field_initializer_is_closed(exp: &Expression, env: &Environment<Type>) -> bool {
    match exp {
        Expression::Var(_) | Expression::Lambda(_) | Expression::ClassInstance(_) => false,
        Expression::FuncCall(name, args) => {
            env.lookup_class(name).is_some()
                && args.iter().all(|e| field_initializer_is_closed(e, env))
        }
        // ... operadores binários e unários recursivos
        Expression::FieldAccess(_, _) | Expression::MethodCall(_, _, _) => false,
        // ... literais
        | Expression::CNothing => true,
    }
}
```

**Por que fechado?** O valor padrão é avaliado a cada `Point()`, em qualquer lugar do programa. Se dependesse de uma variável, o resultado mudaria com o ponto de chamada.

**Demonstração.**

```bash
cargo test --test type_checker_classes_tests declaration_edge_cases
# test result: ok. 13 passed
```

### 4.4 F2.3: métodos e `self`

**O que foi implementado.**

- nomes de métodos não se repetem na classe;
- o primeiro parâmetro de todo método é `self` com o tipo da própria classe;
- os corpos são checados **depois** de todas as assinaturas, então um método pode chamar outro declarado abaixo (`self.outro()`);
- um método **não** é função global: seu corpo é checado sob o nome qualificado `Classe.metodo`, que nenhuma chamada consegue escrever. Assim, `get(self)` sem receptor é rejeitado, inclusive dentro do próprio `get`.

**Código.** Final de `check_class_def_stmt`:

```rust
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
```

O corpo de cada método reusa `check_func_def_stmt`, o mesmo verificador de funções, que já trata parâmetros, escopo e `return`.

**Demonstração.**

```bash
cargo run -q -- examples/classes/type_errors/wrong_self_type.rpy
# Erro de tipo: [Type Error] first parameter of method 'area' must be 'self: Square'.
cargo run -q -- examples/classes/type_errors/method_without_receiver.rpy
# Erro de tipo: Function FuncSignature { name: "get", argument_types: [TClass("Counter")] } was called but never declared
cargo test --test type_checker_classes_tests methods
```

A segunda mensagem vem do verificador de chamadas que já existia: como o método não está registrado como função, a chamada sem receptor é tratada como função inexistente.

### 4.5 F2.4: tipos de classe fora das classes

**O que foi implementado.** Qualquer anotação de tipo (variável, parâmetro, retorno, campo, e tipos aninhados como `[Point]`) que mencione uma classe precisa mencionar uma classe declarada. Nomes de ADTs também são aceitos, porque o parser lê qualquer identificador em posição de tipo como `TClass`.

**Código.** `check_type_is_known`, em `expression_type_checker.rs`:

```rust
pub(crate) fn check_type_is_known(t: &Type, env: &Environment<Type>) -> Result<(), ErrorMessage> {
    match t {
        Type::TClass(name)
            if env.lookup_class(name).is_none() && env.lookup_adt(name).is_none() =>
        {
            Err(format!("[Type Error] unknown class '{}'.", name))
        }
        Type::TList(inner) | Type::TMaybe(inner) => check_type_is_known(inner, env),
        // ... Result, tuplas e funções, recursivamente
    }
}
```

**Demonstração.**

```bash
cargo run -q -- examples/classes/type_errors/unknown_type.rpy
# Erro de tipo: [Type Error] unknown class 'Pont'.
cargo test --test type_checker_classes_tests class_types_outside_classes
```

### 4.6 F2.5: instanciação

**O que foi implementado.** O parser não sabe se `Point()` é chamada de função ou criação de objeto: ele produz `FuncCall("Point", [])`. A decisão é **semântica**: o checker consulta o mapa de classes antes das funções. Como não há construtores com argumentos, `Point(1)` é rejeitado. O tipo resultante é `TClass("Point")`.

**Código.** `check_func_call` e `check_instantiation`, em `expression_type_checker.rs`:

```rust
pub fn check_func_call(
    func_name: Name,
    exp_vector: Vec<Expression>,
    env: &Environment<Type>,
) -> Result<Type, ErrorMessage> {
    if env.lookup_class(&func_name).is_some() {
        return check_instantiation(func_name, &exp_vector);
    }
    // ... chamada de função comum, como antes
}

fn check_instantiation(class_name: Name, args: &[Expression]) -> Result<Type, ErrorMessage> {
    if !args.is_empty() {
        return Err(format!(
            "[Type Error] class '{}' has no constructor with arguments.",
            class_name
        ));
    }
    Ok(Type::TClass(class_name))
}
```

**Demonstração.** `cargo run --example typecheck -- examples/classes/point_full.rpy` aceita `val p = Point();`.

### 4.7 F2.6: acesso a campo

**O que foi implementado.** Em `obj.campo`, o tipo estático de `obj` precisa ser `TClass`, a classe precisa existir e declarar `campo`. O resultado tem o tipo declarado do campo.

**Código.** `lookup_field` e `class_of`, em `expression_type_checker.rs`:

```rust
pub(crate) fn lookup_field(
    obj: &Expression,
    field: &Name,
    env: &Environment<Type>,
) -> Result<(Class, FieldDeclaration), ErrorMessage> {
    let class = class_of(obj, env, "fields")?;
    match class.fields.iter().find(|f| &f.name == field) {
        Some(decl) => Ok((class.clone(), decl.clone())),
        None => Err(format!(
            "[Type Error] class '{}' has no field '{}'.",
            class.name, field
        )),
    }
}

fn class_of(
    obj: &Expression,
    env: &Environment<Type>,
    members: &str,
) -> Result<Class, ErrorMessage> {
    match check_expr(obj.clone(), env)? {
        Type::TClass(name) => env
            .lookup_class(&name)
            .cloned()
            .ok_or_else(|| format!("[Type Error] unknown class '{}'.", name)),
        other => Err(format!(
            "[Type Error] only class instances have {}, found {}.",
            members, other
        )),
    }
}
```

Como `class_of` chama `check_expr` recursivamente, cadeias como `l.a.x` funcionam: cada `.` resolve a classe do passo anterior.

**Demonstração.**

```bash
cargo run -q -- examples/classes/type_errors/missing_field.rpy
# Erro de tipo: [Type Error] class 'Point' has no field 'z'.
cargo test --test type_checker_classes_tests field_access
```

### 4.8 F2.7: chamada de método

**O que foi implementado.** Em `obj.metodo(args)`, o método precisa existir na classe de `obj`, e os argumentos são comparados com os parâmetros **depois de `self`**, que é ligado implicitamente ao receptor. O tipo do resultado é o tipo de retorno do método.

**Código.** `check_method_call`, em `expression_type_checker.rs`:

```rust
fn check_method_call(
    obj: Expression,
    method: Name,
    args: Vec<Expression>,
    env: &Environment<Type>,
) -> Result<Type, ErrorMessage> {
    let class = class_of(&obj, env, "methods")?;
    let decl = class
        .methods
        .iter()
        .find(|m| m.name == method)
        .ok_or_else(|| {
            format!(
                "[Type Error] class '{}' has no method '{}'.",
                class.name, method
            )
        })?;
    // Every method starts with `self` (checked at declaration), so skip it here.
    let params = decl.params.get(1..).unwrap_or(&[]);
    if params.len() != args.len() {
        return Err(format!(
            "[Type Error] method '{}' expects {} argument(s), found {}.",
            method,
            params.len(),
            args.len()
        ));
    }
    for (i, (param, arg)) in params.iter().zip(args).enumerate() {
        let arg_type = check_expr(arg, env)?;
        if !type_fits(&param.argument_type, &arg_type) {
            return Err(format!(
                "[Type Error] argument {} of method '{}' expects {}, found {}.",
                i + 1,
                method,
                param.argument_type,
                arg_type
            ));
        }
    }
    Ok(decl.kind.clone())
}
```

**Demonstração.**

```bash
cargo run -q -- examples/classes/type_errors/wrong_argument.rpy
# Erro de tipo: [Type Error] argument 1 of method 'add' expects Int, found String.
cargo test --test type_checker_classes_tests method_call
```

### 4.9 F2.8: atribuição a campo e mutabilidade

**O que foi implementado.** `obj.campo = expr` exige que o campo exista, tenha sido declarado com `var` e receba um valor do tipo declarado. A mutabilidade pertence ao **campo**, não à variável que guarda o objeto: `val p = Point(); p.x = 1` é aceito quando `x` é `var`. `val p` impede apenas `p = outra_coisa`.

**Código.** `check_field_assignment_stmt`, em `statement_type_checker.rs`:

```rust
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
```

Reaproveita `lookup_field` (F2.6): a resolução do campo é a mesma para leitura e escrita.

**Demonstração.**

```bash
cargo run -q -- examples/classes/type_errors/val_field_assignment.rpy
# Erro de tipo: [Type Error] field 'id' of class 'Account' is a val and cannot be reassigned.
cargo test --test type_checker_classes_tests field_assignment
```

### 4.10 F2.9: retorno em todos os caminhos

**O que foi implementado.** Uma função ou método com tipo de retorno diferente de `Unit` precisa retornar em todos os caminhos. Funções `Unit` podem terminar sem `return`. A análise é estrutural e conservadora: laços nunca contam como retorno garantido, porque provar que um laço termina exigiria análise de fluxo.

**Código.** Em `check_func_def_stmt`, depois de checar o corpo:

```rust
if function.kind != Type::TVoid && !statement_guarantees_return(&body) {
    return Err(format!(
        "[Type Error] function '{}' may finish without returning {}.",
        function.name, function.kind
    ));
}
```

e a análise:

```rust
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
```

**Demonstração.**

```bash
cargo run -q -- examples/classes/type_errors/missing_return.rpy
# Erro de tipo: [Type Error] function 'sinal' may finish without returning Int.
cargo test --test type_checker_classes_tests function_returns
```

### 4.11 Testes da Fase 2

Arquivo: `tests/type_checker_classes_tests.rs`, com os programas escritos em R-Python e passados pelo parser real.

| Módulo | Testes | Cobre |
|---|---|---|
| `class_declaration` | 11 | duplicatas, colisões, campos, defaults |
| `methods` | 8 | `self`, duplicatas, corpos, método não é função global |
| `class_types_outside_classes` | 3 | tipos de classe em variáveis, parâmetros e retornos |
| `declaration_edge_cases` | 13 | inicializadores fechados, recursão, ordem |
| `field_access` | 6 | campos existentes, inexistentes, receptor não instância |
| `method_call` | 8 | aridade, tipos dos argumentos, retorno |
| `field_assignment` | 6 | `val`/`var`, tipos, mutabilidade do campo |
| `function_returns` | 2 | retorno em todos os caminhos |
| testes de exemplos | 3 | a declaração da proposta e o `Point` tipam; cada arquivo de `examples/classes/type_errors/` falha com a mensagem certa |

```bash
cargo test --test type_checker_classes_tests
# test result: ok. 60 passed; 0 failed
```

---

## 5. Ponte: da Fase 2 para a Fase 3

| Elemento | Fase 2 | Fase 3 |
|---|---|---|
| `Environment<A>` com classes | criado para o checker | **reaproveitado sem alteração** pelo interpretador (`Environment<Expression>`) |
| Resolução de `Point()` | checker consulta classes antes de funções | interpretador faz **a mesma escolha** em `eval_function_call` |
| `self` implícito na chamada | checker pula o primeiro parâmetro | interpretador **insere o receptor** como primeiro argumento |
| Mutabilidade por campo | checada estaticamente | o runtime confia no checker e só escreve no mapa de campos |
| Corpo de método | checado com `check_func_def_stmt` | executado com `call_user_function`, **compartilhado com funções** |
| Valores de runtime | não existiam para objetos | **novo** `Expression::ClassInstance` |
| CLI | sem type check | **passa a chamar o checker** antes de executar ou gerar TAC |
| Regras novas do checker | | igualdade restrita, `_` descartável, `tuple_get`, para não quebrar programas existentes ao ligar o checker no CLI |
| Pretty printer | classe impressa como `class X: ... end` | **imprime a classe completa**, reparseável |

A Fase 3 não substitui nada da Fase 2. Ela consome as mesmas estruturas (AST, `Environment`, `Function`) e acrescenta a semântica de execução.

---

## 6. Fase 3: o interpretador de classes e o CLI tipado

### 6.1 F3.1: valor de instância e identidade

**O que foi implementado.** Um objeto em execução é `Expression::ClassInstance`, com o nome da classe e um mapa de campos compartilhado. Copiar a variável copia a **referência**, não os campos: `val b = a` cria um alias, e uma escrita por `b` aparece em `a`. Igualdade entre instâncias é **identidade**: mesma classe e mesmo mapa.

**Código.** `src/ir/ast.rs`:

```rust
pub struct ClassInstance {
    pub class_name: Name,
    pub fields: Rc<RefCell<HashMap<Name, Expression>>>,
}

impl ClassInstance {
    pub fn new(class_name: Name, fields: HashMap<Name, Expression>) -> Self {
        Self {
            class_name,
            fields: Rc::new(RefCell::new(fields)),
        }
    }

    pub fn same_instance(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.fields, &other.fields)
    }
}

impl PartialEq for ClassInstance {
    fn eq(&self, other: &Self) -> bool {
        self.class_name == other.class_name && self.same_instance(other)
    }
}
```

- `Rc` dá posse compartilhada: vários valores apontam para o mesmo mapa;
- `RefCell` dá mutabilidade interior, com empréstimos verificados em runtime, suficiente porque o interpretador tem uma única thread;
- `Debug` é implementado à mão e imprime só os nomes dos campos, para não entrar em laço se um objeto apontar para si mesmo.

Em `eval_eq` e `eval_neq` (`expression_eval.rs`), o novo braço usa essa igualdade:

```rust
// Instances compare by identity (see `ClassInstance::eq`).
(Expression::ClassInstance(a), Expression::ClassInstance(b)) => {
    Ok(ExpressionResult::Value(if a == b {
        Expression::CTrue
    } else {
        Expression::CFalse
    }))
}
```

**Demonstração.** Linhas 4 e 6 do demo da Fase 3 (seção 6.7) e:

```bash
cargo test --test class_runtime_values_tests
# test result: ok. 3 passed
```

### 6.2 F3.2: declaração de classe em execução

**O que foi implementado.** Executar `class ...` só registra a declaração no ambiente. Nada é avaliado nesse momento.

**Código.** `execute`, em `src/interpreter/statement_execute.rs`:

```rust
Statement::ClassDef(class) => {
    new_env.map_class(class);
    Ok(Computation::Continue(new_env))
}
```

### 6.3 F3.3: instanciação com valores padrão

**O que foi implementado.** `Point()` avalia o inicializador de cada campo, no momento da instanciação, e cria uma instância nova. Duas chamadas produzem dois objetos independentes.

**Código.** Início de `eval_function_call`, em `src/interpreter/expression_eval.rs`. A classe é consultada antes das funções, como no checker (F2.5):

```rust
if let Some(class) = env.lookup_class(&func_name).cloned() {
    if !args.is_empty() {
        return Err(format!(
            "[Runtime Error] class '{}' has no constructor with arguments.",
            func_name
        ));
    }

    let mut fields = std::collections::HashMap::new();
    for field in class.fields {
        let value = match eval(*field.initializer, env)? {
            ExpressionResult::Value(value) => value,
            ExpressionResult::Propagate(value) => {
                return Ok(ExpressionResult::Propagate(value))
            }
        };
        fields.insert(field.name, value);
    }
    return Ok(ExpressionResult::Value(Expression::ClassInstance(
        ClassInstance::new(func_name, fields),
    )));
}
```

**Demonstração.** Linhas 1 e 5 do demo (seção 6.7).

### 6.4 F3.4: leitura de campo

**O que foi implementado.** `obj.campo` avalia o receptor, exige que seja uma instância e lê o campo do mapa. Erros viram mensagens, nunca pânico.

**Código.** `eval_class_receiver` e `eval_field_access`, em `expression_eval.rs`:

```rust
pub(crate) fn eval_class_receiver(
    obj: Expression,
    env: &Environment<Expression>,
) -> Result<Result<ClassInstance, Expression>, String> {
    match eval(obj, env)? {
        ExpressionResult::Value(Expression::ClassInstance(instance)) => Ok(Ok(instance)),
        ExpressionResult::Value(other) => Err(format!(
            "[Runtime Error] only class instances have fields, found {:?}.",
            other
        )),
        ExpressionResult::Propagate(value) => Ok(Err(value)),
    }
}

fn eval_field_access(
    obj: Expression,
    field: Name,
    env: &Environment<Expression>,
) -> Result<ExpressionResult, String> {
    let instance = match eval_class_receiver(obj, env)? {
        Ok(instance) => instance,
        Err(value) => return Ok(ExpressionResult::Propagate(value)),
    };
    let fields = instance.fields.borrow();
    fields
        .get(&field)
        .cloned()
        .map(ExpressionResult::Value)
        .ok_or_else(|| {
            format!(
                "[Runtime Error] class '{}' has no field '{}'.",
                instance.class_name, field
            )
        })
}
```

`eval_class_receiver` é compartilhada por leitura, escrita e chamada de método.

### 6.5 F3.5: escrita de campo

**O que foi implementado.** `obj.campo = expr` escreve no mapa compartilhado, então a mudança é vista por todos os aliases. O lado direito é avaliado **antes** de pegar o empréstimo mutável, o que permite `a.x = a.x + 1` e `a.x = a.get()` sem conflito no `RefCell`.

**Código.** `execute`, em `statement_execute.rs`:

```rust
Statement::FieldAssignment(obj, field, exp) => {
    let instance = match eval_class_receiver(*obj, &new_env)? {
        Ok(instance) => instance,
        Err(value) => return Ok(Computation::PropagateError(value, new_env)),
    };
    let value = match eval(*exp, &new_env)? {
        ExpressionResult::Value(value) => value,
        ExpressionResult::Propagate(value) => {
            return Ok(Computation::PropagateError(value, new_env))
        }
    };
    let mut fields = instance.fields.borrow_mut();
    let Some(slot) = fields.get_mut(&field) else {
        return Err(format!(
            "[Runtime Error] class '{}' has no field '{}'.",
            instance.class_name, field
        ));
    };
    *slot = value;
    drop(fields);
    Ok(Computation::Continue(new_env))
}
```

**Demonstração.**

```bash
cargo test --test class_interpreter_fields_tests
# test result: ok. 6 passed
```

### 6.6 F3.6: chamada de método

**O que foi implementado.**

- o receptor é avaliado e o método é buscado na classe **da instância**;
- a aridade é conferida sem contar `self`;
- o receptor entra como primeiro valor da lista de argumentos e é ligado ao parâmetro `self`;
- o corpo roda com `call_user_function`, a mesma função usada para chamadas de função;
- o ambiente da chamada recebe as funções e as classes visíveis, então um método pode instanciar classes e chamar funções globais, inclusive recursivamente;
- um método `Unit` que termina sem `return` devolve `CVoid`.

**Código.** `eval_method_call`, em `expression_eval.rs`:

```rust
fn eval_method_call(
    obj: Expression,
    method: Name,
    args: Vec<Expression>,
    env: &Environment<Expression>,
) -> Result<ExpressionResult, String> {
    let instance = match eval_class_receiver(obj, env)? {
        Ok(instance) => instance,
        Err(propagated) => return Ok(ExpressionResult::Propagate(propagated)),
    };
    let func = env
        .lookup_class(&instance.class_name)
        .and_then(|class| class.methods.iter().find(|m| m.name == method))
        .cloned()
        .ok_or_else(|| {
            format!(
                "[Runtime Error] class '{}' has no method '{}'.",
                instance.class_name, method
            )
        })?;
    if func.params.len() != args.len() + 1 {
        // ... erro de aridade
    }
    let mut values = vec![Expression::ClassInstance(instance)];
    match eval_call_args(&args, env)? {
        Ok(rest) => values.extend(rest),
        Err(propagated) => return Ok(ExpressionResult::Propagate(propagated)),
    }
    // ... assinatura com os tipos dos parâmetros
    call_user_function(func, signature, values, env)
}
```

e `call_user_function`, extraída do antigo corpo de `eval_function_call` para ser usada por funções e métodos:

```rust
fn call_user_function(
    func: Function,
    func_signature: FuncSignature,
    actual_arg_values: Vec<Expression>,
    env: &Environment<Expression>,
) -> Result<ExpressionResult, String> {
    let mut new_env = Environment::new();

    new_env.set_current_func(&func_signature);
    new_env.set_global_functions(env.get_all_functions());
    new_env.set_global_classes(env.get_all_classes());
    // ... liga cada parâmetro formal ao valor (self incluído)

    match super::statement_execute::execute(*func.body.as_ref().unwrap().clone(), &new_env) {
        // Methods and functions declared `-> Unit` may finish without `return`.
        Ok(Computation::Continue(_)) if func.kind == Type::TVoid => {
            Ok(ExpressionResult::Value(Expression::CVoid))
        }
        Ok(Computation::Continue(_)) => Err("Function did not return a value".to_string()),
        Ok(Computation::Return(value, _final_env)) => Ok(ExpressionResult::Value(value)),
        // ... propagação de erro, break e continue fora de laço
    }
}
```

**Demonstração.**

```bash
cargo test --test class_interpreter_methods_tests
# test result: ok. 9 passed
```

### 6.7 Demonstração integrada da execução

O programa `examples/classes/runtime_demo.rpy` exercita F3.1 a F3.6 e imprime cada resultado:

```rpy
class Counter:
    var n: Int = 0;
    val step: Int = 1;

    def inc(self: Counter) -> Unit:
        self.n = self.n + self.step;
    end;

    def add(self: Counter, k: Int) -> Unit:
        self.n = self.n + k;
    end;

    def twice(self: Counter) -> Int:
        self.inc();
        self.inc();
        return self.n;
    end;
end;

val a = Counter();
var _ = print("1. valor padrao de n: ");
var _ = print_line(a.n);
// ... (o arquivo continua com os passos 2 a 6)
```

O arquivo real não tem comentários, porque a linguagem não possui sintaxe de comentário; a linha `// ...` acima só marca o recorte.

```bash
cargo run -q -- examples/classes/runtime_demo.rpy
```

Saída:

```text
1. valor padrao de n: 0
2. depois de a.add(5): 5
3. a.twice() devolve: 7
4. depois de b.n = 100, a.n vale: 100
5. instancia nova comeca em: 0
6. identidade: a == b e a != c
```

| Linha | Prova |
|---|---|
| 1 | instanciação com valor padrão (F3.3) e leitura de campo (F3.4) |
| 2 | método com argumento e escrita de campo (F3.5, F3.6) |
| 3 | método chamando métodos por `self`, `Unit` sem `return`, retorno de `Int` (F3.6) |
| 4 | alias: escrita por `b` vista por `a` (F3.1, F3.5) |
| 5 | cada `Counter()` cria uma instância nova (F3.3) |
| 6 | `==` e `!=` por identidade, verificados com `asserttrue` (F3.1) |

### 6.8 F3.7: CLI tipado

**O que foi implementado.** `src/main.rs` passou a ter um pipeline fixo:

1. valida os argumentos (`<arquivo>` ou `<arquivo> --tac <saida>`), saindo com código 2 em uso inválido;
2. lê o arquivo e faz o parse;
3. rejeita entrada não consumida (antes era só um aviso);
4. roda o type checker em todas as instruções;
5. com `--tac`, gera, imprime e salva o TAC; sem `--tac`, executa.

**Código.** Trecho de `main`:

```rust
if !rest.trim().is_empty() {
    eprintln!("Erro de parsing: código não consumido: '{}'", rest.trim());
    std::process::exit(1);
}

// Programs rejected by the type checker never run.
let mut type_env: Environment<Type> = Environment::new();
for stmt in &stmts {
    match check_stmt(stmt.clone(), &type_env) {
        Ok(next) => type_env = next,
        Err(e) => {
            eprintln!("Erro de tipo: {}", e);
            std::process::exit(1);
        }
    }
}

if let Some(out) = tac_output {
    let program = tacl::lower_program(&stmts).unwrap_or_else(|e| {
        eprintln!("{}", e);
        std::process::exit(1);
    });
    let tac = tacl::print_program(&program);
    print!("{}", tac);
    // ... grava em `out`
    return;
}
```

Ligar o checker no CLI expôs programas existentes (exercícios beecrowd) que o checker antigo recusava. Para não quebrar o que já funcionava, a Fase 3 ajustou o checker em três pontos, em `expression_type_checker.rs` e `statement_type_checker.rs`:

- `==` e `!=` aceitam números misturados ou dois valores do mesmo tipo escalar ou de classe (`check_equality_expression`); listas e tipos não relacionados continuam recusados;
- `_` pode ser declarado várias vezes, como nome de descarte (`var _ = print(...)`);
- `tuple_get` ganhou assinatura no checker.

**Demonstração.**

```bash
cargo run -q -- examples/classes/type_errors/missing_field.rpy; echo "código de saída: $?"
# Erro de tipo: [Type Error] class 'Point' has no field 'z'.
# código de saída: 1
cargo run -q -- a b
# uso: r-python [<arquivo.rpy> [--tac <saida.tac>]]
cargo test --test cli_tests
# test result: ok. 8 passed
cargo test --test beecrowd
# test result: ok. 26 passed
```

### 6.9 F3.8: pretty printer de código-fonte para classes

**O que foi implementado.** Na Fase 1, uma classe era impressa como `class X: ... end`. Na Fase 3, o pretty printer imprime a classe completa (campos e depois métodos) e todo programa impresso pode ser lido de volta pelo parser, produzindo a mesma AST. Para isso:

- comandos compostos (`if`, `while`, `for`, `def`, `class`) terminam com `end;`, para poderem ser seguidos de outro comando;
- parâmetros ficam numa linha (`def m(self: P)`), porque o parser de métodos não aceita `( self`;
- asserts e operações de erro usam a sintaxe da linguagem (`asserttrue`, `isError`, `unwrap`, `tryUnwrap`), e reais mantêm o `.0`.

**Código.** `src/pretty_print/pretty_statements.rs`:

```rust
// Fields first, then methods (the AST does not keep their interleaving).
Statement::ClassDef(class) => {
    let fields = class.fields.iter().map(|f| {
        let kw = if f.mutable { "var" } else { "val" };
        concat(
            text(format!("{} {}: ", kw, f.name)),
            concat(
                f.field_type.to_doc(),
                concat(text(" = "), concat(f.initializer.to_doc(), text(";"))),
            ),
        )
    });
    let methods = class.methods.iter().map(|m| concat(m.to_doc(), text(";")));
    let members: Vec<Rc<Doc>> = fields.chain(methods).collect();
    concat(
        text(format!("class {}:", class.name)),
        concat(
            nest(4, concat(hardline(), join(hardline(), members))),
            concat(hardline(), text("end;")),
        ),
    )
}
```

**Demonstração.** O teste de ida e volta faz parse, imprime, faz parse de novo e compara as ASTs:

```bash
cargo test --test pretty_print_tests round_trip
```

### 6.10 Correção: argumentos de funções embutidas avaliados uma vez

Durante a preparação desta documentação, o demo da seção 6.7 mostrou `a.twice()` devolvendo 9 em vez de 7 quando chamado dentro de `print_line`. A causa existia antes das classes: `eval_function_call` avalia os argumentos uma vez (`eval_call_args`) e, ao despachar para uma função da biblioteca padrão, avaliava cada argumento **de novo**. Sem objetos mutáveis isso era invisível; com métodos que alteram estado, o efeito acontecia duas vezes.

A correção usa os valores já calculados em todos os ramos da biblioteca padrão:

```rust
"print" => {
    if args.len() != 1 {
        return Err("[Runtime Error] print expects exactly 1 argument".into());
    }
    let val = match ExpressionResult::Value(actual_arg_values[0].clone()) {
        // ...
```

Teste de regressão: `builtin_arguments_are_evaluated_once`, em `tests/class_interpreter_methods_tests.rs`, que falha sem a correção.

### 6.11 Testes da Fase 3

| Arquivo | Testes | Cobre |
|---|---|---|
| `tests/class_runtime_values_tests.rs` | 3 | identidade, aliases, `Debug` finito |
| `tests/class_interpreter_fields_tests.rs` | 6 | instanciação, defaults novos, leitura e escrita aninhadas, erros |
| `tests/class_interpreter_methods_tests.rs` | 9 | `self`, `Unit`, métodos chamando métodos, recursão, identidade, builtins |
| `tests/cli_tests.rs` | 8 | pipeline do CLI, códigos de saída, `--tac` |
| `tests/pretty_print_tests.rs` | 24 | round trip de classes, asserts, operações de erro, compostos |
| `tests/beecrowd.rs` | 26 | programas existentes continuam rodando com o checker ligado |

---

## 7. Ponte: da Fase 3 para o bônus TAC

O bônus reaproveita a infraestrutura das fases anteriores:

| Reaproveitado | Como |
|---|---|
| AST (`Statement`, `Expression`) | é a entrada do lowering, sem nenhum nó novo |
| type checker | o CLI só gera TAC de programas aceitos pelo checker (F3.7) |
| CLI | ganhou a opção `--tac <saida>`, no mesmo pipeline |
| combinadores `Doc` do pretty printer | formatam o TAC (`ToDoc for Program`) |

O que é novo: o módulo `src/tacl/`, com uma IR própria e o tradutor. A tradução cobre um subconjunto explícito da linguagem (seção 8.8). Classes ficam fora do TAC e são recusadas com uma mensagem clara.

---

## 8. Bônus: geração de código de três endereços

### 8.1 B.1: a IR

**O que foi implementado.** O TAC é gerado primeiro como uma estrutura de dados e só depois vira texto. Cada instrução tem no máximo um operador; rótulos e saltos ligam os blocos. Isso separa a tradução (o que gerar) da formatação (como imprimir) e permite testar a tradução sem comparar strings.

**Código.** `src/tacl/ir.rs`:

```rust
/// An address: a source variable, a compiler temporary, or a constant.
pub enum Operand {
    Var(Name),
    Temp(usize),
    Int(i32),
    Real(f64),
    Bool(bool),
    Str(String),
}

/// One TAC instruction: at most one operator, labels and jumps glue blocks together.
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
pub struct FunctionCode {
    pub name: Name,
    pub body: Vec<Instruction>,
}

pub struct Program {
    pub functions: Vec<FunctionCode>,
}
```

`impl Display for Instruction` define o texto de cada instrução (`temp1 = a + b`, `ifFalse temp1 goto L1`, `param x`, `temp2 = call f, 2`, `x = @parameter0`).

### 8.2 B.2: o tradutor e o contrato das expressões

**O que foi implementado.** `lower_program` percorre as instruções do programa. Funções do usuário viram blocos próprios, na ordem de definição; o código de nível superior vira o bloco `main`. O `Lowerer` guarda contadores monotônicos de temporários (`tempN`) e rótulos (`LN`), então a saída é determinística.

Contrato central: traduzir uma expressão devolve **onde está o resultado** (um operando) e **o código que o calcula**.

**Código.** `src/tacl/lower.rs`:

```rust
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
```

e o caso das operações binárias em `Lowerer::expr`, que devolve `Result<(Operand, Code), String>`:

```rust
let (a, mut code) = self.expr(l)?;
let (b, right) = self.expr(r)?;
code.extend(right);
let t = self.temp();
code.push(Instruction::Binary(t.clone(), a, op, b));
Ok((t, code))
```

Constantes e variáveis não geram código: o operando é o próprio valor. `not e` gera uma instrução `Unary`.

**Demonstração.** Para `val x = a + b * c;` com `a`, `b`, `c` já definidos, o TAC é:

```text
    temp1 = b * c
    temp2 = a + temp1
    x = temp2
```

```bash
cargo test --test tac_lowering_tests arithmetic_uses_one_operator_per_instruction
```

### 8.3 B.3: curto-circuito

**O que foi implementado.** `a and b` não avalia `b` se `a` for falso; `a or b` não avalia `b` se `a` for verdadeiro. O salto sobre o segundo operando aparece **antes** do código que calcula esse operando. `and` salta para um rótulo falso compartilhado; `or`, para um rótulo verdadeiro.

**Código.** `Lowerer::short_circuit`:

```rust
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
```

**Demonstração.** Para `val ok = a < b and b < c;`:

```text
    temp3 = a < b
    ifFalse temp3 goto L1
    temp4 = b < c
    ifFalse temp4 goto L1
    temp5 = true
    goto L2
L1:
    temp5 = false
L2:
    ok = temp5
```

```bash
cargo test --test tac_lowering_tests short_circuits
```

### 8.4 B.4: `if`, `elif` e `else`

**O que foi implementado.** `if` e `if/elif/else` usam a mesma função. Cada ramo testa sua condição e, se falsa, salta para o próximo; um ramo executado salta para o rótulo final compartilhado. Os rótulos são alocados em ordem de leitura.

**Código.** `Lowerer::if_chain`:

```rust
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
```

**Demonstração.**

```bash
cargo test --test tac_lowering_tests elif_chain_falls_through_each_branch
cargo test --test tac_lowering_tests if_else_and_if_without_else
```

### 8.5 B.5: `while`, `break` e `continue`

**O que foi implementado.** O laço tem um rótulo de início, onde a condição é recalculada a cada volta, e um rótulo de saída. Uma pilha guarda o par (destino de `continue`, destino de `break`) de cada laço aberto, o que resolve laços aninhados. Ao entrar numa função, a pilha é esvaziada, então `break` dentro de uma função não enxerga o laço de fora.

**Código.** `Lowerer::stmt`:

```rust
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
```

**Demonstração.** `examples/tacl/controle.rpy` combina `while`, `continue`, `elif`, `or`, `break`, `and` e `not`:

```bash
cargo run -q -- examples/tacl/controle.rpy --tac /tmp/controle.tac
cargo test --test tac_lowering_tests while_recomputes_condition_and_supports_break_continue
cargo test --test tac_lowering_tests nested_loops_get_fresh_labels
cargo test --test tac_lowering_tests break_inside_function_does_not_see_outer_loop
```

No TAC de `controle.rpy`, o `continue` dentro do `if` gera `goto L1` seguido de `goto L4`. O segundo salto é o fim normal do ramo e é inalcançável; o tradutor não elimina código morto, porque otimização está fora do escopo.

### 8.6 B.6: funções, parâmetros, chamadas e retorno

**O que foi implementado.**

- cada função vira um bloco com o seu nome;
- o bloco começa copiando cada parâmetro de `@parameterN` para o nome do parâmetro;
- numa chamada, os argumentos são calculados da esquerda para a direita e depois passados com um `param` cada, seguido de `call f, n`;
- uma chamada usada como comando não tem destino;
- funções `Unit` recebem um `return` explícito no final.

**Código.** `Lowerer::call` e `Lowerer::function`:

```rust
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
    // ... traduz o corpo e restaura a pilha de laços
    if func.kind == Type::TVoid && !matches!(body.last(), Some(Instruction::Return(_))) {
        body.push(Instruction::Return(None));
    }
    // ... empilha o bloco em self.functions
}
```

**Demonstração.** `examples/tacl/soma.rpy` e o TAC esperado `examples/tacl/soma.tac`:

```text
soma:
    x = @parameter0
    y = @parameter1
    temp1 = x + y
    return temp1

main:
    a = 5
    b = 10
    param a
    param b
    temp2 = call soma, 2
    r = temp2
```

`examples/tacl/fatorial.rpy` mostra recursão e uma função `Unit` (`mostra`) com `return` final explícito.

### 8.7 B.7: o pretty printer de TAC e o arquivo `.tac`

**O que foi implementado.** A IR é convertida em `Doc`, com os mesmos combinadores do pretty printer de código-fonte. Cada bloco começa com `nome:`, rótulos ficam na margem, instruções são indentadas com 4 espaços e blocos são separados por uma linha em branco. Como não há `group`, a saída não depende da largura da página. O CLI imprime o TAC no terminal e grava o mesmo texto no arquivo pedido.

**Código.** `src/tacl/print.rs`:

```rust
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

pub fn print_program(program: &Program) -> String {
    format!("{}\n", pretty(80, &program.to_doc()))
}
```

**Demonstração.**

```bash
cargo run -q -- examples/tacl/soma.rpy --tac /tmp/soma.tac
diff /tmp/soma.tac examples/tacl/soma.tac && echo "igual ao esperado"
cargo test --test tac_lowering_tests golden_examples_match_saved_tac
```

### 8.8 B.8: subconjunto suportado e recusas explícitas

**O que foi implementado.** O TAC cobre: inteiros, reais, strings e booleanos; variáveis `val`/`var` e atribuição; aritmética, comparação, `and`, `or`, `not`; `if`/`elif`/`else`; `while`, `break`, `continue`; funções sem sobrecarga, chamadas e `return`. Fica de fora, com erro explícito: classes, listas, tuplas, `for`, ADTs, `Result`/`Maybe`, lambdas, asserts e testes.

Duas restrições protegem a saída textual:

- nomes do usuário que pareceriam gerados (`temp3`, `L2`) e uma função chamada `main` são recusados, porque colidiriam com temporários, rótulos e o bloco principal;
- funções sobrecarregadas são recusadas, porque o TAC identifica funções só pelo nome.

**Código.** `user_name` e `unsupported`, em `lower.rs`:

```rust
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
```

**Demonstração.**

```bash
cargo run -q -- examples/classes/point_full.rpy --tac /tmp/point.tac
# [TAC Error] unsupported construct: ClassDef
cargo test --test tac_lowering_tests unsupported_constructs_report_explicit_errors
cargo test --test tac_lowering_tests names_that_look_like_temps_labels_or_main_are_rejected
cargo test --test tac_lowering_tests overloaded_functions_are_rejected
```

### 8.9 Testes do bônus

`tests/tac_lowering_tests.rs` tem 14 testes: um operador por instrução, literais e `not`, curto-circuito de `and` e `or`, `if` com e sem `else`, cadeia `elif`, `while` com `break` e `continue`, laços aninhados, recusas, funções e chamadas, `break` dentro de função, goldens, nomes reservados e sobrecarga. Os goldens comparam a saída de `soma`, `controle` e `fatorial` com os arquivos `.tac` salvos.

---

## 9. Roteiro prático de apresentação

Sequência cronológica para conduzir a demonstração na máquina. Cada passo indica o que executar, o que abrir e o que dizer, e aponta a seção deste documento onde está a explicação completa. Duração sugerida: 25 a 30 minutos.

### Passo 1: preparação do ambiente (antes de chamar o professor)

Diretório inicial: a pasta do repositório.

```bash
cd r-python
git checkout main
git pull
cargo build
cargo build --examples
cargo test --all-targets --all-features
# esperado: todos os "test result: ok", 0 failed
```

Prepare os retratos das fases anteriores e compile-os agora, para não esperar durante a apresentação:

```bash
git worktree add ../rpython-fase1 9db19cc
git worktree add ../rpython-fase2 c45d5ae
(cd ../rpython-fase1 && cargo build -q)
(cd ../rpython-fase2 && cargo build -q --examples)
```

Deixe abertos:

- um terminal na pasta `r-python`, com fonte grande;
- o editor com a pasta `r-python` aberta;
- no navegador, os slides das Fases 2 e 3, como apoio visual opcional.

Para achar a linha de qualquer função citada no roteiro:

```bash
grep -n "fn check_class_def_stmt" src/type_checker/statement_type_checker.rs
```

### Passo 2: inicialização e visão geral (3 minutos)

Mostre que o sistema compila e que o CLI tem dois modos:

```bash
cargo run -q -- examples/classes/point_full.rpy; echo "código de saída: $?"
# código de saída: 0
cargo run -q -- examples/tacl/soma.rpy --tac /tmp/soma.tac
# imprime o TAC de soma (seção 8.6)
```

Diga:

- a proposta do projeto e o pipeline (seção 1.2);
- a Fase 1 entregou a sintaxe; a Fase 2, os tipos; a Fase 3, a execução; o bônus, o TAC;
- o mesmo programa passa pelo type checker antes de executar ou traduzir.

Em seguida, a evolução entre as fases (seção 3.2), no mesmo terminal:

```bash
(cd ../rpython-fase1 && cargo run -q -- examples/classes/point_full.rpy)
# Erro em tempo de execução: not implemented yet
(cd ../rpython-fase2 && cargo run -q --example typecheck -- examples/classes/type_errors/missing_field.rpy)
# [Type Error] class 'Point' has no field 'z'.
(cd ../rpython-fase2 && cargo run -q -- examples/classes/type_errors/missing_field.rpy)
# Erro em tempo de execução: not implemented yet
cargo run -q -- examples/classes/type_errors/missing_field.rpy
# Erro de tipo: [Type Error] class 'Point' has no field 'z'.
```

Explique cada linha com a tabela da seção 3.2.

### Passo 3: apresentação do código

Abra os arquivos nesta ordem. Para cada item, mostre o trecho e explique o ponto indicado; o código e a explicação completa estão na seção citada.

**3.1 Ponte com a Fase 1 (2 minutos)**

| Ordem | Arquivo | O que mostrar | Explicar |
|---|---|---|---|
| 1 | `src/ir/ast.rs` | `struct Class`, `struct FieldDeclaration` | são os nós da Fase 1 que o checker e o interpretador consomem sem mudanças (2.2, 3.1) |
| 2 | `src/environment/environment.rs` | `pub struct Scope<A>` e `classes`, `map_class`, `lookup_class` | a única mudança estrutural da Fase 2, genérica em `A` (3.1) |

**3.2 Fase 2 (8 minutos)**

| Ordem | Arquivo | Função | Explicar |
|---|---|---|---|
| 3 | `src/type_checker/statement_type_checker.rs` | `check_stmt`, braços `ClassDef` e `FieldAssignment` | onde os stubs da Fase 1 foram substituídos (4.1) |
| 4 | mesmo arquivo | `check_class_def_stmt` | ordem: duplicata, registro antecipado, campos, assinaturas, corpos com nome qualificado (4.2, 4.3, 4.4) |
| 5 | mesmo arquivo | `field_initializer_is_closed`, `expression_constructs_class` | por que o default é fechado e não recursivo (4.3) |
| 6 | `src/type_checker/expression_type_checker.rs` | `check_type_is_known` | tipos de classe em qualquer anotação (4.5) |
| 7 | mesmo arquivo | `check_func_call`, `check_instantiation` | `Point()` é `FuncCall` resolvido pelo ambiente (4.6) |
| 8 | mesmo arquivo | `lookup_field`, `class_of` | acesso a campo e cadeias `a.b.c` (4.7) |
| 9 | mesmo arquivo | `check_method_call` | `self` implícito: `params.get(1..)` (4.8) |
| 10 | `statement_type_checker.rs` | `check_field_assignment_stmt` | mutabilidade é do campo (4.9) |
| 11 | mesmo arquivo | `check_func_def_stmt` e `statement_guarantees_return` | retorno em todos os caminhos (4.10) |

Ao terminar a Fase 2, diga a ponte da seção 5: o interpretador reaproveita o mesmo `Environment`, a mesma resolução de `Point()` e o mesmo tratamento de `self`.

**3.3 Fase 3 (7 minutos)**

| Ordem | Arquivo | Função | Explicar |
|---|---|---|---|
| 12 | `src/ir/ast.rs` | `struct ClassInstance`, `same_instance`, `impl PartialEq` | `Rc<RefCell<...>>`, aliases e identidade (6.1) |
| 13 | `src/interpreter/statement_execute.rs` | braço `Statement::ClassDef` | declarar só registra (6.2) |
| 14 | `src/interpreter/expression_eval.rs` | início de `eval_function_call` | instanciação avalia os defaults a cada `Point()` (6.3) |
| 15 | mesmo arquivo | `eval_class_receiver`, `eval_field_access` | leitura com erro explícito (6.4) |
| 16 | `statement_execute.rs` | braço `Statement::FieldAssignment` | lado direito antes do `borrow_mut` (6.5) |
| 17 | `expression_eval.rs` | `eval_method_call`, `call_user_function` | receptor vira `self`; função compartilhada; `Unit` sem `return` (6.6) |
| 18 | `expression_eval.rs` | braço `ClassInstance` em `eval_eq` | `==` por identidade (6.1) |
| 19 | `src/main.rs` | `main` | parse completo, checker, `--tac` ou execução (6.8) |
| 20 | `src/pretty_print/pretty_statements.rs` | braço `Statement::ClassDef` | impressão completa e reparseável (6.9) |

**3.4 Bônus TAC (6 minutos)**

| Ordem | Arquivo | Função | Explicar |
|---|---|---|---|
| 21 | `src/tacl/ir.rs` | `Operand`, `Instruction`, `Program` | IR antes de texto (8.1) |
| 22 | `src/tacl/lower.rs` | `lower_program`, `struct Lowerer` | blocos, `main`, contadores determinísticos (8.2) |
| 23 | mesmo arquivo | `Lowerer::expr` | contrato (operando, código) (8.2) |
| 24 | mesmo arquivo | `Lowerer::short_circuit` | salto antes do segundo operando (8.3) |
| 25 | mesmo arquivo | `Lowerer::if_chain` | rótulos por ramo e fim compartilhado (8.4) |
| 26 | mesmo arquivo | braços `While`, `Break`, `Continue` em `Lowerer::stmt` | pilha de laços (8.5) |
| 27 | mesmo arquivo | `Lowerer::call`, `Lowerer::function` | `param`, `call`, `@parameterN`, `return` final (8.6) |
| 28 | mesmo arquivo | `user_name`, `unsupported` | recusas explícitas (8.8) |
| 29 | `src/tacl/print.rs` | `impl ToDoc for Program` | layout com `Doc` (8.7) |

### Passo 4: demonstração das funcionalidades

Execute na ordem. Cada comando prova a funcionalidade indicada.

**Fase 2: o checker rejeita cada tipo de erro antes de executar**

```bash
cargo run -q --example typecheck -- examples/classes/point_full.rpy
# examples/classes/point_full.rpy: ok, the program is well typed
cargo run -q -- examples/classes/type_errors/wrong_self_type.rpy          # F2.3
cargo run -q -- examples/classes/type_errors/method_without_receiver.rpy  # F2.3
cargo run -q -- examples/classes/type_errors/unknown_type.rpy             # F2.4
cargo run -q -- examples/classes/type_errors/missing_field.rpy            # F2.6
cargo run -q -- examples/classes/type_errors/wrong_argument.rpy           # F2.7
cargo run -q -- examples/classes/type_errors/val_field_assignment.rpy     # F2.8
cargo run -q -- examples/classes/type_errors/missing_return.rpy           # F2.9
```

Abra um dos arquivos (por exemplo `val_field_assignment.rpy`) para mostrar que o programa é pequeno e tem um único erro. A lista completa com o erro esperado está em `examples/classes/type_errors/README.md`.

**Fase 3: execução de objetos**

```bash
cat examples/classes/runtime_demo.rpy
cargo run -q -- examples/classes/runtime_demo.rpy
```

Leia a saída com a tabela da seção 6.7.

**Bônus: TAC**

```bash
cat examples/tacl/soma.rpy
cargo run -q -- examples/tacl/soma.rpy --tac /tmp/soma.tac
cat examples/tacl/controle.rpy
cargo run -q -- examples/tacl/controle.rpy --tac /tmp/controle.tac
cargo run -q -- examples/tacl/fatorial.rpy --tac /tmp/fatorial.tac
cargo run -q -- examples/classes/point_full.rpy --tac /tmp/point.tac
# [TAC Error] unsupported construct: ClassDef
```

No TAC de `controle`, aponte: rótulo de início do `while` com a condição recalculada, `ifFalse` para a saída, `continue` como `goto` para o início, `break` como `goto` para a saída, e o curto-circuito de `or` e `and` (seções 8.3 a 8.5).

### Passo 5: validação

```bash
cargo test --test type_checker_classes_tests     # Fase 2: 60 testes
cargo test --test class_runtime_values_tests      # Fase 3: 3 testes
cargo test --test class_interpreter_fields_tests  # Fase 3: 6 testes
cargo test --test class_interpreter_methods_tests # Fase 3: 9 testes
cargo test --test cli_tests                       # Fase 3: 8 testes
cargo test --test pretty_print_tests              # Fase 3: 24 testes
cargo test --test beecrowd                        # regressão: 26 programas
cargo test --test tac_lowering_tests              # bônus: 14 testes
diff /tmp/soma.tac examples/tacl/soma.tac && echo "TAC igual ao esperado"
```

Resultado esperado: `test result: ok` em todos, com `0 failed`. Para fechar, a suíte completa, como no CI:

```bash
cargo test --all-targets --all-features
```

### Passo 6: encerramento (2 minutos)

Retome a evolução em quatro frases, apontando para a saída da demonstração de fases do passo 2:

1. **Fase 1**: a linguagem passou a reconhecer classes, campos, métodos e membros, sem semântica.
2. **Fase 2**: o type checker passou a recusar, antes de executar, cada erro de classe: `self` errado, tipo inexistente, campo ou método inexistente, argumento errado, escrita em `val` e retorno faltando.
3. **Fase 3**: o interpretador passou a executar objetos com estado compartilhado, métodos com `self` e igualdade por identidade, e o CLI passou a exigir programas bem tipados.
4. **Bônus**: programas do subconjunto são traduzidos para TAC por uma IR própria, com curto-circuito, controle de fluxo e funções, formatados e salvos em arquivo.

Limites declarados: construtores com argumentos, herança, visibilidade e TAC de objetos ficaram fora do escopo.

Depois da apresentação, remova os retratos:

```bash
git worktree remove ../rpython-fase1
git worktree remove ../rpython-fase2
```

---

## 10. Perguntas técnicas prováveis

### O type checker executa o programa?

Não. Ele percorre a AST, resolve nomes e calcula ou verifica tipos. Valores padrão são tipados, não executados. A execução acontece depois, com `Environment<Expression>`.

### Como `Point()` é distinguido de uma chamada de função?

Pelo ambiente. O parser gera `FuncCall`; o checker (`check_func_call`) e o interpretador (`eval_function_call`) consultam o mapa de classes antes das funções.

### Por que método não vira função global?

Métodos pertencem à classe e são encontrados pelo tipo do receptor. Registrá-los globalmente faria métodos de mesmo nome em classes diferentes colidirem e permitiria `get_x()` sem objeto. Por isso o corpo é checado sob o nome `Classe.metodo`.

### Como `self` é ligado?

O receptor é avaliado, convertido em `ClassInstance` e inserido como primeiro valor da lista de argumentos. O corpo recebe esse valor no parâmetro `self`.

### Por que `val p = Point(); p.x = 1` é aceito?

Porque `val` protege a variável `p`, não o objeto. A mutabilidade de `x` é a do campo: se ele foi declarado com `var`, pode ser escrito.

### Como aliases preservam mutações?

Clonar `ClassInstance` clona o `Rc`, não o mapa. Todos os clones apontam para o mesmo `RefCell<HashMap>`.

### Por que avaliar o lado direito antes do `borrow_mut`?

Para permitir que o lado direito leia o mesmo objeto (`a.x = a.x + 1`) ou chame métodos nele. Segurar o empréstimo mutável durante essa avaliação causaria conflito no `RefCell`.

### O que impede pânico em acesso inválido?

`eval_class_receiver` retorna erro para receptor que não é instância, e leitura e escrita usam `get`/`get_mut` com mensagens explícitas para campo inexistente.

### Por que funções `Unit` podem não ter `return`?

`Unit` não tem valor útil. Ao terminar normalmente, o interpretador devolve `CVoid` e o TAC acrescenta `return`. Funções de outros tipos precisam retornar em todos os caminhos, o que o checker verifica.

### Por que o TAC tem uma IR própria?

Para separar tradução de impressão, garantir uma operação por instrução, testar controle de fluxo estruturalmente e permitir otimizações futuras sem analisar strings.

### O TAC é SSA?

Não. Temporários são novos a cada uso, mas variáveis do programa podem receber várias atribuições. Não há funções phi.

### O TAC é executável?

Não neste projeto. É uma representação intermediária gerada para inspeção.

### Como o curto-circuito é preservado?

O salto sobre o segundo operando vem antes das instruções que o calculam, então essas instruções só rodam quando necessário.

### Por que `not` não precisa de rótulos?

Porque a IR tem `Unary(t, UnaryOp::Not, x)`, impresso como `t = !x`. `and` e `or` precisam de rótulos por causa do curto-circuito.

### Por que sobrecarga e nomes como `temp1` são recusados no TAC?

O TAC identifica funções e temporários só pelo texto. Sem renomear, duas funções `f` ou uma variável `temp1` produziriam saída ambígua.

### Como o pretty printer foi validado?

Por ida e volta: parse, impressão, novo parse e comparação das ASTs (`tests/pretty_print_tests.rs`). O printer de TAC é validado por goldens (`golden_examples_match_saved_tac`).

### O que ficou fora do escopo?

Construtores com argumentos, herança, visibilidade e TAC de objetos. No TAC também ficam fora listas, tuplas, `for`, ADTs, `Result`/`Maybe`, lambdas, asserts e testes.

---

## 11. Documentos relacionados

| Documento | Conteúdo |
|---|---|
| `docs/IMPLEMENTATION_GUIDE.md` | guia da Fase 1 (parser) |
| `docs/TYPE_CHECKER_GUIDE.md` | detalhes da Fase 2, decisões e limitações |
| `docs/INTERPRETER_GUIDE.md` | detalhes da Fase 3 e da revisão |
| `docs/TACL_GUIDE.md` | contrato e receitas do TAC |
| `docs/presentation/index.html` | slides da Fase 1 |
| `docs/presentation/type-checker.html` | slides da Fase 2 |
| `docs/presentation/interpreter-tacl.html` | slides da Fase 3 e do bônus |
| `examples/classes/type_errors/README.md` | os programas com erro de tipo e a mensagem esperada |
