---
title: "Everything you need to take an agent to production"
authors: "Ishaan Lal"
publisher: LangChain
date: 2026-12-23
url: https://www.langchain.com/blog/everything-you-need-to-take-an-agent-to-production
kind: article
theme: harness
source: lc/everything-you-need-to-take-an-agent-to-production
read: full
---

# Everything you need to take an agent to production

**In one line:** Decide how an agent is reached, resumed, interrupted, remembered, authorised, limited and observed before writing it, because each answer shapes the code around the model.

## Abstract
The article is a checklist for teams that have a working agent on a laptop and now need to serve it to real users. It argues that building the agent has become easy and that serving it is the hard part. Its seven questions cover entry points, long runs and failures, many users at once, memory, identity and credentials, execution limits, and observation. The piece ends by offering LangSmith Managed Agents as a runtime that covers these parts. It contains no measurements.

## Problem
A prototype serves one patient person on one machine. A deployed agent has long runs, keeps state, is shared by several people and acts on live systems. It has to survive a server restart in the middle of a 20-minute run, a second message during the first, an approval that arrives after the weekend, and the use of a person's credentials without holding them.

## What they did
The author asks seven questions. The design advice under each is summarised here.

### 1. How do people and systems reach the agent?
Put one small API server in front, with an adapter for every source, such as Slack, an API client, a monitoring alert or a timer. The adapter translates in both directions. The server stores where each conversation began, for example a Slack channel or a callback address, so that a reply finds its way back.

The agent itself should not know the source. It always gets the same three things: what was said, who said it and which conversation it belongs to. Scheduled runs have no sender, so their output needs an explicit destination.

### 2. What happens when a run is long or fails partway?
Separate receiving a message from doing the work.

- **Background runs.** The server puts the message in a queue such as Redis or Amazon SQS and answers at once. Worker processes take jobs from the queue, and capacity grows by adding workers.
- **Saved progress.** The agent writes checkpoints to a database. If a worker dies, another continues from the last checkpoint.
- **Pausing for approval.** A run that waits for a person stores its state, releases its worker and goes back into the queue when the answer arrives.
- **Progress events.** Each run has an ID, and events describing current activity are stored under it, so a client that lost its connection can catch up.
- **Repeatable steps.** A worker can crash after an action and before the save. The resumed run will then do the action again, for example sending an email twice, so steps must be safe to repeat.

### 3. What happens when many people use it at once?
- Different conversations run in parallel, but only one run at a time may work inside a single conversation. Two would overwrite the same history.
- A message that arrives during a run needs a policy: wait in line, restart the run with the new message, or be refused.
- Runs carry a priority, so people who are waiting go ahead of scheduled work when capacity is short.

Define what an interruption means. If a new message may change the work in progress, the agent has to stop cleanly, including tool calls already sent. If messages can wait, the agent is simpler and users wait longer.

### 4. What should it remember, and for whom?
- **Short-term history** is the conversation. It sits in a database, often the one that holds the checkpoints, and is loaded when a message arrives.
- **Long-term memory** is what the agent learned across conversations. It can be a normal database, files the agent reads and edits, or a vector database, which finds notes by meaning.
- **Two owners.** Agent memory holds facts useful to everyone, such as a known limit of an internal API. User memory holds one person's preferences and is stored under that person's ID.
- **Maintenance.** A scheduled job, which the article calls dreaming, merges duplicates, updates notes and removes stale ones.
- **Privacy.** Decide what may never be stored, with passwords and customer records as the examples.

### 5. Whose permissions, and where are the credentials?
- Check who is asking before acting. API callers use keys or sign-in tokens from an identity provider such as Okta or Auth0, and Slack users are matched to accounts.
- Some actions run as the person, through a one-time OAuth grant that the system stores and refreshes. Others run on the agent's own service account.
- Keys live in a secrets manager and are added only at the moment an outside service is called.

A **tool gateway** joins the three. This proxy works out who a request is for, attaches the right credential and forwards the call.

### 6. What may it execute, and what needs a person?
The article asks for limits that code enforces, in three layers: a sandbox (container or lightweight virtual machine) with restricted network and resources, human approval on sensitive tools, and middleware, meaning code that runs around the agent's steps. Middleware examples are removing personal data before the model sees it and capping model calls per request.

### 7. How will you see and improve it?
- **Trace every run**: inputs, model calls, tool calls, outputs, time and cost for each step, with alerts for errors, slowness and cost spikes.
- **Online evaluations** score live conversations with rules or a model as grader. User feedback adds to them.
- **Offline evaluations** turn failed conversations into test cases that run before every change.

This should be in place before the first user arrives.

### The product offered
LangSmith's version of these parts is Agent Server, the runtime under Managed Agents, with the open-source Deep Agents harness on top. It runs in LangSmith Cloud, in the customer's own cloud account or self-hosted.

## Results
No measurements reported.

## Limits
The author says only that tracing and evaluations will show whether the decisions were right.

Our caution: this is a vendor article that ends in its own product, with no failure rates, costs or comparison with other runtimes. It says steps must be safe to repeat but gives no method, such as a unique key per action. It gives no default for the policy on follow-up messages. Letting the agent edit shared memory files also sits uneasily with LangChain's own article on knowledge factories, which warns that working agents should flag errors in shared knowledge and leave the editing to a separate curator.

## Use it
- **Save state and release the worker** at every approval step, so a wait of days costs nothing.
- **Give each outside action a unique key and check it before acting**, wherever a run can resume from a checkpoint. The key is our addition. The article only states the need.
- **Write down the follow-up policy first**, before coding the loop. Choosing to let new messages change running work means building cancellation of tool calls.
- **Tag runs by who is waiting**, as soon as scheduled and live work share the same workers.
- **Keep the agent ignorant of the channel**, if more than one entry point is likely. Adding a source then means adding an adapter.
- **Start tracing and a small set of offline tests before launch**, and add each failed conversation to the set.

## Quotes
> It is much easier to write an agent for a runtime than it is to move one onto a runtime later.

> As agents become increasingly autonomous, they need guardrails beyond prompt instructions.

## Related
- LangSmith Managed Agents, Agent Server and Deep Agents, the products the article recommends. Its links are not in the text we read.
- LangChain Academy course on building and deploying managed agents, named as further reading.
