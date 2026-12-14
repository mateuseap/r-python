# Guia de estudo e defesa técnica: fases 2 e 3, com bônus TAC

Este guia prepara você para **apresentar**, **mostrar o código** e **responder perguntas técnicas** sobre:

- fase 2: type checker de classes;
- fase 3: interpretador de classes e integração do CLI;
- bônus: geração e pretty print de código de três endereços (TAC).

Ele não substitui os outros guias. Use-o como índice de estudo e roteiro de banca:

- `docs/TYPE_CHECKER_GUIDE.md`: detalhes da fase 2;
- `docs/INTERPRETER_GUIDE.md`: detalhes da fase 3;
- `docs/TACL_GUIDE.md`: contrato e receitas do TAC;
- `docs/presentation/type-checker.html`: 18 slides da fase 2;
- `docs/presentation/interpreter-tacl.html`: 21 slides da fase 3 e TAC.

---

## 1. O que você precisa saber sem consultar nada

### Fase 2 em uma frase

O type checker registra classes no `Environment<Type>`, valida campos e métodos, tipa instanciação, acesso a membros e chamadas, e rejeita programas mal tipados antes da execução.

### Fase 3 em uma frase

O interpretador representa cada objeto como uma instância com campos compartilhados por referência, executa leitura, escrita e métodos com `self`, e o CLI agora checa tipos antes de executar.

### Bônus TAC em uma frase

O compilador baixa a AST, já aceita pelo type checker, para uma IR estruturada de três endereços, cria temporários e rótulos determinísticos, preserva curto-circuito e fluxo de controle, formata a IR e salva o resultado em arquivo.

### Pipeline completo

```text
arquivo .rpy
    |
    v
parser -> Vec<Statement>
    |
    v
type checker -> Environment<Type>
    |
    +-> interpretador -> Environment<Expression>
    |
    +-> lower TAC -> Program -> pretty printer -> arquivo .tac
```

O ponto importante: o caminho de TAC também passa pelo type checker. Um programa mal tipado não é executado nem traduzido.

---

## 2. Ordem recomendada de estudo

### Passo 1: rode os exemplos antes de ler a implementação

```bash
cargo run --example typecheck -- examples/classes/point_full.rpy
cargo run -- examples/classes/point_full.rpy
cargo run -- examples/tacl/soma.rpy --tac /tmp/soma.tac
cat /tmp/soma.tac
```

Depois rode um erro de tipo e um erro do subconjunto TAC:

```bash
cargo run -- examples/classes/type_errors/missing_field.rpy
cargo run -- examples/classes/point_full.rpy --tac /tmp/point.tac
```

Resultados esperados:

- `point_full.rpy` passa no type checker e no interpretador;
- `missing_field.rpy` é rejeitado antes de executar;
- a tradução de `point_full.rpy` é recusada porque classes estão fora do subconjunto TAC.

### Passo 2: estude a fase 2

1. Veja `docs/presentation/type-checker.html`.
2. Leia as seções 1, 4, 5 e 7 de `docs/TYPE_CHECKER_GUIDE.md`.
3. Abra os PRs #6, #7, #8 e #9 nessa ordem.
4. Siga `examples/classes/point_full.rpy` pelo código.

### Passo 3: estude a fase 3

1. Veja os slides 1 a 12 de `docs/presentation/interpreter-tacl.html`.
2. Leia as seções 1 a 8 de `docs/INTERPRETER_GUIDE.md`.
3. Abra os PRs #14, #15, #16 e #17 nessa ordem.
4. Siga a mesma expressão `p.init(3, 4)` pelo interpretador.

### Passo 4: estude o TAC

1. Veja os slides 13 a 18 da apresentação da fase 3.
2. Leia `docs/TACL_GUIDE.md` inteiro.
3. Abra os PRs #18 e #19.
4. Compare cada `.rpy` com seu `.tac` em `examples/tacl/`.
5. Leia `src/tacl/ir.rs`, depois `lower.rs`, depois `print.rs`.

