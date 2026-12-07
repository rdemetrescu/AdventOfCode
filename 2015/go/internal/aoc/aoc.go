// Package aoc contém utilitários compartilhados entre os dias.
package aoc

import (
	"fmt"
	"os"
	"path/filepath"
	"runtime"
	"strings"
)

// ReadInput lê 2015/inputs/dayXX.txt e devolve o conteúdo sem espaços/linha final.
func ReadInput(day int) string {
	// runtime.Caller dá o caminho deste arquivo-fonte; subimos até 2015/.
	_, here, _, _ := runtime.Caller(0)
	path := filepath.Join(filepath.Dir(here), "..", "..", "..", "inputs", fmt.Sprintf("day%02d.txt", day))
	data, err := os.ReadFile(path)
	if err != nil {
		panic(fmt.Sprintf("não consegui ler %s: %v", path, err))
	}
	return strings.TrimRight(string(data), " \t\r\n")
}
