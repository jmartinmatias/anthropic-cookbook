---
title: "Deep Agents overview"
authors: "LangChain"
publisher: LangChain
date: undated
url: https://docs.langchain.com/oss/python/deepagents/overview
kind: docs
theme: harness
source: lc/docs-python-deepagents-overview
read: full page text; skipped the navigation menu and the embedded page code; linked pages were not read
---

# Deep Agents overview

**In one line:** A map of what a complete agent harness contains, with the exact tool names, permission rules and version limits of LangChain's `deepagents` package.

## Abstract
This documentation page describes Deep Agents, LangChain's open source harness built on LangChain's agent loop and the LangGraph runtime. It splits a harness into four parts: where the agent acts, how its context is managed, how it hands work over, and how a person steers it. For each part it names the tools, parameters and defaults. It also shows two ways to run the harness, as a hosted service or inside your own process. The page changes over time and carries no date; it mentions `deepagents` 0.7.50, so it is newer than the v0.7 release of July 2026. It claims results close to each model maker's own harness, often at lower cost, but prints no figures. Read it as a reference, not as evidence.

## Problem
A plain loop that calls tools is not reliable enough for long work. Files, permissions, context limits, delegation and approval all have to be added. The page helps a builder see which of these Deep Agents supplies, which are on by default, and which must be switched on.

## What they did

### Two ways to run it
- **LangSmith Managed Agents:** LangChain hosts the harness, server, sandboxes and schedules. The page recommends this for production without managing infrastructure.
- **Deep Agents SDK:** you host the agent. Choose it when you need your own backend, store or checkpointer (the part that saves state between steps).

`create_deep_agent(model=..., tools=[...], system_prompt=...)` creates an agent. The model string selects the provider, for example Google, OpenAI, Anthropic, OpenRouter, Fireworks, Baseten or a local model through Ollama. Tools can be functions, LangChain tools or tools from a Model Context Protocol (MCP) server.

### Part 1: where the agent acts

**File tools** work on a virtual filesystem. Its backend can be memory in the agent state, the local disk, a LangGraph store, a mix chosen by path, or your own.

| Tool | What it does | Version note |
|---|---|---|
| `ls` | Lists files with size and time of change | |
| `read_file` | Reads with line numbers, `offset` and `limit`; also returns images, video, audio and documents | Default 1,000 lines from 0.7.44, 100 before |
| `write_file` | Creates or overwrites a file | |
| `edit_file` | Replaces exact text, once or everywhere | |
| `delete` | Removes a file, or a folder with its contents | From 0.7; hidden if the backend cannot delete |
| `glob` | Finds files by pattern | |
| `grep` | Searches contents; returns file names, lines or counts | `ignore_case` from 0.7.47 |
| `execute` | Runs shell commands | Only with a sandbox backend |

**Reducing the file tools** can be done in two ways:
- Pass `FilesystemMiddleware(backend=..., tools=[...])` through `middleware=` with only the tools you want. `read_file` must be in the list, or creation fails with `ValueError`. The general-purpose subagent inherits the limit; subagents that you declare yourself do not and need their own instance. Your custom tools are not affected.
- Register a `HarnessProfile` with `excluded_tools` to hide them all. Removing `FilesystemMiddleware` itself is refused, because other features depend on it.

**Permissions** are a list of rules in `permissions=`. Each rule has `operations` (`read`, `write`), `paths` (patterns) and `mode` (`allow` or `deny`). The first rule that matches decides. If none matches, the operation is allowed. The rules cover only the built-in file tools. They do not apply to sandbox backends, because a shell command can reach any file.

**Running code** also has two forms:
- a sandbox backend adds `execute` for shell commands, package installs and tests;
- an interpreter adds `eval`, which runs JavaScript in a small QuickJS runtime. It suits loops, batching, data changes and calling tools from code. It has no shell, package, file or network access.

**Streaming** reports state updates, tokens and custom events. With subgraph streaming on, each event says whether it came from the main agent or a subagent.

### Part 2: context management
- **Skills:** folders with a `SKILL.md`. The header is read at startup and the rest when needed.
- **Memory:** `AGENTS.md` files passed in `memory`. Unlike skills they are always loaded, and the agent can update them. They live in a `StateBackend`, `StoreBackend` or `FilesystemBackend`.
- **Summarisation and offloading:** old conversation and large tool results are compressed automatically. This page gives no thresholds.
- **Prompt caching:** repeated parts of the system prompt are stored by the provider so that they are not processed again. It is automatic for Anthropic models and for Claude and Nova on Amazon Bedrock. From `deepagents` 0.7.50 with `langchain-openai` 1.8.10 it also covers `langsmith:anthropic/...` models. Other providers need their own middleware.

### Part 3: delegation
- **Task planning** is optional since v0.7. `TodoListMiddleware` adds `write_todos`, with the states `pending`, `in_progress` and `completed`. The page suggests it for long tasks, for weaker models and for interfaces that show progress.
- **Subagents** are started with the `task` tool, and a general-purpose one is on by default. They return one final report and cannot send further messages.
  - `mode: "isolated"`, the default, gives a fresh context. `mode: "fork"` copies the parent's whole conversation.
  - Synchronous subagents make the main agent wait. Asynchronous ones run in parallel and have tools to launch, check, update and cancel them.

### Part 4: human control
`interrupt_on` maps tool names to a pause before the call. `interrupt_on={"edit_file": True}` stops before each edit, so that a person can approve it, change its input or add guidance.

## Results
No measurements reported. The page states that Deep Agents competes with model makers' own harnesses on popular benchmarks, and refers to a separate benchmark page for the figures.

## Limits
The page states three limits itself: permissions do not cover sandboxes, the interpreter has no system access, and subagents you declare do not inherit file restrictions.

**Our caution:** This is a vendor's page about its own product, and its comparison has no numbers here. Two defaults deserve attention. A path without a matching rule is allowed, so a forgotten rule leaves a file open. Restrictions on file tools also do not reach every subagent. The opening text still names planning as something the harness adds, while a later section says that it is off by default; the later section agrees with the v0.7 release post. LangChain's separate page on built-in middleware still lists four file tools for the same middleware, so trust this table instead. The cached copy of the neighbouring `/harness` page has the same content as this one.

## Use it
- End your permission list with a rule that denies everything, because the default is to allow. Do this in any agent that can read secrets.
- Use an isolated sandbox, and not path rules, as the boundary once the agent has a shell.
- Give each subagent its own file restriction, and check it with a test that tries to write.
- Pause on tools that delete, pay, send or publish, and let the others run.
- Check your installed version before relying on `delete`, `ignore_case` or the longer `read_file` page.
- Use this four-part list to review your own harness and mark which parts are missing on purpose.

## Quotes
> If no rule matches, the operation is allowed.

> Permissions do not apply to sandbox backends, which support arbitrary command execution via the execute tool.

## Related
- [Deep Agents v0.7](https://www.langchain.com/blog/deep-agents-v0-7), the release that made planning optional and added `delete`.
- [Deep Agents vs LangChain vs LangGraph](https://www.langchain.com/blog/deep-agents-vs-langchain-vs-langgraph), on choosing the layer.
- [Prebuilt middleware](https://docs.langchain.com/oss/python/langchain/middleware/built-in), settings of the parts used here.
- [Profiles](https://docs.langchain.com/oss/python/deepagents/profiles), [backends](https://docs.langchain.com/oss/python/deepagents/backends) and [subagents](https://docs.langchain.com/oss/python/deepagents/subagents), LangChain documentation.