### Passo 5: estude o review final

Abra o PR #20. Ele mostra problemas encontrados por revisão adversarial e por que cada correção existe. Este PR é especialmente útil se o professor perguntar sobre validação, regressões ou decisões defensivas.

---

## 3. Mapa dos PRs para estudar

## Fase 2

| PR | Ideia principal | Código para mostrar | Teste ou exemplo |
|---|---|---|---|
| #6 | Declaração de classe, métodos e instanciação no type checker | `check_class_def_stmt`, `check_instantiation`, classes no `Environment` | `tests/type_checker_classes_tests.rs` |
| #7 | Acesso a campo, chamada de método e atribuição | `class_of`, `check_method_call`, `check_field_assignment_stmt` | `point_full.rpy`, erros em `examples/classes/type_errors/` |
| #8 | Runner de demonstração e casos inválidos | `examples/typecheck.rs` | cinco programas de erro |
| #9 | Guia e apresentação da fase 2 | `docs/TYPE_CHECKER_GUIDE.md` | slides da fase 2 |

## Fase 3 e bônus

| PR | Ideia principal | Código para mostrar | Teste ou exemplo |
|---|---|---|---|
| #14 | Valor de instância e identidade | `ClassInstance`, `PartialEq`, `Debug` | `class_runtime_values_tests.rs` |
| #15 | Construção e campos | `eval_function_call`, `eval_field_access`, `FieldAssignment` | `class_interpreter_fields_tests.rs` |
| #16 | Métodos e `self` | `eval_method_call`, `call_user_function` | `class_interpreter_methods_tests.rs` |
| #17 | CLI tipado e pretty print de classes | `src/main.rs`, `ClassDef::to_doc` | `cli_tests.rs`, round trips |
| #18 | IR TAC, expressões e controle | `src/tacl/ir.rs`, `expr`, `short_circuit`, `stmt`, `if_chain` | primeiros testes de `tac_lowering_tests.rs` |
| #19 | Funções, printer e arquivo TAC | `call`, `function`, `ToDoc for Program`, `--tac` | goldens em `examples/tacl/` |
| #20 | Revisão adversarial e material final | retorno obrigatório, overload TAC, round trip do printer | 742 execuções verdes |

A pilha #14 a #20 foi mergeada em ordem na `develop`, cada PR sobre o anterior. O release #22 levou tudo para a `main`. O release antigo #21 foi fechado antes porque a `develop` ainda não tinha a pilha, e o diff não batia com a descrição.

---

## 4. Fase 2: como explicar o type checker

## 4.1 O ambiente é parametrizado pelo que ele armazena

O mesmo `Environment<A>` serve a fases diferentes:

- `Environment<Type>` no type checker;
- `Environment<Expression>` no interpretador.

Na fase 2, o ambiente guarda:

- variáveis com tipo e mutabilidade;
- assinaturas de funções;
- ADTs;
- classes, com campos e métodos.

Código principal: `src/environment/environment.rs`.

### Resposta curta para banca

> O ambiente resolve nomes e escopos. O parâmetro genérico separa análise estática de execução: no checker ele guarda tipos; no interpretador, valores.

## 4.2 Por que `Point()` continua sendo `FuncCall`

O parser não sabe se `Point` é função ou classe. Essa informação depende do ambiente semântico. Por isso a AST mantém:

```rust
Expression::FuncCall("Point", vec![])
```

No type checker, `check_func_call` consulta `lookup_class`. Se o nome for classe, chama `check_instantiation`; caso contrário, procura uma função.

Código:

- `src/type_checker/expression_type_checker.rs:61` (`check_func_call`);
- `src/type_checker/expression_type_checker.rs:206` (`check_instantiation`).

### Pergunta provável

**Por que não criar `Expression::New` no parser?**

