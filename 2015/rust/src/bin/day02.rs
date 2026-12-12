//! Dia 2 — <https://adventofcode.com/2015/day/2>
//! Rode com:  cargo run -q --bin day02     |  testes: cargo test --bin day02

use aoc2015::read_input;

use gift::Gift;

mod gift {
    use std::str::FromStr;

    /// Presente com dimensões sempre ordenadas: a <= b <= c.
    /// Só pode ser criado via `parse()`, que garante a ordem.
    pub struct Gift {
        a: u32,
        b: u32,
        c: u32,
    }

    impl FromStr for Gift {
        type Err = String;

        fn from_str(s: &str) -> Result<Self, Self::Err> {
            let mut dims = s
                .split('x')
                .map(|n| n.parse::<u32>().map_err(|e| format!("{n:?}: {e}")))
                .collect::<Result<Vec<_>, _>>()?;
            dims.sort_unstable();
            let [a, b, c] = dims[..] else {
                return Err(format!("esperava 3 dimensões em {s:?}"));
            };
            Ok(Gift { a, b, c })
        }
    }

    impl Gift {
        /// Papel: área da superfície + a área da menor face.
        pub fn paper(&self) -> u32 {
            let Self { a, b, c } = *self;
            // a <= b <= c, então a menor face é sempre a*b
            2 * (a * b + b * c + c * a) + a * b
        }

        /// Fita: menor perímetro de uma face + o volume (para o laço).
        pub fn ribbon(&self) -> u32 {
            let Self { a, b, c } = *self;
            // o menor perímetro usa os dois menores lados
            2 * (a + b) + a * b * c
        }
    }
}

/// Converte cada linha do input em um Gift.
fn parse(input: &str) -> impl Iterator<Item = Gift> + '_ {
    input
        .lines()
        .map(|line| line.parse().unwrap_or_else(|e| panic!("{e}")))
}

/// Total de papel: área da superfície de cada caixa + a área da menor face.
fn part1(input: &str) -> u32 {
    parse(input).map(|g| g.paper()).sum()
}

/// Total de fita: menor perímetro de uma face + o volume (para o laço).
fn part2(input: &str) -> u32 {
    parse(input).map(|g| g.ribbon()).sum()
}

fn main() {
    let input = read_input(2);
    println!("Parte 1: {}", part1(&input));
    println!("Parte 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        assert_eq!(part1("2x3x4"), 58);
        assert_eq!(part1("1x1x10"), 43);
        assert_eq!(part1("2x3x4\n1x1x10"), 101);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2("2x3x4"), 34);
        assert_eq!(part2("1x1x10"), 14);
        assert_eq!(part2("2x3x4\n1x1x10"), 48);
    }
}
