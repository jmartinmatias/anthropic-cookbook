---
title: "Introducing Tool Retrieval in the Gemini API"
authors: "Lucia Loher, Nora Kassner"
publisher: Google
date: 2026-11-19
url: https://blog.google/innovation-and-ai/technology/developers-tools/gemini-api-tool-retrieval/
kind: article
theme: harness
source: gg/gemini-api-tool-retrieval
read: full, with the Python and JSON samples; the page also carries summaries marked as AI-generated, which were not used
---

# Introducing Tool Retrieval in the Gemini API

**In one line:** The model sees only a line about each tool and fetches the full definition when it needs it, which saves tokens in large tool libraries, although the announcement leaves out what each search costs.

## Abstract
An agent with dozens or hundreds of tools normally sends every full definition with every request. Google's Tool Retrieval keeps the parameter definitions out of the prompt until the model asks for one by name. Google can run the search, or your own program can. Loaded definitions are added late in the conversation, so the saved start of the prompt (the cache) stays valid. The feature is a preview for Gemini 3.6 and later models. The post claims fewer tokens, less delay and better tool choice, but it prints no measurement. Google's manual page adds a cost the post does not mention.

## Problem
A long list of tools has three effects, according to the authors: more input tokens on every request, slower answers, and worse choices as the number of candidates grows. The post gives no figures for any of them.

## What they did

### Server-side search
1. Add `{"type": "tool_search"}` to `tools`.
2. Mark each tool you want to hold back with `defer_loading: true`, and leave frequently used tools unmarked.
3. The model still sees the name and description of every deferred tool. When it wants one, it asks for it by name, the API loads the definition, and the model calls the function, all within a single request.

There is no index to build or host. The response lists three steps: `tool_search_call`, `tool_search_result` and `function_call`. The authors suggest reading them to see which tools the model considered when a name or description works badly. Your program then runs the function and returns a `function_result`, as usual.

### Whole tool servers
Setting `defer_loading: true` on an `mcp_server` entry holds back every tool of that remote server (MCP is a common protocol for outside tools), so you need not list them one by one.

### Client-side search
Set `"execution": "client"` on the `tool_search` entry and define its name, description and search parameters. The model then calls your search like a function, and you return matching definitions.
- It suits an existing registry, a search index of your own, or a filter by user permission.
- It costs one extra round trip per search.
- Tools need no advance declaration. You can offer new ones midway, for example when a user connects an account.

### Effect on the cache
Deferred definitions are absent from the start of the prompt, and loaded ones are placed later in the conversation. The start therefore stays the same from turn to turn.

### Price and availability
No separate charge. Switching the feature on adds a small fixed block of input tokens, whose size is not stated. Each loaded definition is billed as input for the rest of the conversation. The authors say you save when the definitions you never load outweigh those you do, and tell readers to measure it on their own traffic. It is available only in the Interactions API.

## Results
No measurements reported. The sample request uses more than 50 deferred functions as an illustration, not as a test.

## Limits
The authors admit that savings depend on the traffic, that client mode adds a round trip, and that this is a preview.

Our caution:
- **The post does not mention the price of a search.** The [manual page](docs-gemini-long-runs.md) says each server-side search triggers another model call with the full context, billed as input. In a long session this can cost more than sending all definitions at the cached price. The manual concedes that small libraries, or very long contexts with a search at every turn, can be cheaper without the feature.
- **The two texts differ on what stays visible.** The post says the full description. The manual says only a `short_description` or the first sentence of the description, so whatever follows the first sentence cannot help the model find the tool.
- **A smaller prompt can lose the cache.** The manual warns that deferring many tools may bring a prompt below the minimum of 4,096 tokens.
- The claim that tool choice improves is not backed by a number, and nothing is said about how often the model fails to search for a tool it needs.

## Use it
- **Leave the tools used on most turns loaded** and defer the long tail. Below about 20 stable tools, the manual recommends sending them all.
- **Put the deciding words in the first sentence of each description,** or write a `short_description`, because the rest may be hidden.
- **Do not defer a tool that your instructions mention by name.** The manual warns that the model may call it without searching.
- **Use client mode when tools depend on the user's permissions,** so that a tool the user may not use never reaches the model.
- **Record `total_tool_use_tokens` and the number of requests** before and after switching on, not only the input tokens.
- **Read the search steps when a run picks the wrong tool,** and repair the name or first sentence before changing the prompt.

## Quotes
> There's no index to build or host.

> Measure it against your own traffic.

## Related
- [Gemini API for long runs](docs-gemini-long-runs.md) covers the manual page, with errors, limits and the cache rules.
- [Mid-conversation instructions](gemini-api-mid-conversation-updates.md) is the second way to change tools without losing the cache. It cannot be used during a tool loop.
- [Responses API for long runs](docs-responses-long-runs.md) describes OpenAI's version, which uses the same names `tool_search`, `defer_loading` and `execution: "client"`.
- [MiniMax Code](arxiv-2612.13801.md) supplies the missing test on another system: with 162 tools, weighted cost fell by 43.8%, requests rose from 13.3 to 16.8, and the change in pass rate was not significant.
