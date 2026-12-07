"""Utilitários compartilhados entre os dias."""

from pathlib import Path

INPUTS = Path(__file__).resolve().parent.parent / "inputs"


def read_input(day: int) -> str:
    """Lê 2015/inputs/dayXX.txt e devolve o conteúdo sem espaços/linha final."""
    return (INPUTS / f"day{day:02}.txt").read_text().rstrip()
