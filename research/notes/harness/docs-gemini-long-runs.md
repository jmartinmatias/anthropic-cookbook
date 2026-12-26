---
title: "Gemini API for long runs: 10 manual pages"
authors: "Google"
publisher: Google
date: 2026-12-26
url: https://aistudio.google.com/docs/interactions-overview
kind: docs
theme: harness
source: gg/docs-gemini-long-runs
read: all 10 pages (Interactions API overview, background execution, webhooks, caching, mid-conversation instructions, tool retrieval, long decode, thought signatures, Flex inference, Temporal example), text in full with the Python and REST samples; the same samples in other languages were skimmed; linked pages such as pricing, rate limits and the API reference were not read. No page prints a "last updated" date, so the date above is the date read
---

# Gemini API for long runs: 10 manual pages

**In one line:** The server keeps the conversation for you but not your tools, instructions or settings, so a run that must survive a crash and stay cheap has to save those itself and send them again, unchanged, on every turn.

## Abstract
The Interactions API is Google's recommended interface for its models and hosted agents. These pages cover what a long run needs: stored history, runs without an open connection, reuse of processed input, new rules and tools midway, very long answers, a half-price tier, and durability through Temporal, a separate workflow engine. They give exact limits and prices but no test of quality or savings. Cache writes on Gemini 4 stop being free on 12 January 2027, and several defaults store data or raise cost unless you change them. No page offers a way to compact history.

## Problem
A plain HTTP request usually closes after about 60 seconds, while an agent may work for hours. Its history grows at every step, its rules change midway, and its process can die.

## What they did

### What the server keeps
| Item | Rule |
|---|---|
| Storage | `store=true` by default |
| Kept for | 55 days on the paid tier, 1 day on the free tier |
| Change it | AI Studio: 7, 14, 28 or 55 days (paid); or delete by ID |
| `store=false` | rules out `background=true` (400 error) and `previous_interaction_id` |
| Kept in a chain | inputs, outputs, tool steps, thought signatures |
| Not kept | `tools`, `system_instruction`, `generation_config` |

Each turn is an **interaction** with an ID. Passing it as `previous_interaction_id` continues the conversation. Without storage, you resend every step yourself, including the encrypted `signature` fields. What happens to a chain whose earlier turns have expired is not stated.

### Running without a connection
`background=true` (default false) returns an ID at once, and the run may last up to 24 hours.

- **States:** `in_progress`, `queued`, `requires_action` (your tool result or answer is needed), `completed`, `incomplete` (out of output tokens), `failed`, `cancelled`.
- **Reconnecting:** save the interaction ID and each `event_id`, then call `get` with `stream=true` and `last_event_id`. Hosted-agent streams have no `event_id` yet and replay from the start.
- **Errors arrive late.** Creating a run returns 200 even when a quota is exhausted. The run then turns `failed`, with `RESOURCE_EXHAUSTED` in `errors`, and polling still returns 200.
- **Retries:** start a failed run again as a new one, with growing, randomised waits. No idempotency key (a mark that stops a repeated request from running twice) is described. Work done before a failure or cancellation is billed.
- **No steering:** chaining onto a run in progress returns 400.

### Webhooks (preview)
Google calls your address when a run ends or needs action, for a whole project or for one request (`webhook_config`, which needs `background=true`). Answer with a 2xx status within a few seconds, or delivery is retried for 24 hours. The same event can arrive twice, so remove duplicates by the `webhook-id` header, and reject timestamps older than 5 minutes. The message holds only an ID and status, not the result.

### Cache rules and prices
The cache keeps the processed start of a prompt (the prefix), so a later request with the same start costs less. It is on by default. For Gemini 4:

| Rule | Now | From 12 January 2027 |
|---|---|---|
| Read | 0.05 times the input price | same |
| Write | free | 1.25 times |
| Storage | free | not stated |
| Lifetime | best effort: up to 24 hours in memory, 12 on disk | at least 5 minutes by default, apparently renewed by reuse |
| Shortest prompt | 4,096 tokens | not stated |

- **Refusing writes:** `cache_control={"mode": "off"}` pays 1.0 and still allows reads. It is accepted already, starts to work on that date, and must be repeated on every turn. Batch jobs are exempt for now.
- **The last 2,050 tokens are always recomputed.** If a turn adds fewer than that, the end of the previous turn is billed in full again.
- Named caches with their own lifetime do not exist on Gemini 4. Pinging an entry to keep it alive may not work.
- Cached tokens count fully towards tokens per minute.

By our arithmetic, from January a prefix used twice costs 1.30 times one pass, and ten times 1.70, against 2 and 10 uncached. A write pays for itself only if the chance of one reuse is above about 26%. A pause that outlives the entry makes the next turn 25 times dearer for that prefix.

### What breaks the cache
Gemini 4 builds the prompt in this order, and a change invalidates everything after it:

1. `thinking_level`, JSON mode on or off, and server tools such as `google_search`.
2. Tools: deferred ones sorted by name, then your functions in your order, then MCP tools (from outside tool servers).
3. `system_instruction`.
4. History, then any JSON schema, then the newest message.

So a new `thinking_level` loses the whole prefix, and a timestamp in `system_instruction` loses the history. Leaving out tools or settings on a follow-up, or reordering JSON keys or files, also breaks it.

### New rules and tools midway (preview, Gemini 4 only)
A `system_input` step placed directly before a `user_input` adds a rule without touching the prefix. `added_tools` and `removed_tools` on that step change the functions.

