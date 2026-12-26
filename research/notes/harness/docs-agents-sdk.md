---
title: "Agents SDK, and 8 of its guide pages"
authors: "OpenAI"
publisher: OpenAI
date: undated
url: https://developers.openai.com/api/docs/guides/agents/sdk
kind: docs
theme: harness
source: oa/docs-agents-sdk
read: full text of 9 pages, as served on 2026-12-26 (overview, agent definitions, running agents, orchestration, guardrails, results, sandboxes, integrations and tracing, models), code samples included; the quickstart, the evaluation page and the TypeScript reference were not read; the Python manual has its own note
---

# Agents SDK, and 8 of its guide pages

**In one line:** a small Python and TypeScript library that runs the agent loop inside your own application, where a tool runs unless you attached a check to that very tool.

## Abstract
The OpenAI Agents SDK gives an application a loop, tools, delegation between agents, checks, saved state, sandboxes and tracing. Your server owns the tools, storage and approval decisions. The pages contain short examples and no measurement. For a builder, the gaps matter most: checks belong to one agent or one tool and not to the run, the simplest "sandbox" is a temporary folder on your own machine, and tracing is on by default. Several defaults that decide safety are not stated on these pages; most are in the [Python manual](docs-openai-agents-python.md), quoted below as "the manual".

## Problem
Calling a model directly leaves you to write the loop, run tools, keep history and pause for approval. In the Agents API, OpenAI runs all of that. The SDK sits in between: a ready loop inside your own application.

## What they did

### The loop and how it ends
`Runner.run()` in Python, or `run()` in TypeScript, repeats one cycle:
1. Call the current agent's model.
2. If it asked for tools, run them and go on.
3. If it handed over to another agent, switch and go on.
4. If it gave a final answer and wants no more tools, return.

A run can also end in two other ways. It **fails** on a turn limit, a guardrail exception or a tool error (in the manual, a tool error goes back to the model by default). Or it **pauses** for approval: `final_output` may then be empty and `interruptions` lists the waiting calls.

The word "turn" has two meanings. One page calls a whole run one turn. The sandbox page calls each model step a turn, and says that shell work may use none. The examples pass `max_turns=20`. No default is printed (the manual: 10 model calls), and neither source mentions a limit on money or total time.

### Defining an agent
An `Agent` has `name`, `instructions` (text, or a function that builds it for each user), `model`, `tools`, `handoffs`, `handoff_description`, `output_type` for structured answers, guardrails and MCP servers (outside tools through the Model Context Protocol). Hooks are named once and not explained (the manual: they observe, and no way to block is described). A `context` object carries user data and database clients to your code; the model does not see it.

### Four ways to keep state
| Strategy | Where it lives | Next time you send |
|---|---|---|
| `result.to_input_list()` (`history` in TypeScript) | Your application | The whole history |
| `session` | Your storage, through the SDK | The same session |
| `conversationId` | OpenAI's Conversations API | The ID and the new message |
| `previous_response_id` | OpenAI's Responses API | The last ID and the new message |

Pick one per conversation, because mixing local and server state can repeat context. The pages recommend sessions for durable memory. Their examples use `MemorySession` and `SQLiteSession("conversation_123")` without saying where either stores its data. The manual: this SQLite form is lost when the process ends, unless you add a file path.

### Two ways to use a second agent
- **Handoff:** the specialist takes over the conversation and answers the user. `last_agent` tells you who should receive the next message.
- **Agent as a tool** (`agent.as_tool()`): the manager calls the specialist for one bounded task and writes the answer itself.

The advice is to start with one agent and split only for different tools, rules or models. No limit on depth or number is given.

### Checks: what they see and what they miss
| Check | Runs | Misses |
|---|---|---|
| Input guardrail | On the first agent only | Agents reached by a handoff, unless `run_handoff_input_guardrails=True` (the manual) |
| Output guardrail | On the agent that gives the final answer | Everything done before that answer |
| Tool guardrail | On the function tool it is attached to | Other tools; the manual names handoffs, hosted, shell, patch and computer tools |
| `needs_approval=True` | Before that tool, also inside nested agents | Tools without the flag |

When an input guardrail sets `tripwire_triggered`, the run raises `InputGuardrailTripwireTriggered`. With `run_in_parallel=False` it finishes before the agent starts. In parallel mode the agent is already working while the check runs. The default is not stated; the manual says parallel.

**The pages describe no general permission step,** such as a deny rule or a mode for the whole run. By the loop above, a tool with no guardrail and no approval flag is simply run.

To approve, turn the result into a state with `to_state()`, call `state.approve(...)` or reject, and run again from that state. It can be stored and resumed later. The sample code approves everything in a loop, so do not copy it as a review. The pages advise tying an approval to the exact arguments and, for security work, treating a review that times out as a refusal. You have to build both. Codex's automatic reviewer does not come with the SDK.