Porque distinguir classe de função exige a tabela de símbolos. Colocar isso no parser misturaria sintaxe com semântica e exigiria que o parser conhecesse declarações e escopos.

## 4.3 Como uma classe é checada

Abra `check_class_def_stmt` em `src/type_checker/statement_type_checker.rs:586`.

Ordem importante:

1. rejeita classe duplicada;
2. rejeita colisão com variável ou função;
3. registra a classe inteira (campos e assinaturas dos métodos) antes de checar os membros;
4. rejeita campos duplicados e valida os tipos dos campos;
5. exige inicializadores fechados;
6. impede construção recursiva direta da própria classe;
7. valida defaults contra o tipo declarado;
8. rejeita métodos duplicados e exige primeiro parâmetro `self: NomeDaClasse` em cada método;
9. checa os corpos depois, cada um sob o nome qualificado `Classe.metodo`, que nenhuma chamada consegue escrever (então um método não chama a si mesmo sem receptor).

### Por que registrar a classe antes dos membros?

Para permitir que seus próprios campos e métodos mencionem o tipo da classe. Sem isso, `self: Point` seria reportado como tipo desconhecido durante a declaração de `Point`.

### Por que checar corpos depois das assinaturas?

Para que todas as assinaturas estejam validadas antes de qualquer corpo. Um método pode chamar outro declarado abaixo (via `self.outro()`) porque a classe inteira foi registrada no passo 3.

## 4.4 `self` é explícito na definição e implícito na chamada

Definição:

```rpy
def get_x(self: Point) -> Int:
    return self.x;
end;
```

Chamada:

```rpy
p.get_x()
```

`check_method_call` encontra a classe do receptor, busca o método e compara os argumentos com `params[1..]`, pulando `self`.

Código: `src/type_checker/expression_type_checker.rs:162`.

### Pergunta provável

**Por que `self` não é palavra reservada no parser?**

Porque ele precisa continuar sendo um identificador em `self: Point` e `self.x`. As regras especiais são semânticas e ficam no type checker.

## 4.5 Mutabilidade: binding e campo são coisas diferentes

```rpy
val p = Point();
p.x = 3;
```

Isso é válido se `x` foi declarado com `var`.

- `val p` impede trocar o valor armazenado em `p`;
- `var x` permite alterar o campo do objeto apontado por `p`.

Não diga que o parâmetro `x` de um método é `var`: parâmetros são mapeados como imutáveis. A mutabilidade está no campo.

## 4.6 Funções não-`Unit` precisam retornar em todos os caminhos

`statement_guarantees_return` em `src/type_checker/statement_type_checker.rs:436` faz uma análise estrutural:

- `return` garante retorno;
- bloco/sequência garantem se algum statement do bloco garante retorno (análise estrutural, sem alcançabilidade);
- `if` garante somente com `else` e retorno nos dois lados;
- `IfChain` garante somente com `else` e todos os ramos retornando;
- laços são conservadores: não são considerados retorno garantido.

### Pergunta provável

**Por que um `while True` com `return` não é considerado garantido?**

Porque provar terminação ou invariantes do laço exige análise de fluxo mais sofisticada. A implementação prefere rejeitar conservadoramente a aceitar uma função que pode terminar sem valor.

---

## 5. Fase 3: como explicar o interpretador

## 5.1 Representação de uma instância

Código: `src/ir/ast.rs:183`.

```rust
pub struct ClassInstance {
    pub class_name: Name,
    pub fields: Rc<RefCell<HashMap<Name, Expression>>>,
}
```

### Por que `Rc`?

Clonar uma expressão de instância deve criar um alias, não uma cópia independente. Todos os aliases compartilham o mesmo mapa de campos.

```rpy
val a = Counter();
val b = a;
b.n = 9;
assert(a.n == 9, "alias");
```

### Por que `RefCell`?

O interpretador é single-threaded e precisa de mutabilidade interior: vários `Rc` compartilham o mapa, e `RefCell` verifica os empréstimos em runtime.

