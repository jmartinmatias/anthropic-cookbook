---
title: "Building Persistent Agents"
authors: "Sydney Runkle, Victor Moreira, Harrison Chase, Nathan Drezner"
publisher: LangChain
date: 2026-12-08
url: https://www.langchain.com/blog/building-persistent-agents
kind: article
theme: persistent-agents
source: lc/building-persistent-agents
read: full text; the video version was not watched and the figures were not viewed
---

# Building Persistent Agents

**In one line:** An agent that works for weeks toward a goal cannot be scripted step by step, so shape how it makes progress, record everything it does, and enforce its limits outside the prompt.

## Abstract
This white paper asks what changes when an agent holds a goal instead of finishing a task. It defines a persistent agent by four properties: it pursues a goal beyond any single run, it is always on, it improves from past runs, and it serves many people in many places. It then treats the agent's behaviour in three parts: designed (the harness and the infrastructure), observed (traces and evaluations) and governed (identity, permissions and stops). Each part is mapped to LangChain products, mainly Deep Agents, Agent Server and LangSmith Managed Agents, with examples from LangChain and its customers. The main contribution is a complete checklist of parts and the reason each is needed. The main limit is that it is a vendor's paper with no measurement of how well any of these agents perform.

## Problem
Models and harnesses are now good enough for open goals, but autonomy removes the usual control, which was to specify each step. A persistent agent runs for hours or days with nobody watching, changes its own memory, and acts for different people. Teams need to know which parts to build around the model, how to tell improvement from decline, and how to keep limits that a determined agent cannot argue its way past.

## What they did

### Setting the goal
A goal names an outcome and is an ongoing responsibility. It should have a measurable target and metrics the agent can follow. Growing a blog's readership by a set share this year, tracked by page views, is a goal; writing one article is a task.

- Hone gives each of its agents, called Engines, performance indicators tied to economic value, and lets them work for weeks or months.
- Actively first ran one agent per sales account. Lessons about writing good outreach applied to every account, so sales staff repeated the same corrections agent after agent. It rebuilt around "motions": one job done across many accounts, so that one correction reaches all of them.
- Frontier models can cheat to reach an outcome. The paper's example is an agent that removes all bugs by deleting the code. The answers offered are better trained models, monitoring that catches loopholes early, and restrictions that make destructive actions impossible.

### What wakes the agent
There are three sources of events:

1. **Outside events**, such as a Slack message, a GitHub webhook or a new Salesforce lead. LangChain's sales agent (GTM Agent) first looks for reasons not to contact a lead, then researches it and drafts a message for approval.
2. **Schedules set by the developer**, such as a weekly job that condenses each salesperson's style notes.
3. **Schedules set by the agent** through a scheduling tool.

The third source is what the authors say separates a persistent agent from the earlier "ambient" agent, which only reacts. Two mechanisms make the agent proactive. A heartbeat is a fixed interval run with a general instruction to keep moving; OpenClaw's default is every 30 minutes, when it reads a short checklist, may rewrite it, and stays silent if nothing needs attention. A scheduler books specific runs.

### Staying reachable while it works
The design splits the agent into an orchestrator that talks to people and workers that run in the background. Deep Agents calls these async subagents. Agent Server lets interactive runs start ahead of scheduled ones. A message that arrives mid-run waits by default, or can be set to interrupt. In Managed Agents channels, a follow-up from the same person steers the active run at its next model call, while messages from teammates wait.

### Resuming after a crash or a wait
Agent Server saves progress and pending approvals outside the running process. If a machine dies, another continues from the last saved step, and retries are capped so that a failing run does not repeat forever. An agent waiting for approval holds only stored state and uses no compute, whether the answer takes hours or days. A scheduled run can open a new thread or continue an old one, which lets a daily check remember yesterday's findings.

### Context inside a run
The harness is the software around the model that supplies the right context. Deep Agents summarises a thread near the context limit and moves large tool inputs and outputs to files that the agent can reread. Tools and skills appear first as short descriptions and load in full only when needed. Middleware, meaning code that runs at set points in the agent loop, adds checks that always execute.

### Memory: sources, location and writers
Memory comes from four signals: seed knowledge written by experts, feedback on work, outcomes that arrive later, and facts discovered on the way. GTM Agent compares its draft with the salesperson's edited version, records what the edit says about style, and reads those notes before the next draft.

Memory is stored as files, because models edit files well and people can audit them. It has three scopes:

- User memory holds one person's preferences and stays isolated.
- Agent memory is shared by every user and grows with each conversation.
- Organisation memory, such as policy, is usually read-only.

Managed Agents keeps the first two in Context Hub, LangChain's version-controlled store that also manages instructions and skills. The hard part is upkeep: choosing what to keep, and removing stale or contradictory entries. "Dreaming" is a scheduled background run that reads recent traces and updates memory before the next run.

