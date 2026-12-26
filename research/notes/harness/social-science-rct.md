---
title: "Can coding agents accelerate social science?"
authors: "Thomas Lyttelton, Maxim Massenkoff and Nathan Wilmers"
publisher: Anthropic
date: 2026-12-07
url: https://www.anthropic.com/research/social-science-rct
kind: paper
theme: harness
source: an/social-science-rct
read: full web version (the working paper itself was not read)
---

# Can coding agents accelerate social science?

**In one line:** Giving researchers a coding agent for two months made them start more projects, but after six months they had not finished more papers or better ones.

## Abstract
Most claims about productivity with agents come from people who chose to use them. This study assigned access by lot. Four hundred social scientists who did not use coding agents got two months of Claude Max, 560 others got nothing, and both were followed for six months. The group with access used AI more for data work and started 14% more projects. It did not submit or post more papers, and an automatic grader saw no difference in quality. Researchers who had taken up agents on their own did produce more and better, but they were not assigned by lot. The authors conclude that coding was not the main bottleneck.

## Problem
Early users of a tool differ from everyone else, so comparing them with others says little about the tool. The authors know of no earlier trial that gave researchers lasting access and followed their real work.

## What they did

### The people
1,208 quantitative social scientists in the United States and Canada, recruited by email. Of these, 248 already used coding agents. They were followed but not assigned. The other 960 were split by lot.

### The treatment
Two free months of Claude Max with Claude Code, worth $200, from March 2026. No training or new way of working is described.

### The measurements
- Surveys at the start, after three months and after six months. At six months 82% of the treated group, 79% of the control group and 70% of the early adopters answered.
- Projects started, and papers submitted or posted, as reported by the participants.
- Quality and effort of a recent paper, scored by Claude Opus 5.5. Quality is the mean of six ratings, among them the importance of the contribution, the research design and whether the claims match the evidence. The score was compared with journal placement and career stage and pointed the same way.
- Outcomes and statistical models were registered beforehand. The questions about opinions were not, and the authors call those results exploratory.

### What the participants used it for
Data cleaning, analysis, checks of robustness and revising. Hardly anyone in either group used AI to find ideas. The largest obstacles they named were getting suitable data and writing the paper, and there the treated group used AI no more than the control group did. The early adopters did.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Empirical projects started | 14% more than the control group | 400 treated, 560 control, six months |
| Papers submitted or posted | No significant difference | Same |
| Quality and effort scores | No better or worse than the control group | Graded by Claude Opus 5.5 |
| AI used for data cleaning | 34% against 25% | Treated against control |
| AI used for analysis | 42% against 35% | Same |
| AI used for robustness checks | 39% against 28% | Same |
| Regular use of a coding agent in October | 46% of the treated group | Months after free access ended |
| Paid for Claude Max afterwards | 31% against 14% | Treated against control |
| Adoption without the study | 20% in March, 40% in October | Untreated participants, weighted |
| Early adopters | More projects, more papers, higher scores | 248 people, not assigned by lot |

## Limits
Six months is short for papers, so gains may still come. The sample had agreed to an experiment with a Claude account and is probably keener than the profession as a whole. The measures of quality leave out some aspects, as the authors say.

**Our caution:** Anthropic paid for the accounts and employs one of the authors, though the main result does not flatter the product. Output is self-reported. The grader is an Anthropic model. A null result with these numbers means that no large effect was found, not that there is none. The page gives no confidence interval in the text for the two main outcomes. The tools changed a great deal between March and October.

## Use it
- **Find the slowest step before buying or building an agent.** If the wait is for data, a decision or a text, faster code will not shorten it.
- **Count finished work, not started work,** when you judge an agent. Here only the second number rose.
- **Give people a changed way of working together with the tool.** Access alone moved them to the nearest use, which was coding.
- **Keep a comparison group** when you introduce agents in a team. The volunteers will look good in any case.
- **Point agents at the stated bottleneck,** for example at gathering public data or sorting a large body of text, which the authors name as the more promising uses.

## Quotes
> realizing the full potential of these tools likely requires substantial changes in scientific workflow, rather than automating individual coding tasks

## Related
- [How AI is changing AI research](ai-changing-ai-research.md) finds the same narrowing between spending and finished work inside Anthropic.
- [Human oversight of AI research](human-oversight-of-ai-research.md) looks at what researchers know about their agents' choices.