### Sandboxes
A `SandboxAgent` works in a separate workspace while the loop and approvals stay in your application, where credentials belong too.
- **`Manifest`** lists the starting files, repositories, mounts, environment variables and users.
- **Capabilities** add tools. Shell, filesystem and compaction (shortening old context) are included by default. Skills and memory are optional.
- **A client** decides where it runs: `UnixLocalSandboxClient`, `DockerSandboxClient`, or a hosted one for Blaxel, Cloudflare, Databricks, Daytona, E2B, Modal or Vercel.

Names that promise too much:
- **Unix-local is for quick development.** The pages point to Docker when you want container isolation, so do not count the local client as a wall. The manual: on Linux it confines nothing.
- **`capabilities=[...]` replaces the defaults.** A list with only `Shell()` drops the file tools and compaction. The page's own memory example loses compaction this way. Add to `Capabilities.default()` instead.
- **A manifest shapes new workspaces only.** On a live session it cannot change the environment, users or mounts.
- **Snapshots skip mounted storage.**
- **Closing the network is up to you.** The Python Docker example passes `network_mode="none"`, the TypeScript one passes nothing, and no default is given. The manual: without it, Docker's own default applies.

### Resuming
Three things are saved separately: `RunState` (the loop, approvals and active agent), the sandbox session, and a `snapshot` of files for a fresh workspace. The runner takes a live session first, then the one inside `RunState`, then a serialised one you pass, and only then creates a new one. An older state can therefore win over the one you supply.

**Sandbox memory** is separate from sessions. When the sandbox session closes, the SDK distils lessons into `MEMORY.md` and `memory_summary.md`, and the summary is put into the next run. Once the capability is added, reading and writing are both on. The files last only if you keep the workspace, snapshot it or mount storage.

### Tools from outside, and tracing
Hosted MCP tools are called through OpenAI's side. Local ones connect from your process, which can filter and approve. The Python example of a hosted server sets `"require_approval": "never"`; the TypeScript one leaves the setting out, and the default is stated neither here nor in the manual.

Tracing is on by default. It records model calls, tool calls with their outputs, handoffs and guardrails, for viewing in OpenAI's Traces dashboard. The pages say that it can be reduced but do not name the setting (the manual: `tracing_disabled`, `trace_include_sensitive_data`).

### Models
Set `model` per agent, per run, or for the process with `OPENAI_DEFAULT_MODEL`. The built-in default can change with a release. Other providers are possible through adapters, documented elsewhere, and some features need OpenAI's Responses API.

## Results
No measurements reported.

## Limits
The pages admit that agent-level guardrails do not cover the whole workflow, that isolation and secrets depend on the sandbox provider, and that running the loop inside the sandbox, though convenient for prototypes, removes a boundary.

**Our caution:** this is a vendor describing its own product. It leaves out the turn limit's default, the guardrail mode's default, budgets, retries, what a handoff passes on (the manual: the whole conversation), and any automatic shortening of context for an agent without a sandbox (the manual: only if you set it up). It is also unclear whether a model set for the run beats one set on the agent (the manual: it does). The answers from the manual hold for Python 0.30.0; TypeScript may differ. We did not run the code.

## Use it
- Set `needs_approval` or a tool guardrail on every tool that changes something, and test that a new tool without either is caught in review.
- Write `run_in_parallel=False` on any input check that must finish before work starts.
- Pass `max_turns` on every run, and count tokens and time in your own code.
- Use Docker or a hosted sandbox with the network closed for work you do not trust, and keep credentials with the loop.
- Decide on tracing before real customer data passes through a run.
- Treat `MEMORY.md` as input that an earlier document could have influenced.

## Quotes
> Input guardrails run only for the first agent in the chain.

> If you pass a `capabilities` list, it replaces the default list

> Tracing is built into the Agents SDK and is enabled by default in the normal server-side SDK path.

## Related
- [Python manual, 0.30.0](docs-openai-agents-python.md) prints most defaults missing here.
- [Claude Agent SDK](docs-claude-agent-sdk.md) decides on tools centrally: hooks, deny rules and modes apply to the run. It has no turn or money limit until you set one.
- [Deep Agents](docs-python-deepagents-overview.md) also allows an action when no file rule matches, and its rules skip sandboxes.
- [Prebuilt middleware](docs-python-langchain-middleware-built-in.md) offers call limits and approval pauses as parts you add, and its shell runs on the host by default.
- [Agents API](../persistent-agents/docs-agents-api.md) is the version that OpenAI hosts. There, too, nothing reviews actions by default.
- [How we contain Claude](how-we-contain-claude.md) reached the same split for Claude Cowork, with the loop outside and only code execution inside.
- [When to fold subagents](building-agents-when-to-fold-subagents-into-your-main-agent-loop.md) also prefers one loop, and says when a second agent is still right.
- [The next evolution of the Agents SDK](the-next-evolution-of-the-agents-sdk.md) announced the sandboxes.
