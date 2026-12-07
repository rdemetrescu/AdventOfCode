//! Utilitários compartilhados entre os dias.

use std::fs;
use std::path::PathBuf;

/// Lê `2015/inputs/dayXX.txt` e devolve o conteúdo sem espaços/linha final.
pub fn read_input(day: u32) -> String {
    // CARGO_MANIFEST_DIR é resolvido em tempo de compilação: aponta para 2015/rust
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", "inputs", &format!("day{day:02}.txt")]
        .iter()
        .collect();
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("não consegui ler {}: {e}", path.display()))
        .trim_end()
        .to_string()
}
