---
title: "Unhobbling agent harnesses"
authors: "Lance Martin"
publisher: Anthropic
date: 2026-12-08
url: https://claude.dev/blog/unhobbling-agent-harnesses/
kind: article
theme: harness
source: web/unhobbling-agent-harnesses
read: full
---

# Unhobbling agent harnesses

**In one line:** Parts added to a harness to correct an older model often only add cost on a newer one, so give the goal, one check at the end and honest limits, and take out the rest after testing.

## Abstract
A harness is everything around the model: instructions, tools, limits and checks. The article lists the parts that once helped Claude and now hold it back, in three groups: patches for weaknesses the model no longer has, orders about how to solve a problem, and hidden or misleading limits. Most points come with a small test on a made-up support desk. Repeated checking, a reviewer on every step and forced delegation raised the cost there without better answers. A token budget that was too small made the agent stop early. The author calls the benchmark a toy and asks readers to measure their own harness.

## Problem
People add structure to a harness when an agent fails. The structure stays after the model improves. It then costs tokens, blocks better solutions or sends wrong signals, and nobody notices because the agent still works.

## What they did
The author injected one bad pattern at a time into a support-desk benchmark of 44 tickets, run mainly with Claude Opus 5.5, and compared cost and accuracy with the plain harness.

### Patches for old weaknesses
- **Verification rituals,** such as an order to look a record up again after each refund. Since Opus 5 the model checks its work unasked.
- **Redundant review steps.** An evaluator after every build stage made sense for Opus 4.5. From Opus 4.6 on, one check of the finished result replaced it. `/goal` in Claude Code does this kind of final check.
- **Reasoning scaffolds,** such as `<brainstorm>` tags or a separate "think" tool. On Opus 5.5, asking the model to write out its reasoning can even get a request declined.

### Orders about how to work
- **Fixed process guidance.** Claude Code removed over 80% of its system prompt for Opus 5 and Fable 5. The old rule against comments became an instruction to follow the style of the surrounding code.
- **Narrow tools.** A special messaging tool limits what agents can do. In the Fermat proof, agents got a shared SQL database and set up their own tables for tasks, notes and announcements.
- **Forced subagents.** Requiring delegation to a specialist cost more than offering it. In several company projects a single agent with skills often did better than a fixed team of specialists.

### Hidden or false limits
- **Budgets that are too small.** The agent sees a countdown, stops early and writes a handover nobody reads.
- **No clock.** Without the elapsed time the agent misjudges how long it has worked.
- **Boosters** such as IMPORTANT, MUST and CRITICAL. They act as an uncontrolled effort setting. Use the `effort` parameter for that.

### What the author advises instead
1. One check of finished work against clear criteria. Send back the specific failures and limit the retries.
2. The goal, the reasons and the finish criteria. Steps only where the order or completeness matters.
3. For each rule you keep, when it applies and why.
4. General tools with a simple interface. Keep a narrow one when it enforces a boundary or testing shows it helps.
5. Tell the agent when delegation is worthwhile, and let it divide work by the context each part needs.
6. Show the real time and token limits, and keep hard limits as a backstop.
7. In unattended runs, a tool for reporting problems, such as a missing file or a credential that fails.

Two commands look for these patterns: `/doctor prompt-audit` for instructions and skills in Claude Code, and `/claude-api harness-audit` for harness code.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Order to look up again after each refund or escalation | About 23% higher cost, no gain | Opus 5.5, 44 support tickets |
| Reviewer model on every tool call | About 89% higher cost per ticket, accuracy not improved | Same benchmark |
| Forced delegation of fact-finding | About 55% higher cost per ticket | Against the same harness with the specialist optional |
| "Be extra careful on every ticket" | About 11% higher cost | Same benchmark |
| Budget of 6,000 tokens for 12 tickets | 41% of the last five tickets solved, 37 of 90 | 18 shifts |
| Same countdown from 40,000 tokens | 100%, 90 of 90 | 18 shifts |
| Claude Code system prompt | Over 80% removed, no measurable loss | Coding evaluations, Opus 5 and Fable 5 |
| Second Fermat proof with general tools | One-third of the output tokens | Started from parts of the first proof |
| The audit commands | About 23% lower cost, accuracy up about 0.8 points | Eight planted patterns |

## Limits
The author states that the audit test is illustrative, because the team planted the patterns itself, and that the advice may not fit every harness.

**Our caution:** a vendor tests its own model on its own toy benchmark. Apart from the budget test, the number of repeated runs is not given. The support desk seems easy enough that extra checking had little left to find, so the result does not show that checking is useless on hard work. The article itself keeps the final check, and [the Claude Code team's own rules](rethinking-claude-code-best-practices.md) keep tests, hooks and a separate reviewer. The faster Fermat run also had a better model and a head start.

## Use it
- **Move checks from every step to the finished result,** when a wrong step can still be undone. Keep a gate before an action that can't.
- **Remove "double-check" and "be careful" lines** and set the effort level instead. Measure cost and score before and after.
- **Offer a specialist, don't require one,** unless the separation is there for safety or for an independent judgment.
- **Test your token budget** on the longest real job. If the last items suffer, the budget is too small.
- **Show the time left and the budget left,** when the agent has to pace itself or manage others.
- **Give an unattended agent a way to report a broken tool or a missing file.** Read those reports before changing the prompt.
- **Remove one part at a time** with each new model.

## Quotes
> Claude can't plan around a limit it can't see, and a limit that's too small stops the work early

> Give Claude the goal, the reasons behind it, and completion criteria.

> Avoid mandatory delegation.

## Related
- [When to fold subagents into your main agent loop](building-agents-when-to-fold-subagents-into-your-main-agent-loop.md) makes the same case for one agent with skills.
- [Harness design for long-running apps](harness-design-long-running-apps.md) is the game maker whose evaluator this article reduces.
- [Safely scaling multi-agent teams](safely-scaling-multi-agent-teams-with-fable-5-2.md) tells the Fermat run in full.
- [Better loops](designing-better-loops-how-to-build-reliable-guardrails-for-multi-agent-coding.md) is the counterweight: on code, agents passed their own tests and failed hidden ones.
