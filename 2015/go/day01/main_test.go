package main

import "testing"

// Testes "table-driven" são o padrão idiomático em Go.
func TestPart1(t *testing.T) {
	cases := []struct {
		in   string
		want int
	}{
		{"(())", 0},
		{"(((", 3},
		{"))(((((", 3},
		{")())())", -3},
	}
	for _, c := range cases {
		if got := part1(c.in); got != c.want {
			t.Errorf("part1(%q) = %d, quero %d", c.in, got, c.want)
		}
	}
}

func TestPart2(t *testing.T) {
	cases := []struct {
		in   string
		want int
	}{
		{")", 1},
		{"()())", 5},
	}
	for _, c := range cases {
		if got := part2(c.in); got != c.want {
			t.Errorf("part2(%q) = %d, quero %d", c.in, got, c.want)
		}
	}
}
