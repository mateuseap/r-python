# Guia: geração de TAC e pretty printer de TAC

Bônus da fase 3. O compilador traduz um programa RPython para código de três endereços
(TAC), imprime o resultado formatado e o salva em arquivo.

Documentos relacionados:

- `docs/sdd/part-3-interpreter-tacl/architecture.md`: contrato do TAC e decisão do subconjunto suportado.
- Referências: capítulo de IR do livro *Compilers: Principles, Techniques and Tools* e o resumo "Geração de TAC: a essência" da disciplina.

---

## 1. Como usar

```bash
cargo run -- examples/tacl/soma.rpy --tac soma.tac
```

O comando:

1. faz o parsing do arquivo;
2. roda o type checker (programas mal tipados nunca chegam ao TAC);
3. traduz a AST para a IR de TAC (`src/tacl/lower.rs`);
4. formata a IR com o pretty printer (`src/tacl/print.rs`);
5. imprime o TAC no terminal e o salva em `soma.tac`.

Sem `--tac`, o programa é executado normalmente pelo interpretador. Uso inválido
(por exemplo `--tac` sem arquivo de saída) termina com código 2.

## 2. Formato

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

- Cada bloco começa com `nome:`. Funções do usuário vêm primeiro, na ordem de definição;
  o código de nível superior forma o bloco `main`.
- Rótulos (`L1:`) ficam na coluna 0; instruções são indentadas com 4 espaços.
- Blocos são separados por uma linha em branco.
- Cada instrução tem no máximo um operador.
- Temporários (`tempN`) e rótulos (`LN`) são numerados por um único alocador, na ordem
  de leitura, então a saída é determinística.

## 3. Arquitetura

| Arquivo | Papel |
|---|---|
| `src/tacl/ir.rs` | IR estruturada: `Operand`, `Instruction`, `FunctionCode`, `Program`, e `Display` de cada instrução |
| `src/tacl/lower.rs` | `lower_program`: AST para IR. Expressões devolvem `(Operand, Vec<Instruction>)`; comandos devolvem `Vec<Instruction>` |
| `src/tacl/print.rs` | `ToDoc for Program` e `print_program`, usando os combinadores `text`, `nest` e `hardline` do pretty printer do projeto |

A tradução não gera strings diretamente: a IR estruturada permite testar a tradução e
a formatação separadamente. O printer não usa `group`, então o layout não depende da
largura da página.

## 4. Receitas de tradução

| Construção | TAC gerado |
|---|---|
| `x = a + b * c` | `temp1 = b * c`, `temp2 = a + temp1`, `x = temp2` |
| `not e` | `temp = !t` (sem saltos) |
| `e1 and e2` | `ifFalse t1 goto LF` antes de avaliar `e2`; os dois testes saltam para o mesmo `LF` |
| `e1 or e2` | espelho do `and`: `if t1 goto LT` |
| `if`/`elif`/`else` | cada ramo testa sua condição com `ifFalse` e salta para o próximo; ramo executado salta para o fim |
| `while` | rótulo antes da condição (recalculada a cada volta), `ifFalse` para o fim, `goto` de volta |
| `break` / `continue` | `goto` para o fim / início do laço mais interno |
| chamada | argumentos calculados da esquerda para a direita, um `param` cada, `temp = call f, n` |
| chamada como comando | `call f, n`, sem destino |
| definição de função | `nome:`, `x = @parameterN` por parâmetro, corpo; funções `Unit` terminam com `return` |

Veja `examples/tacl/controle.rpy` e `examples/tacl/controle.tac` para `while`, `elif`,
`continue`, `break`, `or`, `and` e `not` juntos.

## 5. Subconjunto suportado

Suportado: literais `Int`, `Real`, `Bool` e `String`, variáveis, `val`/`var`, atribuição,
operadores aritméticos e relacionais, `and`, `or`, `not`, `if`, `elif`, `else`, `while`,
`break`, `continue`, funções sem sobrecarga, chamadas (incluindo funções da biblioteca padrão) e `return`. Funções não-`Unit` precisam retornar um valor em todos os caminhos; overloads são recusados porque o formato TAC usa somente o nome como rótulo e destino de `call`.

Fora do contrato, com erro explícito `[TAC Error] unsupported construct: <Variante>`:
listas, tuplas, `for` (itera coleções), ADTs, `Result`/`Maybe`, lambdas, classes e
acesso a membros, funções sobrecarregadas, testes, asserts e meta statements. Classes ficam de fora porque layout
de objetos e despacho de métodos não fazem parte do TAC visto na disciplina.

## 6. Testes

- `tests/tac_lowering_tests.rs`: uma receita por teste, funções e chamadas, rótulos frescos
  em laços aninhados, construções não suportadas e arquivos golden.
- `examples/tacl/*.rpy` com a saída esperada em `examples/tacl/*.tac` (golden).
- `tests/cli_tests.rs`: `--tac` imprime e salva o arquivo, rejeita classes e uso inválido.

Para regenerar um golden após uma mudança intencional no formato:

```bash
cargo run -- examples/tacl/soma.rpy --tac examples/tacl/soma.tac
```
