#!/bin/sh
# Compares Lunna 0 with Lean's own kernel on random declarations.
#   sh referee/run.sh PATH_TO_LEAN [SEEDS] [DECLARATIONS_PER_SEED]
# Then lets it judge proofs that were built on facts of its own library.
# Exits with 0 if Lean accepts all that Lunna accepts, with the same recursors.
set -eu
lean=${1:?usage: sh referee/run.sh PATH_TO_LEAN [SEEDS] [DECLARATIONS_PER_SEED]}
cd "$(dirname "$0")/.."
cargo build --release --quiet --bins --example fuzz
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cases=$work/cases
seed=1
while [ "$seed" -le "${2:-5}" ]; do
    ./target/release/examples/fuzz "$seed" "${3:-3000}" > "$cases"
    "$lean" --run referee/Referee.lean "$cases"
    seed=$((seed + 1))
done
library=$("$lean" --print-libdir)
./target/release/lunna check examples/library.lunna0 --library "$library" --ledger "$work/ledger" > "$work/verdicts" ||
    { grep -v '"verdict":"admitted"' "$work/verdicts"; exit 1; }
./target/release/lunna export --library "$library" --ledger "$work/ledger" > "$cases"
"$lean" --run referee/Referee.lean "$cases"
echo "no alarm"
