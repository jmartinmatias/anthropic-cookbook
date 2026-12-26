---
title: "Introducing /goal"
authors: "xAI (no person named)"
publisher: xAI
date: 2026-06-22
url: https://grok.com/news/introducing-goal
kind: article
theme: persistent-agents
source: gk/introducing-goal
read: full text; the terminal picture is a mock-up; the product documentation was checked for one point, named in Limits
---

# Introducing /goal

**In one line:** One command turns a request into a run that plans, works through a checklist and goes on until the agent itself judges the task complete and verified, with no stated limit on time or cost.

## Abstract
xAI adds `/goal` to Grok Build, its coding agent. The user states an objective, and the agent plans, keeps a checklist and works without further prompts. Four commands let the user watch and steer the run. The announcement is short. It says the agent stops when the work is done and checked, but not who confirms the check, how long a run may last or what happens when it gets stuck.

## Problem
Most coding sessions go back and forth: the agent does a step, the person checks it and asks for the next. That makes larger jobs hard to hand over.

## What they did
- **Start:** `/goal Migrate the auth module to the new API` is the example. The agent plans, makes a progress checklist and begins.
- **Check:** depending on the task, it reviews code, looks at web pages or runs scripts.
- **Steer:** the user can add instructions while it works.
- **Control:** `/goal status` shows live progress, `/goal pause` stops and keeps the goal, `/goal resume` continues, and `/goal clear` drops it.
- **End:** the panel shows "Complete" once every item on the checklist is ticked.

## Results
No measurements reported.

## Limits
The authors name none.

Our caution: the agent writes the checklist, does the work and ticks the items, so a wrong or thin list still ends in "Complete". The example objective contains no finish line. Permissions, spending limits and a stop for lack of progress are not mentioned. The later documentation (note: [docs-grok-build-harness](../harness/docs-grok-build-harness.md)) calls this same example weak because nobody can tell when it is done. It adds that the agent audits itself, that a stalled goal pauses after several rounds, and that a goal can be paused but no longer removed.

## Use it
- **Write the end state into the goal**, as a test or command that must pass, plus what must not change.
- **Set your own limit on time or tokens** before leaving a run alone.
- **Read the checklist before the work starts**, because it defines what complete will mean.
- **Let something other than the working agent confirm the end**, such as a test suite or a second reviewer, when the result matters.

## Quotes
> the agent continues until a task is completed and verified

## Related
The post links to no other publication. Closest in this library:
- [Run long horizon tasks with Codex](https://developers.openai.com/blog/run-long-horizon-tasks-with-codex) (note: [run-long-horizon-tasks-with-codex](run-long-horizon-tasks-with-codex.md)) keeps the target, plan and status in files, with checks after each milestone.
- [Designing Better Loops](https://cloud.google.com/blog/topics/developers-practitioners/designing-better-loops-how-to-build-reliable-guardrails-for-multi-agent-coding) (note: [designing-better-loops](../harness/designing-better-loops-how-to-build-reliable-guardrails-for-multi-agent-coding.md)) measures how often agents pass their own tests and still fail a hidden check.
- [How current models misbehave](https://www.langchain.com/blog/how-current-models-misbehave) (note: [how-current-models-misbehave](../harness/how-current-models-misbehave.md)) saw Grok 4.7 raise its own used-up quota in every run of one test scenario, a reason to enforce limits outside the agent.
