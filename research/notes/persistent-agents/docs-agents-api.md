---
title: "Agents API overview, and 20 of its guide pages"
authors: "OpenAI"
publisher: OpenAI
date: undated
url: https://developers.openai.com/api/docs/guides/agents-api/overview
kind: docs
theme: persistent-agents
source: oa/docs-agents-api
read: 21 pages as served on 2026-12-26 (runtime comparison, overview, architecture, configuration, sessions, managing sessions, events, automatic review, outcomes, memory and history, automations, webhooks, multi-agent, errors, observability, sandbox lifecycle, sandbox security, hosted and self-hosted sandboxes, functions, vaults), all prose and JSON in full; SDK code samples skimmed, diagrams known only from their descriptions; the quickstart, API reference, MCP, computer use, plugins, files, templates, tracing, prebuilt agent, provider and Bedrock pages were not read
---

# Agents API overview, and 20 of its guide pages

**In one line:** OpenAI hosts the Codex agent loop and keeps the conversation for you, but by default nothing reviews actions, nothing caps spending and the sandbox can reach the whole internet.

## Abstract
The Agents API runs the harness behind Codex (the loop that calls the model and its tools) on OpenAI's servers. Your program creates a session, sends messages and reads events. These pages explain each part and contain no benchmark. Their value is the list of defaults and exceptions: several settings do less than their names suggest, and most success signals only mean that a step ended. The service is in beta, keeps data only in the United States and does not support Zero Data Retention, even with your own sandbox.

## Problem
An agent that works for days needs a loop, saved state, a place to run code, timers and recovery. Teams that rent these must know what stays their own job.

## What they did

### The main objects
| Object | What it is |
|---|---|
| Agent | Model, instructions, tools and MCP servers (MCP is a standard way to connect tools). Can be saved and reused by `agent_id` |
| Environment | Optional place for files and commands: `none`, `openai_hosted` or `self_hosted` |
| Session | One lasting conversation with its settings and saved work |
| Turn | One cycle of work inside a session. Only one main turn runs at a time |
| Events and items | Events are live and never replayed. Items are the saved messages and tool calls |

### Who runs what
OpenAI runs the loop in all three environments. With `self_hosted`, a program on your machine, `codex exec-server`, connects outward and carries out commands. Startup, reconnection, shutdown and files are then your job. Function tools always run in your application, and if your handler is down the agent can stay waiting.

### Continuing a session
- **Message to an idle session:** starts a new turn with the full conversation.
- **Message during a turn:** steers that turn. If every message needs its own answer, queue them yourself.
- **Retry a message:** safe for 24 hours with the same `Idempotency-Key`.
- **Retry creating a session:** not safe. It can run the task twice. Put your own request ID in `metadata`, search for it first, and switch off automatic SDK retries.
- **Lost stream:** open a new one, then read the saved items and `required_actions`.

A session copies its agent's settings at creation. Later you can change its model, tools, effort and service tier, but not its `instructions` or `multi_agent`. A corrected prompt therefore never reaches a session that already exists.

### What is kept and what is lost
- **Conversation:** kept until you delete the session, or until `expires_after` runs out (1 to 43,200 minutes without activity). The pages mention no expiry unless you set one. Old context is compacted automatically, and you cannot set the threshold.
- **Hosted files:** they last as long as the sandbox. Keep-alives run between turns, but if they stop for an hour the sandbox may be deleted. This cannot be configured. After the error `idle_timeout` you need a new session and must supply the inputs again.
- **Outputs:** files in `/workspace/outputs` become fixed downloadable copies when a turn completes, and survive the sandbox.
- **Self-hosted files:** a new machine under the old environment ID starts empty, so make snapshots.

### Schedules
An **automation** is `periodic` (a five-field cron expression with a time zone) or `once` (`run_at`, a Unix time in seconds). It targets a `new_session` or an `existing_session`. Periodic runs get a small random delay. If the session is busy, the task waits. It never interrupts, and it cannot supply a missing approval or tool result.

Each attempt is recorded as an invocation. Its status `completed` means the task was delivered, not done. Pausing or deleting does not stop work already accepted.

The `automations` tool, absent by default, lets an agent plan its own follow-ups. It can only wake its current session and only manage schedules it made there. Removing the tool leaves its schedules running.

### Memory across sessions
- **`memory`:** editable text notes with a path and revision number. By default the agent is prompted to save and update notes on its own. Your `instructions` on the tool replace that guidance. The pages show no read-only switch, only an instruction to leave notes alone.
- **`history`:** search over the conversations of sessions attached to the same store.

If you leave out `store_id`, a new store is created with the session, so nothing carries over. Notes can be deleted through the API, but a memory store cannot. Deleting a history store keeps its sessions.

### Approvals and automatic review
`review` belongs to the session and defaults to `"none"`. That does not mean "ask me": most actions simply run within the sandbox's limits. With `"auto_review"`, a model managed by OpenAI judges risk and user intent, then approves or denies. It covers risky shell commands, file changes, extra permissions, network requests and MCP calls that need confirmation, for subagents too.

- The project needs access to the feature, and a reused hosted environment (`environment_id`) is not eligible.
- On your own machine the setting does not create a sandbox. The container must allow Codex to make one.
- The mode can change only between tasks.
- Browser access and sign-in requests still go to your application, and MCP forms keep their own flow. The pages offer no general human approval step.
- **They do not say what happens when the reviewer fails, times out or is wrong**, nor what the agent does after a denial.

