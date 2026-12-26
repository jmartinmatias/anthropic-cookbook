---
title: "Scaling Managed Agents: Decoupling the brain from the hands"
authors: "Lance Martin, Gabe Cemaj, Michael Cohen"
publisher: Anthropic
date: 2026-04-08
url: https://www.anthropic.com/research/managed-agents
kind: article
theme: persistent-agents
source: an/managed-agents
read: full
---

# Scaling Managed Agents: Decoupling the brain from the hands

**In one line:** Keep the record of what happened outside both the loop that calls the model and the machine that runs its code, and any of the three can crash or be replaced without losing the work.

## Abstract
Anthropic explains how it rebuilt its hosted agent service. The first version put the session record, the harness (the loop that calls the model and routes its tool calls) and the sandbox (the machine where code runs) into one container, so a failed container meant a lost session. The new version separates them behind a few small interfaces: the session is a durable log, the harness keeps no state, and the sandbox is just another tool. Credentials moved out of reach of the code the model writes. Waiting time before the first response fell sharply. The article is an account by the builders, with two latency figures and no reliability numbers.

## Problem
With everything in one container, the container became something that had to be nursed. If it died, the session was gone. If it hung, the only view was a WebSocket event stream in which a harness bug, a lost packet and an offline container looked the same. Opening a shell inside was close to unacceptable, because the container also held user data. Customers who wanted Claude to work in their own private cloud network had to join their network with Anthropic's or run the harness themselves. Code written by the model also ran beside the credentials, so a prompt injection only had to make Claude read its own environment.

A second problem is that harnesses contain guesses about what the model cannot do, and the guesses expire. Sonnet 4.5 ended tasks early when it sensed its context limit, so the team added context resets. On Opus 4.5 the behaviour was gone and the resets were useless weight.

## What they did

### Three parts behind stable interfaces
The comparison is with operating systems, where a call such as `read()` outlived the disks it was written for. The team fixes the shape of the interfaces and leaves open what runs behind them.

| Part | What it is | What it promises |
|---|---|---|
| Session | Append-only log of every event | Durable, and can be read from outside |
| Harness | Loop that calls Claude and routes tool calls | Holds nothing that must survive a crash |
| Sandbox | Place where code runs and files change | Can be replaced at any time |

### The sandbox becomes a tool
The harness left the container and calls it like any other tool: `execute(name, input)` returns a string. If the container dies, the harness catches that as a tool error and passes it to Claude. If Claude decides to try again, a new container is made from a standard recipe with `provision({resources})`.

### How a run resumes
During the loop the harness writes each event with `emitEvent(id, event)`. When a harness fails, a new one starts with `wake(sessionId)`, fetches the log with `getSession(id)` and continues from the last event.

### Credentials outside the sandbox
Giving tokens a narrow scope was rejected as the main defence, since it again assumes that Claude cannot do much with a limited token. Instead, the tokens are never reachable from where generated code runs. There are two patterns:
- **Bound to the resource.** For Git, the access token is used to clone the repository while the sandbox is being set up and is wired into the local remote. Push and pull work, and the agent never handles the token.
- **Held in a vault.** For custom tools through MCP (a standard protocol for connecting tools), OAuth tokens stay in a vault. Claude calls a proxy with a token tied to the session, and the proxy fetches the real credential and makes the outside call. Not even the harness sees it.

### The session is more than the context window
Compaction, memory files and trimming all make choices that cannot be undone about what the model will still see. Here the full log stays in the session. `getEvents()` returns slices of it by position, so the harness can continue where it stopped reading, go back a few events before a certain moment, or reread what led to an action. Fetched events can be reshaped before they reach the model, for example to improve prompt cache hits. Storage that can be recovered belongs to the session, and choosing what the model sees belongs to the harness, because nobody can predict what later models will need.

### Many brains, many hands
A session used to pay for container setup before the first inference, even when it never ran code. Now inference starts as soon as pending events are read from the log, and a container is created only when a tool call needs one. Scaling out means starting more harnesses without state. One brain can also use several execution environments, and since no environment belongs to one brain, brains can pass them to each other. The authors say earlier models could not manage several environments, which is why they began with one container.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Median (p50) time to first token | down roughly 60% | Anthropic's own service, before against after the separation |
| Slowest cases (p95) time to first token | down over 90% | same |

Absolute times, sample size and period are not given. Improvements in recovery and debugging are described but not measured.

## Limits
- The authors state that they make no assumption about how many brains or hands are needed, or where they run.
- Choosing between several environments is a harder task for the model than working in one shell.
- They accept that the harness behind the interfaces will keep changing.

Our caution: this describes the vendor's own product. The latency gain comes mainly from not starting containers that are not needed, so a service that already starts them late would gain less. Work inside a container that dies, such as uncommitted files, is not covered by the event log, and the article does not say how it is restored. Resuming from the last event also leaves open what happens when a tool had already acted but its result was not yet logged.

## Use it
- Store an append-only event log outside the process that runs the loop, and write to it before and after each tool call, for any agent that runs longer than one request.
- Test recovery by killing the harness in the middle of a run and starting a new one from the log alone.
- Treat the sandbox as disposable: script its setup and return its failure to the model as a normal tool error.
- Keep credentials in a proxy or bound to a resource during setup, whenever the agent can read outside text or run generated code.
- Keep the complete record even when you compact the context, so a later model or tool can reread what was dropped.
- Start containers on the first tool call that needs one, if users wait for the first reply.

## Quotes
> Because the session log sits outside the harness, nothing in the harness needs to survive a crash.

> The structural fix was to make sure the tokens are never reachable from the sandbox where Claude’s generated code runs.

> The resets had become dead weight.

## Related
- Effective harnesses for long-running agents: https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents (note: effective-harnesses)
- Harness design for long-running apps: https://www.anthropic.com/engineering/harness-design-long-running-apps (note: harness-design-long-running-apps)
- Building effective agents: https://www.anthropic.com/engineering/building-effective-agents
- Effective context engineering for AI agents: https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents
- Paper cited for keeping context as an object outside the window: https://arxiv.org/abs/2512.24601
- The Bitter Lesson, cited for assumptions that go stale: http://www.incompleteideas.net/IncIdeas/BitterLesson.html
- Later product article on the same design: https://claude.com/resources/articles/building-with-claude-managed-agents (note: building-with-claude-managed-agents)
