---
title: "Run long horizon tasks with Codex"
authors: "Derrick Choi"
publisher: OpenAI
date: 2026-02-23
url: https://developers.openai.com/blog/run-long-horizon-tasks-with-codex
kind: article
theme: persistent-agents
source: oa/run-long-horizon-tasks-with-codex
read: full (screenshots, the printed prompts, the list of check commands and the repository link are not in the text)
---

# Run long horizon tasks with Codex

**In one line:** Four Markdown files (what to build, the plan, the working rules and a running status log), read again and again, plus checks after every milestone, kept one coding agent on course for about 25 hours.

## Abstract
An OpenAI employee wanted to see how long Codex, the company's coding agent, could work alone. They gave it an empty repository, full access and one task: build a design tool. The agent ran for about 25 hours without a break and produced about 30,000 lines of code. The article credits four files that hold the goal, the plan, the rules of work and the status, together with tests after each milestone. It is a useful template for long coding jobs. The evidence is one run described by the vendor, with no comparison, defect count or cost.

## Problem
Agents given a large open task tend to drift from the request, declare success too early or build something impressive that nobody asked for. One large prompt does not prevent this over many hours. The author wanted to know whether files in the repository could, using a task where a wrong architecture shows quickly: a design tool with a user interface, a data model, editing operations and many special cases.

## What they did

### The set-up
- Model: GPT-5.3-Codex with reasoning set to "Extra High".
- Starting point: an empty repository, full access, and a detailed specification.
- First instruction: treat the specification file as the complete description of the project and derive a plan with milestones from it.

### The four files

| File | Purpose | What it holds |
|---|---|---|
| `Prompt.md` | Fix the target | Goals and non-goals, hard constraints (speed, repeatable behaviour, user experience, platform), deliverables, and "done when" checks with a demo flow |
| `Plan.md` | Turn the target into checkpoints | Milestones that fit in one work loop, acceptance criteria and check commands for each, notes on decisions, the intended architecture |
| `Implement.md` | Tell the agent how to work | The plan is the authority; run checks after each milestone; keep changes within scope; update the documentation all the time |
| `Documentation.md` | Shared memory and audit log | Status of each milestone, decisions with reasons, how to run and show the product, known problems |

Two rules inside these files matter most:
- **Stop and fix.** If a check fails, the agent repairs it before the next milestone.
- **Write down decisions.** This keeps the agent from switching back and forth between two solutions.

The author calls these files durable project memory. They also let a person leave for hours and still see afterwards what happened.

### The work loop
Codex plans, edits code, runs tools, looks at the results, repairs failures, updates the status file and starts again. The checks were tests, a linter (a tool that finds style and simple code errors), type checking and the build. The article shows one case where a linter failed and the agent repaired it.

The author's explanation for the staying power is threefold: real feedback from tools, state kept outside the conversation, and the chance for a person to correct the course without starting over.

### Product features mentioned
- Plan mode, switched on with `/plan`, proposes steps and asks questions before anything is changed.
- The Codex app offers parallel threads, Skills (reusable instructions), Automations (background routines) and Git worktrees, which give each run its own copy of the files.

### What was built
A working design tool with canvas editing, live collaboration, layers, history with restore, a replay timeline, a prototype mode, comments, and export to JSON and to React with Tailwind. The author says it was real and testable, but neither perfect nor ready for production.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Length of the run | about 25 hours, uninterrupted | GPT-5.3-Codex, Extra High reasoning, one run |
| Tokens used | about 13M | same |
| Code produced | about 30k lines | same |

The article also cites METR, an outside evaluation group: the length of software tasks that leading agents finish at about 50% and 80% reliability has doubled roughly every 7 months. That is background and not a result of this run.

## Limits
The author calls it an experiment and not a production rollout.

Our caution: a vendor describes a single run of its own product.
- **No baseline.** The article reports no run of the same task without the four files, so their effect is an opinion. The same holds for the claim that they prevented drift.
- **Quality is not measured.** One passage speaks of quality code and another says the result was not ready for production. No test totals, defects or outside review are given.
- **The agent checked its own work.** No separate reviewer appears.
- **Crash recovery was not tested.** The run was not interrupted. The files should make a restart possible, but the article does not try it.
- **Compaction is not mentioned.** We are not told how often the history was summarised over 13 million tokens, which matters for anyone who wants to copy the method.
- **Full access** was acceptable in an empty repository. It is not a setting for an agent with real credentials.
- The cost is missing, and it is not said whether the token count includes repeated cached input.

## Use it
- Write the goal, non-goals and "done when" checks into a file before a coding run that will outlast one context window.
- Give each milestone its own check command, and forbid the next one until the check passes.
- Keep the status log separate from the specification, so that the agent updates one and never edits the other.
- Record each design decision with its reason when a run goes back and forth between solutions.
- Kill the run once on purpose and restart it from the files alone, before you rely on them as memory.
- Limit access and give the finished work to a separate checker when the result will really be used.

## Quotes
> This was an experiment, not a production rollout.

> The most important technique was durable project memory.

> Codex did not just write code and hope it worked.

## Related
- Named in the source without a link in our text: METR, "Measuring AI Ability to Complete Long Tasks"; Cursor, "Scaling agents", on building a web browser with agents; OpenAI's article on the Codex agent loop: https://openai.com/index/unrolling-the-codex-agent-loop (note: [unrolling-the-codex-agent-loop](../harness/unrolling-the-codex-agent-loop.md))
- [Effective harnesses](../harness/effective-harnesses.md) uses the same idea, a requirements list and a progress file, for work spread over many sessions. It keeps the list in JSON, because the model was less likely to overwrite that than Markdown.
- [Harness design for long-running apps](../harness/harness-design-long-running-apps.md) gives checking to a separate agent, which still found functions that existed only on screen. That speaks against relying on self-checks.
- [No Reset](arxiv-2611.41417.md) measured less effort and less checking when one session is kept for many tasks. This article reports steady work, but on one connected project.
- [Self-Induced Livelock](arxiv-2612.29384.md) shows why finished work belongs in a file outside the summary.
- [Securing persistent agents like OpenClaw](securing-persistent-agents-like-openclaw-at-openai.md), a later OpenAI article, rules out full access for its OpenClaw agents.
