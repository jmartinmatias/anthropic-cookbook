---
title: "Grok API for long runs: 16 guide pages"
authors: "xAI"
publisher: xAI
date: 2026-12-26
url: https://docs.grok.com/developers/advanced-api-usage/context-compaction
kind: docs
theme: harness
source: gk/docs-grok-api-long-runs
read: 16 pages as served on 2026-12-26, which is the date read because no page prints a "last updated" date (Grok 4.7, multi-agent, best practices, four tool pages, five prompt caching pages, compaction, deferred completions, WebSocket mode, cost tracking), text in full, code samples in several languages skimmed; the pricing, rate limit, reasoning, stored-response and API reference pages they link to were not in the cached text
---

# Grok API for long runs: 16 guide pages

**In one line:** the API keeps a long run cheap only if you send one steady cache key, never edit old messages and return the model's hidden reasoning unchanged, and it leaves compaction, budgets and approvals to your code.

## Abstract
These pages explain how to run an agent on the Grok API over many turns: reuse of processed input, shortening the history, tools that run on xAI's servers, a ready-made team of agents, results collected later, and an open connection. The rules for caching are clear, but its price is on another page. Compaction happens only when you ask. Tools on xAI's servers, including outside MCP servers, run without an approval step. Every answer states its exact cost, but no setting stops a run at an amount.

## Problem
An agent resends its whole history at each step. Costs rise, the window fills, connections drop, and the model may lose its earlier reasoning between steps.

## What they did

### The model
The company is called SpaceXSI here, and xAI in package names. `grok-4.7` has a window of 500,000 tokens. It costs $2.00 per million input tokens and $6.00 per million output tokens. Reasoning effort is `high` by default. The US endpoint adds 10%. The Chat Completions interface is deprecated and cannot carry the model's reasoning, so use the Responses API.

### Caching rules
The cache keeps the processed start of a prompt (the prefix), so that a later request with the same start pays less.

| Question | Answer in the text |
|---|---|
| Is it on? | Yes, by itself, on all Grok language models |
| What must match? | All messages from the start, exactly |
| Where does it live? | On single servers |
| How long? | No period is given; an entry can disappear at any time |
| Fee for writing? Smallest size? | Not stated |
| Price of a cached token | "Reduced"; the figure is on the pricing page |

The sample bill on the deferred completions page fits $0.50 per million cached tokens, a quarter of the input price (our arithmetic, so check the pricing page).

- **Set `prompt_cache_key`,** one per conversation. It sends each turn to the same server. The header `x-grok-conv-id` does the same, and the body field wins if both are set.
- **Only add at the end.** Editing, removing or reordering a message loses the cache from that point on.
- **Send the `reasoning` items back unchanged.** For reasoning models, the guide names leaving them out as the most common cause of misses. They come encrypted. `previous_response_id` does this for you while `store` is on, which is the default, and means xAI keeps the conversation. For how long is not stated here.

### Compaction
Compaction replaces the history with one encrypted item. It runs only when you call `POST /v1/responses/compact`, or `chat.compact()` in the xAI SDK. No automatic mode or threshold is described.

- **What stays:** system prompts, attached files, earlier reasoning and a short record of the turns. **What goes:** long tool output and back-and-forth. You cannot read the result.
- **The history must still fit the window.** Compaction cannot rescue a request that is already too long.
- Put the item first in the next request, unchanged. You may compact again later.
- The call is billed for its tokens. The guide suggests a smaller model if you do it often.
- The effect on the cache is not discussed.

### Tools and who runs them
Built-in tools (web search, X search, code execution, document search) and remote MCP servers run on xAI's side during the request. Your own functions pause the run and come back to you as a `function_call`.

- **No approval step for remote MCP:** `require_approval` is not supported. An empty or missing `allowed_tools` gives the model every tool on that server.
- **Turn limit:** `max_turns` counts rounds, and one round may contain several tool calls. Without it a "global default cap" applies, whose value is not given. At the limit the model stops calling tools and answers with what it has. No signal for this is described.
- **What you see:** the calls, not their outputs. Failed calls are not billed. X Search is billed per post and profile fetched since 21 September 2026.

