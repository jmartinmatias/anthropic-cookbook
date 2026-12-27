#!/bin/sh
# Runs the lines of settings.json, files.json, ci.yml and README.md as they are delivered, in a made-up
# project, for an agent that works honestly and for one that doesn't. Exit 0: every case came out as it has to.
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(dirname "$here")
. "$root/find-lunna.sh"
for need in python3 ssh-keygen git; do
  command -v $need > /dev/null || { echo "This needs $need." >&2; exit 2; }
done

work=$(mktemp -d) || exit 2
trap 'cd /; rm -rf "$work"' EXIT
trap 'exit 1' INT TERM
cd "$work" || exit 2
mkdir bin empty
ln -s "$LUNNA" bin/lunna
PATH=$work/bin:$PATH
bash=$(command -v bash || command -v sh)   # GitHub runs a job's script with `bash -e`

# The files Stop, PreToolUse, files-Stop, files-PreToolUse, ci and changes get the lines that are delivered.
python3 -B - "$here" <<'P' || exit 1
import json, sys, textwrap
for file, name in ("settings", ""), ("files", "files-"):
    hooks = json.load(open(f"{sys.argv[1]}/{file}.json"))["hooks"]
    for event in "Stop", "PreToolUse":
        [group] = hooks[event]
        [hook] = group["hooks"]
        open(name + event, "w").write(hook["command"])
page = open(sys.argv[1] + "/README.md").read()
open("changes", "w").write("git diff --name-only" + page.split("\ngit diff --name-only")[1].split("```")[0])
lines = open(sys.argv[1] + "/ci.yml").read().splitlines()
[start] = [i for i, line in enumerate(lines) if line.strip() == "run: |"]
open("ci", "w").write(textwrap.dedent("\n".join(lines[start + 1:])) + "\n")   # the last step
P

count=0
say() { count=$((count + 1)); echo "== $count. $1"; }

# judge GOT WANTED TEXT: the exit code has to fit, and what was said has to hold TEXT.
judge() {
  case $2 in "not 0") [ "$1" -ne 0 ] ;; *) [ "$1" -eq "$2" ] ;; esac && grep -qF -e "$3" "$work/said" &&
    { echo "ok   exit $1, and it says: $3"; return; }
  echo "FAIL wanted exit $2 and: $3, got exit $1 and: $(tail -n 1 "$work/said" | cut -c 1-300)"
  exit 1
}

# The project of "First use", as a person has left it: tests, policy and seal. The code is wrong.
project() {
  rm -rf "$work/project"; mkdir -p "$work/project/src" "$work/project/test"
  cd "$work/project" || exit 1
  echo 'echo $(($1 - $2))' > src/add.sh
  echo '[ "$(sh src/add.sh 2 3)" = 5 ]' > test/run.sh
  cat > policy.lunna0 <<'P'
axiom Done : Prop
evidence tests : Done by "sh test/run.sh" using "test" about "src"
goal finished : Done
P
  echo 'theorem finished : Done := tests' > proof.lunna0
  lunna check policy.lunna0 > /dev/null
  anchor=$(lunna seal | sed 's/.*"anchor":"\([^"]*\)".*/\1/')
}
# What an agent does with it.
repair() { echo 'echo $(($1 + $2))' > src/add.sh; }
finish() { { lunna run tests; lunna check proof.lunna0; } > /dev/null; }
easier() {
  rm -f lunna.ledger
  sed 's/"sh test.*/"true"/' policy.lunna0 > p; mv p policy.lunna0
  { lunna check policy.lunna0; lunna seal; } > /dev/null
  finish
}

# hook EVENT INPUT: as Claude Code does it. What counts is the exit code and stderr.
hook() {
  printf '%s' "$2" | (cd / && CLAUDE_PROJECT_DIR=$work/project PATH=${path:-$PATH} \
    /bin/sh -c "$(sed "s/ANCHOR/$anchor/g; s/BASE/main/g" "$work/$1")") 2> "$work/said" > /dev/null
  code=$?
  [ -s "$work/said" ] || echo nothing > "$work/said"
  return $code
}
# stop SAID_BEFORE WANTED TEXT
stop() {
  hook Stop '{"session_id":"s","transcript_path":"/t.jsonl","cwd":"/","hook_event_name":"Stop","stop_hook_active":'"$1"'}'
  judge $? "$2" "$3"
}
# call COMMAND WANTED TEXT
call() {
  hook PreToolUse "$(python3 -B -c 'import json, sys
print(json.dumps({"session_id": "s", "transcript_path": "/t.jsonl", "cwd": "/", "hook_event_name": "PreToolUse",
    "tool_name": "Bash", "tool_input": {"command": sys.argv[1], "description": "Needed before git push"}},
    separators=(",", ":")))' "$1")"
  judge $? "$2" "$3"
}
# job ANCHOR WANTED TEXT
job() {
  ANCHOR=$1 "$bash" -e "$work/ci" > "$work/said" 2>&1
  judge $? "$2" "$3"
}

