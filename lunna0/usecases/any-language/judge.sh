#!/bin/sh
# judge.sh LANGUAGE: runs the program in the folder with this name on every case, and compares.
# A program gets lines of "paid percent", and answers each with the refund, all in whole cents.
set -eu
out=$(mktemp -d); trap 'rm -rf "$out"' EXIT
export GOCACHE="$out/go" GOTOOLCHAIN=local GOFLAGS=-mod=mod
case $1 in
  python) set -- python3 -B -I python/refund.py ;;
  javascript) set -- node javascript/refund.js ;;
  typescript) set -- node --experimental-strip-types --no-warnings typescript/refund.ts ;;
  # Go counts how it is used, in the home folder. This gives it another one, that goes away again.
  go) set -- env HOME="$out" XDG_CONFIG_HOME="$out" go run go/refund.go ;;
  rust) rustc --edition 2021 -O -o "$out/refund" rust/refund.rs; set -- "$out/refund" ;;
  c) cc -O1 -fwrapv -o "$out/refund" c/refund.c; set -- "$out/refund" ;;
  java) javac -d "$out" java/Refund.java 2> "$out/said" || { cat "$out/said" >&2; exit 1; }
        set -- java -cp "$out" Refund ;;
  ruby) set -- ruby ruby/refund.rb ;;
  *) echo "no such language: $1" >&2; exit 2 ;;
esac
cut -d ' ' -f 1,2 cases.txt | "$@" > "$out/answers"
cut -d ' ' -f 3 cases.txt | paste -d ' ' cases.txt "$out/answers" - | awk '
  $3 != $4 { print "paid " $1 ", percent " $2 ": wanted " $3 ", got " $4; bad = 1 }
  END { exit bad }'
[ "$(wc -l < "$out/answers")" -eq "$(wc -l < cases.txt)" ]