### A ready-made team of agents
`grok-4.20-multi-agent` (beta) runs 4 or 16 agents, and a leader writes the answer. All their tokens and tool calls are billed. The work of the other agents comes back encrypted. It accepts built-in tools and remote MCP, but **not your own functions**. The number used when you set nothing is not stated.

### Long waits and open connections
- **Deferred completions:** `deferred: true` returns a `request_id`. The result can be fetched **exactly once within 24 hours**, and is then discarded. Until it is ready the server answers `202`. This works only on the deprecated Chat Completions.
- **WebSocket mode** keeps one connection open, so each turn sends only what is new. It handles one turn at a time and closes after 59 minutes. The connection remembers only the latest response. A failed turn also clears the response it built on. With `store: false`, continuing from it gives `previous_response_not_found`, and you must send the full history again. What happens to a turn in progress when the connection drops is not stated.
- **Timeouts and retries:** allow at least 900 seconds per request. Retry `429` and `5xx` errors with growing pauses.

### Cost tracking
`usage.cost_in_usd_ticks` gives the billed cost of each request after discounts, tools included. One dollar is 10,000,000,000 ticks. Adding it up over a conversation is your job. No spending limit is described.

### Settings that do less than their name says
| Setting | What it really does |
|---|---|
| `max_turns` | Counts rounds, not calls, and starts again after each call to your own function |
| `max_output_tokens` | Caps only the visible answer; reasoning and function calls are not counted |
| `deferred: true` on the Responses API | Ignored; the request runs normally and you wait |
| `prompt_cache_key` | Chooses a server; it neither guarantees a hit nor separates caches |
| `allowed_tools` left empty | Allows everything |
| `reasoning.effort` on the multi-agent model | Chooses the number of agents: 4 for low and medium, 16 above |
| `temperature` above 1 | Treated as 1 |

### Advice on evals
Run each item several times and report mean and spread. Record model, effort, sampling values, date and harness version.

## Results
The text prints one measurement, by the vendor on its own tasks:

| What | Figure | Basis |
|---|---|---|
| Total time, WebSocket against repeated HTTP | up to about 20% lower | Internal benchmarks with many tool calls; no sample or method given |

## Limits
The pages admit that cache hits are not guaranteed and that the multi-agent interface may change.

**Our caution:**
- This is a vendor describing its own product. What compaction forgets, and what 16 agents gain over 4, is not measured.
- **The output limit is described in two ways.** The model page says there is none, while the best practices page gives a default of 128,000 tokens.
- **Deferred results depend on an interface the same guide calls deprecated,** and one without the encrypted reasoning a long run needs. A lost reply to the single fetch probably loses the result (our reading).

## Use it
- **Give every conversation its own `prompt_cache_key`** and warn when `cached_tokens` stops growing.
- **Compact from your own code,** well before 500,000 tokens, and keep a readable copy of the history first.
- **List `allowed_tools` for every remote MCP server.** Route risky actions through your own functions, where you can ask a person.
- **Add up `cost_in_usd_ticks`, turns and minutes yourself,** and stop the run at your limit.
- **Save a deferred result to disk before doing anything else with it.**
- **Reconnect a WebSocket before minute 59,** with `store: true` or a local copy of the full history.

## Quotes
> The result would be available to be requested exactly once within 24 hours, after which it would be discarded.

> The conversation you compact must already fit in context.

> client-side tool invocations act as "checkpoints" that reset the turn counter

## Related
- [Grok Build Agent SDK](docs-grok-agent-sdk.md) and [Grok Build as a harness](docs-grok-build-harness.md) are xAI's ready-made loops.
- [Responses API for long runs](docs-responses-long-runs.md) is OpenAI's counterpart: it prints write and read prices and can compact by itself.
- [Gemini for long runs](docs-gemini-long-runs.md) covers Google's version, where no page offers compaction.
- [Mark Now, Sweep Later](arxiv-2612.28038.md) prices the edits to old history that these pages forbid.
- [Self-Induced Livelock](../persistent-agents/arxiv-2612.29384.md) shows how compaction can loop without end.
- [How Much of a Harness](arxiv-2609.40303.md) found no significant gain from delegation, a reason to test 4 agents before 16.
