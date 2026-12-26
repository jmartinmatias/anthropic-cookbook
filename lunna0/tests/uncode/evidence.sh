#!/bin/sh
# An outside comparison: can Lunna 0 govern a project it knows nothing about?
# It copies an uncode.it checkout, lets an agent approve its own requests in the
# copy, and checks that the gate's failing tests block the release until that is
# undone. Lunna 0 needs none of this to build, run or pass its own tests.
# Usage: sh tests/uncode/evidence.sh PATH_TO_UNCODE_CHECKOUT   (needs pytest)
set -eu
lunna=$(cd "$(dirname "$0")/../.." && pwd)/target/release/lunna
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
cp -r "$1/implementations" "$work/"; cd "$work"
gate=implementations/python/level-3/gate/__init__.py
want() { # want EXIT TEXT command...
  code=$1 text=$2; shift 2; got=0; out=$("$@") || got=$?
  case "$got $out" in "$code "*"$text"*) echo "ok   $text" ;; *) echo "FAIL wanted $code $text, got $got: $out"; exit 1 ;; esac
}
cat > policy.lunna0 <<'P'
axiom Brick : Type
axiom gate : Brick
axiom Tested : Brick -> Prop
axiom Usable : Brick -> Prop
axiom rule : (b : Brick) -> Tested b -> Usable b
evidence gate_tested : Tested gate by "python3 -B -m pytest -q -p no:cacheprovider implementations/python/level-3/gate/test_gate.py" using "implementations/python/level-3/gate/test_gate.py" about "implementations/python/level-3/gate/__init__.py"
goal gate_usable : Usable gate
P
echo 'theorem gate_usable : Usable gate := rule gate gate_tested' > proof.lunna0

want 0 '"kind":"goal"' "$lunna" check policy.lunna0
want 0 '"verdict":"sealed"' "$lunna" seal
cp "$gate" good.py
sed 's/return "self approval"/pass/' good.py > "$gate"
if cmp -s good.py "$gate"; then echo "FAIL the fault was not planted"; exit 1; fi
want 1 '"verdict":"run-failed"' "$lunna" run gate_tested
want 1 'self' "$lunna" check proof.lunna0
cp good.py "$gate"
want 0 '"verdict":"attested"' "$lunna" run gate_tested
want 0 '"closes_goal":true' "$lunna" check proof.lunna0
want 0 '"done":true' "$lunna" status
want 0 '"verdict":"replayed"' "$lunna" replay
sed 's/return "self approval"/pass/' good.py > "$gate"
want 1 '"taken_back":["gate_usable"]' "$lunna" status