### Por que não `Arc<Mutex<_>>`?

Não há threads. `Arc` e locks adicionariam custo e complexidade sem benefício. Se o interpretador se tornasse concorrente, seria necessário trocar a representação ou criar um heap próprio.

### Igualdade

`PartialEq` exige:

1. mesmo `class_name`;
2. mesmo mapa de campos via `Rc::ptr_eq`.

Isso define identidade de objeto. Duas instâncias diferentes com os mesmos valores continuam diferentes.

### `Debug` finito

O `Debug` imprime o nome da classe e apenas os nomes dos campos. Não imprime recursivamente os valores, então um objeto que aponta para si mesmo não estoura a pilha.

## 5.2 Construção de objeto

Abra `eval_function_call` em `src/interpreter/expression_eval.rs:652`.

Se `func_name` for uma classe:

1. rejeita argumentos de construtor;
2. cria um `HashMap` novo;
3. avalia cada default no ambiente atual;
4. insere os campos;
5. devolve `Expression::ClassInstance`.

Cada chamada avalia os defaults de novo. Assim, campos que criam outros objetos também são frescos por instância.

### Pergunta provável

**Por que a construção está em `eval_function_call`?**

Porque `Point()` continua sendo `FuncCall` na AST. O interpretador faz a mesma resolução semântica do type checker: primeiro consulta classes, depois funções.

## 5.3 Leitura e escrita de campo

Leitura:

- `eval_class_receiver` avalia qualquer expressão receptora;
- exige `ClassInstance`;
- `eval_field_access` faz `borrow`, busca e clona o valor.

Código:

- `src/interpreter/expression_eval.rs:479`;
- `src/interpreter/expression_eval.rs:493`.

Escrita: braço `Statement::FieldAssignment` em `src/interpreter/statement_execute.rs:582`.

Ordem importante:

1. avalia o receptor;
2. avalia o lado direito;
3. só então faz `borrow_mut` no mapa;
4. atualiza o campo.

Isso evita empréstimo duplo em:

```rpy
a.x = a.x + 1;
```

## 5.4 Chamada de método

Abra `eval_method_call` em `src/interpreter/expression_eval.rs:608`.

Fluxo:

1. avalia o receptor;
2. descobre a classe da instância;
3. procura o método;
4. confere aridade;
5. coloca a própria instância como primeiro valor (`self`);
6. avalia os argumentos explícitos;
7. chama `call_user_function`.

`call_user_function`, em `src/interpreter/expression_eval.rs:555`, é compartilhada por funções e métodos. Ela cria um ambiente novo, copia as funções e classes visíveis no ponto da chamada (variáveis não são copiadas, então globais não são visíveis dentro de funções), liga parâmetros e executa o corpo.

### Por que copiar classes para o ambiente da chamada?

Para um método poder construir outra classe:

```rpy
def make(self: Factory) -> Box:
    return Box();
end;
```

Sem `set_global_classes`, `Box()` não seria encontrado dentro do método.

### Retorno `Unit` implícito

Se o corpo termina com `Computation::Continue` e o retorno declarado é `Unit`, a chamada devolve `Expression::CVoid`. Funções que devolvem valor precisam de `return`, já garantido pelo type checker.

## 5.5 Pipeline tipado do CLI

Abra `src/main.rs`.

Ordem:

1. valida os argumentos (uso inválido sai com código 2);
2. lê o arquivo (sem arquivo, roda um programa de demonstração embutido) e faz parse;
3. exige que toda entrada tenha sido consumida;
4. roda `check_stmt` em todos os statements;
5. se `--tac` foi passado, baixa para TAC, grava no arquivo e também imprime no stdout;
6. caso contrário, interpreta.

### Pergunta provável

**Por que ainda há validações de runtime se o type checker roda antes?**

Porque as funções do interpretador também podem ser usadas diretamente em testes ou por outras APIs. Além disso, erros defensivos impedem panics caso um valor inválido alcance o runtime.

