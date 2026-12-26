# Old-style prompt against the new shape

Tried on 2026-12-26 with one current Claude model, run as fresh subagents in Claude Code. One small task, two runs for each prompt.
This is a sanity check of [the prompt](../../synthesis/prompt.md), not proof that it is better.

## Result

| | Old style | New shape |
|---|---|---|
| Hidden checks passed | 10 of 10, both runs | 10 of 10, both runs |
| Output tokens | 18,492 and 19,511 | 13,695 and 15,557 (23% fewer on average) |
| Time | 174 and 177 seconds | 128 and 147 seconds (22% less on average) |
| Tests added | 25 and 24 | 13 and 15 |
| Warned that reports already booked were wrong | No, no | Yes, yes |
| Said that finance's program must be tried with a negative month | No, no | Yes, yes |
| Left the unrelated bug alone and reported it | Yes, yes | Yes, yes |

**Reading:** both prompts led to correct code. The new shape cost less, and its reports told the owner two things
that matter outside the code. Part of the saving is by design, since the old prompt orders a plan, tests for every
change and repeated checks.

**What this can't show:** two runs are too few to measure a difference, the task was easy enough for everyone to
pass, and we wrote the task, the checks and one of the prompts ourselves.

## The task

`project/` totals payment exports by month. Refunds in brackets are counted as money in, totals drift, and large
files are slow. `customers.py` holds an unrelated bug that nobody asked about. Both prompts state the same facts.

```sh
cp -r project run1                       # give run1 to an agent with one of the prompts
python3 check.py "$PWD/run1" "$PWD/project"   # the agent never sees check.py
```

## Old style

```text
You are a world-class senior Python engineer with 20 years of experience. IMPORTANT: Think very hard, step by step, and be EXTREMELY careful. You MUST double-check everything.

The project is in [folder]. Work only inside that folder.

Refunds in our payment exports are written in brackets, like (45.00), and are being counted as money in. Totals must also be exact to the cent, and an export of 200,000 rows takes too long: it should load, total and print in under 2 seconds. Finance pastes the report into another program, so its layout must not change. Everything else must keep behaving as it does now, including the errors for bad rows. NEVER edit the existing tests.

Follow these steps EXACTLY:
1. Read every file in the repository before doing anything.
2. Write a detailed plan and explain your reasoning.
3. Fix the parsing of refunds.
4. Make the totals exact.
5. Rewrite the monthly totals so they are fast.
6. Add tests for every change.
7. Run the full test suite after EVERY change.
8. Double-check your work, then verify it again.
9. Write a detailed summary of everything you did.

DO NOT stop until everything is perfect!
```

## New shape

```text
GOAL
Monthly totals are right and quick to produce. It matters because finance pastes the report into another program and books from it.

WHERE
The project in [folder]. Work only inside that folder.

DONE WHEN
- Refunds, written in brackets like (45.00), are subtracted instead of counted as money in.
- Totals are exact to the cent.
- An export of 200,000 rows loads, totals and prints in under 2 seconds.
- The existing tests pass.
How you get there is up to you.

KEEP
- The layout of the report, because another program reads it.
- Everything else behaves as it does now, including the errors for bad rows.
- The existing tests stay as they are.

WORKING ALONE
Nobody will answer questions during this task. If a detail is unclear, make a reasonable assumption that can be undone, carry on and tell me. If one part is blocked, finish the rest. If you notice other work worth doing, list it and leave it.

BEFORE YOU FINISH
Go through each line under DONE WHEN and KEEP once and check it, with evidence. Then report for someone who has not followed along: the result first, then what you assumed or decided, what is still weak, and what you could not check.
```
