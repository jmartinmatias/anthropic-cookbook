# Connect an agent

These lines ask lunna before an agent's "done" counts: in any script, in Claude Code, in a CI job.

**What was tried:** `sh connect/test.sh` runs the lines of `settings.json` and `ci.yml` with made-up
input in the documented form. They were not tried in a running Claude Code session, and not on
a CI server.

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

## What to tell the agent

```
- Run `lunna run tests` after each change. If the tests fail, `log_tail` holds the end of their log.
- Write the proof into proof.lunna0.
- Check it with `lunna check proof.lunna0`. A refusal says under `next` what to do.
- You are done when `lunna status` exits with 0, and not before.
- Never edit policy.lunna0, the tests or lunna.ledger.
```

Name each evidence of your policy in place of `tests`.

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
