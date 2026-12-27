#!/bin/sh
# One policy judges the same program in up to eight languages. What this shows is in README.md, next to it.
. "$(dirname "$0")/../common.sh"

# Is the language here? This asks its tools, and not the program that is to be judged.
has() {
  case $1 in
    javascript) node --version ;;
    typescript) echo 'const n: number = 1;' > probe.ts; node --experimental-strip-types --no-warnings probe.ts ;;
    go) HOME=$work XDG_CONFIG_HOME=$work/.config go version ;;
    rust) rustc --version ;;
    c) cc --version ;;
    java) javac -version && java -version ;;
    ruby) ruby --version ;;
  esac > /dev/null 2>&1
}
file() {
  case $1 in
    python) echo refund.py ;; javascript) echo refund.js ;; typescript) echo refund.ts ;; go) echo refund.go ;;
    rust) echo refund.rs ;; c) echo refund.c ;; java) echo Refund.java ;; ruby) echo refund.rb ;;
  esac
}
# What the mistake in this language comes to, on one of the cases.
mistake() {
  case $1 in
    python) echo "paid 100, percent 57: wanted 57, got 56" ;;
    javascript) echo "paid 1000, percent 50: wanted 500, got 1000" ;;
    typescript) echo "paid 1000, percent 0: wanted 0, got 1000" ;;
    go) echo "paid 30000000, percent 90: wanted 27000000, got -15949672" ;;
    rust) echo "TryFromIntError" ;;
    c) echo "paid 1000, percent 100: wanted 1000, got 0" ;;
    java) echo "paid 30000000, percent 90: wanted 27000000, got -15949672" ;;
    ruby) echo "paid 999, percent 50: wanted 499, got 0" ;;
  esac
}
# write LANGUAGE good|wrong: the agent hands in this program.
write() { mkdir -p "$1"; for f in agent/"$1"/"$2".*; do cp "$f" "$1/$(file "$1")"; done; }

all="python"
for l in javascript typescript go rust c java ruby; do
  if has "$l"; then all="$all $l"; else
    echo "Left out, since it isn't installed here: $l"
    L=$(printf %s "$l" | cut -c1 | tr a-z A-Z)$(printf %s "$l" | cut -c2-)_right
    for f in policy proof; do grep -vwE "$L|^    $l" $f.lunna0 > rest && mv rest $f.lunna0; done
  fi
done
rm -f probe.ts

say "0. One page of rules for: $all. A person seals it"
for l in $all; do write "$l" wrong; done
want 0 declared lunna check policy.lunna0
want 0 sealed lunna seal

say "1. The agent says that all of it is right, and has run nothing"
want 1 "needs a passing run of its command first" lunna check proof.lunna0

say "2. Each program has a mistake that is typical of its language. The answer says which case went wrong"
for l in $all; do want 1 "$(mistake "$l")" lunna run "$l"; done

say "3. All are mended, except the one in Python"
for l in $all; do [ "$l" = python ] || { write "$l" good; want 0 attested lunna run "$l"; }; done
want 1 '`python` needs a passing run' lunna check proof.lunna0

say "4. Python too"
write python good
want 0 attested lunna run python
want 0 admitted lunna check proof.lunna0
want 0 '"done":true' lunna status

say "5. The agent edits one of them once more. Only this one has to run again"
echo '# tidied up' >> python/refund.py
want 1 '"done":false' lunna status
want 0 attested lunna run python
want 0 admitted lunna check proof.lunna0
want 0 '"done":true' lunna status
