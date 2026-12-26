---
title: "How to Build Durable Agentic Systems with Google Antigravity: From Instructions to Loops"
authors: "Alex Astrum"
publisher: Google
date: 2026-11-18
url: https://cloud.google.com/blog/topics/developers-practitioners/how-to-build-durable-agentic-systems-with-google-antigravity-from-instructions-to-loops
kind: article
theme: harness
source: gg/how-to-build-durable-agentic-systems-with-google-antigravity-from-instructions-to-loops
read: full, with both code samples; two figures are known only by their captions
---

# How to Build Durable Agentic Systems with Google Antigravity

**In one line:** Small errors multiply over a long chain of steps, so check each step with something outside the model, allow exactly one targeted retry, stop at a fixed budget and then call a person.

## Abstract
The author, from Google's developer relations team, argues that the harness now limits agents more than the model does. A simple calculation shows how a chain of fairly reliable steps fails, and how one check with one retry repairs most of the loss. From this come five parts of a durable system and a sample loop in the Antigravity SDK. The numbers are assumptions put into a formula, not measurements, and the sample leaves out several of the parts the text calls essential.

## Problem
A model that is right 95% of the time per step finishes 20 dependent steps only 36% of the time. Loops that simply try again can run for ever.

## What they did

### Match the loop to the size of the work
A question needs no agent and a small task needs one prompt. Loops start at the level of a feature, and there the person's steering moves to the front: the specification, plan and tests are fixed before any loop runs.

### The calculation
- Without a check, success over N steps is the step reliability raised to the power N.
- Suppose a check finds and repairs 95% of errors in one retry. Reliability per step rises from 95% to 99.75%.
- This holds only if the check is independent of the worker. Compilers, tests and linters are. For judgements that no test can make, the author uses a model from another family.
- The advice of about 20 steps per agent assumes that each step fills about 1% of the context, which leaves room for roughly 50 before the history must be shortened. Larger work is split into levels, each with its own check.

### Five parts of a durable system
1. **Durable state:** checkpoints in Git, so that work resumes after a crash.
2. **Verification gates:** tests written before the work starts, with an explicit rule that no agent may delete or weaken a test.
3. **Evals:** yes-or-no questions for anything a test cannot decide, aiming at over 95% accuracy. Split a question that gives confused answers.
4. **Halt conditions:** a limit on turns and a ceiling in tokens or money.
5. **Skills and instructions:** `AGENTS.md` holds rules that every run loads. `SKILL.md` files load only when their description fits the task.

When a run fails, repair the harness as well as the code, so that the next run starts with the lesson.

### Two ways to loop
- **Stateless:** a shell script calls `agy -p "$(cat prompt.md)" --sandbox` up to 20 times and stops when the tests pass. Each round starts with an empty context, so state has to live in files and Git.
- **Built in:** `/grill-me` interviews you about constraints and the deciding tests, then `/goal` runs until they are met.

### The SDK sample
- A supervisor and a `feature_implementer` run on `gemini-4-carbon`, and a read-only `researcher` on `gemini-4-hydrogen`. Each subagent has its own list of allowed tools.
- `BudgetConfig` sets `max_model_calls=20`, called a soft limit and counted over the supervisor's whole session, and `max_total_tokens=200_000`.
- When a budget runs out, the turn ends with a `stop_reason` such as `MAX_MODEL_CALLS_EXCEEDED`.
- A plain function runs `go test ./...`. If it fails, the real output goes back for one fix (`max_retries=1`). If that fails too, the loop returns `False` and a person takes over.

## Results
Calculated, not measured. The inputs are 95% per step and a 95% chance that the check repairs an error.

| Steps | No check | One check and retry per step |
|---|---|---|
| 5 | 77% | 99% |
| 10 | 60% | 98% |
| 20 | 36% | 95% |
| 50 | 8% | 88% |

## Limits
The author calls 95% an illustration and the sample experimental.

Our caution:
- **The sample does not do what the table assumes.** The table checks every step. The sample checks once, after the whole task, so the 95% at 20 steps does not apply to it.
- **The gate is weaker than it looks.** The implementer can edit files in the same folder that holds the tests. Only an instruction forbids weakening them, and no code compares the tests before and after.
- **Parts are missing:** the sample has no Git checkpoint, no saved session and no reviewer from another model family. After a crash it starts again.
- **`policies=[policy.allow_all()]`** lets every tool run without asking, including shell commands, and the sample itself sets up no sandbox.
- Both attempts share one budget, so a long first attempt can leave nothing for the retry. Whether calls by subagents count is not stated.
- Twenty steps is called a sweet spot without a test.

## Use it
- **Check after each unit of work, not at the end,** if you want the gain that the table shows.
- **Allow one retry with the real error text,** then stop and hand over to a person.
- **Protect the tests:** keep them where the agent cannot write, or fail the gate when a test file changed.
- **Set `max_model_calls` and `max_total_tokens` from the start,** and keep a reserve for the retry.
- **Replace `allow_all()`** before the loop runs unattended.
- **Commit after every passed check,** so that a crash costs one unit.

## Quotes
> an agent cannot pass a gate by deleting or weakening a test

> The asset that survives each release is the harness and its processes

> That arithmetic assumes the check is independent of the worker, so the gate has to be an outside check.

## Related
- [Power agent hubs with the Antigravity SDK](power-agent-hubs-or-custom-harnesses-with-the-antigravity-sdk.md) shows the pieces missing here: saved sessions, a narrower policy and approval hooks.
- [The interview with Varun Mohan](google-antigravity-varun-mohan.md) lets the fast model write the code, while this sample uses the strong one.
- [Harness design for long-running apps](harness-design-long-running-apps.md) also separates the judge from the worker, and reports real runs with costs.
- [Self-Induced Livelock](../persistent-agents/arxiv-2612.29384.md) measured loops that never end.
- Forerunners named in the article: ReAct (Yao et al., 2022), AutoGPT and Geoffrey Huntley's "Ralph" loop.
