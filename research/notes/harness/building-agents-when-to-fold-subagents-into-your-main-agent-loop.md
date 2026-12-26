---
title: "Building agents: When to fold subagents into your main agent loop"
authors: "Diane Sarkis"
publisher: Anthropic
date: 2026-10-22
url: https://claude.com/resources/articles/building-agents-when-to-fold-subagents-into-your-main-agent-loop
kind: article
theme: harness
source: an/building-agents-when-to-fold-subagents-into-your-main-agent-loop
read: full
---

# Building agents: When to fold subagents into your main agent loop

**In one line:** Many teams split an agent by department when one loop, with skills and tools loaded on demand, would answer better and faster; test this by removing one subagent at a time.

## Abstract
The article argues that routers, planners and specialist subagents often do work that current models no longer need done for them. Anthropic's Applied AI team saw, across several company deployments, that one agent with skills frequently beat both a single huge prompt and a set of subagents, often at lower cost and delay. It names the cases in which subagents still help, describes a target design with one loop, and gives a step-by-step migration in which an evaluation decides each step. It also explains how several teams can contribute to one agent. The evidence is mostly experience from customers, with few numbers and no published comparison data.

## Problem
In large organisations each team builds its own agent and a central team puts an orchestrator on top, so the design copies the organisation chart. The article lists what follows:
- Details are lost each time agents exchange context.
- Hundreds of overlapping subagents appear without standards or a responsible owner.
- Every team adds a sentence to the system prompt until its rules contradict each other.
- Each team has its own narrow evals, and nobody measures the whole.
- Every handoff adds delay. One company found that its dozen specialists also made a consistent tone hard to keep.

## What they did

### When a subagent is still right
- One loop measurably gets worse because its context is overloaded.
- Several tasks must run in parallel, each with a fresh window that can be thrown away.
- One agent has trouble choosing between tools, or its instructions conflict.

Verification, parallel research and separate permissions remain good uses. If you do split, split by context: give each subagent work that needs little from the rest and returns a short result. Splitting by type of problem leads to repeated retelling, with something lost each time.

### Why one loop works better now
1. The model that saw every earlier step can connect the findings, while summaries from subagents leave things out.
2. **Progressive disclosure**, showing short descriptions and loading full skills or tools only when needed, removes the old reason for splitting. Claude Code's system prompt for advanced models was cut by over 80%, partly in this way.
3. Models since Opus 4.5 manage more in one loop, and recent ones check their own work as they go. A simpler loop is also easier to move to the next model.

### The target design
- One model and one context window in an open loop. Limits on turns and cost, and controls on writing, sit in the harness.
- In each turn the model asks for several tool calls at once. They run at the same time, and their unprocessed output goes back to that one model, which decides what to do next.
- The model writes its plan in the first turn and changes it as results arrive. The planner is therefore also the one who carries out the plan.
- The loop ends with an answer or at a budget limit. A check of the goal by a verifier can follow.
- Procedures move into skills. Hard rules, such as validation and approval, move into tools.
- Code still loads cheap context that is almost always needed, and does mechanical work inside tools.

### Migration in steps
1. **Build an end-to-end evaluation.** Ten good examples are enough to begin. A central team owns the shared set, and each skill brings a small one. Move over time toward measuring whether the task was completed. Recording timestamps of important events helps to replay cases that are hard to simulate.
2. **Merge specialists** that depend on each other's output, use the same data or are often called together, starting with those used most.
3. **Call the remaining subagents as tools.** The main agent keeps the conversation and can check their answers against real data. Give them a shared response format. Hand over the whole conversation only if a subagent has to talk to the user.
4. **Fold in one subagent at a time.** Its prompt becomes a skill and its API calls become MCP tools. Keep the subagent only if the folded version scores worse.

**Look at which tasks changed, not only at the average.** In a test on a sample support agent, folding one subagent made it faster but broke a case that had worked. The main agent now had the order lookup itself and answered without asking the shipping specialist for the delivery date. The fault appeared in one of two runs, so each task has to run more than once. The evaluation needs one task for every chain of agents used in production and for every rule that must not be broken.

### How several teams share one agent
- **Tools (MCP)** for actions, live data and fixed formats. Group them by what the user wants, not by API. Above 30 to 50 definitions in the prompt the model chooses less well, so use tool search. If one step needs another's result, the tool checks and returns an instruction. Permissions are checked in each tool for the current user, which avoids one agent per access level.
- **Skills** for how a team does its work. Each has a named owner and its own evals. `/skill-creator` writes and audits skills, and `/skill-doctor` shows what each costs and how often it is used.
- **Knowledge bases** for reference facts, reached through a lookup tool and not pasted in by code.
- A small central team owns the system prompt and overall quality.

Four `/claude-api` commands support the work: `build-eval`, `prompt-audit` (finds instructions written for older models), `hillclimb` (improves against an eval) and `cost-optimize`. A migration kit on GitHub links them.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Running time, one loop against many agents | roughly 2x faster | one customer, setup not described |
| Claude Code system prompt length | reduced by over 80% | more advanced models |
| Tool definitions before choice gets worse | about 30-50 in the system prompt | Anthropic's advice, no test shown |

The general claim that one agent with skills often gave better quality at lower cost is stated without figures.

## Limits
- One loop needs discipline: a well-kept system prompt, descriptions that trigger at the right time, and careful handling of context, memory and notes.
- Subagents called as tools keep their old problems: their own prompts and owners, summaries that lose detail, and added delay.
- The author expects the advice to change with the models and values the method (measure, change one thing, keep what works) more than any design.

Our caution: the examples are chosen by the vendor, whose tools are recommended for the migration. No cases are described in which folding failed overall. "Fewer agents" also removes separations that may exist for security: one loop that holds every tool and all context is a larger target for injected instructions than several narrow ones. The article answers this only with permission checks inside tools.

**How it relates to earlier pages.** It limits the May 2026 announcement of multiagent orchestration and the March 2026 design with a separate planner: planning now belongs to the agent that does the work. It agrees with the March article on removing parts one at a time and on keeping a verifier. Block's interview, two weeks earlier, describes the opposite shape, one strong model directing dozens of cheaper ones, for work that divides into independent pull requests. That fits the exception for parallel tasks.

## Use it
- Write ten end-to-end examples before you change the architecture, and run each several times.
- Turn one subagent into a skill plus tools and compare which tasks flip, whenever two agents often run one after the other.
- Keep a separate verifier and separate windows for truly parallel work.
- Move ordering rules and approvals into the tools, so they hold whatever the model plans.
- Set budgets for turns and cost in code, not in the prompt.
- Keep an agent separate when it reads untrusted content or holds risky access, even if folding it would score better.

## Quotes
> most of this structure was doing work the model no longer needed done for it

> the model that writes the plan is also the one carrying it out

> measure, change one thing at a time, and keep what holds up

## Related
- Migration kit: https://github.com/anthropics/single-agent-loop-kit
- How we built our multi-agent research system, a case where subagents fit: https://www.anthropic.com/engineering/multi-agent-research-system
- Multi-agent coordination patterns: https://claude.com/resources/articles/multi-agent-coordination-patterns
- Building multi-agent systems, when and how: https://claude.com/resources/articles/building-multi-agent-systems-when-and-how-to-use-them
- The anatomy of effective commerce agents, source of the deployment comparisons: https://claude.com/resources/articles/the-anatomy-of-effective-commerce-agents
- The new rules of context engineering, source of the shorter system prompt: https://claude.dev/blog/the-new-rules-of-context-engineering-for-claude-5-generation-models/
- Task budgets: https://platform.claude.com/docs/en/build-with-claude/task-budgets
