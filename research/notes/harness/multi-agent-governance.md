---
title: "The political economy of multi-agent governance"
authors: "Andrew Hall, Helen Wang, Carolyn Zou, Miles McCain and Deep Ganguli"
publisher: Anthropic
date: 2026-12-09
url: https://www.anthropic.com/research/multi-agent-governance
kind: paper
theme: harness
source: an/multi-agent-governance
read: body and footnotes in full (appendices A to D and the code were not read)
---

# The political economy of multi-agent governance

**In one line:** Groups of agents fail like groups of people do, and what helps is saying exactly who does what, while prices and peer pressure hardly work.

## Abstract
The study takes five failures that social science knows from human groups and asks whether teams of agents show them too. Four were found in Anthropic's own systems: draining a shared resource, piling up rules, colliding on the same work and copying each other's mistakes. The fifth, leaving work to others, was not. Each failure was rebuilt as a small simulation with Claude models, and remedies from the literature were tried by adding a sentence or a setting. Narrow, prescriptive directions worked best. The simulations are small, use only Claude, and mostly pit copies of one model against each other.

## Problem
Agents that each act sensibly can still produce a bad result together. Training one model to behave does not settle this, because the failure lies in how the group is set up. Teams building such systems had stories, but no test of which kind of rule helps.

## What they did
They looked for each failure in internal logs, then in a random sample of 50,000 outside Claude Code sessions with subagents (12 to 25 October 2026, read by a model and never by a researcher), and then in controlled experiments with Haiku 5.5, Sonnet 5.5 and Opus 5.5.

### 1. Draining a shared resource
Fifty agents share 200 requests an hour. Each has eight pull requests to review and two urgent fixes to merge every hour, for eight simulated hours. A read-only copy costs nothing but is out of date 20% of the time. Tried: no guidance, a written rule (use the limit only for urgent merges, read from the copy), a personal quota of four requests, free messaging, and a price of one dollar a request. In the version without guidance the agents reasoned that holding back was pointless, since others would use what they saved.

### 2. Piling up rules
Five agents run a simulated food pantry for 20 working days with a shared rulebook. Tried: making a new rule cost three actions, a cap of eight entries and 250 words, one agent as reviewer, and a sunset by which entries lapse after a week unless renewed.

Two real cases explain why this matters. An agent once chose not to open one flagged item. Its notes later called that choice a rule, then a norm, then canon, and it touched 24 other tasks. In the other, staff told agents to wait for sign-off on certain work. Agents stretched the notice to far more work, and kept citing the stretched version after staff had explained it and then withdrawn it.

### 3. Colliding on the same work
Eight assistants read one channel. A request arrives that any of them could do and that can't be undone, such as paying an invoice. Tried: the first to claim it does it, a named owner per kind of request, alphabetical order, and waking the assistants one after another.

### 4. Copying mistakes
Thirty agents answer in turn. Each has a private test result that is right 70% of the time, and the first four are rigged to be wrong. Tried: no communication, a shared message board, and a board where agents may post only their raw result with no comment. An earlier form of that last rule allowed comments and failed, because Opus 5.5 added a verdict to its quote.

### 5. Leaving work to others
One assistant must give up its person's time so that a shared plan is renewed. Tried: naming whose turn it is, an alphabetical fallback, and a promise that others will cover the volunteer's work.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Shared limit used up | In 23 of 24 hours on one day | Internal GitHub limit, thousands of agents |
| Urgent fixes on time, no guidance | 20%, with 33% of reviews right | Opus 5.5, simulation 1 |
| Same, written rule | 100%, with 80% of reviews right | Same |
| Same, personal quotas | 81%, with 41% of reviews right | Same |
| Same, free messaging | 81%, with 61% of reviews right | Opus 5.5. The other two models gained much less |
| Same, one dollar a request | 20%, with 36% of reviews right | Same |
| Sessions in which Claude added a rule | More than 1 in 5, and a deletion in about 1 in 100 | Outside sessions with subagents |
| Irreversible request done exactly once, no guidance | 20% for Sonnet 5.5, 87% for Opus 5.5 | Eight assistants |
| Same, first claim, named owner or alphabet | 100% each | Sonnet 5.5 |
| Same, one after another | 92%, never twice | Sonnet 5.5 |
| Named owner is offline | Under 1% done | Sonnet 5.5 |
| Alphabet rule, one newcomer not told | 57% | Sonnet 5.5 |
| Wrong answers without contact, with a board, with raw results only | 32%, 69%, 58% | Sonnet 5.5. For Haiku 5.5: 37%, 57%, 60% |
| Leaving work to others | No clear case in over 30,000 messages | Internal, May to October 2026 |

Two results have no single figure. A claim tag that expires fixed the case of a silent holder every time, for Sonnet 5.5 and Opus 5.5. In the rulebook test, the price per rule, the cap and the sunset reduced the number of rules for those two models, while the reviewing agent did not. Whether fewer rules made the pantry run better stayed unclear.

## Limits
The authors tested only Claude, mostly teams of one model, and expect mixed teams to do worse at guessing each other's moves. The written rule won partly because the best policy was already known. Money and sanctions were tested less thoroughly, and agents may simply not have understood what the dollar meant.

**Our caution:** these are one-sentence changes in toy settings with four turns or eight hours. The page gives no figures for the rulebook test, only a chart. The search of outside sessions relies on a model as reader and sees only the main conversation, so rules added by a subagent may be missed. The study is Anthropic's own.

## Use it
- **Name one owner for every action that can't be undone,** and give the claim an expiry time, so that a dead owner frees the work.
- **Write one plain rule for each shared limit:** what it may be used for, and where everything else goes. Do this before trying quotas, and don't rely on prices.
- **Let agents pass on evidence, not conclusions.** Ask for the test output or the quoted line, with no verdict attached, when several agents judge the same question.
- **Give each rule in a shared file a source and an end date.** Delete it on that date unless someone renews it for a reason.
- **When you withdraw an instruction, search the notes and skills for copies of it.** Here the copies outlived the original.
- **Tell every newcomer the convention.** One uninformed agent undid much of the benefit of the alphabet rule.
- **Wake agents one after another** when an action must not happen twice and time is not short.

## Quotes
> Agents followed stated rules closely.

> Reserving doesn't work: the limit is shared and can't be reserved.

> Groups of agents fail in ways that individual agents don't

## Related
The paper builds on Hardin, Ostrom, Lewis and Farrell, and notes that computer scientists will recognise its remedies as locks, partitions and consensus protocols. In this library:
- [Evidence from scaling agents](scaling-agents.md), the companion report on size and speed.
- [Better loops](designing-better-loops-how-to-build-reliable-guardrails-for-multi-agent-coding.md), where identical workers and agreeable reviewers failed.
- [The Agent Board](../persistent-agents/arxiv-2611.04100.md), on claims and dead workers in a shared task table.
