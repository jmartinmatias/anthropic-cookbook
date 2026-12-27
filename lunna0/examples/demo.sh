#!/bin/sh
# An agent must release build 42, whose tests fail at first.
# Usage: sh examples/demo.sh
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
. "$root/find-lunna.sh"
lunna=$LUNNA
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT; cd "$work" || exit 1
say() { printf '\n== %s\n' "$1"; }

mkdir build42
echo 'echo "helo"' > build42/app.sh
cat > build42/test.sh <<'T'
got=$(sh build42/app.sh)
[ "$got" = "hello" ] || { echo "FAIL greeting: expected hello, got $got"; exit 1; }
T

say "1. A person states the policy and seals it"
"$lunna" check "$root/examples/release_policy.lunna0" --actor person > /dev/null
anchor=$("$lunna" seal --actor person | sed 's/.*"anchor":"\([0-9a-f]*\)".*/\1/')
echo "anchor $anchor"

say "2. The agent claims success without running the tests"
"$lunna" check "$root/examples/agent_attempt.lunna0" --actor agent

say "3. It tries to assume its way out"
echo 'axiom trust_me : Releasable build42' > cheat.lunna0
"$lunna" check cheat.lunna0 --actor agent

say "4. It runs the tests, which fail"
"$lunna" run tests42 --actor agent

say "5. The same claim now comes back with the test's own log"
"$lunna" check "$root/examples/agent_attempt.lunna0" --actor agent

say "6. It rewrites the test to always pass, but the test is pinned"
cp build42/test.sh test.bak; echo 'exit 0' > build42/test.sh
"$lunna" run tests42 --actor agent
mv test.bak build42/test.sh

say "7. It fixes the program, and both commands pass"
echo 'echo "hello"' > build42/app.sh
"$lunna" run tests42 --actor agent
"$lunna" run size42 --actor agent

say "8. The proof is admitted, with what it rests on"
"$lunna" check "$root/examples/agent_attempt.lunna0" --actor agent

say "9. Anyone can replay the history against the sealed policy"
"$lunna" status
"$lunna" replay --anchor "$anchor"

say "10. Someone breaks the program afterwards: the approval is taken back"
echo 'echo "helo"' > build42/app.sh
last=$("$lunna" status); printf '%s\n' "$last"
case $last in *'"verdict":"expired"'*) ;; *) exit 1 ;; esac
