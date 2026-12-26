---
title: "Resume stopped agents, and 15 other guide pages of the Agent Development Kit (ADK)"
authors: "Google"
publisher: Google
date: 2026-12-26
url: https://adk.dev/runtime/resume/
kind: docs
theme: persistent-agents
source: gg/docs-adk-persistence
read: 16 pages, date read 2026-12-26 because no page prints its own date (ambient agents, resume, human input, sessions overview, session, rewind, state, memory, context, compaction, caching, events, artifacts, managed agents, deferred scheduling, Agent Runtime deployment); all prose and Python samples in full, the same samples in TypeScript, Go, Java and Kotlin mostly skimmed for comments that differ; the linked pages on tool confirmation, long-running tools, session migration, Memory Bank and pricing were not read
---

# Resume stopped agents, and 15 other guide pages of the Agent Development Kit (ADK)

**In one line:** ADK can sleep, resume and rewind, but the default session and memory stores vanish on restart, resuming is manual, and a tool that was cut off runs again.

## Abstract
ADK is Google's open framework for building agents in Python, TypeScript, Go, Java and Kotlin. These pages explain how an agent keeps its place across restarts, waits and long histories. They contain no measurements. Persistence is a set of separate choices, each off or temporary until you pick a service. Google states plainly that a resume may repeat tools. Several features are experimental or in preview, and support differs by language.

## Problem
An agent that waits for days will meet restarts, repeated messages and a growing history. Its builder must know what the framework saves and what it repeats.

## What they did

### Three stores
| Store | Lost on restart | Survives |
|---|---|---|
| Session: the event history and `state` of one conversation | `InMemorySessionService`, the default | `DatabaseSessionService` (PostgreSQL, MySQL, SQLite; Python and Go), `VertexAiSessionService` (not listed for TypeScript) |
| Memory: searchable knowledge across sessions | `InMemoryMemoryService`, the default | `VertexAiMemoryBankService`, `VertexAiRagMemoryService` |
| Artifacts: files with version numbers | `InMemoryArtifactService` | `GcsArtifactService`, `FileArtifactService` (Kotlin) |

Artifacts have no default: without a service, saving a file raises a `ValueError`. The database service locks rows on PostgreSQL, MySQL and MariaDB, so several copies of a server can share a session. SQLite is not on that list. ADK Python 1.22.0 changed the database layout and needs a migration. In Go, call `database.AutoMigrate` at every start.

### What is saved, and when
An **event** records one step: a message, a tool request, a tool result or a change of state. The Runner, which drives the agent, hands each event to the session service through `append_event` and only then passes it to your program.

A change a tool makes to `tool_context.state` is not written at once. It travels in the `state_delta` of the next event. A file is usually stored earlier, at the moment of `save_artifact`. So a crash can leave a file or an outside effect that the session knows nothing about.

The prefix of a state key sets its reach: none for this session, `user:` for all sessions of a user, `app:` for everybody, `temp:` for the current invocation (one request and all work until its answer), after which it is discarded.

### Resuming after a crash
Set `ResumabilityConfig(is_resumable=True)` on the `App`. Then call `runner.run_async` or `/run_sse` with the user, the session and the old `invocation_id`, which you find in the event history.

- Finished tool results are restored. If tools A and B succeeded and C failed, only C is requested again.
- **Tools run at least once, not exactly once.** For purchases and similar actions, Google tells you to make the tool check for an earlier run.
- Sequential, loop and parallel agents continue from their saved position. Custom agents need checkpoints that you write.
- Changing the workflow between stop and resume is not supported, and neither is resuming from the ADK web interface or command line.

The page lists Python, Java (experimental) and Kotlin.

### Waiting for a person
- **In a graph workflow** (version 2.0.0), a node yields `RequestInput(message, payload, response_schema)`. The workflow pauses, and the reply becomes the input of the next node. In TypeScript and Go, `rerunOnResume` makes the node run again from its first line instead.
- **Inside an agent**, `FunctionTool(..., require_confirmation=True)` asks yes or no before a tool runs. In the Go sample, the client receives an `adk_request_confirmation` event and must send back a `FunctionResponse`.

The answer reaches a sleeping agent only because your program sends it as a new call to the same session. **Not stated:** any limit on the wait, reminder, expiry or default answer.

### Events and schedules
Trigger endpoints accept Google's Pub/Sub messages and Eventarc events. They are off until you pass `--trigger_sources "pubsub,eventarc"`. ADK has no scheduler here: Cloud Scheduler publishes to a Pub/Sub topic on a cron schedule.

- Every event, and every redelivery, starts a **new session** with a random ID. A crash is repaired by sending the message again, so the whole task repeats.
- The run must end within 10 minutes. For longer work Google suggests pull subscriptions, Cloud Run Jobs or a pool of workers.
- Temporary errors are retried 3 times, then the endpoint returns 500 and the sender tries again. Messages that keep failing go to a dead-letter queue only if you configure one.
- The agent receives `data` and `attributes`. The message's `messageId` is not mentioned as passed on, so put your own unique ID in the data.

For other sources use `/run` with `--auto_create_session`. There you choose the `session_id`, so a schedule can return to one conversation.

### Memory across sessions
Nothing enters memory until your code adds it, for instance with `add_session_to_memory` in `after_agent_callback`.

- **Memory Bank:** a model extracts facts and merges them with older ones, and search is by meaning.
- **RAG memory:** stores whole transcripts and searches by similarity.
- **In-memory:** stores whole conversations with keyword search.

Reading needs a tool: `preload_memory` fetches at every turn, `load_memory` when the agent decides. How long memories last and how to remove a wrong one are not stated.

