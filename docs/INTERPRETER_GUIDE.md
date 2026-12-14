# Guia de Implementação: interpretador de classes e TAC no RPython

Fase 3 do projeto de classes. A fase 1 ensinou o parser a reconhecer a sintaxe e a fase 2
ensinou o type checker a decidir se um programa com classes é bem tipado. Esta fase faz o
**interpretador** executar classes, liga o type checker ao CLI e adiciona o bônus pedido
pelo professor: tradução para **código de três endereços (TAC)** com pretty printer e
saída em arquivo.

Documentos relacionados:

- `docs/IMPLEMENTATION_GUIDE.md`: fase 1 (parser).
- `docs/TYPE_CHECKER_GUIDE.md`: fase 2 (type checker).
- `docs/TACL_GUIDE.md`: detalhes do TAC (formato, receitas, subconjunto).
- `docs/PROPOSTA_CLASSES.md`: proposta completa.
- `docs/sdd/part-3-interpreter-tacl/`: requisitos, arquitetura, tarefas e progresso desta fase.
- `docs/presentation/interpreter-tacl.html`: slides desta fase.

PRs: #14 (valores de instância), #15 (construção e campos), #16 (métodos), #17 (CLI
tipado e pretty printer de classes), #18 (TAC: IR, expressões e controle), #19 (TAC:
funções, printer e arquivo) e #20 (esta documentação).

---

## 1. Como o interpretador funciona

O interpretador percorre a AST já checada. Há duas funções centrais:

| Função | Arquivo | Recebe | Devolve |
|---|---|---|---|
| `eval` | `src/interpreter/expression_eval.rs` | uma `Expression` e o ambiente | `ExpressionResult::Value(v)` ou `Propagate(erro)` |
| `execute` | `src/interpreter/statement_execute.rs` | um `Statement` e o ambiente | uma `Computation` (`Continue`, `Return`, `BreakLoop`, ...) |

O ambiente de execução é `Environment<Expression>`: os mesmos escopos usados pelo type
checker, mas guardando **valores** em vez de tipos. Classes ficam registradas no ambiente
(`map_class`/`lookup_class`) como na fase 2.

## 2. Requisitos desta fase

Resumo de `docs/sdd/part-3-interpreter-tacl/requirements.md`:

| ID | Requisito | Onde |
|---|---|---|
| INT-01 a INT-03 | registrar classes, instanciar com defaults frescos, ler campos | #15 |
| INT-04, INT-12, INT-13 | chamar métodos com `self`, retorno `Unit` implícito, enxergar funções e classes globais | #16 |
| INT-05, INT-06, INT-15 | atribuir campos, preservar identidade em aliases, receptores aninhados | #14, #15, #16 |
| INT-07, INT-16 | erros de execução descritivos; igualdade e debug sem recursão infinita | #14, #15, #16 |
| INT-09, INT-11 | `point_full.rpy` checa e executa; o CLI checa tipos antes de executar | #16, #17 |
| INT-10 | pretty printer completo para classes | #17 |
| TACL-01 a TACL-08 | traduzir para TAC, formatar e salvar em arquivo | #18, #19 |

## 3. Representação de uma instância

```rust
// src/ir/ast.rs
pub struct ClassInstance {
    pub class_name: Name,
    pub fields: Rc<RefCell<HashMap<Name, Expression>>>,
}
```

- **`Rc`**: clonar o valor (atribuir a outra variável, passar como argumento, guardar em
  um campo) compartilha o mesmo armazenamento. Por isso `val q = p; q.x = 9;` é visível
  por `p`, como em Python.
- **`RefCell`**: permite mutar campos a partir de uma referência compartilhada.
- **Igualdade por identidade**: duas instâncias são iguais quando têm a mesma classe e
  compartilham o mesmo mapa de campos (`Rc::ptr_eq`). Comparar conteúdo poderia entrar em laço com auto-referência.
- **`Debug` finito**: mostra o nome da classe e os nomes dos campos, nunca os valores,
  então uma instância que aponta para si mesma não estoura a pilha.

