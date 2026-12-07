package aoc2015;

import static org.junit.jupiter.api.Assertions.assertEquals;

import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.CsvSource;

// @ParameterizedTest é o equivalente ao @pytest.mark.parametrize.
class Day01Test {

    @ParameterizedTest
    @CsvSource({
            "'(())', 0",
            "'(((', 3",
            "'))(((((', 3",
            "')())())', -3"
    })
    void part1(String data, long expected) {
        assertEquals(expected, Day01.part1(data));
    }

    @ParameterizedTest
    @CsvSource({
            "')', 1",
            "'()())', 5"
    })
    void part2(String data, long expected) {
        assertEquals(expected, Day01.part2(data));
    }
}