---

## 6. Bônus TAC: o que mostrar no código

## 6.1 Primeiro a IR, depois o texto

Abra `src/tacl/ir.rs`.

Os tipos centrais são:

- `Operand`: variável, temporário ou literal;
- `Instruction`: atribuição, operação, rótulo, salto, parâmetro, chamada e retorno;
- `FunctionCode`: nome e corpo;
- `Program`: lista de funções.

### Resposta curta para banca

> Não baixo direto para strings. A IR separa semântica da tradução e layout. Posso testar a sequência de instruções sem depender de espaços, e testar o printer separadamente.

## 6.2 Contrato de `Lowerer::expr`

No código, `Lowerer::expr` retorna:

```rust
Result<(Operand, Vec<Instruction>), String>
```

Significado:

- `Operand`: onde ficou o valor;
- `Vec<Instruction>`: como calcular esse valor.

Exemplo:

```rpy
x = a + b * c;
```

```text
temp1 = b * c
temp2 = a + temp1
x = temp2
```

Cada instrução tem no máximo um operador.

## 6.3 Temporários e rótulos

`Lowerer` mantém contadores monotônicos:

- `tempN` para temporários;
- `LN` para rótulos.

Isso gera saída determinística e evita reuso acidental.

Nomes do usuário que parecem `temp3` ou `L2`, e função chamada `main`, são recusados para impedir colisões no texto TAC.

## 6.4 Curto-circuito

Código: `src/tacl/lower.rs:108` (`short_circuit`).

### `and`

```text
código de e1
ifFalse t1 goto Lfalse
código de e2
ifFalse t2 goto Lfalse
resultado = true
goto Lfim
Lfalse:
resultado = false
Lfim:
```

O detalhe técnico: o código de `e2` aparece **depois** do primeiro salto. Assim, os efeitos de `e2` não acontecem quando `e1` já decide o resultado.

### `or`

É o espelho: usa `if t goto Ltrue` e materializa `false` no caminho que não saltou.

## 6.5 `if` e `elif`

`if_chain` cria:

- um rótulo de próximo ramo;
- um rótulo final compartilhado;
- `ifFalse` para cair no próximo ramo;
- `goto fim` após um ramo executado.

Sem `else`, o último `ifFalse` salta diretamente para o fim.

## 6.6 `while`, `break` e `continue`

A condição fica depois do rótulo inicial, então é recalculada a cada iteração:

```text
Linicio:
código da condição
ifFalse cond goto Lfim
código do corpo
goto Linicio
Lfim:
```

`Lowerer::loops` é uma pilha de pares:

```text
(continue_target, break_target)
```

Em laços aninhados, o topo da pilha sempre representa o laço mais interno.

## 6.7 Funções e chamadas

Definição:

```text
soma:
    x = @parameter0
    y = @parameter1
    temp1 = x + y
    return temp1
```

Chamada:

```text
param a
param b
temp2 = call soma, 2
```

Argumentos são avaliados da esquerda para a direita. Depois, cada endereço é passado por `param`.

Uma chamada usada como statement não precisa de destino:

```text
call mostra, 1
```

Overloads são recusados porque o formato adotado identifica o destino apenas pelo nome. Sem name mangling, duas funções `f` virariam dois rótulos `f:` ambíguos.

## 6.8 Pretty printer TAC

Abra `src/tacl/print.rs`.

Ele implementa `ToDoc for Program` com os combinadores já existentes:

- `text`;
- `hardline`;
- `nest`;
- `concat`.

Regras de layout:

- rótulos ficam na coluna 0;
- instruções têm quatro espaços;
- funções são separadas por linha em branco;
- não usa `group`, então a largura da página não muda os golden files.

### Por que isso conta como pretty printer?

Porque há uma representação estruturada (`Program`/`Instruction`) transformada em um documento (`Doc`) e depois renderizada. Não é concatenação ad hoc no lowering.