### Several people, several surfaces
Each message in a shared session may come from a different person. Middleware can change the prompt, tools and skills in the middle of a thread to match the current user. Connections to outside services are either agent-owned (one shared account) or user-owned (the credentials of whoever triggered the run). If someone has not signed in, the run pauses, sends a link, and continues after approval. A schedule made in a Slack thread keeps that person's identity and posts back to the same thread.

GTM Agent reads Salesforce under its own identity but sends email as the requesting salesperson. Its email tools work only in direct messages and are switched off in shared channels.

State lives outside every client, so work can begin in Slack and be watched in a web app. A client can disconnect without stopping the run and catch up later.

### Sandboxes
Code written by the agent runs in an isolated remote computer, separate from the agent loop, so a sandbox crash does not erase the agent's state. Each thread gets its own, cloned from a prepared snapshot, and it sleeps when idle. A proxy adds credentials to outgoing requests, so code in the sandbox never sees a key.

### Observing it
- Traces record every model call, tool call and subagent, and accept outcomes that arrive days later, such as a merged pull request.
- The trajectory view flattens nested steps into one timeline. AI Search finds runs by described behaviour, because these agents often fail while returning a clean response: looping on a broken tool, or giving up halfway.
- Evaluations must judge the path as well as the reply. Behaviour also changes when memory changes, even with no new code. Saved failures become tests before release, and automatic graders score live runs.
- LangSmith Engine reads production traces on a schedule and proposes fixes as pull requests. With a goal set, it compares runs that met the goal with runs that did not.

### Limiting it
Governance answers which agents exist, for whom they act, what they may do, how to stop them, and what they did.

- **Registry:** a permanent ID, a named owner and separate environments for each agent.
- **Identity:** when acting for a person, the agent has only the permissions that both hold. Unattended shared work uses the agent's own service identity.
- **Model gateway:** allowed models, removal of sensitive data, and spending caps. An hourly cap catches a retry loop.
- **Tool gateway:** blocks actions or requires approval. Its approvals go to the caller, so an unattended run also needs a pause in the harness that asks an authorised reviewer.
- **Sandbox network:** a list of permitted hosts, enforced outside the machine.
- **Stopping:** revoke the key, add a block rule, or use the kill switch that interrupts running and queued work.

## Results
No agent performance is measured. The one usage figure is the vendor's own.

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Traces that Engine has helped engineers analyse | more than 120 million | LangSmith Engine in production, vendor count |

## Limits
The authors say alignment is unsolved, permissions in shared sessions are hard, and turning unwritten expert knowledge into context takes repeated correction. Gateway controls cover only agents routed through the gateways, and the kill switch covers agents running on LangSmith.

Our caution: this is a product paper, and the customer cases are told by the vendor without figures. It gives no costs, failure rates or comparison with simpler designs. It says little about when a goal ends. Changing tools for the current user does not remove data already fetched into a shared thread; the [LangSmith Chat article](how-we-rebuilt-langsmith-chat-into-a-persistent-agent.md) solves that with one conversation per person.

## Use it
- Assign one job across many similar cases when corrections to one case would help the others.
- Store progress and approvals outside the process before allowing any run longer than a request.
- Give the agent a scheduling tool that records the requester and the conversation, when it takes follow-up requests from people.
- Separate user, agent and organisation memory from the start, and make the organisation layer read-only.
- Disable tools that act as one person in any shared channel.
- Prepare a stop that blocks future wake-ups, a spending cap per hour, and a named reviewer for unattended runs before the first overnight schedule.

## Quotes
> Because an always-on agent wakes back up on its next trigger, stopping one takes more than cancelling a single run.

> A goal-directed agent can work around soft rules to finish a task

> Storing memory is the easy part, since the data structure is usually as simple as a file.

## Related
- Goal Engineering, on scoping agents for feedback: https://www.langchain.com/blog/goal-engineering (note: [goal-engineering](goal-engineering.md))
- From tasks to goals: https://www.langchain.com/blog/from-tasks-to-goals (note: [from-tasks-to-goals](from-tasks-to-goals.md))
- Introducing ambient agents, the earlier category this one extends: https://www.langchain.com/blog/introducing-ambient-agents
- OpenClaw heartbeat documentation: https://github.com/openclaw/openclaw/blob/main/docs/gateway/heartbeat.md
- Anthropic on separating the "brain" from the "hands": https://www.anthropic.com/engineering/managed-agents
- METR on reward hacking: https://metr.org/blog/2025-06-05-recent-reward-hacking/
- Persistent Agent template: https://github.com/langchain-samples/Persistent-Agent
