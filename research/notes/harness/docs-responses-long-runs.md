---
title: "Responses API for long runs: 8 guide pages"
authors: "OpenAI"
publisher: OpenAI
date: undated
url: https://developers.openai.com/api/docs/guides/compaction
kind: docs
theme: harness
source: oa/docs-responses-long-runs
read: all 8 guide pages (compaction, prompt caching, cache diagnostics, tool search, skills, background mode, steering, multi-agent), text in full with the Python and JSON samples; the same samples in other languages were skipped, and linked pages such as pricing, data controls and WebSocket mode were not read
---

# Responses API for long runs: 8 guide pages

**In one line:** What a long run costs and remembers depends on small choices: where a cache breakpoint falls, which of three ways you compact, and whether standing instructions sit in `input` or in `instructions`.

## Abstract
The Responses API is OpenAI's interface for calling its models step by step. These guides cover what a long run needs: shortening the history, reusing processed input, loading tools and skills on demand, running without an open connection, changing direction midway, and letting the model start subagents. They give exact rules, prices and limits, but no test of quality or savings. The difficulty for a builder is that nearby features follow different rules, and that several settings do less than their names suggest.

## Problem
An agent sends its growing history again at every step. That costs money each time, the window eventually fills, and a user who spots a mistake has to wait for the end.

## What they did

### Prompt caching: rules and prices
The cache keeps the processed state of the start of a prompt (the prefix). A later request with the same start pays less for it. It is on by default. For GPT-5.6 and later:

| Rule | Value |
|---|---|
| Shortest prefix that can be cached | 1,024 tokens, not counting OpenAI's hidden text |
| Write, `ttl: "30m"` (default) | 1.25 times the normal input price |
| Write, `ttl: "12h"` | 2.5 times |
| Read | 0.1 times; 0.05 times on GPT-6.3 Astra, GPT-6.2 Astra and Sol, GPT-6.1 Sol and Terra |
| Writes per request | at most four |
| Where a match is looked for | the first 2 and latest 50 explicit breakpoints; implicit mode adds its own breakpoint, up to 20 earlier message endings and the end of the opening developer messages |

- A **breakpoint** marks where a saved prefix ends. `implicit` mode places one at the end of the latest user message or group of tool results. `explicit` mode uses only those you mark with `prompt_cache_breakpoint`, so a changing tail is never written.
- A read keeps a 30-minute entry alive for 30 more minutes. It does not restart a 12-hour clock. Raising a live 30-minute prefix to 12 hours is billed as a full new write.
- By our arithmetic, one gap longer than 30 minutes does not justify `12h`: a long write plus a read costs 2.55 to 2.6, against 2.5 for writing twice. A second gap within the 12 hours does.
- `prewarm: true` writes the prefix without producing output, at the write price.
- Entries sit on single machines. Above 15 requests a minute, traffic may reach a machine without the entry.
- Cached tokens still count toward rate limits.
- Models before GPT-5.6 charge nothing for writes and use `prompt_cache_retention` instead of `ttl`.

### What breaks the cache
Everything before the breakpoint must match. Changes to these prevent it: model, service tier, `tools` (including order), `parallel_tool_calls`, `text.format`, `text.verbosity`, `reasoning.effort`, `image.context_compression`, `prompt_cache_key`, any earlier message, and compaction. Four cases are easy to miss:
- Requests share a long developer message but end differently. In implicit mode only the full version was saved, so mark the shared part yourself.
- Text is added to an existing user message instead of a new one.
- One turn uses implicit mode and the next uses explicit mode.
- Tool images go over WebSocket, then again over HTTP, where the default `auto` may compress them differently.

Changes that keep the prefix: append a `configuration_update` item for a new effort or output format (supported GPT-6 and later models), restrict tools with `allowed_tools` or `tool_choice: "none"`, and append new tools instead of editing the list.

### Cache diagnostics
Pass an earlier response's ID as `prompt_cache_options.comparison_response_id`. The result is `cache_hit`, `cache_miss` with a reason such as `tools_changed`, `comparison_response_not_found` or `unavailable`. It is free, names only the first cause, and depends on records that expire after an unstated short time.

### Compaction: three ways, three results
| | Automatic | `compaction_trigger` item | `/responses/compact` |
|---|---|---|---|
| Starts | when context passes `compact_threshold`, during the stream | when it is the last input item | when called; the history must still fit the window |
| Tools added midway (`additional_tools`) | kept | lost | lost |
| Latest effort and format updates | returned as a fresh item | send them again | history containing them is rejected; remove them, then add one again |
| Older items | may be dropped if you resend history yourself | not stated | pass the result on without pruning |

Each returns an encrypted item said to carry the key state and reasoning. People cannot read it, and the page does not say what is dropped. For hosted MCP servers (outside tool servers), automatic compaction keeps only the label, so send the address and credentials again. The examples use a threshold of 200,000 tokens. Neither a default nor a price for the compaction pass is given.

### Tool search
Available from `gpt-5.4`. Add a `tool_search` tool and mark others with `defer_loading: true`. Definitions that are found go to the end of the context, so the cached prefix survives. OpenAI can run the search, or your program can (`execution: "client"`). In client mode, removing a loaded tool later breaks the cache from that point. The advice is to group functions in namespaces of fewer than 10.

### Skills
A skill is a folder with a `SKILL.md`. Its name, description and path enter the user prompt, and the model reads the rest if it chooses to. It ranks as user input, not system input. Limits are 50 MB per zip, 500 files per version and 25 MB per uncompressed file. Without a version you get `default_version`, not the newest.

### Background mode
`background: true` returns an ID at once. You collect the result by webhook or polling.

