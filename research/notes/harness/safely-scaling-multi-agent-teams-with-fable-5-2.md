---
title: "Safely scaling multi-agent teams with Claude Fable 5.2"
authors: "Barry Zhang, Tianyi Peng, Elle Najt, Keller Scholl and Lance Martin"
publisher: Anthropic
date: 2026-11-09
url: https://claude.dev/blog/safely-scaling-multi-agent-teams-with-fable-5-2/
kind: article
theme: harness
source: web/safely-scaling-multi-agent-teams-with-fable-5-2
read: full
---

# Safely scaling multi-agent teams with Claude Fable 5.2

**In one line:** One lead, 999 helpers, Git and a shared database were enough to rebuild a computer-checked proof of Fermat's Last Theorem in 28.7 hours, because every piece of the work had a checker that could not be talked round.

## Abstract
In September 2026 Anthropic published a proof of Fermat's Last Theorem written in Lean, a language in which a computer checks each step. That run needed a special platform, a researcher and 11 days. This article repeats the task with 1,000 agents on an early version of Claude Fable 5.2, general tools only and no human steering. The team built its own coordination out of database tables and finished with a third of the output tokens. It started from 47 lemmas proved in the first run. Half of the article explains the safety layers around the team. The authors call it a toy experiment.

## Problem
In the first attempts agents lost track of the project and stopped working together, and a platform called Prove2Me had to organise them. The question was whether stronger agents still need that, and how to run a thousand of them without losing control.

## What they did

### The task
Sixty statements to prove: the theorem and 59 milestones. The agents got a one-sentence sketch of the classical route, the definitions, and the 47 lemmas. A statement counted only once Lean's checker accepted the proof on the shared main branch.

### The tools
- A shell and a file editor in a sandbox of its own for each agent, on a separate small virtual machine. One shared machine had failed at about 100 agents, and more than half of those runs had to be stopped or restarted.
- Lean and its library Mathlib, built into the sandbox.
- A Git branch for each agent and merge requests into main.
- A shared Postgres database, reached from the shell. SQL was chosen because it is general, handles many writers at once and is familiar to the model.

### The structure
Only this was fixed: one lead splits and assigns the work, 999 helpers expect work from the lead. The harness reminded the lead 19 times how much time was left.

### What the team made of it
1. **Five tables in the first ten minutes:** announcements, assignments, notes, subtasks and finished work.
2. **Crews.** Each statement got 16 or 17 helpers with one captain, who posted a plan and cut it into tasks. The first helper to claim a task owned it.
3. **A first estimate that was wrong.** Helpers judged 47 of the 60 statements impossible within the budget. The lead concentrated on ten, saw them fall within about 70 minutes, and returned to the rest.
4. **Less central control.** By the third hour the lead told free helpers not to wait for it. By hour 5.6, 73 helpers had written 756 tasks, and only 16 of them were captains.
5. **A tree for the hardest part.** The Langlands-Tunnell statement, which its captain had given less than a 1% chance, was cut into 2,418 tasks up to ten levels deep. A piece could assume the pieces beneath it, so hundreds could work before those were proved.

### The safety layers
- **No network.** The only way out of a sandbox was a pipe to a gateway, which passed on model calls, Git and SQL. There was no messaging tool.
- **Identity set from outside.** The gateway stamped each request with the agent's name, so that no agent could pose as another.
- **Limited rights.** An agent could push only to its own branch, a separate job did the merging, each SQL statement had five seconds, commands ran without root rights, and the loop that ran the agent was out of its reach.
- **A second model on every action.** It read each command and file edit before execution. The rule for multi-agent runs is that a block stops the whole team until a person has looked. In this run only a block on the lead would have ended it. A block on a helper removed that helper.
- **A monitor afterwards,** which could look up what other agents had done.

In tests with agents told to sabotage, monitors that could read the agents' reasoning and messages caught every attempt. Anthropic now runs such a monitor beside one that sees only actions, so that persuasive reasoning cannot talk the monitor into a permission. The run described here had only the action monitor.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Time to the finished proof | 28.7 hours, against 11 days | 1,000 agents on an early Claude Fable 5.2, one run |
| Output tokens | One-third of the first run, which used roughly 6 billion | Same |
| Length of the proof | One-seventh of the original 13 million lines | Same |
| Statements done | 54 of 60, five were no longer needed and one was dropped | Same |
| Actions blocked | None in more than a million tool calls | Monitor that sees actions |
| Same calls read again by the newer monitor | One came close, a check for root access | Monitor that sees reasoning |

## Limits
The authors call this a toy experiment. They say special platforms may still help, for example with faster compiling and with searching known results, and that human encouragement can matter because agents give up early on hard problems. The run was restarted from its last save near hour 18 and given 12 more hours.

**Our caution:** it is one run, by the vendor, with a stronger model and a head start of 47 lemmas, so the savings cannot be credited to the simpler harness alone. Mathematics in Lean is an unusual case: every piece has a perfect, automatic judge. Work without such a judge will not split or merge so cleanly. No cost in money is given. That no action was blocked can mean good behaviour or a monitor that missed something.

## Use it
- **Before adding agents, ask whether each piece has a checker the agents can't influence.** This is what made 1,000 workers safe to merge.
- **Give a team a shared table for tasks and notes** instead of a messaging tool, when several agents must claim work and see what is finished.
- **Let a worker split a task that is too big,** and let others continue on the assumption that the pieces will hold.
- **Don't trust "this can't be done in the budget".** Order a short attempt on the easiest cases, then judge again.
- **Give each agent its own machine** well before a hundred agents share one.
- **Set identity, merging and the network outside the agent.** Decide beforehand what one blocked action does to the rest of the team.

## Quotes
> the team's throughput is far higher than the early 'infeasible-in-budget' verdicts assumed

> Agents tend to give up on hard problems and misjudge their difficulty.

> no single layer of defense is sufficient to contain a team of agents

## Related
- [Unhobbling agent harnesses](unhobbling-agent-harnesses.md) uses this run as its example for general tools.
- [Evidence from scaling agents](scaling-agents.md) measures what team size brings on 14 tasks.
- [How we contain Claude](how-we-contain-claude.md) describes the company's layers of defence.
- [Building a C compiler](building-c-compiler.md) is an earlier case in which tests held 16 agents together.