## 6.9 Subconjunto e exclusões

Suportado:

- literais, variáveis, declaração e atribuição;
- aritmética e relações;
- `not`, `and`, `or`;
- `if`, `elif`, `else`;
- `while`, `break`, `continue`;
- funções sem overload, chamadas e retorno.

Recusado explicitamente:

- classes e membros;
- listas, tuplas e `for`;
- ADTs, `Result`/`Maybe` e lambdas;
- asserts, testes e meta statements.

### Pergunta provável

**Por que classes não entram no TAC?**

O contrato da disciplina cobre TAC clássico para expressões, controle e funções. Objetos exigiriam definir layout de memória, offsets de campos, alocação e despacho de métodos. Inventar isso sem requisito ampliaria o escopo e tornaria a IR incompatível com a referência usada.

---

## 7. Demos recomendadas para a apresentação

## Demo 1: fase 2, programa válido

```bash
cargo run --example typecheck -- examples/classes/point_full.rpy
```

Fale:

> O runner faz apenas parse e type check. Ele mostra isoladamente a fase 2.

## Demo 2: fase 2, erro real

```bash
cargo run --example typecheck -- examples/classes/type_errors/missing_field.rpy
```

Se quiser variar:

```bash
cargo run --example typecheck -- examples/classes/type_errors/wrong_self_type.rpy
cargo run --example typecheck -- examples/classes/type_errors/val_field_assignment.rpy
```

## Demo 3: fase 3, execução de classes

```bash
cargo run -- examples/classes/point_full.rpy
```

Depois abra `examples/classes/point_full.rpy` e mostre:

- defaults;
- `init` sem `return` explícito;
- `self.x` e `self.y`;
- `get_x` retornando valor;
- assert final.

## Demo 4: TAC simples

```bash
cargo run -- examples/tacl/soma.rpy --tac /tmp/soma.tac
cat /tmp/soma.tac
```

Mostre `@parameterN`, `param`, `call` e temporário de retorno.

## Demo 5: TAC de controle

```bash
cargo run -- examples/tacl/controle.rpy --tac /tmp/controle.tac
cat /tmp/controle.tac
```

Aponte:

- rótulo antes da condição do `while`;
- `continue` voltando ao início;
- `break` indo ao fim;
- curto-circuito de `or` e `and`.

## Demo 6: erro de escopo do TAC

```bash
cargo run -- examples/classes/point_full.rpy --tac /tmp/point.tac
```

Fale:

> O erro é intencional e documenta o subconjunto. O tradutor não finge suportar objetos.

## Demo 7: testes

```bash
cargo test --test type_checker_classes_tests
cargo test --test class_interpreter_methods_tests
cargo test --test tac_lowering_tests
cargo test --all-targets --all-features
```

Estado revisado: 742 execuções, 0 falhas.

---

## 8. Como navegar pelo código ao vivo

Não tente abrir arquivos enormes do início. Procure pelos símbolos nesta ordem. Os números de linha citados neste guia correspondem ao topo atual da pilha; depois de merge ou rebase, prefira buscar pelo nome do símbolo.

### Fase 2

```text
check_class_def_stmt
check_method_call
check_instantiation
check_func_def_stmt
statement_guarantees_return
```

### Fase 3

```text
ClassInstance
eval_function_call
eval_class_receiver
eval_field_access
eval_method_call
call_user_function
Statement::FieldAssignment
```

### TAC

```text
Operand
Instruction
lower_program
Lowerer::expr
Lowerer::short_circuit
Lowerer::stmt
Lowerer::call
Lowerer::function
ToDoc for Program
print_program
```

### Estratégia ao responder

1. Mostre primeiro a assinatura.
2. Explique a responsabilidade em uma frase.
3. Mostre apenas o braço do `match` relevante.
4. Abra o teste que prova o comportamento.
5. Se necessário, rode o exemplo.

