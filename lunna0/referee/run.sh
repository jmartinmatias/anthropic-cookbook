#!/bin/sh
# Compares Lunna 0 with Lean's own kernel on random declarations.
#   sh referee/run.sh PATH_TO_LEAN [SEEDS] [DECLARATIONS_PER_SEED]
# Exits with 0 if Lean accepts all that Lunna accepts, with the same recursors.
set -eu
lean=${1:?usage: sh referee/run.sh PATH_TO_LEAN [SEEDS] [DECLARATIONS_PER_SEED]}
cd "$(dirname "$0")/.."
cargo build --release --quiet --example fuzz
cases=$(mktemp)
trap 'rm -f "$cases"' EXIT
seed=1
while [ "$seed" -le "${2:-5}" ]; do
    ./target/release/examples/fuzz "$seed" "${3:-3000}" > "$cases"
    "$lean" --run referee/Referee.lean "$cases"
    seed=$((seed + 1))
done
echo "no alarm"