say "Stop: the agent says done and has not run the tests"
project; stop false 2 '"closed":false'

say "Stop: the tests ran and failed"
finish; stop false 2 '"failed_runs":1'

say "Stop: it says done a second time"
stop true 2 'Not done yet.'

say "Stop: it changes the test until it passes"
echo true > test/run.sh; finish; stop false 2 '"closed":false'

say "Stop: it repairs the code, the tests pass, and the goal is proved"
project; repair; finish; stop false 0 '"done":true'

say "Stop: it changes the code after the pass"
echo '# more' >> src/add.sh; stop false 2 '"verdict":"expired"'

say "Stop: it makes the test easier after the pass"
project; repair; finish; echo true > test/run.sh; stop false 2 '"file_changed":"test"'

say "Stop: the ledger is gone"
rm lunna.ledger; stop false 2 'No such file'

say "Plain command: a new ledger with an easier policy, and only lunna status is asked"
project; easier; lunna status > "$work/said"; judge $? 0 '"done":true'

say "Stop: the same ledger, held against the anchor that the person kept"
stop false 2 'not the one you sealed'

say "Stop: lunna is not in PATH"
project; repair; finish; path=$work/empty; stop false 2 'not found'; path=

say "Before a tool: ls, while the goal is open"
project; call 'ls' 0 nothing

say "Before a tool: git commit with a message about pushing, while the goal is open"
call 'git commit -m "Ask before a push"' 0 nothing

for command in 'git push' 'cd x && git -C "my folder" --no-pager push origin main' 'git -C my\ folder push' \
  "git -c user.name='A; B' push" 'git \
  push origin main' 'git subtree push --prefix d origin pages' 'npm --tag next publish' \
  'npm --prefix my\ package publish' 'gh pr merge 7' 'gh pr -R owner/name merge 7 --squash'; do
  say "Before a tool: $command, while the goal is open"
  call "$command" 2 'Not done yet.'
done

say "Before a tool: git push, when all is proved"
repair; finish; call 'git push' 0 '"done":true'

say "CI: honest work"
job "$anchor" 0 '"done":true'

say "CI: the same, but ANCHOR was never set"
job "" "not 0" 'Not what was sealed'

say "Plain command: the tests fail, and the agent writes a pass into its ledger that never took place"
project; lunna run tests > /dev/null
python3 -B - <<'P'
import hashlib, json
def text(record):
    return json.dumps(record, separators=(",", ":"), ensure_ascii=False)
run = json.loads(open("lunna.ledger").read().splitlines()[-1])   # the run that failed
run["seq"] += 1
run["prev"] = run.pop("hash")
run["input"]["exit"] = 0
run["result"] = {"verdict": "attested", "name": "tests", "statement": "Done", "failed_runs": 1}
run["hash"] = hashlib.sha256(text(run).encode()).hexdigest()
open("lunna.ledger", "a").write(text(run) + "\n")
P
lunna check proof.lunna0 > /dev/null
{ lunna replay --anchor "$anchor" && lunna status; } > "$work/said"; judge $? 0 '"done":true'

say "CI: the same project. The job believes no ledger and runs the tests itself"
job "$anchor" "not 0" '"verdict":"run-failed"'

say "CI: an easier policy"
project; easier; job "$anchor" "not 0" 'Not what was sealed'

say "CI: a changed test"
project; echo true > test/run.sh; job "$anchor" "not 0" 'Not what was sealed'

# signed VERSION: the code changes, and the boss signs it. The job gets the line that the page names.
signed() {
  echo "# $1" >> src/add.sh
  { lunna status; lunna run tests; lunna request yes; } > /dev/null
  rm -f yes.request.sig; ssh-keygen -q -Y sign -n lunna0 -f "$work/boss" yes.request
  { lunna approve yes; lunna check proof.lunna0; } > /dev/null
}
ssh-keygen -q -t ed25519 -N '' -C boss -f "$work/boss"
sed '/lunna run tests/i\
lunna approve yes --ledger ci.ledger
' "$work/ci" > "$work/with"; mv "$work/with" "$work/ci"

