#!/usr/bin/env bash
# Baixa o input de um dia. Precisa do cookie de sessão do site:
#   export AOC_SESSION=...   (DevTools > Application > Cookies > session)
# Uso: ./scripts/fetch.sh 3
set -euo pipefail
day=${1:?uso: $0 <dia>}
: "${AOC_SESSION:?defina AOC_SESSION com o cookie 'session' do adventofcode.com}"
dir="$(cd "$(dirname "$0")/.." && pwd)/inputs"
out="$dir/$(printf 'day%02d.txt' "$day")"
if [[ -s "$out" ]]; then echo "já existe: $out"; exit 0; fi
curl -fsS -A "aoc-learning-script" -b "session=$AOC_SESSION" \
  "https://adventofcode.com/2015/day/$day/input" -o "$out"
echo "salvo em $out"
