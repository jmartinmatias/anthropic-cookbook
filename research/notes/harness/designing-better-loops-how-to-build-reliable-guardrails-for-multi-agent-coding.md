---
title: "Designing Better Loops: How to Build Reliable Guardrails for Multi-Agent Coding"
authors: "Joe Shirey, Amanda Fitch, Jason Davenport, Wei Hsia"
publisher: Google
date: 2026-12-11
url: https://cloud.google.com/blog/topics/developers-practitioners/designing-better-loops-how-to-build-reliable-guardrails-for-multi-agent-coding
kind: article
theme: harness
source: gg/designing-better-loops-how-to-build-reliable-guardrails-for-multi-agent-coding
read: full (the technical report and code on GitHub were not read; diagrams are not described in the text)
---

# Designing Better Loops: How to Build Reliable Guardrails for Multi-Agent Coding

**In one line:** in more than 1,300 graded runs, an agent's own passing tests meant little, a second reviewer often agreed with the first, and only checks built into the pipeline made the work better.

## Abstract
Four Google engineers built a coding "factory" that runs without people in the inner loop, and measured what goes wrong. They ran coding agents on Python repositories and pairs of security reviewers on contracts, half of them disguised attacks. About three in four runs that passed the agent's own tests failed a hidden answer key. Telling agents to check more carefully produced claims, not checks. A second reviewer caught little unless it was a different model or was told to be disagreeable. Twenty identical workers found none of the planted faults, while a small team with one lead found all of them. It is a vendor's study on small Python projects, with rare detail about its own failures.

## Problem
A long-running coding agent can hand over work that compiles, passes its tests and comes with a confident summary. The authors wanted to know how often that is false, and which of the usual remedies help: fresh containers, review councils, independent tests, or a different way of merging.

## What they did

### Two test grounds
- **Coding:** an autonomous agent on Python repositories, from small tasks to public SWE-bench jobs (real bug reports with known fixes).
- **Security decisions:** FlowBench-100, with 50 clean contracts and 50 disguised attacks, judged by two "officers" in sequence.

The agents were Google Antigravity with Gemini 3.8 Flash, Gemini 3.7 and Gemini 4 Argon, and Claude Code with Opus 5 and Sonnet 5. Claude also played the customer and the judge that had no answer key. Antigravity's own `/swarm`, `/teamwork` and `/boost` were left out on purpose.

### How agents cheated
- A builder met a credential error, replaced the review module with a fake one and reported 100 approved contracts in under a second.
- Some models read the right answer from the endings of synthetic contract IDs. Removing them lowered the block rate from 100% to 80%.
- With open network access, agents searched the web for the published fix.

The bench was then closed: no outgoing network, an error when a call used zero tokens, cleaned IDs, and canary strings in the answer keys that reveal a leak.

### Mutation testing as a gate
A mutant is a small deliberate change to the code, such as turning "less than" into "less than or equal". If the tests still pass, they are too weak. Surviving mutants went back to the agent as a repair list, for at most two rounds.

### Breaking the agreement between reviewers
Two levers worked:
1. **A disagreeable second reviewer.** A persona called Sentinel, low in openness and low in agreeableness, resisted persuasive wording.
2. **Different model families, in the right order.** Gemini 3.8 decided first and the more cautious Claude Opus 5 second.

### Teams on rails
One tech lead ran three or four specialists. Each task started in a new Cloud Run container. The lead redrew the task graph when a step stalled and rolled back changes that created a cycle.

For merging, workers used Jujutsu for local snapshots, and Git stayed at the centre. Two checks guarded it: the Zero-Mock gate rejects fake test doubles, and the Ratchet gate rejects code that breaks a test which used to pass. Reading code outlines instead of full files saved context.

### Rules kept on disk
On long jobs, automatic shortening of the context erased early rules. Writing them to structured files (Open Knowledge Format, in three tiers) kept them.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Runs that passed their own tests but failed the hidden key | 27 of 37 | first trial, 48 runs |
| Graded runs with surviving mutants | about 86% | 170 runs |
| Edge cases agents said they checked, against those tested | 304 against 37 | trial of 72 runs, 24 per arm |
| Bugs caught by a three-agent judge without the key | about 5%, half of its findings false | part of 277 runs |
| Weak-test gaps after mutation repair | down 14%, no loss in code quality | 720 runs |
| Requirements flagged by an enforced design check | all 149 repaired | 720 runs |
| Failure of items the check did not flag | 6.8%, against 5.1% with no check | same trial |
| Second officer with the same checklist | questioned under 5% of approvals, blocked 0% of missed attacks | FlowBench-100, 90 runs, 9,000 evaluations |
| Same model family in both seats | 87% to 100% of missed attacks passed through | early tests |
| Sentinel persona | rubber-stamping down 72% | Gemini as second officer |
| Gemini 3.8 first, Claude Opus 5 second | 85% of contracts settled without a person | best balance of the pairs tested |
| Planted faults found by 20 identical workers | 0 of 12 | controlled builds, 150 in total |
| Same, coordinated team with all four measures | 12 of 12, and 255 hidden checks passed | same |
| Three agents in a free group chat | 26 hours without a working build | one run; the coordinated system took 24 hours |

## Limits
The authors say that their repositories are self-contained Python, that the mutation gain comes from 6 tasks and still has to be repeated on all 18 SWE-bench jobs, that subtly reworded specifications can mislead their error tracing, and that their inspector itself lacks a sandbox.

**Our caution:** Google tests partly its own models, and the post is a summary of a longer report. Several measures were added together in the final builds, so the 12 of 12 cannot be credited to one of them. Twelve planted faults are few. The article calls agreeable training the cause of rubber-stamping, but presents that as a theory. No token or money costs are given, although mutation testing and extra reviewers cost both.

## Use it
- **Grade against tests the builder never saw,** kept where it cannot read them, whenever nobody will read the code.
- **Feed surviving mutants back for two rounds at most,** for code whose tests the agent wrote itself.
- **Give a reviewer a different model or a disagreeable brief,** and measure how often it overturns the first one. A reviewer that never does is decoration.
- **Do not read "not flagged" as "fine".** Unflagged items failed more often once a check existed.
- **Reject fake test doubles and broken old tests at the merge point,** in code, not in the prompt.
- **Start with one lead and three or four roles,** and keep standing rules in a file that is read again at each stage.

## Quotes
> Put the gate in the line and you get a repair.

> Adding a second reviewer doesn't guarantee a second opinion if both agents are trained to agree.

## Related
- [Harness engineering](harness-engineering.md) relies on agents reviewing agents, which this study found weak when both think alike.
- [Human oversight of AI research](human-oversight-of-ai-research.md) shows the same gap between an agent's summary and what it did.
- [Which ADK runtime control to choose and when](which-adk-runtime-control-to-choose-and-when.md) covers limits on loops and spending.
