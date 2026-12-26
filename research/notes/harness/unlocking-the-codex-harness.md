---
title: "Unlocking the Codex harness: how we built the App Server"
authors: "Celia Chen"
publisher: OpenAI
date: 2026-02-04
url: https://openai.com/index/unlocking-the-codex-harness
kind: article
theme: harness
source: oa/unlocking-the-codex-harness
read: full
---

# Unlocking the Codex harness: how we built the App Server

**In one line:** One long-running process holds the agent, and every interface, from editor to web page, talks to it through a small set of events: items, turns and threads.

## Abstract
Codex, OpenAI's coding agent, appears in a terminal, in editors, in a desktop app and on the web. The article explains how one harness serves them all. The answer is the Codex App Server, a process that hosts conversations and speaks a two-way message protocol. The author describes its parts, the three building blocks of the protocol, how approvals work, and how different clients connect. A comparison with other ways of using Codex helps a builder choose. It is a design account without measurements, written while the terminal client had not yet moved to the new server.

## Problem
Codex began as a terminal program in which interface and agent ran in one process. The VS Code extension needed the same agent without a second implementation. An editor also needs more than a question and an answer: it shows progress, displays file changes and asks for approval.

The team first tried to offer Codex as an MCP server (the Model Context Protocol, made for connecting tools). It was hard to express what an editor needs in those terms. They wrote their own protocol that copied the terminal's loop. Then partners such as JetBrains and Xcode wanted it too, so it had to become stable.

## What they did

### Inside the harness
The agent's logic is a library called **Codex core**. Around the loop it handles three more jobs:
- **Threads:** creating, resuming, forking and archiving conversations, and saving their events.
- **Configuration and sign-in.**
- **Tools:** running shell and file tools in a sandbox, and connecting MCP servers and skills under the same policy.

The App Server process has four parts: a reader for incoming messages, a message processor, a thread manager, and one core session for each thread. The processor translates requests into core operations, and turns the many internal events into a smaller, stable set for the interface.

### Three building blocks
| Block | What it is | Its events |
|---|---|---|
| **Item** | One piece of input or output: a message, a tool run, an approval request, a file change | `item/started`, optional `item/*/delta`, `item/completed` |
| **Turn** | All the work that follows one user input | `turn/started`, `turn/completed` |
| **Thread** | The lasting conversation, made of turns | `thread/started` |

An interface can draw an item when it starts, update it with each delta, and settle it when it completes. Because the history is saved, a client that reconnects can rebuild the same view.

### The conversation between client and server
1. The client sends one `initialize` request before anything else, with its name and version. Both sides agree on protocol version and features.
2. The client creates a thread, then a turn.
3. The server reports progress as notifications.
4. **If the agent needs approval, the server sends a request to the client.** The turn waits until the client answers "allow" or "deny".
5. The server sends the final message and `turn/completed`.

Messages use a light form of JSON-RPC, a simple standard for requests and replies. Each message is one line of JSON over standard input and output, and the usual `"jsonrpc": "2.0"` field is left out.

Tools for client authors:
- `codex app-server generate-ts` writes TypeScript definitions;
- `codex app-server generate-json-schema` writes a schema for other languages;
- `codex debug app-server send-message-v2 "..."` prints the messages of a full turn.

### How different clients connect
- **Editors and desktop app:** they start the server as a child process. OpenAI's own clients ship with one tested version. Xcode's client stays the same and can point to a newer server, which works because the protocol is meant to stay compatible with older clients.
- **Web:** a worker starts a container with the project and runs the server inside. The browser talks to a backend, and state stays on the server, so work goes on when the tab closes.
- **Terminal:** it still called the core directly. The plan was to turn it into a normal client, which would also allow a terminal to control an agent on another machine.

### Which way to use Codex
| Way | Good for | Drawback |
|---|---|---|
| App Server | A product with its own interface | You write the client |
| `codex mcp-server` | Calling Codex as one tool, for example from the Agents SDK | Loses details such as live file changes |
| `codex exec` | One task in a script or test pipeline | No interaction |
| Codex SDK | Controlling local agents from TypeScript code | Covers fewer languages and features |
| Protocols for several agent makers | One interface to many agents | Usually only what all of them share |

## Results
No measurements reported.

## Limits
The author says that client code has to be written per language, that the first version was not designed as a stable interface, and that the terminal had not yet been converted.

**Our caution:** this is a vendor recommending its own protocol.
- The post does not say what happens when nobody answers an approval request. As described, the turn waits, so an unattended client needs its own time limit.
- The advice against protocols shared by several makers comes from a party that gains if you adopt its own.
- Sign-in, access control and encryption for a server on another machine are not discussed.
- Version, commands and the state of the SDK are from February 2026.

## Use it
- Separate the agent process from the interface as soon as you want a second interface. Send events, not screen text.
- Copy the started, delta and completed pattern. It allows live display and a clean final record at the same time.
- Make approval a request from the server to the client, and give it a time limit that ends in refusal when nobody is watching.
- Keep the state of long work on the server, so that closing a window loses nothing.
- Test early whether your JSON-RPC library accepts messages without the version field. A strict one may refuse them.
- Choose `codex exec` before the App Server when a job needs no person.

## Quotes
> the web app cannot be the source of truth for long-running tasks

> The approval will pause the turn until the client replies with either “allow” or “deny.”

## Related
- [Unrolling the Codex agent loop](unrolling-the-codex-agent-loop.md) explains the loop that this server hosts.
- [Codex as a platform](codex-as-a-platform.md) repeats the choice between `exec`, SDK and server half a year later.
- [Claude Agent SDK](docs-claude-agent-sdk.md) also runs a separate process per session, but offers it as a Python or TypeScript library with hooks and a callback for approvals.
- [Building with Claude Managed Agents](../persistent-agents/building-with-claude-managed-agents.md) shares the idea that the event log lives outside the client, there as a hosted service.
- [Your harness, your memory](your-harness-your-memory.md) asks who can read the saved state, a question this post does not raise.
