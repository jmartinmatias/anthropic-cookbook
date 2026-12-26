---
title: "Self evolving AI in practice: Six emerging enterprise patterns"
authors: "Anant Nawalgaria, Sri Gourisetti, Douglas Gebert, Ashish Chauhan, George Rooney, David Stone, Juan Bustos, Ivan Nardini"
publisher: Google
date: 2026-12-18
url: https://developers.googleblog.com/self-evolving-ai-in-practice-six-emerging-enterprise-patterns/
kind: article
theme: harness
source: gg/self-evolving-ai-in-practice-six-emerging-enterprise-patterns
read: full (seven figures and at least two result tables have no values in our copy)
---

# Self evolving AI in practice: Six emerging enterprise patterns

**In one line:** Google lets a search program rewrite skills, detection rules and planning code, but trusts a rewrite only after it wins on cases the search never saw, because one unchanged skill scored anywhere from 47% to 68% on the same benchmark.

## Abstract
The article describes six places where a system may improve itself while an offline loop, separate from the working agent, proposes and tests the changes. AlphaEvolve, Google's program that lets a model rewrite code and keeps the best versions, does the rewriting in the first three. Two security tests give usable numbers: a detector for Windows attacks and a checker for cloud configurations both rose far above weak starting rules on separate test cases. In a harness prototype, the last gate rejected a candidate with a much higher score because it skipped a required step. The other three patterns are designs without results. The introduction promises little or no human involvement, yet in most of the six people approve or steer.

## Problem
Hand-written harnesses, detection rules and playbooks go stale, and people repair them by trial and error. An automatic search is faster, but it can learn the test, exploit a fault in the simulator, or gain points by dropping a safety step.

## What they did

### What changes, what holds it back, who decides
| Pattern (the second covers two projects) | What the loop changes | Gate | Who approves |
|---|---|---|---|
| Harness | Instructions, skills, tool code and descriptions, settings; the model stays fixed | Fresh cases, then sealed cases with limits on harm | Human review before rollout is advised; not stated for the prototype |
| Sports tracking | Decoders, a filter, ways to combine signals | Locked unseen games with added sensor noise | An engineer steers between rounds |
| Air cargo | The planning algorithm; Gemini also rewrites the goals for the next round | Unseen cases and a repeatability check, which pick the winner | No person named |
| Security | Detection rules, firewall and access policies, checking code | Attacks, normal traffic, unit tests, compliance checks | Engineers, before deployment |
| Marketing | Rule cards learned from specialists' edits | Comparison with a fixed baseline on held-out briefs; scan by Model Armor | Specialists switch rules on or off |
| Sales | Rules for one customer segment, packaged as skills | Replay of single past turns, synthetic buyers, release by segment | "Approved rules", approver not named |
| Knowledge graph | Its own links and grouping rules, at each refresh | A privacy filter and a log for later review | Nobody beforehand; users correct by pinning files and changing links |

### The harness prototype
- The team marks which parts may be edited, and the rest is locked. Google's skill optimiser does this with `EVOLVE-BLOCK` markers in a `SKILL.md`.
- Candidates work in a simulated business with mock data and tools. A model from another family plays the customer, and code grades the final state.
- Three gates follow: beat the current version on the same batch, win again on fresh cases, then pass one final test on sealed cases with ceilings on harm fixed in advance.

### Advice on the loop
- **Keep rejected edits and the reason.** WikiSkill has unchangeable traces, a wiki that only grows, and skills that can be reverted.
- **Record each step**, with OpenTelemetry or Harbor's trajectory format ATIF, and group similar failures.
- **Weigh several goals together** (accuracy, time, tokens, cost, violations), for example with the optimiser GEPA.
- **Block cheating.** Cargo candidates run in a locked process on shuffled identifiers and altered data, and a frozen ledger counts. In the sports project an earlier automatic method had exploited a one-frame simulator bug.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Spread of one unchanged skill | about 47% to 68% | 20 measurements, 89 tasks of Terminal-Bench 2.0; model not named |
| Skill rewritten by AlphaEvolve | about 5% above a hand-written skill, which equalled no skill | Terminal-Bench 2.0; number of runs not given |
| Rejected harness candidate | 23 points above a 64% baseline, but a required escalation skipped in 1 of 30 cases | Card dispute agent for a fictional bank, 100 sealed cases, October 2026 |
| Windows attacks caught by the starting rule | 9 of 30 (30.0%) | 30 attacks kept for the final test |
| Same, evolved detector | "nearly tripled"; password theft 2 of 7 to 6 of 7, defence evasion 2 of 10 to 8 of 10, lateral movement 1 of 6 to 5 of 6 | same attacks, after 30 rounds |
| Terraform flaws, first rewrite | 86.9% caught, 6 of 52 safe files wrongly flagged | 113 practice configurations |
| Same, after 29 rounds | 60 of 61 caught, 0 of 52 wrongly flagged | same practice set |
| Terraform flaws on separate files | from 26 of 121 (21.5%) to more than four times as many | 206 configurations, 121 flawed and 85 safe |
| Cargo container slots | over a fifth fewer, within about 10% of the theoretical limit on a multi-month schedule | Three runs, well under $100 of computing |

## Limits
The authors call the sales pattern design guidance without measured results. In the tracking project breakthroughs needed an engineer, and video review found four hidden bugs after the automatic search had ended.

Our caution: Google describes its own products and customers.
- **The 5% gain is smaller than the noise reported a few paragraphs later.** Without the number of runs it is not evidence.
- **The starting points were weak.** The Windows rule looked for four fixed strings. The rejected bank candidate gained partly by restoring rules the first harness lacked.
- **False alarms on the final security tests are not in our copy.** Without them, more detections prove little.
- **Practice and test cases came from the same libraries**, so attacks from elsewhere may be missed.
- Computing cost is given only for cargo, and how often people rejected a candidate is never reported.
- Savings in review hours and recovered cargo are only potential.

## Use it
- **Measure your unchanged harness many times first**, and accept only gains larger than that spread.
- **Split the cases three ways** when a program proposes changes: one set to search on, fresh ones to confirm, sealed ones used once.
- **Set a ceiling for each harmful act before the search starts**, and let it overrule the average score.
- **Lock the grader, the rules and the ledger**, and mark the parts that may change.
- **Keep a person at release.** The article gives no evidence that leaving this step out is safe.

## Quotes
> all with little to no human intervention

> so one run could not rank two candidates

> When a candidate reaches the target score, engineers review and approve it before deployment

## Related
The article builds on "Project Chrysalis, Part 1" and names AutoHarness, Meta-Harness, MemEvolve, ACE, SafeEvolve, AGrail, AgentEvolver and Dream-RSI, without links in our copy. Library notes:
- [RSIBench](arxiv-2612.41450.md) agrees on noise: one unchanged harness started between 33 and 67, and 5 of 21 accepted runs did not rise on new tasks.
- [Agentic Harness Engineering](arxiv-2604.25850.md) shows what happens without sealed cases: 7.3 points gained on the tasks used, 0.4 on others.
- [Self-improving tax agents](building-self-improving-tax-agents-with-codex.md) keeps engineers at the release step, but has no held-back set.
