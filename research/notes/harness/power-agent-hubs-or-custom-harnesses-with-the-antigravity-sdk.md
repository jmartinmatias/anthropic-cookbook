---
title: "Power agent hubs or custom harnesses with the Antigravity SDK in one toolkit"
authors: "Wei Yih Yap, Paul Datta"
publisher: Google
date: 2026-09-08
url: https://cloud.google.com/blog/topics/developers-practitioners/power-agent-hubs-or-custom-harnesses-with-the-antigravity-sdk
kind: article
theme: harness
source: gg/power-agent-hubs-or-custom-harnesses-with-the-antigravity-sdk
read: full, with all four code samples
---

# Power agent hubs or custom harnesses with the Antigravity SDK

**In one line:** Google's coding agent runtime can be embedded in your own program, with saved sessions, a folder limit and hooks around every tool call, but the sample hook that looks like an approval gate approves everything.

## Abstract
Some organisations build their own place to run and watch many agents instead of buying a platform. Two Google Cloud engineers show how the Antigravity SDK, a Python library with the same runtime as the Antigravity app and command line, can serve as the core. They cover four parts: skills, built-in tools limited to a folder, sessions saved on disk, and hooks that report or stop each action. The article is a short tour with working fragments. It reports no measurements and says nothing about budgets, failure in the middle of a tool call, or how long sessions should be kept.

## Problem
An operations engineer has to watch several agents at once. According to the authors, this usually means following logs in many terminals, reading raw transcripts to find a stuck tool call, not knowing which skills or connectors an agent has loaded, and having no running total of tokens and time.

## What they did
The design has two parts. The SDK runs the model, the tools and the skills. A layer of hooks sends events to a dashboard over WebSockets, a connection that stays open in both directions. An agent is described by `LocalAgentConfig` and run with `Agent(config)`.

### Skills
`skills_paths` lists folders that contain a `SKILL.md` file. There is no registry. The runtime finds the skills and adds them to the system prompt while it runs.

### Built-in tools and the folder limit
- `CapabilitiesConfig(enabled_tools=[...])` switches on tools one by one: `list_directory`, `find_file`, `search_directory`, `view_file`, `create_file` and `edit_file`. The list shown has no shell command.
- `workspaces=["./workspace"]` names the permitted folders.
- `policies=[policy.workspace_only()]` blocks file operations outside them.

What applies if you set no policy is not stated.

### Saved sessions
- `save_dir` is the root folder for all sessions. Steps, tool results and produced files are stored under `traj-<conversation_id>`.
- Passing an existing `conversation_id` attaches to that session and continues it. Without one, the SDK creates an ID at the first turn.
- No outside database is needed.

Not stated: whether anything is saved without `save_dir`, how long files remain, whether two processes may open one session, and what happens to a tool call that was running during a crash.

### Hooks
Hooks are small asynchronous functions that the runtime calls at fixed moments:

| Hook | When | Used for |
|---|---|---|
| `on_session_start` | session opens | status "running" |
| `pre_tool_call_decide` | before a tool runs | see name and arguments, then allow or block |
| `post_tool_call` | after a tool ran | record result or error |
| `on_session_end` | session closes | status "idle" |

The deciding hook returns `HookResult(allow=True)` or a refusal. This is where a person's approval or an audit belongs, and the text says such a hook can also change a call.

### Watching the answer
One response can be read as three parallel streams: visible text, `response.thoughts` for the reasoning, and `response.tool_calls` with the name and arguments of each call.

### Updates
SDK agents receive improvements automatically when the core runtime is updated. The authors present this as an advantage. How to hold back a version is not described.

## Results
No measurements reported.

## Limits
The authors state no limits. They point teams that want a finished product to Gemini Enterprise Agent Platform.

Our caution:
- **The approval sample approves everything.** It sends the call to the dashboard and returns `allow=True` at once. The code for waiting on a person, and for what happens when nobody answers, is left to you.
- **The folder limit covers the built-in file tools.** Whether it holds for a shell command, a script inside a skill or a connector is not stated.
- **Skills in the system prompt can cost money.** On the Gemini API, a changed system instruction loses the saved prompt start for the whole history, as the [manual pages](docs-gemini-long-runs.md) explain. If skills are added midway, watch the share of cached tokens (our reading).
- **The dashboard promises token totals,** but no sample shows them and no budget setting appears.
- Import paths differ between Google's articles: `policy` comes from `google.antigravity.policies` here and from `google.antigravity.hooks` in the [November article](how-to-build-durable-agentic-systems-with-google-antigravity-from-instructions-to-loops.md). Check your installed version.

## Use it
- **Set `save_dir` and your own `conversation_id` in the first version,** and store the ID with the job, so that a restarted process can continue it.
- **Rewrite the sample hook before real use.** Refuse by default, let harmless reading tools pass, and wait for a person with a time limit for the rest.
- **List tools one by one** with `enabled_tools`, and add `workspace_only()`.
- **Add the budget** (`BudgetConfig`) shown in the November article, because this one has none.
- **Test a resume by stopping the process during a tool call,** not between turns. The article does not describe that case.
- **Fix the SDK version** and rerun your own checks before each update.

## Quotes
> When the core runtime updates, your SDK agents get those optimizations automatically.

> Return HookResult to approve or block execution

## Related
- [How to Build Durable Agentic Systems](how-to-build-durable-agentic-systems-with-google-antigravity-from-instructions-to-loops.md) uses the same SDK for a loop with budgets, a test gate and a single retry.
- [OpenAI Agents SDK](docs-agents-sdk.md) has a similar weak spot: a tool runs unless a check was attached to that very tool.
- [Unlocking the Codex harness](unlocking-the-codex-harness.md) solves the same task, one agent core behind many interfaces, with a long-running process and a set of events.
- [Claude Code auto mode](claude-code-auto-mode.md) shows one way to fill the empty approval hook, with a second model that judges each action.
