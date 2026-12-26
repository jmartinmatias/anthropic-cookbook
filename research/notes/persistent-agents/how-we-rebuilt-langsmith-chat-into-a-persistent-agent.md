---
title: "How we rebuilt LangSmith Chat into a persistent agent"
authors: "Vishnu Suresh, Tom Nguyen"
publisher: LangChain
date: 2026-12-14
url: https://www.langchain.com/blog/how-we-rebuilt-langsmith-chat-into-a-persistent-agent
kind: article
theme: persistent-agents
source: lc/how-we-rebuilt-langsmith-chat-into-a-persistent-agent
read: full text; figures not viewed
---

# How we rebuilt LangSmith Chat into a persistent agent

**In one line:** A shared agent stays safe when every turn runs with the sender's own access and each person has a separate conversation, even inside one Slack thread.

## Abstract
LangChain describes turning a chatbot that answered questions about traces into a persistent agent that holds goals, runs scheduled checks and works in Slack. The chat was merged with LangSmith Engine, its agent for improving other agents. The engineering rests on an evaluation suite built from real usage, a managed runtime, and tools taken from one shared server. The Slack part covers identity, permissions, silence and scheduled work. The authors report that the rewrite took under a month without harming users and removed a large amount of tool code. The evidence is one team's account of its own product, with no evaluation scores published.

## Problem
The old chat could explain why one ticket was escalated, but was weak at goals such as resolving more tickets or sending a daily report. Moving into Slack raised harder questions, because one bot serves people with different access rights, investigations outlast their credentials, and an agent that talks too much gets muted.

## What they did

### Evaluation before the rewrite
The move from TypeScript to Python began with one very large pull request. Four choices made it testable:

- The 61 tasks mirror what people really ask and how often, including typed phrases, clicked suggestions and production failures, plus some cases traffic had not yet produced.
- Each attempt runs in its own Harbor sandbox (an outside project, linked below) with a full LangSmith backend restored from a fixed snapshot, so a changed score means the agent changed.
- A model reads the whole trajectory against yes or no checks, and code inspects what the agent actually changed. Describing an action without taking it fails.
- Every task has a correct answer and a plausible wrong one. The checks must accept the first and reject the second before they are used.

The old and new versions answered the same tasks side by side.

### Runtime and tools
The agent runs on Managed Agents, LangChain's hosted runtime, which supplies a sandbox for each conversation, a subagent for long questions, summaries of long threads, and scheduled jobs. The sandbox holds no credentials and has limited network access.

Tools come from the LangSmith MCP Server (MCP is an open protocol that lets agents use tools). The agent calls it as the person asking. With tool search, only the tool descriptions the model looks for are sent. The team keeps a few tools of its own, for actions only a chat agent can take. Any other LangSmith operation goes into the server so that every agent gets it.

### Identity in Slack
Giving the bot one service key would let anyone in a channel read whatever the bot can. The rule is that the agent has no access of its own. This raised three problems.

- **Matching accounts.** A Slack user ID means nothing to LangSmith and can repeat across Slack workspaces. Agent Auth, LangChain's identity service, records each person by provider, issuer and subject. At sign-in they choose a workspace, and each turn exchanges the stored grant for a token limited to it.
- **Short-lived tokens.** A long investigation can outlast its token. The agent never stores one. When a token nears expiry, the run pauses, a worker fetches a new token, and the run continues. This can happen up to 20 times per turn. Slack is read by code outside the agent, because the agent's input is saved in checkpoints and traces and the bot token, which lasts a long time, would be saved with it.
- **Several people in one thread.** If a person with production access asks a question and a colleague with staging access follows up, a shared conversation would carry the first person's data into the second person's turn. Each person therefore has a separate conversation whose ID combines workspace, channel, thread and user, and only its owner can read or continue it. Both still see the visible Slack thread, but new lookups use the sender's rights.

