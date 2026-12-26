---
title: "LegalOn halves Codex costs while maintaining development speed"
authors: "OpenAI"
publisher: OpenAI
date: 2026-10-08
url: https://openai.com/index/legalon-halves-codex-costs
kind: article
theme: harness
source: oa/legalon-halves-codex-costs
read: full (customer story; the closing links to other stories were skipped)
---

# LegalOn halves Codex costs while maintaining development speed

**In one line:** A company that had given every developer its strongest setup in fast mode cut its estimated daily cost by about 65% with three measures together: a model per kind of task, fast mode off by default, and budget caps.

## Abstract
LegalOn Technologies, a maker of AI software for legal work, first let its developers use GPT-5.5 in Fast mode without limits. When the yearly budget was at risk, a central team wrote rules for choosing among three newer models, switched Fast mode off by default and set caps per department, group and person. OpenAI reports a cut of about 65% in estimated daily cost with development speed unchanged. The division of work between the models is specific enough to copy. The figures are weak: the baseline was the most generous setup possible, cost is an estimate, and no measure of speed or quality is given.

## Problem
Unlimited use of the strongest model would have gone past the annual budget. A general restriction could have cost the productivity that AI had brought. The company needed to spend less where it did not matter.

## What they did

### A model for each kind of task
A central group, the AI-powered Development CoE (AID CoE), tests models, watches usage and writes guidance. Managers pass it on, and each engineer chooses. The rule is to begin with a light model and move up as the task gets harder.

| Model | Used for |
|---|---|
| GPT-6 Luna, the lightest | Writing code to clear requirements, mostly as a subagent; everyday automations; simple analysis |
| GPT-6.1 Sol | Standard design, routine analysis and documents; work that must finish sooner than Luna would manage |
| GPT-6 Astra, the most capable | Architecture, complex analysis and documents; directing the other agents |

The lightest model is therefore not chosen for speed. Work that has to be quick goes to the middle one.

### Fast mode off by default
Fast mode became an exception that people request when they need it. Some feared slower work. Teams answered by running tasks in parallel.

### Budgets that differ by business
- Administrator settings limit monthly use per department and person, and the central group adjusts the limits.
- The established legal product was asked to become up to about 20% more efficient.
- New products received generous budgets, because reaching the market quickly mattered more there.

### A better measure of value
The company says faster development does not prove value for customers. It can see the cost of single tasks, but not of a finished feature. It is building a measure that takes one feature release as the unit and sets the AI cost against what the release brings customers. The data pipeline was not finished at publication.

### Next steps
A shared knowledge base will collect which combinations of models work for design, implementation and review. AI skills already count in hiring.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Estimated daily cost | about 65% lower | LegalOn, reported by OpenAI; GPT-5.5 before, GPT-6 and 6.1 models after; number of users, period and amounts not given |
| Cost in the established business | 20% lower on the results panel; "up to approximately 20%" as a request in the text | LegalOn; not clear whether it was reached |

Development speed is said to have been maintained. No figure supports this.

## Limits
The story names no weakness in the result. It does say that the return on the spending is not yet known.

Our caution:
- **This is a customer story published by the vendor** whose models and coding tool it describes. It leaves out the number of developers, tokens, amounts of money, the period, and how speed and quality were judged.
- **The three headline figures do not match.** The title says halved, the subtitle and the panel say 65%, and the 20% appears once as a result and once as a target.
- **The cause is unclear.** One passage credits model choice, restrictions and budgets together. Another credits the choice of models alone. Caps can also lower the bill simply by stopping work.
- **The baseline flatters the result.** Everyone had one strong model in Fast mode without limits. A team that already mixes models will save less.
- Costs moved to people are not counted: choosing a model, asking for exceptions, supervising parallel tasks and correcting weaker output.

## Use it
- **Switch the fast tier off by default** and allow it on request. It is the simplest of the three measures to reverse.
- **Send clearly specified implementation to the lightest model as a subagent**, and keep the strongest for design and coordination.
- **Try a middle model when time matters.** The lightest one may take longer to finish.
- **Change one thing at a time** and record cost, finished tasks and corrections for each, so that you know which change saved money.
- **Set caps by the stage of the product**, with a named person who can raise them quickly.
- **Track cost per finished feature or merged change**, not only per task.

## Quotes
> the total cost of a complete piece of work—a feature release—often remains a black box

> What we really want to understand is whether that faster development actually translates into value for customers.

> Excessive restrictions through rules and budgets can undermine an organization's momentum.

## Related
- [Second frontier of intelligence](second-frontier-of-intelligence.md) agrees that a cheaper mix can work, with better evidence: routing on the first message cut the average cost per thread by 42%, and the team also scored completion and how often users had to correct the agent.
- [How Block orchestrates Claude Fable](how-block-orchestrates-claude-fable-across-thousands-of-pull-requests.md) describes the same division, a strong planner with cheaper workers, also as a vendor's customer story without figures on quality.
- [MiniMax Code](arxiv-2612.13801.md) measured it: a strong coordinator with cheap workers cost 0.23 to 0.45 times as much as with strong workers, with quality of 0.676 to 0.689 against 0.700. The strong model working alone was not shown.
- [Responses API for long runs](docs-responses-long-runs.md) shows a limit: subagents inside one API request all use the same model, so this split has to be built in Codex or in your own code.
