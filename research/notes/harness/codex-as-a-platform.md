---
title: "Codex as a platform: build on the open agent harness"
authors: "Nicolas Bonamy, Derrick Choi"
publisher: OpenAI
date: 2026-08-19
url: https://developers.openai.com/blog/codex-as-a-platform
kind: article
theme: harness
source: oa/codex-as-a-platform
read: full
---

# Codex as a platform: build on the open agent harness

**In one line:** Put the agent inside the screen where people already work, let the application own data, rules and approvals, and reuse Codex for the loop.

## Abstract
OpenAI invites developers to build products on Codex, its coding agent, by reusing the open source harness and replacing the interface. The article separates what the harness does from what your application should own, and names three ways to connect. A sample application, Relay, shows an agent beside a shipping dashboard that must ask before it changes a booking. Two figures support the case: a large gain on a puzzle benchmark from keeping reasoning and shortening context, and a tax-preparation pilot. Neither comes with a method. The article is a clear division of work and also an advertisement for the platform.

## Problem
A team that wants an agent in its own product often starts by building a chat window and a new loop. The loop is the part that many products share: understanding a task, keeping context, calling tools, showing progress, handling failure and asking for approval. The screen is the part that differs. A security analyst needs a queue of alerts; a support engineer needs account history. A general chat box shows neither.

## What they did

### Who owns what
| Your application | Codex |
|---|---|
| The interface: dashboards, queues, maps, approval screens | The agent loop |
| Business data, rules and records | Conversation state across turns |
| Tools, offered through your own MCP services (Model Context Protocol) | Calling the tools and streaming what happens |
| Which files and tools are allowed, and what needs approval | Enforcing the sandbox and approval policy you configured |
| Where the agent runs and how it is watched | Running commands in a sandbox |

### What is open
The command-line program, the app-server and the official Codex SDK are open source. Access to the models and the managed services is separate and is not.

### Three ways to connect
- **`codex exec`** runs one bounded job in a script or test pipeline and returns structured output.
- **Codex SDK** starts, resumes and streams tasks from your own code.
- **Codex app-server** fits when the agent is part of the product. Your application connects to a local Codex process, keeps conversations open, receives events, interrupts work, offers tools and answers approval requests.

### The Relay example
Relay is a sample application with invented shipping data. The user does not write a prompt. They pick a shipment and press a button such as "Compare recovery". The application adds the relevant context. Codex then fetches current data through the application's tools and explains the options. A person must approve before a shipment is rebooked. After a tool has changed a record, the application refreshes its own screen.

Three choices in it are worth copying:
- a button starts the work, so the task is well defined;
- the agent reads live data instead of relying on what the page showed;
- reading is free, and writing with consequences waits for a person.

### Who is said to use it
GitHub and JetBrains in their editors, Cisco in App Builder inside Cisco Cloud Control, and Thrive Holdings with Crete for tax returns.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Score with retained reasoning and context compaction | from 13.3% to 38.3% | GPT-5.6 Sol on ARC-AGI-3; the text does not say who ran it or how often |
| Output tokens in the same comparison | fewer by a factor given as "sixfold" | Same |
| Time to prepare a tax return | about a third less | Pilot of Thrive Holdings and Crete, 7,000 returns; no method given |

## Limits
The authors say that Relay uses invented data and that models and managed services are not part of the open source offer.

**Our caution:** this is a vendor promoting its own platform.
- The benchmark figure changes two things together, reasoning kept and context shortened, so the share of each is unknown. The task is a puzzle benchmark and not product work.
- The tax figure measures time and says nothing here about errors. It is not independent: OpenAI's own article on [the tax agent](https://openai.com/index/building-self-improving-tax-agents-with-codex) says that its engineers helped to build it.
- An open harness is not independence. The article does not mention other makers' models.
- It says nothing about running costs, about serving many customers from one local process, or about what happens when an approval is never answered.
- The approval in Relay protects one action. Which other tools need one is left to you.

## Use it
- Begin with one action on one existing screen, not with a chat box. This suits internal tools with clear records.
- Let the button supply the identifiers and have the agent fetch the current values itself.
- Mark every tool as reading or writing, and require approval for writes by default.
- Refresh the screen from your database after a change. Do not show the agent's own summary as the record.
- Take the simplest connection that works: `codex exec`, then the SDK, then the app-server.
- Test kept reasoning and compaction separately on your own tasks before you credit either.

## Quotes
> A capable agent is more than a prompt and a model response.

> The open-source layer is the harness and integration surface; model access and managed services remain separate.

## Related
- [Unlocking the Codex harness](unlocking-the-codex-harness.md) describes the protocol of the app-server in detail.
- [An empirical study of harness design](arxiv-2609.20804.md) also finds that managing context helps, but its gain shrinks from 35.7 points in a 32k window to 2.7 in a 128k one.
- [The April postmortem](april-23-postmortem.md) shows the reverse side of kept reasoning: a bug that deleted it made Claude Code forgetful.
- [Claude Agent SDK](docs-claude-agent-sdk.md) offers a comparable base, Claude Code's harness as a library.
- [Deep Agents](docs-python-deepagents-overview.md) is an alternative that accepts models from many providers.
- [Your harness, your memory](your-harness-your-memory.md) warns that Codex is open source while its compaction summary is encrypted.
- [Auto mode](claude-code-auto-mode.md) reports that users accept 93% of permission requests, which is a reason to keep approvals as rare as Relay does.
