---
title: "How Block orchestrates Claude Fable across thousands of pull requests"
authors: "Anthropic, interview with Bradley Axen (Block)"
publisher: Anthropic
date: 2026-10-08
url: https://claude.com/resources/articles/how-block-orchestrates-claude-fable-across-thousands-of-pull-requests
kind: article
theme: harness
source: an/how-block-orchestrates-claude-fable-across-thousands-of-pull-requests
read: full
---

# How Block orchestrates Claude Fable across thousands of pull requests

**In one line:** Block lets an expensive model plan a large code migration and direct dozens of cheaper models that do the edits, while people keep the merge to main and two people approve every deploy.

## Abstract
This is an interview with the head of AI capabilities at Block, the company behind Square and Cash App. He describes code migrations of hundreds to thousands of pull requests in which Claude Fable 5 plans and coordinates, Opus and Sonnet carry out the tasks, and an engineer steers. He also explains how Block chooses models, why it treats effort level as part of the model choice, and which actions agents may never take alone. The account is useful as a picture of practice in a large company. It contains no measured quality, cost or failure figures.

## Problem
Company-wide migrations touch many repositories and millions of lines. People had to coordinate them, because models could manage only one or a few pull requests at a time, and in 2025 such attempts rarely worked. Meanwhile more code is shipped than before, so technical debt also grows faster. And when every employee has the strongest model, it is easily wasted on trivial work.

## What they did

### Strong planner, cheaper workers
A human engineer steers. Fable does the design work first: data models, API specifications, algorithms. It then directs up to dozens of sessions with smaller models such as Opus or Sonnet, which edit files and run tests. One migration may merge about a thousand pull requests. Early results, according to Axen, show that a larger share of tokens goes to the cheaper models without a loss of quality. He calls this the first time in the company's work on code that using the strongest model for everything was not the right answer.

### A shared workspace
The work runs in **Buzz**, Block's open-source workspace, where people and agents share channels and threads. Tools built around one conversation do not suit a person who works with 45 agents at once. Buzz makes the progress of the whole group visible.

### Agents that maintain the code base
On a code base of around a million lines, agents run daily or weekly over everything and ask what should be cleaned up or merged. This is meant to balance the higher speed at which new code arrives.

### Choosing model and effort
Technical staff have full access to the strongest models. To limit waste, Block is building an automatic selector that suggests a model for each task. Axen says that a model at `xhigh` effort and the same model at medium behave like two different models, and that a strong model on low can beat another on `xhigh`. Block therefore tests every combination of model and effort for each use case and turns the result into a simple default. Experts may deviate from it.

### What agents may and may not do
- **Never alone:** merging to main, deploying to production and related changes such as feature flags. Code must pass security checks, and two people must approve a deploy.
- **Freely:** opening pull requests, reviewing code, and querying logs and analytics databases. Blocking these would cost more than it protects.
- **Outside the model:** many guardrails are cheap checks in the tools people use, sometimes just a regular expression, and increasingly small classifiers.
- **Secure by default:** network access follows a list of what is allowed, not of what is forbidden. Axen expects a move to remote workstations, because they are easier to secure and have more room for the files that agents leave behind.
- **Inside the model:** Block relies on Claude's training and Anthropic's safety classifiers for the many everyday actions it does not block. In its tests Claude refused to work around the two-person approval, and this is part of its benchmarks.

### Knowledge that belongs to the company
Individuals collect skills on their own laptops. Axen sees maturity as the point at which this knowledge sits in a shared system, so that every agent run starts with the best available context.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Agents one person may work with at a time | 45, given as an example | Block, interview statement |

Other quantities are given only in words: about a thousand merged pull requests in one migration, several thousand in the largest, up to dozens of worker models per orchestrator, and a code base near a million lines. No quality, cost or duration was measured in the text.

## Limits
- Axen says that Block is not ready to let language models change production without people.
- Other models have come closer to Fable since its release, so the choice of model is not fixed.
- The automatic selector was still being built.

Our caution: this is a customer interview published by the vendor. The statement that quality did not fall has no method, no baseline and no numbers. Failed migrations, rework, review time and total cost are not mentioned. If a thousand pull requests need human approval, the reviewers may become the slowest part, and the interview does not say how that is handled. How the orchestrator keeps its state across sessions, and what happens when a worker fails, is not described.

**How it relates to other pages.** The article on folding subagents, published two weeks later, warns against many subagents. The two are compatible: migrations divide into independent pieces with a clear result, which is one of the cases where that article still recommends them. The February 2026 compiler project reached a similar scale without any orchestrator, relying on tests and lock files.

## Use it
- Use the strongest model for design and task division and cheaper ones for edits and tests, when a job splits into many independent, testable pieces.
- Benchmark model and effort level together for each use case, and publish one default instead of leaving the choice to each user.
- Keep irreversible steps (merge, deploy, feature flags) outside the agent's permissions and enforce that in the platform, not in the prompt.
- Test whether your agent will try to get around your approval step when asked, and repeat the test for each new model.
- Schedule a regular maintenance run over the whole code base if agents raise the amount of new code.
- Move useful personal skills into a shared, owned library so that every run starts with them.

## Quotes
> A human engineer steers, and Fable focuses on the higher-level design work

> We always leave merges to main and deploys to production up to people

> I don't think of effort levels as a spectrum you walk along.

## Related
- Building effective human-agent teams, linked for Buzz: https://claude.com/blog/building-effective-human-agent-teams
- Claude Fable 5 announcement, linked for the safety classifiers: https://www.anthropic.com/news/claude-fable-5-mythos-5
- When to fold subagents into your main agent loop, listed below the interview: https://claude.com/resources/articles/building-agents-when-to-fold-subagents-into-your-main-agent-loop (note: building-agents-when-to-fold-subagents-into-your-main-agent-loop)
- Building a C compiler with parallel Claudes, compared above (not linked from this page): https://www.anthropic.com/research/building-c-compiler (note: building-c-compiler)