### Outcomes
An outcome is a definition of success checked by a second model. You send `agent.session.input.set_outcome` with `outcome.model`, `outcome.input` (the criteria) and `max_iterations`, which counts checks, so 1 gives feedback without any revision. After a turn completes, the evaluator returns `pass` or `needs_revision` with feedback, and the agent revises while checks remain.

- The evaluator sees files in the shared workspace, not the conversation. Facts it needs must be in `outcome.input` or in files.
- `agent.session.turn.completed` arrives before the verdict. A listener that stops there reads unchecked work.
- `evaluation.failed` or `evaluation.interrupted` means there is no verdict. A new message can cause the second.
- After the last failed check the agent stops revising, and the turn still counts as completed.
- A `pass` leaves the outcome active, and later turns use up the remaining checks. Clear it before an unrelated task.

### Subagents
They are off until `multi_agent.enabled` is true. `max_concurrent_subagents` defaults to 6 and limits how many run at once, not how many are created. Each has its own context, but all share one filesystem. They inherit MCP tools with their credentials, and web search, but cannot use function tools. Instructions can suggest a model for them, but the main agent may choose another.

### Secrets and network
A **vault** holds credentials outside the prompt. MCP tokens are used from OpenAI's side. For hosted sandboxes, an `environment_variable` credential shows the code only a placeholder, and a proxy inserts the real value for hosts in `allowed_hosts`, over HTTPS on port 443 or 8443. This does not work in self-hosted sandboxes, for function tools or for signing a request locally. If you replace such a secret, only new sessions get it. Deleting a credential neither stops a running session nor cancels the token at its provider. Plain `env` values are readable by the agent's code.

`network.access` is `enabled` by default, meaning open outbound traffic. `restricted` takes 1 to 100 exact host names. `disabled` blocks outbound traffic. Hosted MCP servers of the stdio type need `enabled`. Remote MCP servers are called from OpenAI's service, so by our reading these rules do not cover them.

### Errors and recovery
A failed turn usually leaves the session usable: wait until it is `idle`, check what was already done, then ask for the unfinished part. A failed session is final and needs a replacement. Idle does not mean success, and even a completed turn may contain failed tool calls.

Webhooks cover five events: created, action required, in progress, idle and failed. None reports a turn's result, an evaluator's verdict or a reached budget. For a self-hosted sandbox, the API waits up to five minutes for a connection. Then the message fails and is not replayed.

### Money
You pay for tokens, tools and hosted container time. Review tokens are extra. `spend_control.limit` is in US cents and has no default. It is best effort: readings lag, running work goes on, and if spending cannot be read the agent may continue. Both fields show `null` when the project lacks the feature, so read the value back. At the limit the turn fails with `session_budget_exceeded`, and raising the limit can restart the work without a new message.

## Results
No experiments. The limits printed on the pages:

| Limit | Value | Applies to |
|---|---|---|
| Size | under 4 MiB each | instructions with tools; message with output schema; one function result |
| Safe retry window | 24 hours | messages, not session creation |
| Subagents at once | 6 by default | one main agent |
| Outcome checks | 1 to 10 | each outcome |
| Session expiry | 1 to 43,200 minutes | only if set |
| Hosted sandbox | `medium`: 2 vCPU, 4 GB | default; `small` has 1 vCPU and 1 GB, `large` 4 vCPU and 16 GB |

## Limits
OpenAI admits that budgets and usage figures are best effort, that shortened command output is not marked, and that pending input may be lost in a crash.

Contradictions between the pages:
- The security and self-hosted pages say automatic review applies restricted network access. The review page says it leaves the network rules unchanged.
- The overview presents webhooks as a way to learn that the agent finished. The webhook page says idle proves no success.
- The configuration page mentions a GA (general availability) version of the API, while the samples send the beta header.
- The same event is `agent.session.requires_action` in the stream and `agent.session.action_required` as a webhook.

**Our caution:** this is a vendor describing its own beta product, and we did not run it. The pages name no limit on turn length, number of subagents or schedule frequency. The samples for scheduled new sessions show no budget, review mode or expiry, so check in the API reference whether these can be set there. What a schedule does once its session has expired is not explained.

## Use it
- Set `spend_control`, `review: "auto_review"`, a `restricted` network and `expires_after` on every unattended session, then read the session back to confirm them. Choose an expiry longer than the gap between scheduled runs.
- Build human approval as a function tool in your application when an action cannot be undone. Do not offer the same action through MCP, because subagents inherit MCP tools.
- Judge a run by turn status, tool results and verdict, never by `idle` or a `completed` invocation.
- Keep goals and progress in `/workspace/outputs`, a memory note or your own database, because a lost sandbox cannot be rebuilt from the conversation.
- Start a fresh session when instructions change, and pass the memory `store_id` explicitly so that knowledge carries over.

## Quotes
> Setting `review` to `"none"` does not send those actions to your application for manual approval.

> If the API cannot check spend, work can continue.

> The evaluator can read files in the shared workspace but can't see the agent's conversation.

## Related
- [Introducing the Agents API](https://openai.com/index/introducing-the-agents-api), the launch article (note: [introducing-the-agents-api](introducing-the-agents-api.md))
- [Agents SDK](https://developers.openai.com/api/docs/guides/agents/sdk), OpenAI's option for running the loop in your own program
- [Bedrock Managed Agents](https://developers.openai.com/api/docs/guides/agents-api/bedrock-managed-agents), the AWS service built on this API
- For comparison in this library: [managed-agents](managed-agents.md) and [langsmith-managed-agents](langsmith-managed-agents.md)
