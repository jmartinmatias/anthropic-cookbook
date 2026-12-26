---
title: "Introducing the Agents API"
authors: "OpenAI"
publisher: OpenAI
date: 2026-09-10
url: https://openai.com/index/introducing-the-agents-api
kind: article
theme: persistent-agents
source: oa/introducing-the-agents-api
read: full article including code samples and all eight customer statements; page navigation skipped, figures not viewed
---

# Introducing the Agents API

**In one line:** OpenAI now rents out the agent loop behind Codex as a service, while the machine that runs the agent's code can be OpenAI's, a partner's or your own.

## Abstract
This is the launch announcement of the Agents API, in public beta since 10 September 2026. OpenAI runs the Codex harness, the software around the model that manages context, tools and helpers, and developers reach it through one API call. The central design choice is to keep that loop apart from the sandbox, the isolated machine where code runs. The post highlights three harness features: automatic summarising of long sessions, economical use of many tools, and parallel subagents. Evidence consists of short customer statements, some with impressive figures but none with a method. The article says nothing about schedules, lasting memory, approvals or spending limits, which matter most to someone building an agent that runs unattended.

## Problem
Agents that work for hours or days need more than a good model. Something must manage a filling context window, choose among tools, coordinate helpers, keep running for days and offer a place for files and code. OpenAI adds a second problem: each new model tends to require changes to the harness, which takes time away from the product itself.

## What they did

### One call describes the agent
The sample request creates an agent that investigates errors in a service. It sets:

- `model`, here `gpt-6-astra`;
- `tools`, here a monitoring server connected through MCP, a standard way to offer tools to a model;
- `multi_agent`, switched on with at most three subagents working at once;
- `vault_ids`, a reference to credentials stored apart from the prompt;
- `environment`, here `openai_hosted`, with a folder of skills in `capability_directories`;
- `input`, the task itself, which also names `/workspace/outputs` as the place for findings.

### Loop and machine are separate
OpenAI hosts and maintains the loop in every case. The customer picks where commands run:

- **OpenAI hosted sandbox:** uses the same isolation technology as Codex and ChatGPT, and can be prepared with files, packages, skills and plugins.
- **A partner:** Blaxel, Cloudflare, Daytona, DigitalOcean, E2B, Modal, Oracle, Runloop and Vercel are named. They differ in storage, hardware, start time, cost and whether they can run inside the customer's private cloud.
- **The customer's own infrastructure.**

### What the harness adds
- **Long sessions:** when a session nears its context limit, earlier content is compacted, meaning shortened to what the agent still needs. Developers do not write this logic.
- **Many tools:** tool search loads a tool's definition only when it is needed, which saves tokens and keeps the model's cache useful. Programmatic tool calling lets the agent write code that runs calls in parallel, chains them and filters the results, so that only the relevant part enters the context.
- **Subagents:** each has its own context and a separate assignment. The main agent coordinates them and joins the results.

### Open source, but run by OpenAI
The Codex harness is public, so developers can read how it handles model calls, tools and context. The running copy is operated by OpenAI, which promises versioned access to new abilities with each model launch.

### Price
There is no separate fee for the API. Customers pay for tokens and tools.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Customer's own evaluation score | from 0.71 to 0.85 | Ciridae; test and model not named |
| Waiting time with subagents | 4x lower | Ciridae, compared with its earlier setup |
| Cost per case | 60% lower | SafetyKit, case review after moving to the API; performance described as unchanged |
| Failed agent responses | 86% fewer | Hypha, credited to separating harness and sandbox |

All figures come from customers quoted by OpenAI. No sample size, period or test method is given. OpenAI reports no measurement of its own.

## Limits
OpenAI says only that this is a public beta and that it will change quickly on the way to general availability.

**Our caution:** this is a sales announcement with selected customers. Each figure compares the service with that customer's previous system, which is not described, so part of the gain may come from replacing a weak setup or changing the model. "Production-ready" and "beta" appear in the same article. The text does not explain how a session recovers, how long data is kept, what happens to a running agent when OpenAI changes the harness, or who approves risky actions. The documentation answers some of this and shows that budgets, review and network limits are off by default. Its current partner table also differs from this list: Runloop is absent, and AWS, Databricks and Render have been added.

## Use it
- Keep the loop and the machine that runs code apart in your own design as well, so that a broken sandbox does not end the conversation.
- Let the agent filter large tool results in code before they enter the context, when a task reads many records.
- Load tool definitions on demand once the list becomes long.
- Measure cost per finished case and the share of failed responses before and after a move, since these are the figures customers cite and the ones you can check yourself.
- Read the documentation for defaults before running anything unattended, because the launch example sets no budget, review mode or network rule.

## Quotes
> By separating the agent harness from the sandbox, we reduced failed agent responses by 86%.

> OpenAI hosts and maintains the harness. You choose the agent’s compute environment

## Related
- [Agents API overview](https://developers.openai.com/api/docs/guides/agents-api/overview), the documentation (note: [docs-agents-api](docs-agents-api.md))
- [Tool search](https://developers.openai.com/api/docs/guides/tools-tool-search) and [programmatic tool calling](https://developers.openai.com/api/docs/guides/tools-programmatic-tool-calling), the two tool features described
- [Codex on GitHub](https://github.com/openai/codex), the open-source harness
- For comparison in this library: [managed-agents](managed-agents.md), Anthropic's account of the same separation between loop and sandbox
