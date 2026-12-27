#!/bin/sh
# Lets Lunna judge the ten proofs that the agents wrote. Usage: sh check.sh [LUNNA]
cd "$(dirname "$0")" || exit 1
lunna=${1:-../../target/release/lunna}; work=$(mktemp -d); trap 'rm -rf "$work"' EXIT; bad=0
for proof in *.proof.lunna0; do
  name=${proof%.proof.lunna0}; ledger=$work/$name
  if "$lunna" --ledger "$ledger" check base.lunna0 > /dev/null && "$lunna" --ledger "$ledger" check "$name.lunna0" > /dev/null &&
    "$lunna" --ledger "$ledger" seal > /dev/null && "$lunna" --ledger "$ledger" check "$proof" > /dev/null && "$lunna" --ledger "$ledger" status > /dev/null
  then echo "$name: proved"; else echo "$name: NOT PROVED"; bad=1; fi
done
exit $bad