- **It cannot be sent during a tool loop,** next to a `function_result`, or to hosted agents. One is allowed per turn.
- It is permanent. To reverse a rule, add another that says so.
- Keep sending the original `tools` list, including removed tools, and leave added ones out. Either mistake returns 400.
- Only custom functions can be added, not MCP servers or built-in tools.

### Tool retrieval (preview)
Add `{"type": "tool_search"}` and mark tools `defer_loading: true`. The model sees each name and a `short_description`, or the first sentence of the description, and loads parameters on demand. With `execution: "client"` your code runs the search and may return tools never declared before. A loaded tool cannot be unloaded. Fewer than 20 stable tools are better sent whole.

### Long decode
An answer is limited to 65,536 tokens, thinking included. Raising `max_output_tokens` above that, up to 1,048,576 minus the input, chains several **hops**, each resending everything so far. In the background the server does this. Otherwise the SDK does (`automatic_continuation`, on by default), with 20 minutes per streaming hop and 10 per plain one. An `incomplete` run, or a broken client loop, resumes with `continuation_token`.

### Flex tier (preview)
`service_tier="flex"` costs half. The target is 1 to 15 minutes, requests can be dropped (503 or 429), and you write the retries. Set client timeouts to 10 minutes or more.

### Durability with Temporal
Every model and tool call becomes a recorded step, so a restarted worker replays finished steps instead of repeating them. Tool steps need an explicit timeout, model calls default to 60 seconds, and the SDK's own retries should stay off. The integration is experimental.

### Settings that do less than their names say
- **`previous_interaction_id`** restores the conversation, not the agent.
- **`store=false`** stops conversation storage. Cached prefixes may still sit on disk for 12 hours, unless the project has approved zero data retention.
- **`tool_search`** has "no separate charge", yet each server-side search adds a model call over the full context, billed as input under `total_tool_use_tokens`.
- **`tool_choice`** governs only the original tools. The model can still call added ones.
- **`total_input_tokens`** adds up all hops and is not the context size. Compaction triggered by it starts too early.
- **`interactions.get`** after an SDK-chained answer returns only the last hop. Save the merged response from `create`.
- **`service_tier="flex"`** on an unsupported model may silently run at the standard price. Read `service_tier` in the response.
- **`status`** may not be `requires_action` when a function call is returned. Look through `steps`.
- **`max_output_tokens`** does not shorten the thinking, it only cuts it off. The text can be empty.

## Results
No experiments. The pages print these worked examples:

| What | Figure | Basis |
|---|---|---|
| Turn adding 400 tokens to 10,000 | 7,950 cached, 2,450 at full price | Google's example of the trailing window |
| Turn adding 3,200 tokens to 10,000 | 10,000 cached, 3,200 at full price | Same |
| Input counted for one long answer | 397,216 tokens, for a context of about 201,000 | 1,000-token prompt, 200,000 generated, four hops |

## Limits
The pages admit that caching guarantees no saving, that Flex can fail and that four of these features are previews.

Our caution:
- **Vendor text without measurements,** for example on how often tool retrieval picks the right tool.
- **Not stated:** any compaction feature, a limit per run on tool calls or spending, a policy for approving actions, or a longer paid cache lifetime.
- **The background page is incomplete.** It omits `queued` and `incomplete`, and its polling sample stops at anything but `in_progress`. The webhook list has no event for `incomplete`.
- **Signatures:** one page says they sit only in `thought` steps, while two others require them on function calls and tool searches.
- **The Temporal crash test is gentle.** It kills the worker after all tools have finished. A tool that acted but was not yet recorded could run again (our reading). The sample also uses `generateContent`, which the overview calls legacy.
- Adding a tool to the deferred list changes part 2 of the prompt, so it should break the cache too (our reading).

## Use it
- **Save five things before each call:** the last interaction ID, the original `tools`, the system instruction, the generation config, and the `event_id`. A resume with different tools misses the cache or fails.
- **Choose storage on day one.** Shorten the 55 days, or use `store=false` if you need neither background runs nor chaining.
- **Send `cache_control` off for one-off prompts now,** before writes cost money.
- **Fix one `thinking_level` per session,** and move harder work to a separate one.
- **Search for tools early, while the context is short.** If a search is billed uncached, one over 100,000 tokens costs as much as 20 cached reads of them (our arithmetic).
- **Count tool calls, hops and spending in your own code,** and poll as a backstop to webhooks.

## Quotes
> priming or periodic keep-alive requests do not guarantee that a prefix stays cached

> No mid-loop updates during tool execution.

> You pay for every token in every hop, including hops that contain only thinking.

## Related
- [Responses API for long runs](docs-responses-long-runs.md) is OpenAI's counterpart. It has compaction, steering and a change of reasoning effort without cache loss, all missing here. Only Google states how long results are kept.
- [Gemini managed agents](../persistent-agents/docs-gemini-managed-agents.md), Google's hosted agents on the same API, do compact by themselves, at about 135,000 tokens, and accept a token cap.
- [Mark Now, Sweep Later](arxiv-2612.28038.md) prices edits to old history. Google's new 1.25 write and 0.05 read give a ratio of 25, where rare edits win.
- [MiniMax Code](arxiv-2612.13801.md) measured tool search over 162 tools: weighted cost fell 43.8%, while requests rose from 13.3 to 16.8.
- [Exercised, Rarely Recovered](../persistent-agents/arxiv-2611.27090.md) found that public reports of resuming agents rarely describe a full recovery.
- The announcements of [mid-conversation instructions](gemini-api-mid-conversation-updates.md) and [Tool Retrieval](gemini-api-tool-retrieval.md).
