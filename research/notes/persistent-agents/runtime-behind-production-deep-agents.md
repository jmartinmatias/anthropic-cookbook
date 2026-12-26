---
title: "The runtime behind production deep agents"
authors: "Sydney Runkle, Vivek Trivedy"
publisher: LangChain
date: 2026-04-20
url: https://www.langchain.com/blog/runtime-behind-production-deep-agents
kind: article
theme: persistent-agents
source: lc/runtime-behind-production-deep-agents
read: full text; figures not viewed, including one that holds the list of default harness features
---

# The runtime behind production deep agents

**In one line:** Save the agent's state after every step, and waiting for people, surviving crashes, running on a schedule and replaying mistakes all become possible.

## Abstract
The guide separates the harness (prompts, tools, skills and the model loop) from the runtime (the machinery that keeps an agent running). It lists what production agents need and matches each need to a feature of LangSmith Deployment and its Agent Server. Durable execution, meaning progress saved after each step, is presented as the base for approvals, schedules, streaming and handling of overlapping messages. Memory, separation between users, guardrails, traces, sandboxes and open protocols complete the list. It ends with `deepagents deploy`, a command that packages an agent with all of this. The mechanisms are described precisely enough to rebuild elsewhere, but only one result is given and it concerns the harness.

## Problem
An agent loop can run for minutes or hours, start subagents, or wait days for approval. A normal web server loses that work when a process dies and ties up a worker while it waits. Serving more than one user, running code the model wrote, and working out why an agent went wrong add further needs that a harness alone does not meet.

## What they did

### Saving progress
Agents run from a managed task queue. After each super-step (one round of the agent's graph) a checkpoint is written to PostgreSQL by default, filed under a `thread_id`.

- If a worker crashes, its lease on the run is released and another worker continues from the latest checkpoint.
- A run that waits for a person gives up its worker and sleeps for as long as needed.
- Retry rules set the delay, the number of attempts and which errors count, for each node of the graph.

### Two kinds of memory
Short-term memory is the state of one thread and lives in its checkpoints. Long-term memory lives in the Agent Server store, a key-value service whose entries are grouped by a namespace such as user plus "memories". The scope can be a user, an assistant, an organisation or a mix. It can be searched by meaning if embeddings are configured, read directly through an API, and kept in your own database when self-hosted. The authors advise keeping this data in a standard format you control, so that a change of model does not lose it.

### Separating users
- **Data:** an `@auth.authenticate` handler identifies the caller on every request. Handlers such as `@auth.on.threads` tag new items with an owner and filter what each caller can read.
- **Acting for someone:** Agent Auth handles sign-in and token storage, so the agent uses the person's own access to other services.
- **Operators:** role-based access decides which team members may deploy, configure or view traces.

### Waiting for people
`interrupt()` pauses the run and hands a payload to the caller. `Command(resume=...)` continues it, and the value supplied becomes the return value of the pause. The pause can sit inside a tool, so the approval rule travels with that tool. The reply may be an approval, a refusal with reasons, an edited draft or missing facts. Several paused branches can be answered together or one at a time. The two main uses are checking a serious action before it runs, and letting the agent ask a question it cannot settle.

### Live use
Clients can stream full state, changes, tokens or custom events, for one run or a whole thread. A client that reconnects sends `Last-Event-ID` and receives what it missed.

When a message arrives during a run, there are four choices:

- `enqueue`, the default and safest, makes it wait;
- `reject` refuses it;
- `interrupt` stops the run, keeps its progress and continues with the new message, which can leave a tool call half done;
- `rollback` stops the run and discards its progress, including the original message.

### Guardrails in code
Rules that must always apply belong in middleware, which wraps the loop at `before_model`, `wrap_model_call`, `wrap_tool_call` and `after_model`. Two examples are removing personal data before the model or the traces see it, and capping calls to a paid service. Built-in classes include `PIIRedactionMiddleware`, `ToolCallLimitMiddleware`, `ModelRetryMiddleware`, `ModelFallbackMiddleware`, `SummarizationMiddleware` and `HumanInTheLoopMiddleware`.

### Seeing and replaying
Every deployment records model calls, tool calls, subagents and middleware. Runs can be filtered by user, cost, delay, error or feedback. Automatic graders score live traces, and Engine looks for common failures. Time travel picks an old checkpoint, optionally edits its state, and continues on a new branch while the original stays intact. Model calls, tool calls and pauses all happen again on the new branch.

### Running code
With a sandbox configured, the agent gains an `execute` tool; without one, it cannot see that tool. Daytona, Modal, Runloop and LangSmith Sandboxes are supported. The guide stresses that a sandbox protects the host only. Text planted in a web page or email can make the agent run commands inside it, and any key stored there is lost. A proxy running beside the sandbox therefore adds keys to outgoing requests.

### Schedules
Scheduled runs get the same saving, tracing and access rules as others. Times use UTC.

- A schedule tied to a thread (`client.crons.create_for_thread`) adds each run to one conversation, which suits an agent that should remember what it already reported.
- A schedule without a thread (`client.crons.create`) starts fresh each time. The thread is deleted afterwards unless `on_run_completed` is set to `"keep"`.

Schedules keep running and costing money until deleted.

### Connecting and packaging
Each deployment offers an MCP endpoint (a protocol for tools), an A2A endpoint (for calls between agents) and webhooks that send results onward. `deepagents deploy` reads `deepagents.toml`, where only the name is required, and picks up `AGENTS.md`, a `skills/` folder and `mcp.json`. The harness is MIT licensed.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Gain from changing only the harness | 13.7 points | Deep Agents on Terminal Bench 2.0; LangChain's own test, model not named here |

## Limits
The authors note that the `interrupt` choice for overlapping messages needs careful cleanup of half-finished tool calls, that sandboxes do not protect their own contents, and that LangSmith Sandboxes were in private preview at the time.

Our caution: this is a guide to the vendor's own product, and the one result says nothing about the runtime. Continuing from the last saved step means that a step cut off midway may run again, so an email or payment could happen twice; the guide does not cover this for tools with outside effects, and replaying an old checkpoint carries the same risk. It dates from April 2026. LangChain's December articles describe a different tool, `mda`, an `instructions.md` file, and steering a run in progress as a further way to treat a new message, so check current names before copying commands.

## Use it
- Save state after each step and release the worker while waiting, for any agent that needs approvals.
- Put the approval pause inside the risky tool so that every path to it is covered.
- Give each outside action a unique key and check it before acting, because a resumed step can repeat.
- Tie a monitoring schedule to one thread when the agent must know what it already reported, and use fresh threads for independent batches.
- Enforce spending and call limits in code around the loop, never in the prompt.
- Keep keys outside the sandbox and add them on the way out.

## Quotes
> These policies belong in code, not in a prompt.

> sandboxes protect your host, not the sandbox itself

> delete crons when you're done with them

## Related
- Improving Deep Agents with harness engineering, source of the benchmark gain: https://blog.langchain.com/improving-deep-agents-with-harness-engineering/
- The agent improvement loop starts with a trace: https://www.langchain.com/conceptual-guides/traces-start-agent-improvement-loop
- You don't know what your agent will do until it's in production: https://blog.langchain.com/you-dont-know-what-your-agent-will-do-until-its-in-production/
- Going to production guide: https://docs.langchain.com/oss/python/deepagents/going-to-production
- Model Context Protocol: https://modelcontextprotocol.io/
- A2A protocol: https://a2a-protocol.org/
