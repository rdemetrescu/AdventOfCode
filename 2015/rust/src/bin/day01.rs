//! Dia 1 — https://adventofcode.com/2015/day/1
//! Rode com:  cargo run -q --bin day01     |  testes: cargo test --bin day01

use aoc2015::read_input;

/// '(' sobe um andar, ')' desce. Em que andar o Papai Noel termina?
fn part1(input: &str) -> i64 {
    // Iteradores são o jeito idiomático: map + sum, sem loop manual.
    input
        .chars()
        .map(|c| match c {
            '(' => 1,
            ')' => -1,
            _ => 0,
        })
        .sum()
}

/// Posição (1-based) do primeiro caractere que leva ao andar -1.
fn part2(input: &str) -> usize {
    let mut floor = 0i64;
    for (i, c) in input.chars().enumerate() {
        floor += match c {
            '(' => 1,
            ')' => -1,
            _ => 0,
        };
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
        assert_eq!(part2(")"), 1);
        assert_eq!(part2("()())"), 5);
    }
}
