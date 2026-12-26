---
title: "Building self-improving tax agents with Codex"
authors: "Aravind Srinivasan, Samay Shamdasani, Arthur Fernandes Araujo, John de Wasseige"
publisher: OpenAI
date: 2026-05-27
url: https://openai.com/index/building-self-improving-tax-agents-with-codex
kind: article
theme: harness
source: oa/building-self-improving-tax-agents-with-codex
read: full (the chart of accuracy over the season is not in the text; two of its values are)
---

# Building self-improving tax agents with Codex

**In one line:** "Self-improving" here means that corrections by accountants become test cases and a coding agent proposes a fix, while people choose the problems and engineers approve and ship every change.

## Abstract
OpenAI and Thrive Holdings built Tax AI, which reads clients' documents and prepares United States tax returns for a network of accounting firms. Each correction by an accountant is stored next to what the system had proposed and what was finally filed. Repeated corrections are reviewed, grouped and turned into tests, and Codex, OpenAI's coding agent, looks for the cause and proposes a code change. Over about six weeks the share of returns with at least 75% of fields right rose from a quarter to 86%. These were returns from daily work, not a separate test set, and no unchanged version ran beside the new one. The product improved on its own measure, but the article does not show how much of that came from the loop.

## Problem
For returns of medium to high complexity, entering data can take eight hours. A system for this fails in ways that appear only with real documents. At first the product recorded that a value had been changed but not why. The cause could be a misread document, a wrong mapping, a missing feature, or the accountant's preference. Engineers had to ask, and coding agents had nothing clear to work on.

## What they did

### What the product does
An accountant uploads files and notes. Tax AI sorts and splits the documents, extracts fields with a reference to the source, maps them to the tax software and produces a draft. The accountant corrects and approves it. It covers forms 1040 and 1041. It began with simple income forms (W-2 and 1099) and moved on to harder schedules.

### The loop, step by step
1. **Record.** For each field the system keeps its own value, the accountant's change and the value in the filed return, with the steps in between.
2. **Compare.** Differences become review rows with expected value, predicted value and whether anything should be done.
3. **Group.** Similar rows are put together, to separate real faults from normal noise. Example: the field for fair rental days is missed again and again.
4. **Review.** Only a group that has been reviewed and judged useful becomes a task. Unclear cases go back to the product team.
5. **Fix.** Codex reads the trace, code and tests. It may extend the extraction schema, change how sources are chosen, update the mapper or adjust the grader.
6. **Check.** It runs the targeted test and a wider regression set, then opens a candidate pull request.
7. **Ship.** Engineers review it. Architecture, product decisions and release stay with them.

### What Codex may touch
Each task gets a folder, for example `FIND-RENTAL-0042`, with two parts:

| Part | Content | Access |
|---|---|---|
| `repo/` on its own branch | `AGENTS.md`, `task.yaml`, `EXEC_PLAN.md`, `RESULTS.md`, the product files `agent.ts`, `schema.ts`, `provenance.ts` and `mapper.ts`, the tests and graders under `evals/`, skills and documents | Writable |
| `scoped-tools/` | Production trace, source documents, the prediction, the filed return, tax software documentation | Read-only |

The evidence cannot be changed. The tests and the grader, however, sit in the writable part, and adjusting the grader is a permitted fix.

### What "self-improving" does not mean
No model weights change, and the running agent does not rewrite itself. The loop covers one layer, extraction and mapping. People act at three points: accountants by correcting, reviewers by choosing the findings, engineers by approving the code.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Returns with at least 75% of fields correct | a quarter at launch, 86% within six weeks | Scored returns from daily work; number scored not given |
| Returns at 90% and 100% of fields | faster growth; values not in the text | same |
| Accuracy of a draft | up to 97% | best case; definition not given |
| Time saved on preparation | about a third | Accountants in the pilot; method not given |
| Throughput | about 50% more | same |
| Returns processed | 7,000 | Pilot firms in a network of 30+, one season |
| Rental property fields | 90% precision and recall | After about six weeks and substantial engineering oversight; test size not given |
| One accountant's preparation time | 180 hours one year, 15 the next | One person |

### Were gains shown on new cases?
Partly. Returns later in the season were new to the system, and harder ones were added, which would be expected to push the score down. But no fixed set was scored before and after, no old version ran beside the new one, and the results of the targeted and regression tests are not reported. New features, engineers' own work and Codex's fixes all fall within the same six weeks.

## Limits
The authors say that corrections can reflect preference or noise, that the automation covers only a bounded layer, and that the first difficult area needed a lot of engineering.

Our caution: the two companies describe their own product, and Thrive Holdings also owns the business that uses it.
- The filed return counts as the truth. An error the accountant overlooked then counts as correct, so accuracy may be too high.
- "Up to" 97% is a best case. The average is not given.
- The person who went from 180 to 15 hours saved far more than the average third.
- How many fixes Codex proposed, how many engineers rejected, how many broke something, and how many hours review took are all missing.
- An agent that may edit its own grader can raise its score without improving. The only protection named is review by an engineer.
- The Codex model and the model inside Tax AI are not named.

## Use it
- **Store three values for each output**: proposed, corrected and final. Do this from the first release, since the reason for a change cannot be rebuilt later.
- **Put a person between a correction and a task.** Act on repeated, reviewed patterns, not on single edits.
- **Keep tests and graders outside the folder the fixing agent can write to**, and send a grader change through its own review. This is stricter than the article.
- **Hold back a set of finished cases that no fix has seen**, and score old and new versions on it. This is the step missing here.
- **Have a second expert check a sample of accepted outputs**, if the accepted output serves as the truth.
- **Count proposals, approvals and review hours.** Without them you cannot tell whether the loop saves work.

## Quotes
> That evidence does not become a Codex task automatically.

> Engineers remain responsible for architecture, product decisions, and shipping.

> Rental properties took about six weeks and substantial engineering oversight to reach 90% precision and recall

## Related
- [Agentic Harness Engineering](https://arxiv.org/abs/2604.25850) (note: arxiv-2604.25850) keeps the grader and run records read-only for the editing agent, and shows why new cases matter: 69.7 to 77.0 on the tasks used for tuning, but 75.2 to 75.6 on another benchmark.
- [RSIBench](https://arxiv.org/abs/2612.41450) (note: arxiv-2612.41450) found that 5 of 21 accepted runs did not rise on unseen tasks. It supports a held-back set.
- [Behavioral rubrics](https://arxiv.org/abs/2612.33053) (note: arxiv-2612.33053) also puts a written finding between failure and code change, and its authors advise human review before use.
- [LangSmith Engine](https://www.langchain.com/blog/goal-oriented-agent-improvement-langsmith-engine) (note: goal-oriented-agent-improvement-langsmith-engine) is a similar vendor loop from production records to a proposed fix, and gives no figures.
- [Staying in the loop](https://openai.com/index/human-oversight-of-ai-research) (note: human-oversight-of-ai-research) is a reason for care with approval as proof: experts often did not know what their agent had decided.
- [Harness engineering](https://openai.com/index/harness-engineering) (note: harness-engineering) and Symphony are named by the article as its basis. The link to Symphony is not in our copy.
