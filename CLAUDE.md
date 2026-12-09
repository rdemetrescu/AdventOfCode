# Advent of Code — aprendizado de linguagens

## Objetivo
Projeto de **estudo**: aprender Rust, Go e Java (e praticar Python) resolvendo o Advent of Code.
Ano atual: **2015**. Outros anos podem entrar depois, como pastas irmãs (`2016/`, …) com a mesma estrutura.

Fluxo do usuário: resolve cada dia **primeiro em Python** (entender o problema) e depois traduz para Rust, Go e Java (aprender a linguagem).

## Papel do Claude
- **Não resolver os puzzles** nem dar spoilers de dias que o usuário ainda não fez, a não ser que ele peça explicitamente.
- Ajudar com: dúvidas de linguagem, revisão de código, explicar por que algo é (ou não) idiomático, comparar as 4 linguagens.
- Nas revisões, sugerir recursos idiomáticos de cada linguagem (ex.: `FromStr`/`Result` em Rust, tipos com métodos em Go, `record`/`sealed`/`switch` de padrões em Java, `dataclass`/`match` em Python), explicando o porquê.
- Responder em **português**.

## Regras importantes
- **Nunca criar, sobrescrever ou apagar arquivos em `<ano>/inputs/`.** São os inputs pessoais do usuário, ignorados pelo git (sem recuperação). Para validar, usar os testes com os exemplos do enunciado, ou testar numa cópia na área de rascunho.
- Inputs nunca vão para o git: o autor do AoC pede para não redistribuí-los.
- Não fazer commits sem o usuário pedir.

## Estrutura (por ano)
```
2015/
├── README.md          # fluxo e tabela de comandos
├── inputs/dayNN.txt   # inputs pessoais (gitignored)
├── scripts/fetch.sh   # baixa input: AOC_SESSION=... ./scripts/fetch.sh N
├── python/            # uv + pytest       → dayNN.py, aoc.py (read_input)
├── rust/              # cargo             → src/bin/dayNN.rs, src/lib.rs (read_input)
├── go/                # go modules        → dayNN/main.go + main_test.go, internal/aoc (ReadInput)
└── java/              # Maven Wrapper, Java 25, JUnit 6 → src/main/java/aoc2015/DayNN.java, Aoc.java (readInput); testes em src/test/java/aoc2015/DayNNTest.java
```
Cada pasta de linguagem tem seu próprio `.gitignore` com os artefatos dela; o `.gitignore` da raiz do repositório ignora só os inputs.

## Padrões dos arquivos de cada dia
- Cada dia tem `part1(data)` e `part2(data)` recebendo o input inteiro como string (sem espaço/linha final) e um `main` que lê o input e imprime `Parte 1: …` / `Parte 2: …`.
- `part1`/`part2` têm um comentário de documentação curto dizendo **o que** calculam, nas palavras do usuário/Claude (sem copiar o enunciado): docstring em Python, `///` em Rust, `//` antes da função em Go, `/** */` em Java. Comentários internos explicam o **como**, quando não for óbvio.
- Retorno padrão numérico (`int`/`i64`/`int`/`long`); trocar por string quando a resposta for texto.
- Testes ficam junto (Python/Rust/Go) ou espelhados (Java), sempre **parametrizados** com os exemplos do enunciado:
  - Python: `@pytest.mark.parametrize` (sem `unittest`)
  - Rust: `#[test]` no `mod tests`
  - Go: table-driven tests
  - Java: `@ParameterizedTest` + `@CsvSource`
- Esqueletos ainda não resolvidos têm os testes desativados (`@pytest.mark.skip`, `#[ignore]`, `t.Skip`, `@Disabled`).
- Dia 01 **de 2015** está resolvido nas 4 linguagens como referência, com a mesma semântica (caracteres desconhecidos são ignorados). Foi uma exceção única.

## Novos anos (2016 em diante)
- Gerar o esqueleto copiando a estrutura e os padrões de 2015, mas com **todos os dias sem solução, incluindo o dia 01** (nada pré-resolvido).
- O dia 01 de 2015 continua sendo a referência de estrutura para todos os anos.
- Comentários e mensagens em português.

## Comandos (rodar de dentro da pasta da linguagem)
|             | Python                   | Rust                       | Go                | Java                                   |
| ----------- | ------------------------ | -------------------------- | ----------------- | -------------------------------------- |
| Rodar       | `uv run day01.py`        | `cargo run -q --bin day01` | `go run ./day01`  | `./mvnw -q compile exec:java -Dday=01` |
| Testar      | `uv run pytest day01.py` | `cargo test --bin day01`   | `go test ./day01` | `./mvnw -q test -Dtest=Day01Test`      |
| Testar tudo | `uv run pytest`          | `cargo test`               | `go test ./...`   | `./mvnw -q test`                       |

Comandos de "rodar" devem ser silenciosos (só imprimir o resultado). Dias pesados em Rust: `cargo run -qr --bin dayNN`.

## Ambiente
Python 3.14 (via uv), Rust (edition 2024), Go 1.27, OpenJDK 25. Maven não está instalado: usar sempre `./mvnw`.
