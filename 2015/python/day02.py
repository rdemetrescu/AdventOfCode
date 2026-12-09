"""Dia 2 — https://adventofcode.com/2015/day/2

Rode com:  uv run day02.py     |  testes: uv run pytest day02.py
"""

from collections.abc import Iterator

import pytest

from aoc import read_input


def parse(data: str) -> Iterator[list[int]]:
    """Gera as dimensões de cada caixa, ordenadas (menor primeiro)."""
    for line in data.splitlines():
        yield sorted(map(int, line.split("x")))


def part1(data: str) -> int:
    """Total de papel: área da superfície de cada caixa + a área da menor face."""
    # a <= b <= c, então a menor face é sempre a*b
    return sum(2 * (a * b + b * c + c * a) + a * b for a, b, c in parse(data))


def part2(data: str) -> int:
    """Total de fita: menor perímetro de uma face + o volume (para o laço)."""
    # o menor perímetro usa os dois menores lados
    return sum(2 * (a + b) + a * b * c for a, b, c in parse(data))


@pytest.mark.parametrize(
    "data, expected",
    [("2x3x4", 58), ("1x1x10", 43), ("2x3x4\n1x1x10", 101)],
)
def test_part1(data, expected):
    assert part1(data) == expected


@pytest.mark.parametrize(
    "data, expected",
    [("2x3x4", 34), ("1x1x10", 14), ("2x3x4\n1x1x10", 48)],
)
def test_part2(data, expected):
    assert part2(data) == expected


if __name__ == "__main__":
    data = read_input(2)
    print("Parte 1:", part1(data))
    print("Parte 2:", part2(data))
