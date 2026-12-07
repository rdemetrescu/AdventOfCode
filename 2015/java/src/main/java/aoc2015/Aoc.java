package aoc2015;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;

/** Utilitários compartilhados entre os dias. */
public final class Aoc {
    private Aoc() {}

    /** Lê 2015/inputs/dayXX.txt e devolve o conteúdo sem espaços/linha final. */
    public static String readInput(int day) {
        // O Maven sempre roda a partir de 2015/java, então ../inputs é estável.
        Path path = Path.of("..", "inputs", "day%02d.txt".formatted(day));
        try {
            return Files.readString(path).stripTrailing();
        } catch (IOException e) {
            throw new UncheckedIOException("não consegui ler " + path.toAbsolutePath().normalize(), e);
        }
    }
}