### When to speak
A mention always starts work, and the agent reads the thread first. In threads where it has already replied, a small decision model judges whether an untagged message might be meant for it. The agent can post only by calling `slack_reply`, whose description asks for one sentence with the outcome and a link, plus a chart or table when figures need it. A second tool lets it choose silence. Working notes and offers of extra help stay out of the thread.

### Work that continues after the chat
Each Slack message becomes a background run, so the webhook answers within seconds while the work takes minutes. A second message waits in line. If a worker fails partway, the retry reports it instead of silently repeating the request.

Requests such as looking again shortly, reporting every Monday, or watching for a day become scheduled jobs:

- Each is tied to the requester and the thread, and passes the same identity checks when it fires.
- If the person has lost access, the job deletes itself and says so in the thread.
- It also deletes itself before its last run, so a retry cannot post twice.
- It continues the original conversation, which holds its earlier results, and rereads the Slack thread to see what colleagues added.
- The model posts only when there is news, and ends the schedule once the stopping condition is met.

### Choosing the cheapest mechanism
A numeric threshold becomes an ordinary alert rule, created after the user confirms with a button. A question that needs judgement each time becomes a scheduled check. An open outcome becomes an Engine goal: the agent interviews the user to settle the metric, then passes the goal to its continuous investigation loop.

### What broke
- One evaluation task holds a trace in which search results were too large and were silently replaced by a placeholder, so the agent answered without reading them. Every step had succeeded. Engine must spot this and fails if it calls it a tool error.
- A long reply hit the output limit in the middle of a tool call. The parser closed the unfinished arguments, so a file write saved half a file and reported success. Engine found this in its own traces and drafted a fix, which people reviewed.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Evaluation suite size | 61 tasks | Internal, drawn from real use of the product |
| First pull request of the rewrite | 50,000 lines | TypeScript to Python |
| Time for all the changes | under a month, no negative user impact reported | LangChain's own statement |
| Cost avoided by tool search | about 100 tool schemas, roughly 20k tokens on every model call | Their own tool set |
| Tools the agent can call | nearly three times as many as before, 16 maintained by the team | After moving to the MCP server |
| Hand-written tool code removed | about 24,700 lines | Same change |

## Limits
The authors admit few weaknesses. They do say that a prompt fix for one question can quietly break others.

Our caution: no evaluation scores, costs or error rates are given, and the claim of no user harm has no supporting data. The company is recommending its own runtime, identity service and monitoring agent. Separate conversations protect new lookups, but an answer posted in a channel is still visible to everyone there, as the article accepts. The decision model is unnamed and its mistakes are not reported.

## Use it
- Build tasks from real requests, and test each checker against a wrong answer, before a large rewrite.
- Derive the conversation ID from the thread and the person when users have different access rights.
- Keep long-lived secrets out of agent input wherever that input is saved or traced.
- Give the agent one tool to post and one to stay silent, with the posting rules in the descriptions.
- Bind each scheduled job to its requester, recheck access when it fires, and delete it before its final run.
- Use a plain alert for thresholds, and spend model calls only on questions that need judgement.

## Quotes
> Engine has no access of its own and every turn runs as the person who sent the message.

> The worst agent bugs don't throw errors.

> Agent input is checkpointed and traced, so the bot token would end up in both.

## Related
- Building Persistent Agents: https://www.langchain.com/blog/building-persistent-agents (note: [building-persistent-agents](building-persistent-agents.md))
- How we built LangSmith Engine: https://www.langchain.com/blog/how-we-built-langsmith-engine-our-agent-for-improving-agents
- Engine Goals: https://www.langchain.com/blog/goal-oriented-agent-improvement-langsmith-engine
- The article on Robin, source of the reply tool: https://www.langchain.com/blog/second-frontier-of-intelligence
- Agent Auth documentation: https://docs.langchain.com/langsmith/agent-auth
- Harbor: https://github.com/laude-institute/harbor
