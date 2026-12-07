// Dia 1 — https://adventofcode.com/2015/day/1
// Rode com:  go run ./day01     |  testes: go test ./day01
package main

import (
	"fmt"

	"aoc2015/internal/aoc"
)

// '(' sobe um andar, ')' desce. Em que andar o Papai Noel termina?
func part1(input string) int {
	floor := 0
	// range sobre string itera por runas (caracteres Unicode).
	for _, c := range input {
		switch c {
		case '(':
			floor++
		case ')':
			floor--
		}
	}
	return floor
}

// Posição (1-based) do primeiro caractere que leva ao andar -1.
func part2(input string) int {
	floor := 0
	for i, c := range input {
		switch c {
		case '(':
			floor++
		case ')':
			floor--
		}
		if floor == -1 {
			return i + 1
		}
	}
	panic("nunca chegou ao porão")
}

func main() {
	input := aoc.ReadInput(1)
	fmt.Println("Parte 1:", part1(input))
	fmt.Println("Parte 2:", part2(input))
}
