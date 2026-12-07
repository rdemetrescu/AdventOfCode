"""Dia 1 — https://adventofcode.com/2015/day/1

Rode com:  uv run day01.py     |  testes: uv run pytest day01.py
"""

import pytest

from aoc import read_input


def part1(data: str) -> int:
    """'(' sobe um andar, ')' desce. Em que andar o Papai Noel termina?"""
    return data.count("(") - data.count(")")


def part2(data: str) -> int:
    """Posição (1-based) do primeiro caractere que leva ao andar -1."""
    floor = 0
    for i, c in enumerate(data, start=1):
        match c:  # match/case existe desde o Python 3.10
            case "(":
                floor += 1
            case ")":
                floor -= 1
        if floor == -1:
            return i
    raise ValueError("nunca chegou ao porão")


@pytest.mark.parametrize(
    "data, expected",
    [
        ("(())", 0),
        ("(((", 3),
        ("))(((((", 3),
        (")())())", -3),
    ],
)
def test_part1(data, expected):
    assert part1(data) == expected


@pytest.mark.parametrize(
    "data, expected",
    [
        (")", 1),
        ("()())", 5),
    ],
)
def test_part2(data, expected):
    assert part2(data) == expected


if __name__ == "__main__":
    data = read_input(1)
    print("Parte 1:", part1(data))
    print("Parte 2:", part2(data))