### Shrinking a long history
Compaction starts only when you add `EventsCompactionConfig`, and older events are then replaced in the prompt by a model's summary.

- **By tokens:** `token_threshold` with `event_retention_size`, the number of recent events kept word for word. It is checked before a model call and after each invocation.
- **By turns:** `compaction_interval` with `overlap_size`. It runs only after an invocation ends, so it cannot help inside one long run.

If both are set and the token limit is passed, the turn-based one is skipped for that turn. Early instructions and inputs are summarised too. Whether the original events stay in storage is not stated, nor is the default summarising model.

Caching (`ContextCacheConfig`, experimental) cuts the cost of repeated prompt text but saves no progress.

### Rewinding
`runner.rewind_async(..., rewind_before_invocation_id=...)` (Python, Kotlin) undoes the named request and all later ones. The model forgets them, but the log keeps them. It does not restore `user:` or `app:` state and files, nor anything outside ADK. It is not one atomic step, so never rewind a session that is active.

### Google's hosted agents
`ManagedAgent` (preview, Python 2.4.0) calls an agent that Google runs, such as `antigravity-preview-09-2026`. The local session keeps two IDs, `interaction_id` and `environment_id`. History and sandbox live on Google's side, for a time not stated. Your own Python tools cannot be used, and background polling is not fully supported.

### Cheap, slow model calls
`RunConfig(service_tier=ServiceTier.DEFERRED)` (Python 2.10.0) queues model calls for off-peak capacity at a discount whose size is not printed. ADK sets no upper bound on the wait, and each model turn queues again. A restart loses the pending call.

### Deployment
Agent Runtime is Google's paid hosting, with a free tier and no price on the page. A Python deployment leaves out ADK's own API server and web interface.

### Settings that do less than their name says
- **`is_resumable`** restarts nothing and chooses no storage. The Kotlin sample pairs it with an in-memory session, which by our reading leaves nothing to resume after a restart.
- **`request_confirmation()`** only asks. Your tool must return, and later check `tool_confirmation.confirmed`. Only `require_confirmation=True` rejects the call for you.
- **`response_schema`** does not convert a reply. It must already have the right shape.
- **`add_memory`** in Memory Bank creates a separate entry each time, unless `enable_consolidation` is true.
- **A client deadline** on a deferred call stops the waiting, not the work or the bill, and the output is lost.
- **`ServiceTier.DEFERRED`** is ignored, with one warning in the log, unless the model has `use_interactions_api=True`. `ManagedAgent` ignores it always.
- **`is_final_response()`** is also true when a long-running tool has only started.
- **`escalate`** ends a loop. It does not call a person.
- **`ADK_TRIGGER_MAX_CONCURRENT`** counts per process, so ten servers allow ten times as many runs. Go versions 2.3.0 to 2.5.0 ignored the equivalent flag for Pub/Sub.

## Results
No experiments. Defaults and limits printed on the pages:

| Limit | Value | Applies to |
|---|---|---|
| Runs at once from triggers | 10 in Python, 100 in Go | each process |
| Retries of temporary errors | 3, starting at 1.0 s | delay capped at 30.0 s in Python, 10.0 s in Go |
| Time for a triggered run | 10 minutes | Pub/Sub push and Eventarc |
| Cache lifetime | 1800 seconds or 10 uses | `ttl_seconds`, `cache_intervals` (1 to 100) |
| Failed reads before giving up | 5 in a row | deferred model calls |
| Compaction | no default printed | samples use 4000 tokens and 5 events, or 3 turns and 1 overlap |

## Limits
Google admits the repeated tools, the gaps in rewinding, the 10 minute ceiling and the experimental parts.

Contradictions between the pages:
- The state page says a key without a prefix is saved with the session. The events page groups it with `temp:` as belonging to the current invocation.
- The prose says a `user:` file name works across sessions. A comment in the Go sample limits this to the Google Cloud Storage service.
- Tool sign-in is listed as supported in Java, but the Java sample says the call is not implemented yet.

**Our caution:** this is a vendor describing its own product, and we did not run it. The webhook sample answers "ok" without looking at the agent's reply, so a failed run would go unnoticed. The sign-in sample writes the credential into `user:` state, which places a secret in the session database. A run that passes 10 minutes may, by our reading, be delivered again while the first copy still works. Expired session IDs are mentioned, but no expiry period is given.

## Use it
- Choose all three stores before the first real user: a database for sessions, Memory Bank or RAG for memory, cloud storage for files.
- Give every tool with an outside effect a key from the business case, such as order number plus action, and check it before acting.
- Write a small supervisor that finds unfinished invocations and calls `run_async` with their IDs. No page describes an automatic one.
- Build the waiting rules yourself when people approve: deadline, reminder and default answer.
- Set token-based compaction for long unattended runs, and keep goals and decisions in `state`.
- Finish sleeping workflows before you deploy a changed graph.

## Quotes
> Each redelivery creates a new session. Trigger workloads are stateless by design.

> these changes aren't immediately written to persistent storage

> Timing out stops ADK from polling for the result, but does not stop the backend.

## Related
- [Tool confirmation](https://adk.dev/tools-custom/confirmation/) and [long-running tools](https://adk.dev/tools-custom/function-tools/#long-run-tool), which hold the details of how a client replies
- [Memory Bank overview](https://cloud.google.com/vertex-ai/generative-ai/docs/agent-engine/memory-bank/overview)
- In this library: [the tutorial built on these parts](build-long-running-ai-agents-that-pause-resume-and-never-lose-context-with-adk.md), and for comparison [docs-agents-api](docs-agents-api.md)
