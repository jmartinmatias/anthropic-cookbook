---
title: "Harness design for long-running application development"
authors: "Prithvi Rajasekaran"
publisher: Anthropic
date: 2026-03-24
url: https://www.anthropic.com/research/harness-design-long-running-apps
kind: article
theme: harness
source: an/harness-design-long-running-apps
read: full (videos and screenshots are only described in the text)
---

# Harness design for long-running application development

**In one line:** Give the judging of work to a separate, sceptical agent that uses the running product, and remove every other part of the harness, one at a time, once a newer model no longer needs it.

## Abstract
The author wanted Claude to design good web pages and to build whole applications without human help. The method borrows from adversarial networks: one agent produces, another grades against written criteria and sends the work back. For full applications a planner is added in front. With Opus 4.5 a full run took 6 hours and $200, compared with 20 minutes and $9 for one agent, but the central feature worked only in the full run. When Opus 4.6 arrived, the author removed the division into sprints and most of the checking, and built a music program in just under four hours for about $125. The evidence is a few single runs judged by the author.

## Problem
Two failures had survived earlier harness work. First, models lose the thread as the context window fills, and some, notably Sonnet 4.5, wrap up early when they believe the limit is near ("context anxiety"). Second, agents praise their own work. This is worst for design, where no test says pass or fail, but it also occurs in tasks with checkable results.

## What they did

### Two ways to handle a full context
**Compaction** summarises earlier turns, and the same agent goes on. **A context reset** starts a fresh agent with an empty window and a written handoff containing state and next steps. The reset cures context anxiety but adds orchestration, tokens and delay, and it depends on a good handoff file.

### Stage 1: making design gradable
A generator and an evaluator received the same four criteria:
- **Design quality:** a coherent whole with its own mood.
- **Originality:** visible custom decisions. Stock components and typical AI patterns, such as purple gradients over white cards, fail.
- **Craft:** typography, spacing, colour and contrast.
- **Functionality:** users can find actions and finish tasks.

The first two weighed more, because Claude already did the others well. The evaluator was calibrated with a few scored examples. It used the Playwright MCP server, a browser automation tool, to move through the live page before scoring. Each generation went through 5 to 15 rounds and could take up to four hours. After each round the generator chose to refine its direction or to start a different one. Scores rose and then levelled off, and the author sometimes preferred a middle version to the last. The wording of the criteria shaped the results: a phrase about museum quality made designs look alike.

### Stage 2: three agents for full applications (Opus 4.5)
Built on the Claude Agent SDK, with React, Vite, FastAPI and SQLite (later PostgreSQL), and git.
- **Planner:** turns one to four sentences into a product specification. It is told to be ambitious in scope and to avoid technical detail, because a wrong detail early would spread through all later work. It also looks for places to add AI features.
- **Generator:** works in sprints, one feature at a time, and checks its own work before handing it over.
- **Evaluator:** clicks through the running application and tests the interface, API endpoints and database state. It grades product depth, functionality, visual design and code quality. Each has a hard threshold, and one failure fails the sprint.

Before each sprint the generator and evaluator agreed on a **sprint contract**: what will be built and how success will be tested. The agents communicated through files. Context resets were dropped at this stage, because Opus 4.5 mostly no longer showed context anxiety. Each build ran as one session with automatic compaction.

**Making the evaluator strict** took several rounds. At first it found real problems, argued them away and approved the work, and it tested only the surface. The author read its logs, looked for judgments to disagree with and changed its prompt. After tuning, its findings could be acted on without further investigation; one named the file, the line and the wrong condition.

### Stage 3: removing parts (Opus 4.6)
The guiding idea is that each part of a harness is a guess about something the model cannot do. A first attempt to cut many parts at once failed, and it was no longer clear which part mattered. The author then removed one part at a time and compared results.
- **Sprints removed.** Opus 4.6 stayed coherent without them.
- **Planner kept.** Without it the generator built a smaller product.
- **Evaluator moved from every sprint to one pass at the end of a build.** The run below needed three such rounds of building and checking. The evaluator is worth its cost only when a task lies beyond what the model does reliably alone.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| One agent, retro game maker | 20 min, $9; entities did not respond to input | Opus 4.5, one run |
| Full harness, same prompt | 6 hr, $200; playable, with rough physics | Opus 4.5, one run, 16 features in ten sprints |
| Test criteria in one sprint contract | 27 | Sprint 3, level editor |
| Simplified harness, music workstation | 3 hr 50 min, $124.70 | Opus 4.6, one run |
| Planner in that run | 4.7 min, $0.46 | same |
| Three build rounds | $71.08, $36.89 and $5.88 | same; the first took 2 hr 7 min |
| Three checking rounds | $3.24, $3.09 and $4.06 | same; 6.8 to 9.6 min each |

Checking cost little more than eight per cent of the last run. It still found core functions that existed only on screen, such as clips that could not be moved and a recording button without recording.

## Limits
- The evaluator still missed small layout faults, awkward interactions and bugs in deeply nested features.
- Claude cannot hear, so checking was weak on musical quality.
- The simplified harness remains long and expensive.
- The author expects such parts to go out of date again with new models.

Our caution: each comparison is one run judged by the person who built the harness. The two harness versions built different products with different models, so $200 and $124.70 do not show how much the simplification saved. There is no ablation table for the parts that were removed.

**How it relates to other pages.** It revises the November 2025 article on effective harnesses: context resets and strict one-feature sessions are gone, and self-checking is replaced by an outside judge. The two pages differ on one detail: this one says the earlier harness needed a detailed specification from the user, while the earlier article describes an initializer that expands a short prompt. Later Anthropic pages (April and June 2026) use the dropped resets as their standard example of an outdated part. The October 2026 article on folding subagents goes further and also moves planning into the main loop, but keeps separate verification as a valid use of a second agent.

## Use it
- Separate the judge from the maker whenever nobody will read the output before it is used, and let the judge operate the real product, not only read the code.
- Tune the judge from its logs: collect cases where you disagree with it and adjust its prompt until it stops excusing faults.
- Agree on testable completion criteria in a file before building starts, if the plan is intentionally general.
- Remove one harness part at a time after every model change and rerun the same tasks. Cutting several at once hides which one mattered.
- Keep the plan about deliverables, and leave technical choices to the agent that builds.
- Skip the judge for tasks the model already completes reliably alone, since it then only adds cost.

## Quotes
> tuning a standalone evaluator to be skeptical turns out to be far more tractable than making a generator critical of its own work

> every component in a harness encodes an assumption about what the model can't do on its own

> Out of the box, Claude is a poor QA agent.

## Related
- Effective harnesses for long-running agents, the earlier design: https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents (note: effective-harnesses)
- Building effective agents, source of the rule to start simple: https://www.anthropic.com/research/building-effective-agents
- Effective context engineering for AI agents: https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents
- Ralph Wiggum method, keeping an agent in a loop: https://ghuntley.com/ralph/
- Frontend design skill used by the planner: https://github.com/anthropics/claude-code/blob/main/plugins/frontend-design/skills/frontend-design/SKILL.md
- When to fold subagents into your main agent loop, a later page: https://claude.com/resources/articles/building-agents-when-to-fold-subagents-into-your-main-agent-loop
