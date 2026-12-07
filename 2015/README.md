# Advent of Code 2015 — Python, Rust, Go & Java

## Fluxo de um dia
1. Leia o enunciado: https://adventofcode.com/2015/day/N
2. Baixe o input: `./scripts/fetch.sh N` (precisa de `AOC_SESSION`) ou cole em `inputs/dayNN.txt`
3. Cole os exemplos do enunciado nos testes e faça-os passar
4. Rode com o input real

|                               | Python (`cd python`)     | Rust (`cd rust`)            | Go (`cd go`)      | Java (`cd java`)                       |
| ----------------------------- | ------------------------ | --------------------------- | ----------------- | -------------------------------------- |
| Rodar                         | `uv run day01.py`        | `cargo run -q --bin day01`  | `go run ./day01`  | `./mvnw -q compile exec:java -Dday=01` |
| Testar                        | `uv run pytest day01.py` | `cargo test --bin day01`    | `go test ./day01` | `./mvnw -q test -Dtest=Day01Test`      |
| Testar tudo                   | `uv run pytest`          | `cargo test`                | `go test ./...`   | `./mvnw -q test`                       |
| Rápido (dias pesados, ex.: 4) | —                        | `cargo run -qr --bin day04` | —                 | —                                      |