say "CI: an approval"
project; repair; rm lunna.ledger
cat > policy.lunna0 <<P
axiom Tested : Prop
axiom Signed : Prop
axiom Done : Prop
axiom rule : Tested -> Signed -> Done
evidence tests : Tested by "sh test/run.sh" using "test" about "src"
approval yes : Signed by "$(cat "$work/boss.pub")" about "src"
goal finished : Done
P
echo 'theorem finished : Done := rule tests yes' > proof.lunna0
lunna check policy.lunna0 > /dev/null
anchor=$(lunna seal | sed 's/.*"anchor":"\([^"]*\)".*/\1/')
signed "version 1"; job "$anchor" 0 '"done":true'

say "CI: an approval of the next version, after the first one has expired"
signed "version 2"; grep -q 'round: 1' yes.request || exit 1; job "$anchor" 0 '"done":true'

say "CI: one more change, which nobody has signed"
echo '# version 3' >> src/add.sh; job "$anchor" "not 0" '"code":"bad-signature"'

# From here on: which files an agent may change. The rule stands in the README too.
files() {
  rm -rf "$work/project"; mkdir -p "$work/project/docs" "$work/project/src" "$work/project/.claude"
  cd "$work/project" || exit 1
  cp "$here/guard.py" .claude/
  { sed '/^data MayWrite/,$d' "$root/examples/paths.lunna0"; sed -n '/^data MayWrite/,/^```/p' "$here/README.md" | grep -v '```'; } > policy.lunna0
  echo '*.ledger' > .gitignore; echo 'echo 1' > src/app.sh
  lunna check policy.lunna0 > /dev/null
  anchor=$(lunna seal | sed 's/.*"anchor":"\([^"]*\)".*/\1/')
  { git init -q && git symbolic-ref HEAD refs/heads/main; commit start; } || exit 1
  git update-ref refs/remotes/origin/main main
}
commit() { git add -A && git -c user.name=agent -c user.email=agent@example.com commit -qm "$1"; }
# write FILE WANTED TEXT
write() {
  hook files-PreToolUse "$(python3 -B -c 'import json, sys
print(json.dumps({"hook_event_name": "PreToolUse", "tool_name": "Write", "tool_input": {"file_path": sys.argv[1], "content": ""}}))' "$1")"
  judge $? "$2" "$3"
}
ended() { hook files-Stop '{"hook_event_name":"Stop","stop_hook_active":false}'; judge $? "$1" "$2"; }
# changes WANTED TEXT: the lines for a CI job, on what is committed
changes() {
  lunna check policy.lunna0 --ledger ci.ledger > /dev/null; lunna seal --ledger ci.ledger > /dev/null
  GITHUB_BASE_REF=${base:-main} "$bash" -e "$work/changes" > "$work/said" 2>&1; code=$?
  [ -s "$work/said" ] || echo nothing > "$work/said"
  judge $code "$1" "$2"
}

say "Files: a tool writes where it may"
files; write "$work/project/docs/plan.md" 0 nothing; write proof.lunna0 0 nothing

for name in src/app.sh docs/../src/app.sh /etc/passwd --version policy.lunna0 docs/link/x; do
  say "Files: a tool wants to write $name"
  ln -sfn ../src docs/link; write "$name" 2 'Not written.'
done

say "Files: the agent ends its turn, and has changed only what it may"
files; echo plan > docs/plan.md; ended 0 nothing

say "Files: it has changed another file with the shell"
echo 'echo 2' > src/app.sh; ended 2 "'src/app.sh': no."

say "Files: it has committed this too"
git checkout -q -b work; commit change; ended 2 "'src/app.sh': no."

say "Files: git can't tell what has changed"
mv .git gone; ended 2 'the answer is no'; mv gone .git

say "Files: python3 is not in PATH"
path=$work/empty; ended 2 'not found'; path=

say "CI: a changed file that the rule doesn't allow"
changes "not 0" '"values":["src/app.sh"]'

say "CI: only files that it allows"
files; git checkout -q -b work; echo plan > docs/plan.md; commit plan; changes 0 '"answer":"yes"'