Isso é melhor que rolar centenas de linhas tentando encontrar a lógica durante a banca.

---

## 9. Perguntas técnicas prováveis e respostas curtas

### O type checker executa o programa?

Não. Ele percorre a AST, resolve nomes e produz/verifica tipos. Defaults são **tipados**, não executados. A execução ocorre depois, com `Environment<Expression>`.

### Como vocês distinguem classe e função em `Point()`?

Pelo ambiente semântico. O parser gera `FuncCall`; checker e interpretador consultam primeiro o mapa de classes.

### Por que método não vira função global?

Métodos pertencem à declaração da classe e são encontrados pelo tipo do receptor. Registrá-los globalmente causaria colisões entre classes com métodos de mesmo nome e permitiria chamar `get_x()` sem objeto. Isso vale também dentro do próprio corpo do método, que é checado sob o nome qualificado `Classe.metodo`.

### Como `self` é ligado?

O receptor é avaliado, convertido em `ClassInstance` e inserido como primeiro valor da lista de argumentos. O corpo recebe esse valor no parâmetro formal `self`.

### Como aliases preservam mutações?

`ClassInstance` é clonado, mas o mapa está dentro de `Rc<RefCell<_>>`. O clone incrementa a contagem do `Rc`; não copia o mapa.

### O que impede panic em acesso inválido?

`eval_class_receiver` retorna erro para receptor que não é instância. Leitura e escrita usam `get`/`get_mut` e produzem mensagens explícitas para campo inexistente.

### Por que avaliar o lado direito antes do `borrow_mut`?

Para permitir que o lado direito leia ou chame métodos no mesmo objeto. Segurar o empréstimo mutável durante essa avaliação causaria conflito do `RefCell`.

### Por que funções `Unit` podem não ter `return`?

`Unit` representa ausência de valor útil. Ao terminar normalmente, o interpretador devolve `CVoid`. Funções de outro tipo precisam retornar em todos os caminhos, verificado estaticamente.

### Por que o TAC usa uma IR própria?

Para separar tradução de impressão, manter uma instrução por operação, testar controle de fluxo estruturalmente e permitir futuras otimizações sem analisar strings.

### O TAC é SSA?

Não. Temporários são frescos, mas variáveis-fonte podem receber várias atribuições. Não há funções phi nem renomeação completa de variáveis.

### O TAC é executável?

Não neste projeto. É uma representação intermediária didática, gerada e impressa para inspeção.

### Como o curto-circuito é preservado?

O salto sobre o segundo operando aparece antes das instruções que calculam esse operando. Logo, os efeitos do lado direito só ocorrem quando necessários.

### Por que `not` não precisa de rótulos?

A IR possui `Unary(t, UnaryOp::Not, x)`, impresso como `t = !x`, então `not e` pode ser uma única instrução. `and` e `or` precisam de rótulos por causa do curto-circuito.

### Como `break` e `continue` funcionam em laços aninhados?

Uma pilha guarda os destinos do laço corrente. `continue` usa o primeiro elemento do topo; `break`, o segundo. Ao sair do lowering do corpo, o par é removido.

### Por que overload é recusado no TAC?

A instrução `Call` e os rótulos usam somente o nome. Sem name mangling, duas assinaturas produziriam o mesmo rótulo e chamadas ambíguas.

### Por que nomes como `temp1` e `L1` são recusados?

Eles colidiriam textualmente com temporários e rótulos gerados. A recusa mantém a saída inequívoca sem adicionar uma etapa de renomeação.

### Por que o pretty printer não gera strings direto no lowering?

Porque isso mistura semântica e layout. A IR implementa `Display` por instrução e `ToDoc` no nível do programa; o lowering só decide quais instruções existem.

### Como vocês validaram o pretty printer?