`Expression::ClassInstance` só existe em tempo de execução: o parser nunca o produz. O
type checker o tipa como `TClass(nome)` e o pretty printer o mostra como `<Point instance>`.

## 4. O que mudou, arquivo por arquivo

### PR #14: valores de instância

- `src/ir/ast.rs`: `ClassInstance` e a variante `Expression::ClassInstance`.
- Type checker e pretty printer reconhecem a nova variante.
- `tests/class_runtime_values_tests.rs`: aliases compartilham campos, instâncias distintas
  não são iguais, `Debug` termina com auto-referência.

### PR #15: construção e campos

- `execute` de `Statement::ClassDef` registra a classe no ambiente.
- `eval_function_call`: se o nome é uma classe, avalia cada inicializador de campo e cria
  uma instância nova. Construtores com argumentos são rejeitados.
- `eval_class_receiver` avalia o receptor e exige uma instância; `eval_field_access` lê o
  campo. Receptores aninhados (`linha.inicio.x`) funcionam porque o receptor é uma
  expressão qualquer.
- `execute` de `Statement::FieldAssignment` avalia o receptor, avalia o valor e só então
  pega o `borrow_mut`, então `a.x = a.x + 1` não gera empréstimo duplo.
- `tests/class_interpreter_fields_tests.rs`.

### PR #16: métodos

- `eval_method_call`: avalia o receptor, procura o método na classe, confere a aridade e
  passa a instância como primeiro argumento (`self`).
- `call_user_function`: caminho único para funções e métodos. O ambiente da chamada recebe
  todas as funções **e classes** visíveis, então métodos podem instanciar classes, chamar
  funções globais e recursão via `self` funciona.
- Funções e métodos declarados `-> Unit` podem terminar sem `return` (devolvem `CVoid`).
- `tests/class_interpreter_methods_tests.rs`; `examples/classes/point_full.rpy` executa.

### PR #17: CLI tipado e pretty printer de classes

- `src/main.rs`: o programa inteiro passa pelo type checker antes de executar. Erro de
  parsing, erro de tipo ou entrada não consumida encerram com código 1 sem executar nada.
- Ligar o type checker ao CLI revelou lacunas que quebravam soluções do beecrowd já
  existentes. Correções no type checker:
  - `_` pode ser redeclarado (nome de descarte, como em `var _ = print(...)`);
  - `==` e `!=` aceitam dois valores do mesmo tipo (antes só números);
  - `tuple_get` passou a ter tipo.
- Pretty printer: classes imprimem campos e métodos como código válido, e `def` imprime
  `def f(a: Int) -> Int:`. Os testes fazem parse, impressão e parse de novo e comparam as ASTs.
- Correção no recurso `pp-flatten-cache`: o cache usava o endereço do `Doc` como chave sem
  manter o `Doc` vivo; um endereço reaproveitado devolvia entrada velha (`L()` saía `L(`).
- `tests/cli_tests.rs`.

### PRs #18 e #19: TAC

- `src/tacl/ir.rs`: IR estruturada (`Operand`, `Instruction`, `FunctionCode`, `Program`).
- `src/tacl/lower.rs`: tradução composicional seguindo as receitas da disciplina.
- `src/tacl/print.rs`: pretty printer do TAC sobre os combinadores `Doc` do projeto.
- `src/main.rs`: `--tac <saida.tac>` imprime e salva o TAC.
- Detalhes em `docs/TACL_GUIDE.md`.

### PR #20: documentação e revisão final

Uma revisão independente do código das PRs #14 a #19 encontrou problemas, corrigidos aqui:

- `==`/`!=` passavam no type checker para listas e tuplas e falhavam na execução. Agora o
  checker só aceita números, `Bool`, `String` e classes, e o interpretador compara
  instâncias por identidade.
- No TAC, uma variável chamada `temp1` ou `L1` se confundia com um temporário ou rótulo, e
  uma função `main` duplicava o bloco `main`. Esses nomes agora são recusados com
  `[TAC Error] name '...' is reserved in TAC`.
