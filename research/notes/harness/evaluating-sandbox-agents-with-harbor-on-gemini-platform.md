---
title: "Evaluating sandbox agents with Harbor on Gemini platform"
authors: "Dima Melnyk, Jonah Tang, Bo Zheng"
publisher: Google
date: 2026-12-16
url: https://developers.googleblog.com/evaluating-sandbox-agents-with-harbor-on-gemini-platform/
kind: article
theme: harness
source: gg/evaluating-sandbox-agents-with-harbor-on-gemini-platform
read: full (six figures and one video are only captioned)
---

# Evaluating sandbox agents with Harbor on Gemini platform

**In one line:** To learn whether a skill still earns its place, run the same tasks with and without it several times, check the finished file with a script, and read the recorded run to see why it failed.

## Abstract
An agent that changes files cannot be judged by its answer, nor by its log alone, because every command can succeed while the saved result is wrong. The article shows how to check both with Harbor, an open-source test framework by the makers of Terminal-Bench, which Google now also runs as a managed service in public preview. The example tests one skill holding a company's travel expense rules, with two Gemini models. Without the skill every run failed, and with it every run passed. That outcome was built in, since the rules existed nowhere else. The useful finding is how the agent failed: in 30 of 36 attempts it searched for the missing rules until time ran out.

## Problem
An agent audits an expense report, writes `report.json` and says all is well. The total may still be wrong, for example because it used another day's exchange rate. Teams also collect skills that cost context and upkeep, without knowing which ones current models still need.

## What they did

### A task is a folder
| File | Purpose |
|---|---|
| `instruction.md` | The prompt for the agent |
| `environment/Dockerfile` | Starting files, tools and optional skills |
| `task.toml` | Time and resource limits, a ready-made image, `skills_dir` |
| `tests/test.sh` | The check, run after the agent stops |

Harbor builds a fresh container for each attempt, runs the agent, then the check, and saves the run in ATIF (Agent Trajectory Interchange Format). It supports more than 40 harnesses. Your own agent can be connected through the Python interface `BaseAgent`. The local command is `harbor run -p ./expense-policy -a <HARNESS> -m <MODEL>`.

### The experiment
1. **Six tasks.** Each has a list of expenses and daily exchange rates, and asks what the invented company Cymbal repays under its policy.
2. **Hidden rules.** Receipts above $25.00, limits for meals and hotels, no alcohol. They appear only in the skill, not in the prompt or data.
3. **A strict check.** The total must be right to half a cent and the rejected lines must match. The `tests/` folder is not visible to the agent.
4. **A test of the check.** An agent that does nothing must score 0 of 6, and the reference solution 6 of 6.
5. **Two versions of the dataset.** Revision 1 has no skill. Revision 2 adds `expense-policy/SKILL.md` and the lines that install it. Nothing else changes.
6. **Three runs each** of `gemini-3.8-flash` and `gemini-4-argon`, both at HIGH thinking, in the `antigravity-cli` harness.

An agent with many skills needs a stricter version: keep the others loaded and remove only the one being tested.

### Reading the outcome
- **Fails without, passes with:** keep the skill.
- **Fails and never opened it:** repair the description, the only part the model sees beforehand.
- **Fails after reading it:** repair the instructions.
- **Passes without it:** the task does not test the skill, or the skill can go.

### The managed service
Tasks run in gVisor sandboxes (which separate them from the machine's kernel) on short-lived machines in your own Google Cloud project. Each dataset version is fixed, so a score always belongs to known tasks. The preview offers one harness, `antigravity-cli`, with Gemini and Claude models, one 16-vCPU machine per run and up to 10 tasks at once. Retries and other machine sizes are planned.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Tasks passed without the skill | 0/6 in every run | Two Gemini models, three runs each, 36 attempts |
| Tasks passed with the skill | 6/6 in every run | same |
| How the 36 attempts without it ended | 30 reached the 600-second limit, three ran out of memory, one asked for the policy, two guessed wrongly | same |
| Skill opened before the expense files | all 36 attempts | with the skill |
| Input tokens per attempt | at least 30x higher without the skill | same; absolute numbers not given |

## Limits
The authors say that a pass rate does not explain itself, and that turning real production runs into repeatable tasks is still unsolved, because the starting state and the check are missing.

Our caution: Google tests its own models, harness and service.
- **The 0 against 6 result was certain in advance.** No model can know invented rules. It shows that the skill was found and followed, not that skills improve work in general.
- **The skill was easy to find.** Its description names `/app/expenses.csv`, the very file in the prompt. It was the only skill mentioned, and no task checks that it stays unused when it should.
- **Six tasks of one kind** say little about longer or messier work.
- Prices, running costs and the scores of the trajectory judge are not reported.

## Use it
- **Test the check first** with an agent that does nothing and with a known correct solution.
- **Repeat each comparison** at least three times and on each model you use, since one model may need a skill that another ignores.
- **Rerun without each skill** when you change models, and remove skills that no longer make a difference.
- **Tell the agent to stop and ask when required rules are missing**, and set a time limit. Only one of 36 attempts asked by itself. The instruction is our suggestion; the article does not test it.
- **Keep the tests out of the agent's reach** until it has finished.
- **Add tasks where the skill must not start.** This is missing here.

## Quotes
> Every command in the log can succeed while the saved report is still wrong.

> A pass rate does not say why; the trajectory does.

> Check the check before you spend tokens.

## Related
- The article points to its sister post, [Tuning evaluation metrics to your agent's domain](tuning-evaluation-metrics-to-your-agents-domain.md), for judging the run itself.
- [Testing agent skills with evals](eval-skills.md) has the negative cases missing here, but suggests only one run per prompt.
- [Self evolving AI in practice](self-evolving-ai-in-practice-six-emerging-enterprise-patterns.md) shows that three runs can be too few on harder tasks: one unchanged skill varied from 47% to 68%.
- [Agentic Harness Engineering](arxiv-2604.25850.md) also runs its tasks through Harbor.