Com round trips: parse, pretty print, parse novamente e comparação estrutural da AST. Os testes automatizados (`class_examples_round_trip` e os round trips em `tests/pretty_print_tests.rs`) cobrem os exemplos de classe e as construções principais; além disso, uma verificação manual registrada no PR #20 percorreu todos os `.rpy` parseáveis em `examples/` e nas fixtures beecrowd. O printer de TAC é coberto por goldens (`golden_examples_match_saved_tac`).

### O que ficou fora do escopo?

Construtores com argumentos, herança, visibilidade e TAC de objetos. No TAC também ficam fora listas, tuplas, `for`, ADTs, `Result`/`Maybe`, lambdas, asserts e testes.

---

## 10. Pegadinhas que você deve evitar na fala

Não diga:

- "o parâmetro `x` é `var`";
- "classe, variável e função nunca podem compartilhar nomes";
- "o TAC suporta toda a linguagem";
- "o TAC é SSA";
- "o parser sabe que `Point()` é instanciação";
- "clonar a instância clona todos os campos";
- "o pretty printer é só concatenação de strings";
- "classes têm construtores com argumentos";
- "o release #21 entregou a fase 3" (ele foi fechado; a entrega foi o #22).

Diga:

- parâmetros são imutáveis, campos têm mutabilidade própria;
- classe não pode colidir com variável/função, mas variável e função podem compartilhar nome;
- TAC cobre um subconjunto explícito;
- `Point()` é resolvido semanticamente;
- clones compartilham o mapa por `Rc`;
- o printer transforma IR estruturada em `Doc` e depois em texto;
- a fase 3 chegou à `main` pelo release #22, depois do merge de #14 a #20 na `develop`.

---

## 11. Checklist de preparação

### Na véspera

- [ ] Rodar as 7 demos deste guia.
- [ ] Ver os 18 slides da fase 2 sem consultar notas.
- [ ] Ver os 21 slides da fase 3 sem consultar notas.
- [ ] Explicar `Point()` do parser até o runtime.
- [ ] Explicar `a + b * c` do AST até TAC.
- [ ] Explicar curto-circuito desenhando os rótulos.
- [ ] Localizar todos os símbolos da seção 8 em menos de 30 segundos.
- [ ] Ler as descrições dos PRs #6 a #9 e #14 a #20.

### Antes da apresentação

```bash
cargo test --all-targets --all-features
cargo run -- examples/classes/point_full.rpy
cargo run -- examples/tacl/soma.rpy --tac /tmp/soma.tac
```

- [ ] Abrir `point_full.rpy` em uma aba.
- [ ] Abrir `src/type_checker/statement_type_checker.rs` em `check_class_def_stmt`.
- [ ] Abrir `src/interpreter/expression_eval.rs` em `eval_method_call`.
- [ ] Abrir `src/tacl/lower.rs` em `short_circuit`.
- [ ] Abrir `src/tacl/print.rs`.
- [ ] Deixar o terminal no diretório do projeto.

---

## 12. Roteiro oral de cinco minutos

Se o professor pedir um resumo rápido:

1. **30 s:** "A fase 1 já produzia AST de classes. Na fase 2 adicionamos a semântica estática; na fase 3, a semântica dinâmica. O bônus baixa o subconjunto clássico para TAC."
2. **60 s:** mostre `check_class_def_stmt` e diga como a classe entra no ambiente, como defaults e `self` são validados.
3. **60 s:** mostre `ClassInstance` e explique `Rc<RefCell<HashMap>>`, aliasing e identidade.
4. **60 s:** mostre `eval_method_call` e `call_user_function`, enfatizando `self`, ambiente novo e `Unit` implícito.
5. **60 s:** mostre `Instruction`, `expr` e `short_circuit`, com um exemplo de `and`.
6. **30 s:** mostre `print_program`, o comando `--tac` e os testes.

Fechamento sugerido:

> O projeto agora tem uma linha completa da sintaxe até a execução de classes, mais uma segunda saída para TAC. As limitações não são silenciosas: o type checker e o lowerer recusam explicitamente o que não está no contrato.
