---
title: "Expanding Managed Agents in Gemini API: background tasks, remote MCP and more"
authors: "Philipp Schmid, Mariano Cocirio"
publisher: Google
date: 2026-07-07
url: https://blog.google/innovation-and-ai/technology/developers-tools/expanding-managed-agents-gemini-api/
kind: article
theme: persistent-agents
source: gg/expanding-managed-agents-gemini-api
read: full article including all four code samples (JavaScript); page navigation skipped; claims compared with Google's documentation as read on 2026-12-26
---

# Expanding Managed Agents in Gemini API: background tasks, remote MCP and more

**In one line:** Google's hosted agents can now work without an open connection, reach your own tools and get fresh access tokens in the same sandbox, but your program still has to watch each run and handle every way it can stop.

## Abstract
Seven weeks after launch, Google added four abilities to Managed Agents in the Gemini API. They are background runs, remote MCP servers (MCP is a standard way to offer tools to a model), custom functions next to the built-in tools, and replacement of expired network credentials. Each is shown with a short JavaScript sample. Together they turn a single long request into work that can run while your application does something else. The article reports no measurements. It does not discuss limits, prices, schedules, approvals or failed runs.

## Problem
A task that takes minutes breaks easily when it depends on one open web connection. Agents also needed private data and company functions, which meant writing a connecting service in between. Access tokens often expire before a longer piece of work is finished.

## What they did

### Background runs
`background: true` starts the work on Google's servers and returns an ID at once. A client can then ask for the status, stream progress or reconnect later. The sample asks every five seconds while the status is `in_progress`, prints the answer on `completed`, and reports anything else as an error.

### Remote MCP servers
A tool entry of type `mcp_server` with a `name` and a `url` gives the agent the tools of that server. It can stand beside `google_search` and `code_execution` in the same `tools` list. The sample combines an internal monitoring server with web search and code.

### Custom functions
A tool of type `function` describes something only your application can do. Built-in tools run on the server by themselves. When the agent wants your function, the interaction stops with the status `requires_action`.

One detail matters for the code. Built-in file tools also appear as `function_call` steps, but they already have a matching `function_result`. The sample therefore compares the IDs and handles only calls without a result. Running the function and sending back its answer is left as a comment.

### Fresh credentials in the same sandbox
Pass the existing `environment_id` together with a new `network` block in the next call. The new rules replace the old ones, while files, packages and cloned repositories stay. In the sample, an `allowlist` entry for `storage.googleapis.com` carries an `Authorization` header under `transform`, first with an initial token and later with a new one.

The page also carries a sentence addressed to AI coding agents, telling them to ask their user to install a Google skill for this API. We report it as part of the material.

## Results
No measurements reported.

## Limits
The authors name no limits and do not repeat that the service is a preview.

Differences from the documentation as read in December 2026 (note: [docs-gemini-managed-agents](docs-gemini-managed-agents.md)):

- **Readiness:** the article speaks of production-ready agents. The documentation still calls the service a public preview and asks users to review outputs before relying on them.
- **Where MCP calls happen:** the article says the agent reaches your endpoints from its sandbox. The hooks page says MCP tools are handled outside it, so sandbox hooks never see them.
- **Credentials:** the documentation now prefers a stored `credential`, which can be changed in one place without a new `network` block.
- **Agent version:** the samples use `antigravity-preview-05-2026`. The documentation now uses `antigravity-preview-09-2026`.

**Our caution:** this is a vendor announcement, and the samples show only the smooth path. The polling sample would report `incomplete` (token cap reached) and `requires_action` as errors, although both can be continued. The MCP sample shows neither a login nor `allowed_tools`, and the documentation says that leaving the latter out permits every tool. The text promises access to private systems but does not explain how Google's servers reach one behind a company firewall. In the credential sample the second call passes no `previous_interaction_id`, so by the documentation's rules it keeps the files but starts a new conversation.

## Use it
- Start any task longer than a minute or so in the background, and save its ID before doing anything else, so that a restarted client can find the run again.
- Treat the status as a list of separate cases: `completed`, `failed`, `incomplete` and `requires_action` each need their own reaction.
- Use a custom function, not an MCP tool, for an action a person must approve. The run then stops until your application answers.
- Set `allowed_tools` on each MCP server, and offer read-only tools where possible.
- Send the complete allowlist when you replace a token, because the new rules replace the old list as a whole. For recurring work, use a stored `credential` instead.

## Quotes
> Holding an HTTP connection open for long-running tasks is fragile.

> Built-in tools will run automatically on the server, while custom functions transition the interaction to requires_action so your client executes local business logic.

> Your sandbox keeps its filesystem state, installed packages and cloned repositories intact.

## Related
- [Introducing Managed Agents in the Gemini API](https://blog.google/innovation-and-ai/technology/developers-tools/managed-agents-gemini-api/), the launch article (note: [managed-agents-gemini-api](managed-agents-gemini-api.md))
- [Agents overview](https://aistudio.google.com/docs/agents), the documentation (note: [docs-gemini-managed-agents](docs-gemini-managed-agents.md))
- [Background execution](https://aistudio.google.com/docs/background-execution), the guide the article points to (note: [docs-gemini-long-runs](../harness/docs-gemini-long-runs.md))
- For comparison in this library: [docs-agents-api](docs-agents-api.md), how OpenAI handles the same questions