- O pretty printer imprimia `if x > 0 :` (o parser não aceita o espaço antes de `:`) e
  `end` sem `;` em `if`, `while`, `for` e `def`, então código impresso com esses comandos
  não era lido de volta. Agora imprime `if x > 0:` e `end;`.

## 5. Exemplo: executando o programa da proposta

```bash
cargo run -- examples/classes/point_full.rpy
```

O CLI faz o parsing, checa os tipos e executa. O `assert(px == 3, ...)` do final passa,
então o programa termina com código 0.

## 6. Exemplo: gerando TAC

```bash
cargo run -- examples/tacl/fatorial.rpy --tac fatorial.tac
```

```text
fatorial:
    n = @parameter0
    temp1 = n <= 1
    ifFalse temp1 goto L1
    return 1
L1:
    temp2 = n - 1
    param temp2
    temp3 = call fatorial, 1
    temp4 = n * temp3
    return temp4
```

## 7. Erros de execução

| Situação | Mensagem |
|---|---|
| campo inexistente | `[Runtime Error] class 'Point' has no field 'z'.` |
| método inexistente | `[Runtime Error] class 'Point' has no method 'nope'.` |
| campo ou método em não instância | `[Runtime Error] only class instances have fields, found ...` |
| construtor com argumentos | `[Runtime Error] class 'Point' has no constructor with arguments.` |
| aridade de método | `[Runtime Error] method 'init' expects 2 argument(s), found 1.` |

Pelo CLI, esses casos costumam ser barrados antes pelo type checker; as mensagens de
execução protegem o uso direto do interpretador.

## 8. Decisões de projeto

- **Referências compartilhadas (`Rc<RefCell>`)** em vez de copiar a instância: é a
  semântica esperada para objetos e a que a proposta descreve.
- **Igualdade por identidade**: evita recursão e combina com a semântica de referência.
- **Um caminho de chamada** para funções e métodos: menos código duplicado e o mesmo
  tratamento de parâmetros, retorno e propagação de erros.
- **`Unit` implícito** também para funções comuns: os exemplos da proposta já escreviam
  métodos `Unit` sem `return`.
- **TAC como IR estruturada**, não strings: tradução e formatação são testadas
  separadamente, e o printer reutiliza o pretty printer do projeto.
- **Classes fora do TAC**: layout de objetos e despacho de métodos não fazem parte do TAC
  visto na disciplina; o tradutor recusa com erro explícito.

## 9. Testes

```bash
cargo test --all-targets --all-features
```

| Arquivo | Cobre |
|---|---|
| `tests/class_runtime_values_tests.rs` | identidade, aliases, `Debug` finito |
| `tests/class_interpreter_fields_tests.rs` | defaults frescos, leitura e escrita de campos, aninhamento, erros |
| `tests/class_interpreter_methods_tests.rs` | `self`, `Unit` implícito, recursão, visibilidade global, aliases, erros |
| `tests/cli_tests.rs` | execução tipada, rejeição antes de executar, `--tac` |
| `tests/pretty_print_tests.rs` | formatação de classes e round trip |
| `tests/tac_lowering_tests.rs` | receitas de TAC, funções, construções não suportadas, golden |

O comando completo executa 740 testes (a suíte unitária também roda no alvo binário), todos passando. O CI roda o mesmo `cargo test --all-targets --all-features` em PRs para `develop` e `main`.

## 10. Limitações atuais

- Sem construtores com argumentos, herança, interfaces ou modificadores de visibilidade.
- Campos começam sempre do valor default declarado.
- O TAC cobre o subconjunto descrito em `docs/TACL_GUIDE.md`; classes, listas, tuplas,
  `for`, ADTs e lambdas são recusados.
- O TAC não é otimizado nem executado; é uma IR didática.
- `tuple_get` é tipado como o tipo do elemento, mas um índice fora do intervalo devolve a
  mensagem de erro como `String` em tempo de execução (comportamento da biblioteca padrão).
