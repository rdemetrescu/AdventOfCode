package aoc2015;

/**
 * Dia 1 — https://adventofcode.com/2015/day/1
 * Rode com:  ./mvnw -q compile exec:java -Dday=01  |  testes: ./mvnw -q test -Dtest=Day01Test
 */
public class Day01 {

    /** '(' sobe um andar, ')' desce. Em que andar o Papai Noel termina? */
    static long part1(String data) {
        // chars() devolve um IntStream; switch como expressão (Java 14+).
        return data.chars()
                .map(c -> switch (c) {
                    case '(' -> 1;
                    case ')' -> -1;
                    default -> 0;
                })
                .sum();
    }

    /** Posição (1-based) do primeiro caractere que leva ao andar -1. */
    static long part2(String data) {
        int floor = 0;
        for (int i = 0; i < data.length(); i++) {
            floor += switch (data.charAt(i)) {
                case '(' -> 1;
                case ')' -> -1;
                default -> 0;
            };
            if (floor == -1) {
                return i + 1;
            }
        }
        throw new IllegalStateException("nunca chegou ao porão");
    }

    public static void main(String[] args) {
        var data = Aoc.readInput(1);
        IO.println("Parte 1: " + part1(data)); // java.lang.IO é novo no Java 25
        IO.println("Parte 2: " + part2(data));
    }
}
