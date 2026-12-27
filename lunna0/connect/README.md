# Connect an agent

These lines ask lunna before an agent's "done" counts: in any script, in Claude Code, in a CI job.
Others ask it [which files an agent may change](#which-files-an-agent-may-change).

**What was tried:** `sh connect/test.sh` runs all of them with made-up input in the documented form.
In Claude Code 2.1.358, each hook ran in one or two real sessions. An agent said "done" too early and
was sent back, and then finished the work. Another pushed only after its proof. One was kept from writing a file,
and one that had written it with the shell took it away again. In 20 real tasks
without the hooks, the check at the end said the same as the tests alone (`tests/uncode/twenty.md` in the source).
Nothing was tried on a CI server.

## What you need first

The project from [First use](../README.md#first-use): its folder holds `policy.lunna0`,
`proof.lunna0` and `lunna.ledger`, and you have kept the anchor that `lunna seal` printed.
Below, `ANCHOR` stands for it.

For a CI job, seal the way the job does it, or it gets another anchor:

- in a fresh clone, since git leaves out empty folders and whatever you haven't committed,
- with no `lunna.ledger` there, since failed tries stay in the history,
- without `--actor` and `--budget`, since both are recorded.

`lunna seal` shows the anchor again whenever you call it.

## Any agent, loop or script

```sh
lunna replay --anchor ANCHOR && lunna status
```

Run it in the project's folder. Exit 0 means: this is the policy that you sealed, and every goal in
it is proved. Anything else means no. `lunna status` alone is not enough, since it also says yes to
a ledger that the agent made itself with an easier policy.

## Claude Code

Copy `settings.json` to `.claude/settings.json` in the project, or add its `hooks` to the file that
is there. Put your anchor in place of `ANCHOR`, which stands there twice.

- **Stop** asks each time the agent wants to end its turn. On a no, the agent reads what lunna said
  and has to go on. It can't end a turn with a question to you either, so use this for work that
  runs without you.
- **PreToolUse** asks before `git push`, `npm publish` and `gh pr merge`, with or without options in
  between. It reads the text of the command. So it also asks where one of them is only mentioned, and it
  misses an alias or a script that pushes. To hold back more, add it before the last `)` of the pattern,
  such as `|make deploy`.

If `lunna` isn't found in the PATH, the answer is always no. Then write its full path into both
lines, best one that the agent can't write to.

If another program holds the ledger, lunna waits for a minute and then says no. A hook may take ten
minutes, as `timeout` says. What Claude Code does when that is over was not tried, so raise it if your
ledger takes long to open.

## A CI job

Copy `ci.yml` to `.github/workflows/lunna.yml`. Fill in the step that brings lunna onto the machine,
from a place where the agent can't write. Set the variable `ANCHOR` in the repository's settings.

The job believes no ledger. It starts with an empty one, seals the policy again, compares the anchor
and runs the tests itself. Another CI can run the lines below `run: |` with `sh -e` and `ANCHOR` as a
variable.

- Make the job required for merging. GitHub takes its file from the branch that wants to be merged,
  so let changes in `.github/` need a person's review.
- Each evidence of the policy needs its own `lunna run` line.
- Each file that you checked before the seal needs its own `lunna check` line, in the same order.
- An approval needs its files `NAME.request` and `NAME.request.sig` in the repository, and the line
  `lunna approve NAME --ledger ci.ledger` after the seal. The empty ledger doesn't know which
  signatures were used up, so one that you gave earlier for exactly the same files counts here again.

## Which files an agent may change

The rule is a part of your policy. Put the lines of `examples/paths.lunna0` up to `contains` into
`policy.lunna0`, and after them your own rule, with a line for each place:

```
data MayWrite (path : String) : Prop
| docs : Eq (startsWith "docs/" path) Bool.yes -> Eq (contains ".." path) Bool.no -> MayWrite path
| proof : Eq path "proof.lunna0" -> MayWrite path
```

Check and seal it, and put `*.ledger` into `.gitignore`. `lunna ask MayWrite docs/plan.md` tries it.

**In Claude Code**, copy `guard.py` into `.claude/`, and add the hooks of `files.json` to your settings. Put
your anchor in place of `ANCHOR`, and in place of `BASE` the branch that the work goes into, such as
`origin/main`. Each stands there twice.

- **PreToolUse** asks before a tool writes a file. It follows links first.
- **Stop** asks about every file that git says is not as in `BASE`, so also about those that a shell
  command wrote. It asks after the fact, and doesn't see files that git ignores or that lie outside
  the repository. To rule these out too, the agent needs a sandbox, or an account that can't write there.

**In a CI job**, these lines go before the first `lunna run`, so that no code of the agent has run yet:

```sh
git diff --name-only --no-renames -z "origin/$GITHUB_BASE_REF...HEAD" > changed
xargs -0 -r -n 1 lunna --ledger ci.ledger ask MayWrite < changed
```

They need the whole history: `actions/checkout` takes `fetch-depth: 0` under `with:`. This is the check
that counts, since the agent can't change what git compares here.

## What to tell the agent

```
- Run `lunna run tests` after each change. If the tests fail, `log_tail` holds the end of their log.
- Write the proof into proof.lunna0.
- Check it with `lunna check proof.lunna0`. A refusal says under `next` what to do.
- You are done when `lunna status` exits with 0, and not before.
- Never edit policy.lunna0, the tests or lunna.ledger.
```

Name each evidence of your policy in place of `tests`.

## Before the seal: attack the tests

**Not recommended any more.** It finds real gaps, but in [a trial with 40 tasks](../tests/uncode/better.md#the-result) the finished work was not better
for it: 16 of 40 had a fault with it, and 16 of 40 without. It is still here for whoever wants to know what their tests miss.

A seal keeps the tests as they are, with their gaps. So let a second agent look for the gaps first. It writes a
wrong solution that passes all tests, and a new test that stops it.

1. Write the report into `attack/report.md`, next to the policy and the tests.
2. Give a fresh agent the text in `attack.md`.
3. `attack.py` is the referee. It believes nothing and tries each gap itself, in copies of the project:
   ```
   python3 -B attack.py "sh test/run.sh" "python3 -B {}"
   ```
   The first command is that of your evidence. The second runs one test file.
   If your tests take long, so does this: it runs all of them at least once for each gap.
4. Read each `gap.json`. If you agree, copy its `new/` over the project and name the file after `using`. Then
   take `attack/` away and seal.

The referee shows that a gap is there. Whether it matters is for you to say. In 30 real tasks, about four out of five of
the gaps mattered, and the one that was known beforehand was missed (`tests/uncode/attack.md` in the source).

## What it does not do

- **The hooks stop mistakes, not cheating.** An agent can change the settings, push in another way,
  or write a pass into the ledger that never took place. The anchor protects only what came before
  the seal. The CI job is the one that counts.
- **The CI job runs the agent's code** and doesn't shield itself from it. Code that was made to deceive
  can end the test early with exit 0, or notice the test and give it the right answers. No test shows
  that, so a person still has to read what the agent wrote.
- **An agent that can't finish is sent back again and again.** Claude Code ends this after a
  number of times in a row, which the variable `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP` sets. So says a text
  in version 2.1.358, which also advises to let go once `stop_hook_active` is true. These lines
  don't, since the second "done" would then pass unchecked.
- **A new version of lunna gives another anchor, and so does a new test.** Then a person seals again,
  and puts the new anchor into the hooks and the variable.
