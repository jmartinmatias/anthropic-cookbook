---
title: "Cursor is now Grok Build"
authors: "xAI (no person named)"
publisher: xAI
date: 2026-11-30
url: https://grok.com/news/cursor-is-now-grok-build
kind: article
theme: harness
source: gk/cursor-is-now-grok-build
read: full text; the film and interface mock-ups are not described; also read in full, "Grok Build is Now Open Source" (gk/grok-build-open-source, 15 July 2026)
---

# Cursor is now Grok Build

**In one line:** Cursor and Grok Build became one coding product on Cursor's agent harness, so anyone relying on the harness code published in July should check whether it is still the one that runs.

## Abstract
xAI (SpaceXSI in the text) announces that Cursor, bought by SpaceX in August 2026, is now the Grok Build desktop app. The terminal product keeps its look and gets a new version of Cursor's harness, meaning the program around the model that builds context and runs tools. The post lists what this adds, including outside models, workflows, memory and messages between agents. It matters here mainly for names, dates and migration. The performance claims are the vendor's own, without a method. In July the company had published the source of the earlier Grok Build, and this post does not mention that code.

## Problem
Two products with different harnesses, names and features were being developed by teams that now belong to one company. The old agent window also became slow: switching between long chats could take a few seconds.

## What they did

### Names
- Grok Build is the coding product, as desktop app, terminal program (TUI) and web app. Grok Bot is for general work.
- From 7 December 2026, people mention `@Build` instead of `@Cursor` in Slack, GitHub, Linear and Jira. Automations that call `agent` keep working.

### The desktop app
The Agents Window was rewritten. Heavy work moved to separate worker threads, and the window no longer depends on the internals of VS Code. It is meant for dozens or hundreds of parallel agents and is in open beta. The team says it built this with Projects, a shared space where several people work with agents, in weeks instead of the months first planned.

Other recent additions are hosted apps, an Agents SDK on the same harness, computer use on the user's machine or in the cloud, and SSH agents that go on when the laptop is closed.

### The terminal program
- Models from Anthropic and Google, and open models.
- Code mode and workflows, which split a job across many agents and check the result.
- Memory that carries over between sessions.
- Subagents that message each other, with a person able to steer any of them.
- Remote control from a phone, while commands still run on the user's own computer.
- `/import-claude` takes over Claude Code settings, including permissions, environment variables, MCP servers and hooks. `/resume-claude` and `/resume-codex` continue sessions from those tools.

### The open source release in July
The earlier post published the agent loop, the tools, the terminal interface and the extension system (skills, plugins, hooks, MCP servers, subagents). It says a person can compile it, point it at a local model and control it through `config.toml`. It names no licence.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Responsiveness of the new Agents Window | 3x more responsive | the vendor's claim against the old window; no method, machine or task |
| Switching between long chats | from up to a few seconds to what feels instant | the vendor's description, not a measurement |

## Limits
The authors admit that the old window was slow. The new one was still a beta.

Our caution: this is a product announcement. "Weeks instead of months" compares with a plan that is not shown. The post does not say whether the published source was updated to the new harness, so a team that chose Grok Build for its open code should check the repository. Importing permissions, environment variables and hooks in one step may also carry over secrets and broad rights nobody has looked at again. The text says nothing about what subagents may do without asking.

## Use it
- **Check which harness version you run** before relying on the published source, on old notes about the product or on your own evaluations.
- **Repeat your evaluations after a change of harness**, even if the model stays the same.
- **Review permissions, variables and hooks after an import** from another tool, before the first run without supervision.
- **Change `@Cursor` mentions** in chat rules and tickets.
- **Keep instructions, skills and memory in plain files**, so that a merger or a new product name does not decide what you can take along.

## Quotes
> runs a new, improved version of Cursor's agent harness underneath

## Related
- [Grok Build is Now Open Source](https://grok.com/news/grok-build-open-source), covered above.
- [Workflows in Grok Build](https://grok.com/news/workflows) (note: [workflows](workflows.md)) and [Memory in Grok Build](https://grok.com/news/grok-build-memory) (note: [grok-build-memory](../persistent-agents/grok-build-memory.md)) describe two of the listed features in their earlier form.
- [Your harness, your memory](https://www.langchain.com/blog/your-harness-your-memory) (note: [your-harness-your-memory](your-harness-your-memory.md)) argues for open harnesses because memory is lost when you have to change.
