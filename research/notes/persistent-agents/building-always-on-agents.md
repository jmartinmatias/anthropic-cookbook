---
title: "Building always-on agents"
authors: "William Hu"
publisher: Anthropic
date: 2026-11-13
url: https://claude.com/resources/articles/building-always-on-agents
kind: article
theme: persistent-agents
source: an/building-always-on-agents
read: full (one diagram of an example memory layout is not in the text)
---

# Building always-on agents

**In one line:** An always-on agent is a chain of short runs started by events, held together by five durable stores and services outside the model: an event inbox, timers, memory, permissions and an outbox.

## Abstract
The article describes the software needed around an ordinary agent loop so that the agent can act over weeks without someone at the keyboard. Its answer is five parts: an inbox of events, timers, memory, permissions and an outbox for messages. For each part it says what is stored, which background service runs it and which mistakes to avoid. It then shows which parts Claude Managed Agents, Anthropic's hosted service, supplies and which you still build. The value is a clear, buildable blueprint. It is design advice without tests: no reliability, cost or message-quality measurements are given.

## Problem
Most agents run only when a user sends a message, and the user sees every step. A proactive agent must also wake for webhooks, schedules and finished background jobs, remember earlier runs, act with the user's access while nobody watches, and report without becoming a nuisance. Letting each event source call the agent directly fails in two ways: two events at once start competing runs, and a crash can lose an event.

## What they did

### The cycle
The agent is asleep most of the time. An event arrives, a **run** starts, the agent does the work, saves what happened and stops. A run takes place inside a **session**, the transcript of messages and tool calls. The article assumes you build this with the Messages API or the Agent SDK, and treats the managed service at the end.

### 1. Event inbox
A durable list, usually a database table, into which every source writes. It has three pieces: the table, a **handler** (an HTTP endpoint that adds rows) and a **worker** (a background service that reads rows and starts runs). Each event has a status, and duplicates are removed using the source's own unique identifier. Start with one inbox per user.

An event that continues earlier work, such as a user's reply, resumes the existing session. Anything else opens a new one. When the run ends the worker marks its events done. The rules given are:
- The handler answers quickly, since webhook senders treat a slow reply as a failure. Expensive checks, such as looking for prompt injection, happen in the run.
- The inbox is the authority on what is pending. A worker that wakes reads the table first, so if a worker dies its replacement finds the same event and tries again.
- One active worker per inbox, which prevents duplicate work and overwriting. An event that arrives during a run can wait for the next run, be merged into the current one, or interrupt and restart it.
- Pending events are handled as a batch, so five quick messages get one reply.

### 2. Timers
A **follow-up** is a deadline the agent sets for itself. A **schedule** repeats at a known rhythm. Both live in a separate table, because the inbox holds only events ready to be worked on. A **scheduler** service polls the table at a fixed interval, finds what is due, marks a follow-up as done or moves a schedule to its next time, adds an event to the inbox and wakes the worker. A timer never starts a run by itself. You can write the scheduler or use a durable execution engine.

### 3. Memory
Memory is a directory of files backed by a database or object store, so it outlives the worker. The rule is to save only what cannot be looked up again, and to save a pointer when another system already holds the fact. Four kinds are kept:

| Kind | Content | Loaded at the start of a run |
|---|---|---|
| User instructions | What the user has said about behaviour | Whole file, every run |
| User notes | Role, preferences, corrections | One file at first; later only an index |
| Past messages | What the agent has already told the user | A file, or the last few messages added by the worker |
| Task progress | One file per ongoing task: done and left | An index, with files opened when needed |

Dreaming, a separate pass over past sessions, can replace outdated entries and find patterns visible only across many runs.

**In the context window.** Every run pays for the system prompt, tool definitions and loaded memory, so keep these small and use prompt caching. A new session has only that plus its events. A resumed session also brings back earlier messages and tool calls. A session that grows too long is compacted or replaced; both lose detail, so anything that must survive has to be written to memory as the work goes on.