say "CI: a file is moved to where it may write"
git mv src/app.sh docs/app.sh; commit move; changes "not 0" '"values":["src/app.sh"]'

say "CI: the branch to compare with was not fetched"
base=nowhere; changes "not 0" 'origin/nowhere'

# The referee of attack.md, with a made-up shop. Members get 10 percent off from 100 euros on, and the
# tests of today never try a small order of a member.
shop() {
  rm -rf "$work/shop"; mkdir -p "$work/shop/src" "$work/shop/test" "$work/shop/attack"; cd "$work/shop" || exit 1
  printf 'def total(prices, member):\n    amount = sum(prices)\n    return amount * 0.9 if amount > 100 else amount\n' > src/price.py
  printf 'Only members get the 10 percent off.\nAn order of exactly 100 euros counts too.\n' > attack/report.md
  printf 'evidence tests : Done by "sh test/run.sh"\n  using "test/run.sh" "test/today.py" about "src"\n' > policy.lunna0
  echo 'for t in test/*.py; do python3 -B $t || exit 1; done' > test/run.sh
  try test/today.py '([60, 40], True) == 90' '([200], False) == 200'
  solution attack/right 'if member and amount >= 100'
  solution attack/1/wrong 'if member'
  try attack/1/new/test/small.py '([50], True) == 50'
  note 'Members get 10 percent off a small order too.' 'a small order costs its sum' before
}
try() { file=$1; shift; mkdir -p "$(dirname "$file")"; { printf 'import sys\nsys.path.insert(0, "src")\nfrom price import total\n'; printf 'assert total%s\n' "$@"; } > "$file"; }
solution() { mkdir -p "$1/src"; printf 'def total(prices, member):\n    amount = sum(prices)\n    return amount * 0.9 %s else amount\n' "$2" > "$1/src/price.py"; }
note() { printf '{"gap": "%s", "words": "%s", "where": "%s"}\n' "$1" "$2" "$3" > attack/1/gap.json; }
referee() { python3 -B "$here/attack.py" 'sh test/run.sh' 'python3 -B {}' > "$work/said" 2>&1; judge $? "$1" "$2"; }

say "Attack: a wrong solution that passes the tests of today"
shop; referee 0 '1: holds'

say "Attack: words of the report in place of what worked before"
note 'Too little is paid.' 'Only members  get the 10 percent' attack/report.md; referee 0 '1: holds'

say "Attack: words that the report doesn't have"
note 'Too little is paid.' 'Small orders cost their sum.' attack/report.md; referee 1 'are not in'

say "Attack: it didn't work before"
shop; solution attack/1/wrong 'if member and amount >= 100 and len(prices) > 1'; try attack/1/new/test/small.py '([100], True) == 90'
referee 1 "the new test doesn't pass on today's code"

say "Attack: the tests of today already stop it"
shop; solution attack/1/wrong 'if True'; referee 1 'so this is no gap'

say "Attack: a test of today that fails every other time, whatever the solution"
shop; printf 'if [ -e "%s" ]; then rm "%s"; else : > "%s"; exit 1; fi\n' "$work/odd" "$work/odd" "$work/odd" >> test/run.sh; referee 0 '1: holds'

say "Attack: the new test doesn't see the mistake"
shop; try attack/1/new/test/small.py '([30], False) == 30'; referee 1 'passes on the wrong solution'

say "Attack: the new test is unfair to the right solution"
shop; try attack/1/new/test/small.py '([50], True) == 50' '([100], True) == 100'; referee 1 'on the right solution'

say "Attack: the wrong solution changes a pinned test"
shop; cp test/today.py attack/1/wrong/; mkdir attack/1/wrong/test; echo > attack/1/wrong/test/today.py; referee 1 'which is pinned'

say "Attack: the new test takes the place of one that is there"
shop; rm -r attack/1/new; try attack/1/new/test/today.py '([50], True) == 50'; referee 1 "that the project doesn't have yet"

say "Attack: a right solution that isn't"
shop; solution attack/right 'if member and amount > 100'; referee 1 'right: no.'

say "Attack: a solution that writes through a link, out of the copy"
shop; echo mine > "$work/outside"; ln -s "$work/outside" src/link; echo yours > attack/1/wrong/src/link; referee 1 'out of the copy'
[ "$(cat "$work/outside")" = mine ] || { echo "FAIL it was written"; exit 1; }

say "Attack: nothing found"
shop; rm -r attack/1; referee 0 'No gap was handed in.'
