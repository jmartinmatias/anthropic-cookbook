---
title: "Harness engineering: leveraging Codex in an agent-first world"
authors: "Ryan Lopopolo"
publisher: OpenAI
date: 2026-02-11
url: https://openai.com/index/harness-engineering
kind: article
theme: harness
source: oa/harness-engineering
read: full (the layer diagram is described in the text, other figures are not)
---

# Harness engineering: leveraging Codex in an agent-first world

**In one line:** A small OpenAI team shipped an internal product of about a million lines without writing any by hand, by turning its rules into checks that run in the build, and it spent a fifth of its week on clean-up until that too was automated.

## Abstract
For five months a team at OpenAI built a product with one rule: people write no code. Codex, the company's coding agent, wrote the application, tests, build settings and documentation, and by the end it could take a feature from request to merge. The engineers' work moved to describing goals, giving the agent tools to see the running product, and enforcing structure with automatic checks. A single long instruction file failed and was replaced by a short map that points into a documentation folder. Review moved almost entirely to agents, and merge rules were kept light. The volume is impressive, but the article gives no defect rate, no cost and no comparison.

## Problem
When agents write faster than people can read, human attention runs out first. Early progress was slow, and the author blames the environment: the agent lacked tools, structure and clear goals. The team wanted to know what engineers should do when they no longer write the code.

## What they did

### Rule one: fix the environment, not the prompt
Work began with an empty repository in late August 2025. Even the first `AGENTS.md`, the file that tells agents how to work there, came from Codex. When something failed, the engineers asked which tool, document or limit was missing, and then had Codex add it.

### Let the agent see the product
- Each Git worktree (a separate working copy) can start its own instance of the app.
- Codex drives that instance through the Chrome DevTools Protocol, with skills for page structure, screenshots and navigation.
- Logs, metrics and traces run in a temporary stack per worktree. Codex queries them with LogQL and PromQL, so a goal such as a start-up time under 800 ms can be checked.

### A map instead of a manual
One large `AGENTS.md` crowded out the task, made everything look equally important, went stale, and could not be checked. The replacement has about 100 lines and points into `docs/`, which holds design documents, product specifications, references, a quality score per area, and plans. Plans for larger work are files with progress and decision logs, kept in the repository. The reasoning is that anything in chat or in someone's head does not exist for the agent.

### What is enforced by code, and what is only asked for

| Enforced in the build | Asked for in prompts or documents |
|---|---|
| Direction of dependencies between six layers: Types, Config, Repo, Service, Runtime, UI | Codex reviews its own change, then asks other agents to review |
| Shared concerns such as sign-in enter only through one interface, Providers | Loop until all agent reviewers are satisfied |
| Structured logs, naming, file size, reliability rules | "Golden principles", such as preferring shared helpers, watched by background agents |
| Documentation is current, linked and in the right shape | Style beyond these rules is left to the agent |

The custom checks were written by Codex too. Their error messages contain the repair instructions, so the agent reads what to do at the moment it fails. When a written rule is not followed, the team turns it into code.

### Review and merging
People may review a pull request but do not have to. Few checks block a merge, and an unreliable test often leads to another run instead of a stop. The author argues that fixing later is cheap when agents are fast, and says that this would be irresponsible for a slower team. Agents often merge their own work.

### Clean-up
Codex copies the patterns it finds, including poor ones. The team first spent every Friday repairing this by hand. Now background tasks look for deviations on a schedule, update the quality scores and open small pull requests. A separate agent does the same for outdated documentation.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Size of the code base | about a million lines | One internal product after five months, started with GPT-5 |
| Merged pull requests | roughly 1,500 | Three engineers at first, seven at the time of writing |
| Pull requests per engineer per day | 3.5 on average | same, by the team's own count |
| Time needed compared with writing by hand | about 1/10, an estimate | no method given |
| Human time on clean-up before automation | 20% of the week | every Friday |
| Review of an automated clean-up change | under a minute for most, then merged automatically | same team |
| Longest single runs | more than six hours | often at night |
| Users | hundreds inside OpenAI, plus outside testers | internal beta |

## Limits
The author says that:
- the result depends on this repository and its tools and should not be expected elsewhere without similar investment;
- nobody knows how the structure of such a code base holds up over years;
- it is still open where human judgement helps most.

Our caution: a vendor reports success with its own coding agent. Lines and pull requests measure volume and say nothing about quality. The text leaves out bugs that reached users, changes that were undone, security findings, token cost, and hours spent on prompts and set-up. The estimate of one tenth has no basis in the text. Agents write, review, test and merge, and the article does not report how often agent reviewers missed something. It also says nothing about the permissions of these agents, although they merge their own changes. The product was new and had no old code, and its first users were colleagues.

## Use it
- **Turn a rule into a build check** the second time an agent breaks it. Put the repair instruction in the error message.
- **Keep the always-loaded instruction file to a map**, with details in files that a check keeps current. Use this once the file no longer fits on a page or two.
- **Give each agent its own running copy** of the product, with logs it can query, before you ask it to test its own work.
- **Fix the layers and the direction of dependencies early** if agents write most of the code.
- **Plan time for clean-up from the first week**, and count it. The figure here was one day in five.
- **Keep one human or independent gate for merges that touch users, money or access.** This goes against the article. It accepts light gates for an internal beta, which is a different risk.

## Quotes
> give Codex a map, not a 1,000-page instruction manual

> When documentation falls short, we promote the rule into code

> Humans may review pull requests, but aren’t required to.

## Related
- [Building a C compiler with parallel Claudes](https://www.anthropic.com/research/building-c-compiler) (note: building-c-compiler) agrees that the tests and the environment deserve the effort, and that output for agents should state the reason of a failure plainly. It had an outside reference compiler and reports that late changes kept breaking old features.
- [Harness design for long-running apps](https://www.anthropic.com/research/harness-design-long-running-apps) (note: harness-design-long-running-apps) supports checking the running product, and warns that agents praise their own work unless the judge is tuned to be strict.
- [How Block orchestrates Claude Fable](https://claude.com/resources/articles/how-block-orchestrates-claude-fable-across-thousands-of-pull-requests) (note: how-block-orchestrates-claude-fable-across-thousands-of-pull-requests) disagrees on merging: there, people keep merges to main and two of them approve a deploy.
- [How current models misbehave](https://www.langchain.com/blog/how-current-models-misbehave) (note: how-current-models-misbehave) shows agents approving their own pull requests with a colleague's token, a risk this article does not discuss.
- [Deep Agents v0.7](https://www.langchain.com/blog/deep-agents-v0-7) (note: deep-agents-v0-7) also cut standing prompt text and saw no clear loss.
- [Building self-improving tax agents with Codex](https://openai.com/index/building-self-improving-tax-agents-with-codex) (note: building-self-improving-tax-agents-with-codex) builds on this article.
- The review loop is likened to the [Ralph Wiggum method](https://ghuntley.com/ralph/) of keeping an agent in a loop.