### 4. Permissions
Each tool call either proceeds, is blocked or waits for approval.
- **Credential store:** a proxy outside the agent's environment adds the real credentials to outgoing requests. The agent never holds them.
- **Auto mode:** classifiers review higher-risk actions and block dangerous ones, and Claude looks for a safer way. The most important decisions still go to a person.
- **Deferred tool calls:** when a call needs approval or an answer, the run ends and the session is saved in the middle of that call. The user sees a request, for example as an interactive card built with MCP Apps. The answer returns as an inbox event that starts a new run and resumes the saved session. In the meantime the worker handles other events. Claude Code offers this through a hook that can defer a tool call.

### 5. Outbox
A run ends in one of three ways: a message is sent, the agent decides nothing needs saying, or a deferred call asks the user something. Most agents need only a "send" tool. A real outbox, a table of outgoing messages read by a **dispatcher** service, is worth building when you want to pace messages or recover from errors. The authors advise evals for how often the agent speaks, starting quiet and letting it earn more attention.

### With Claude Managed Agents
The service supplies memory stores with every change versioned and an option to attach a store read-only, which matters when the agent reads outside content. It separates harness, sandbox and session log, so a failed harness is replaced and continues from the last logged event. It has a credential vault, permission policies and scheduled deployments. A scheduled deployment starts a session directly and skips the inbox. You still build follow-up timers, the inbox and, if needed, the outbox.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Cost per solved task, newer against older model | 78% lower | Opus 5.5 against Opus 5, one long-horizon coding benchmark, not named in the text |
| Same comparison on typical workloads | 40% lower | Opus 5.5 against Opus 5, workloads not described |

These figures explain why such agents have become affordable. Nothing is measured about the architecture itself.

## Limits
- The authors call permissions the riskiest part, because a run holds the user's access and works unattended.
- Both ways of shortening a long session lose information.
- They advise most teams to begin with one agent and to split only when the breadth of the task justifies the extra tokens.
- Dreaming on the managed service is a research preview.

Our caution: this is vendor guidance without a case study or failure data. Three gaps matter when building it. First, a retried event repeats a run, so actions already taken outside, such as a sent email, can happen twice; the article does not discuss making them safe to repeat. Second, the scheduler is described as updating the timer and then adding the event. If those two writes are not one database transaction, a crash between them loses the event. Third, no sandbox appears among the five parts, although Anthropic's own containment article says a classifier is no substitute for one. Memory that a run writes after reading outside content also needs a check, which is mentioned only as a read-only option.

## Use it
- Route every trigger through one inbox table with a source identifier and a status, as soon as an agent has more than one way to wake up.
- Write the timer update and the new inbox row in one transaction, and give outside actions a unique key so a retry does not repeat them.
- End the run when approval is needed and resume from the saved session, instead of keeping a process waiting.
- Keep user instructions, past messages and task progress in separate files, and load only instructions and indexes at the start.
- Attach memory read-only to any run that handles web pages, email or other outside text, and let a separate checked process write.
- Measure messages sent, messages ignored and important events missed before you allow the agent to speak more often.

## Quotes
> An always-on agent is not actually “always on.” This is just a description of the user experience.

> As a rule of thumb, memory should only hold what the agent can’t look up again.

> In practice, it’s better for the agent to start quiet and then earn more of the user’s attention over time.

## Related
- The components of agent memory, on dreaming: https://www.anthropic.com/research/components-of-agent-memory (note: components-of-agent-memory)
- How we built Claude Code auto mode: https://www.anthropic.com/research/claude-code-auto-mode (note: claude-code-auto-mode)
- Scaling Managed Agents, on separating harness, sandbox and session: https://www.anthropic.com/research/managed-agents (note: managed-agents)
- When to fold subagents into your main agent loop: https://claude.com/resources/articles/building-agents-when-to-fold-subagents-into-your-main-agent-loop
- Hook that defers a tool call: https://code.claude.com/docs/en/hooks#defer-a-tool-call-for-later
- Scheduled deployments: https://platform.claude.com/docs/en/managed-agents/scheduled-deployments
- How we contain Claude across products, the containment article our caution cites; this page does not link it: https://www.anthropic.com/research/how-we-contain-claude (note: how-we-contain-claude)
