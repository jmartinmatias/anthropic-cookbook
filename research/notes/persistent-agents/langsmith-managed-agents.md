---
title: "Introducing LangSmith Managed Agents"
authors: "Nathan Drezner"
publisher: LangChain
date: 2026-12-09
url: https://www.langchain.com/blog/langsmith-managed-agents
kind: article
theme: persistent-agents
source: lc/langsmith-managed-agents
read: full text, including the text of the product mock-ups; video and figures not viewed
---

# Introducing LangSmith Managed Agents

**In one line:** A persistent agent can be described as one project folder, where adding a file adds a schedule, a channel or a memory.

## Abstract
This is the launch announcement for LangSmith Managed Agents, a hosted product for building and running persistent agents. It joins Deep Agents, LangChain's harness for long tasks, to Agent Server, its runtime, and adds memory, schedules, sign-in, channels and sandboxes. A person can draft an agent in plain language in LangSmith Studio, export it to code, and deploy it to LangChain's cloud, a private cloud or their own servers. The useful idea for a builder is the layout: most behaviour lives in plain files that non-engineers can edit without a new code release. It is a product announcement, so it gives no measurements and little detail on how the parts work.

## Problem
Personal agents such as Meta's Muse and Grok Bot made people want agents that hold goals and work in the background. Businesses that wanted their own faced months of work on the harness and the infrastructure under it. Regulated companies also need control over where data stays, and firm limits on sensitive actions.

## What they did

### What the product joins together
The announcement matches parts to the four properties LangChain uses to define persistent agents, and adds governance as a fifth need.

- **Pursuing goals:** isolated sandboxes, background subagents, and long-lasting threads where a person can interrupt.
- **Staying on:** saved execution state, schedules and triggers, scaling down when idle, recovery after a crash, and steering in the middle of a run.
- **Learning:** memory scoped to the user and to the agent, a "dreaming" job that learns from past work, and LangSmith Engine, which reads traces and proposes improvements.
- **Serving many people in many places:** sign-in and memory per user, channel adapters and webhooks.
- **Governance:** gateways in front of models and tools, control of outgoing network traffic, kill switches, audit logs, and a registry that lists every agent.

### Drafting in Studio
The user describes the agent, and LangSmith drafts the name, instructions, model, connections and channels. The user reviews each step and saves, which deploys it. It can then be tested in LangSmith, Slack or email, with every run traced.

The mock-up shows a project manager agent that reads issues in Linear, flags blocked or overdue work and posts a weekly status to Slack. Its drafted instructions tell it to leave issues unchanged unless the user asks. Its connection type is per user, so tools are reached with each person's own access. In the sample Slack thread, a colleague asks what is holding up a screen, and the agent names the one blocking issue and who has it.

### Moving to code
A Studio agent can be exported as a project and extended in Python or TypeScript with custom tools, middleware (code that runs at set points in the agent loop) and channels. Developers can also start in code and deploy with the `mda` command line tool. A Managed Agents skill teaches coding agents to do this setup.

The project folder carries the design:

- `instructions.md` and a `skills/` folder hold most of the behaviour;
- a file in the schedules folder creates a repeating run at deployment;
- a file in the channels folder connects Slack or a webhook;
- a memory file switches on lasting memory.

### Who may change the agent
On deployment, instructions and skills are versioned in Context Hub, LangChain's store for them. Someone who knows the work can edit them there, and the change takes effect without a code release. Engineers can keep source control as the main copy, and safeguards prevent conflicts when files are edited in both places. The article does not explain how those safeguards work.

### Limits and hosting
A list of permitted hosts for the sandbox is enforced while the agent runs, outside its instructions. A proxy adds credentials to outgoing requests. The product runs on LangSmith Cloud, in a customer's private cloud, or self-hosted. In the last two cases the customer decides where agents run, where traces are kept and how secrets are handled. Any model provider can be used.

### Agents LangChain runs itself
Three internal agents are named: GTM Agent for sales, Robin (formerly Open SWE) for drafting and reviewing pull requests, and LangSmith Engine for improving other agents.

## Results
No measurements reported.

## Limits
The author states no limits. The text promises a working agent within minutes, without data.

Our caution: this is a launch post by the seller. It offers no price beyond a free period for new subscribers to the end of 2026, and no reliability figures or customer results. It does not say what happens when two people edit the same instructions, how an edit made without a release is tested, or whether an edit can be rolled back. An instruction change that goes live at once is convenient, and it is also a way to break a running agent. The mock-up also names two different model versions, so it should be read as an illustration.

## Use it
- Lay out an agent as a folder where each file declares one capability, when several people or coding agents will maintain it.
- Keep instructions and skills outside compiled code so that the person who knows the work can correct them.
- Require a version history and a test run for those edits before they reach an agent that wakes itself.
- Choose per-user connections by default for shared agents, and allow a shared account only on purpose.
- Start an agent that watches other people's work with read-only instructions, then widen its rights.

## Quotes
> A file in the schedules folder provisions a recurring run on deploy

> the change applies without requiring a code redeploy

## Related
- Building Persistent Agents, which explains the same product in more depth: https://www.langchain.com/blog/building-persistent-agents (note: [building-persistent-agents](building-persistent-agents.md))
- How we built LangChain's GTM Agent: https://www.langchain.com/blog/how-we-built-langchains-gtm-agent
- Open SWE, the project that became Robin: https://www.langchain.com/blog/open-swe-an-open-source-framework-for-internal-coding-agents
- Context Hub documentation: https://docs.langchain.com/langsmith/use-the-context-hub
- Managed Agents skill for coding agents: https://github.com/langchain-ai/langchain-skills/tree/main/skills/langchain-managed-deep-agents