| `completion_window` | Discount |
|---|---|
| `soonest` (default) | none |
| `2h` | 30% |
| `8h` | 40% |

The discounted windows are in beta on five models, need Standard processing, cannot stream, and share the batch rate limit. **How long a result is kept is not stated.** It is stored "temporarily", so save the input and output as soon as it arrives.

### Steering
`response.steer` adds a user message to a running response. It needs a GPT-6 family model and a WebSocket, a connection that stays open in both directions. The current output item and any hosted tool already running finish first. The old response may then end as `incomplete` with reason `steered`, and a new one starts with the same settings. Steering cannot undo earlier actions or cancel tools that have started. If your program still owes a tool result or approval, the message waits for it. A disconnect can lose queued messages.

### Subagents
Multi-agent is a beta, switched on with `multi_agent.enabled` and the header `responses_multi_agent=v1`. The main agent receives six hosted actions, such as `spawn_agent`.
- **Limit:** `max_concurrent_subagents` is 3 by default.
- **Isolation:** each agent has its own context, compacted separately. All share one model and one tool list. Nothing is said about separate files.
- **Visibility:** messages between agents reach your program encrypted.
- **Side effects:** automatic compaction switches on by itself. `/responses/compact`, `max_tool_calls` and `reasoning.summary` stop being available. OpenAI's added instructions cannot be removed.

### Settings that do less than their names say
- **`mode: "explicit"`** without a marked breakpoint turns caching off for that request.
- **`prompt_cache_key`** no longer improves reuse from GPT-5.6 on. It separates accounting, and changing it can show as a miss.
- **`instructions`** is placed after the input from GPT-6.2 on and billed at the full input price every time. Diagnostics may still report `cache_hit`.
- **`ttl`** sets the minimum time for which the read price applies. It does not promise a faster answer.
- **`continuation_id`** only makes follow-ups eligible for a better place in the queue. History needs `previous_response_id`.
- **`completion_window`** is a target for the first response only, so a chain of tool calls has no stated finish time.
- **`defer_loading`** on a single function hides only its parameters. Its name and description stay.
- **`max_concurrent_subagents`** limits how many work at once, not how many are created or how deep they nest.
- **`store: false`** does not prevent temporary storage in background mode.

## Results
No experiments. The caching page prints these figures:

| What | Figure | Basis |
|---|---|---|
| Cost of a prefix used twice | 1.35 times one normal pass, against 2 uncached | Arithmetic, reads at 0.1 and 30-minute writes |
| Cost of a prefix used in ten requests | 2.15 times, against 10 | Same |
| Shortest prefix worth padding to 1,024 tokens over 10 requests | 221 tokens | Same |
| Tokens read from cache, one-turn judge | about 70% | One unnamed deployment, called a possible outcome |
| Tokens read from cache, multi-turn agent | over 90% | Same |

## Limits
The pages admit that a matching prefix can still miss, that compaction can lower reuse, and that subagents can use more tokens.

Our caution:
- **This is a vendor describing its own product.** It leaves out what compaction forgets, how often tool search finds the right tool, and what subagents cost or gain.
- **The pages do not fully match.** The caching page's table of settings omits service tier and completion window. The diagnostics page lists the first as a cause of misses, and the background page says ordinary requests cannot reuse entries made in the `2h` and `8h` windows.
- One passage says implicit mode can reuse the opening developer messages, while another shows exactly that case missing. Both hold only if an earlier request, such as a prewarm, ended there (our reading).
- Token and tool-call limits apply per response, so each steered continuation seems to get a new allowance (our reading).

## Use it
- **Put standing instructions in a first `developer` message with an explicit breakpoint.** On GPT-6.2 and later, use `instructions` only for one-off text.
- **Use explicit mode without breakpoints for one-off prompts** over 1,024 tokens, which by our reading otherwise pay the write price for nothing.
- **Track `cache_write_tokens` beside `cached_tokens`,** and run diagnostics when a long thread suddenly writes a lot.
- **Prefer automatic compaction if tools were added midway,** and keep your own readable transcript, since the summary is opaque.
- **Count tool calls, subagents and elapsed time in your own code** when multi-agent, steering or an `8h` window is on.

## Quotes
> When no explicit breakpoints are placed, the request does not use prompt caching or create cache writes.

> Acceptance means the input is queued, not that the model has acted on it.

> Multi-agent runs also have no fixed limit on tree depth or the total number of subagents created during a run.

## Related
- [Mark Now, Sweep Later](arxiv-2612.28038.md) prices edits to old history. OpenAI's 1.25 write and 0.1 read give that paper's ratio of 12.5, where replacing old tool results at every step cost 1.74 to 3.05 times the optimum. Reads at 0.05 give 25 (our arithmetic), which favours even rarer edits.
- [Frames](arxiv-2612.25352.md) agrees that writes matter more than hit rate: they were 54 to 68% of input spend in one workspace. It also saw a changed reasoning effort miss the cache, and a longer lifetime raise write spend on interactive threads.
- [MiniMax Code](arxiv-2612.13801.md) measured what these pages only claim: tool search over 162 tools cut weighted cost by 43.8% but raised requests from 13.3 to 16.8. Its compaction gained score only with a searchable transcript.
- [Self-Induced Livelock](../persistent-agents/arxiv-2612.29384.md) shows how automatic compaction can loop without end. These pages do not mention the risk.
- [How Much of a Harness](arxiv-2609.40303.md) found no significant gain from encouraging delegation, and harm from messages between parallel sessions.
- [Claude Agent SDK](docs-claude-agent-sdk.md) limits how deep subagents nest, which OpenAI does not.
- [Unrolling the Codex agent loop](unrolling-the-codex-agent-loop.md) shows Codex applying the same cache rules.
