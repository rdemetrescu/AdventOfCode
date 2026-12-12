//! Dia 1 — <https://adventofcode.com/2015/day/1>
//! Rode com:  cargo run -q --bin day01     |  testes: cargo test --bin day01

use aoc2015::read_input;

/// Quanto cada caractere move o Papai Noel: '(' sobe, ')' desce, o resto é ignorado.
fn step(c: char) -> i64 {
    match c {
        '(' => 1,
        ')' => -1,
        _ => 0,
    }
}

/// '(' sobe um andar, ')' desce. Em que andar o Papai Noel termina?
fn part1(input: &str) -> i64 {
    // `step` tem a mesma assinatura que o closure, então pode ser passada direto.
    input.chars().map(step).sum()
}

/// Posição (1-based) do primeiro caractere que leva ao andar -1.
fn part2(input: &str) -> usize {
    let index = input
        .chars()
        // scan: um map com estado; gera o andar após cada passo
        .scan(0, |floor, c| {
            *floor += step(c);
            Some(*floor)
        })
        // position: índice do primeiro andar -1 (para assim que encontra)
        .position(|floor| floor == -1)
        .expect("nunca chegou ao porão");

    index + 1
}

/// Versão de `part2` com loop explícito, guardada como referência.
#[allow(dead_code)] // só os testes chamam
fn part2_loop(input: &str) -> usize {
    let mut floor = 0;
    for (i, c) in input.chars().enumerate() {
        floor += step(c);
        if floor == -1 {
            return i + 1;
        }
    }
    panic!("nunca chegou ao porão");
}

fn main() {
    let input = read_input(1);
    println!("Parte 1: {}", part1(&input));
    println!("Parte 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_part1() {
        assert_eq!(part1("(())"), 0);
        assert_eq!(part1("((("), 3);
        assert_eq!(part1("))((((("), 3);
        assert_eq!(part1(")())())"), -3);
    }

    #[test]
    fn examples_part2() {
        // as duas versões têm a mesma assinatura e devem dar o mesmo resultado
        for f in [part2, part2_loop] {
            assert_eq!(f(")"), 1);
            assert_eq!(f("()())"), 5);
        }
    }
}
