---
title: "Unrolling the Codex agent loop"
authors: "Michael Bolin"
publisher: OpenAI
date: 2026-01-23
url: https://openai.com/index/unrolling-the-codex-agent-loop
kind: article
theme: harness
source: oa/unrolling-the-codex-agent-loop
read: full
---

# Unrolling the Codex agent loop

**In one line:** Codex builds each prompt by adding to the end of the last one, so that the provider's cache keeps working, and it reports a change of settings as a new message and never edits an old one.

## Abstract
The article follows one conversation through Codex CLI, OpenAI's open source coding agent for the terminal. It shows what goes into the first prompt and in what order, how tool results are added, and when the loop stops. The central lesson is about cost. The prompt grows with every step, and only an unchanged beginning lets the provider reuse earlier work. The article lists what breaks that reuse, including one bug in Codex itself. It also explains how Codex shortens a conversation near the limit. There are no measurements, but the detail is precise enough to copy.

## Problem
In an agent loop every new request contains the whole conversation. One user message can lead to hundreds of tool calls, so the text sent grows with the square of the conversation's length, and the context window (the most a model can take in at once) may run out. A harness has to control both.

## What they did

### The loop
Codex sends the prompt to the model. The answer is either a tool call or a message to the user. After a tool call, Codex runs the tool, appends the result and asks again. An assistant message ends the turn. Here a **turn** is everything between a user's message and that final message, and a **thread** is the whole conversation.

Codex talks to the Responses API, OpenAI's interface for models, but the address can be changed. It works with a ChatGPT login, an API key, a cloud provider such as Azure, or a local server. With `--oss` it runs gpt-oss locally, through ollama 0.13.4 or later or LM Studio 0.3.39 or later.

### What the first prompt contains, in order
The API server puts three things first: its own system message, the list of tools, and the `instructions`. The instructions come from `model_instructions_file` in `~/.codex/config.toml`, or from a text for that model shipped with Codex. Then follow the items that Codex adds:

1. **Permissions** (role `developer`): how the sandbox works, when to ask the user, which folders are writable.
2. **Developer instructions** from `config.toml`, if set.
3. **User instructions** (role `user`), general ones first and specific ones last:
   - `AGENTS.override.md` and `AGENTS.md` in `$CODEX_HOME`;
   - the same files in each folder from the project root down to the current one, up to 32 KiB by default, plus any names in `project_doc_fallback_filenames`;
   - the name and description of each skill, with an explanation of how to use skills.
4. **Environment:** the current folder and the shell.
5. The user's message.

The tools are a shell, `update_plan`, web search from the API, and whatever the user adds through MCP servers (outside tools through the Model Context Protocol).

**The sandbox covers only the shell tool that Codex provides.** Tools from MCP servers are not sandboxed by Codex and have to protect themselves.

### Keeping the cache
A provider can skip work it has done before, but only for a prompt that begins with exactly the same text. With such cache hits the cost of running the model grows in line with the conversation and not with its square. These changes break it:
- a different set or order of tools;
- a different model, because its instructions sit near the top;
- a different sandbox setting, approval mode or working folder.

Codex answers a change of sandbox, approval mode or folder by appending a new message in the same format as the first one. The old message stays as it was.

Tools are the hard case. The first version of MCP support listed tools in an inconsistent order and so missed the cache. A server can also announce a new list during a conversation with `notifications/tools/list_changed`, and obeying it at once can be expensive.

### Why it does not store state on the server
The API offers `previous_response_id`, which avoids sending the history again. In January 2026 Codex did not use it. Every request is complete in itself, which is simpler for whoever runs the API and allows Zero Data Retention, an agreement that OpenAI stores no customer data. The model's earlier reasoning still travels along, as `encrypted_content` that only the server can read. For these customers OpenAI keeps the key but not the data.

### Shortening the conversation
At first the user had to type `/compact`, and the model wrote a summary that replaced the history. Now Codex calls the endpoint `/responses/compact` by itself when `auto_compact_limit` is passed. It returns a shorter list of items, one of which is an encrypted item of type `compaction` that carries the model's understanding of what went before.

## Results
No measurements reported.

## Limits
The author limits this post to the loop. Tool execution and the sandbox are left for later posts. A different server for the same API may order the prompt in its own way.

**Our caution:** this is a vendor describing its own product.
- It gives no cache hit rate, cost or saving, so the size of the benefit is unknown.
- It does not say how much is lost in compaction. Neither you nor another provider's model can read the encrypted summary, so its quality cannot be inspected.
- It does not say what happens to project instructions beyond 32 KiB.
- Codex changes quickly. Check names and defaults against the version you run.

## Use it
- Put fixed content first and changing content last, and compare the start of two consecutive requests byte by byte in a test.
- Sort the tool list yourself, and hold back changes from MCP servers until the next compaction or the next conversation.
- Announce a new folder, mode or date in an appended message.
- Do not assume that a sandbox for the shell protects you from tools on an MCP server. Isolate those separately.
- Keep the full transcript before compaction if the summary is encrypted, because it is your only readable record.
- Check the total size of your `AGENTS.md` files when a project has many nested folders.

## Quotes
> the old prompt is an exact prefix of the new prompt

> Cache hits are only possible for exact prefix matches within a prompt.

## Related
- [Three patterns for harnessing Claude's intelligence](harnessing-claudes-intelligence.md) gives nearly the same cache rules from Anthropic's side: stable parts first, updates as messages, no change of model or tools.
- [Frames](arxiv-2612.25352.md) measures what this article only explains. In one developer's workspace, 59% of the spending on cache writes went to prefixes that were still alive but were not read.
- [MiniMax Code](arxiv-2612.13801.md) also freezes tool lists between compactions, and tested it.
- [Mark now, sweep later](arxiv-2612.28038.md) prices the alternative, removing old tool results, which breaks the prefix each time.
- [Autonomous context compression](autonomous-context-compression.md) disagrees with a fixed limit as the signal for shortening and lets the model choose the moment.
- [Your harness, your memory](your-harness-your-memory.md) criticises Codex's encrypted summary as a form of dependence on one provider.
- [Inside the Codex sandbox](inside-the-codex-sandbox.md), ten months later, confirms that MCP servers start outside the sandbox.
- [Unlocking the Codex harness](unlocking-the-codex-harness.md) is the next post in the series.
