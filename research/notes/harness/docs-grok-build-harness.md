---
title: "Grok Build as a harness: 20 manual pages"
authors: "xAI"
publisher: xAI
date: 2026-12-26
url: https://docs.grok.com/build/overview
kind: docs
theme: harness
source: gk/docs-grok-build-harness
read: 20 pages in full as served on 2026-12-26, which is the date read because no page prints a "last updated" date (17 on the terminal program, 3 on security, run modes and model safety in the desktop app); we did not run the program, and the linked Enterprise, settings, desktop hooks, sandbox and permissions reference pages were not in the cached text
---

# Grok Build as a harness: 20 manual pages

**In one line:** in the terminal a second model approves most actions, the sandbox is off, and a safety hook that crashes lets the action through, so real limits need three settings changed on the first day.

## Abstract
Grok Build is xAI's coding agent. It comes as a terminal program, `grok`, and as a desktop app called the Agents Window, and the two follow different safety rules. These pages explain modes, permissions, hooks, sandbox, subagents, background work and saved sessions. They name defaults exactly and admit many gaps. A command, `/learn`, lets the agent propose changes to its own setup, which you approve. No page gives a limit on turns or money for a run. There are no measurements.

## Problem
A coding agent that asks about everything is tiresome, and one that asks about nothing is dangerous. You need to know which protections are real and which only advise the model.

## What they did

### Names
You sign in with a "SpaceXSI account" or `XAI_API_KEY`. Desktop files still carry the name Cursor, such as `.cursor/hooks.json` and `cursor-agent`, the old command.

### Who decides in the terminal
**Permission mode** is `auto`, `ask` or `always-approve`, set by `[ui] permission_mode`.

- **`auto` is the default** where that feature is on, otherwise `ask`. A classifier (a second model) approves what looks safe and may ask about the rest.
- **`always-approve`** skips questions, but `deny` rules and hooks still apply.
- **Rules** go in `[permission] rules` or `--allow` and `--deny`. A `deny` always beats an `allow`. A remembered "always allow" still asks for patterns such as `rm` and `git push`. An allow rule in the config file does not.
- Not stated: whether hooks or rules come first, and what a run without a screen does when it needs approval.

### Hooks: a failure lets the action through
Hooks are commands or web calls run at fixed moments, stored in `~/.grok/hooks/` or `.grok/hooks/`. Project hooks need your trust first (`/hooks-trust`). Hooks written for Claude Code and Cursor are read too.

| Question | Answer |
|---|---|
| Which can block? | Only `PreToolUse` and `UserPromptSubmit` |
| How? | Exit code 2, or JSON with `"decision": "deny"` |
| Crash, timeout or unreadable answer? | **The action runs**, and the failure is recorded |
| How to reverse that? | `"failClosed": true` on the hook, for those two events only |
| Default time allowed | 5 seconds for `PreToolUse`, 30 for `UserPromptSubmit`, 600 for `PostToolUse` and `Stop` |

A check slower than 5 seconds therefore has no effect unless you raise `timeout`.

### Sandbox
The operating-system sandbox of the terminal program is **off by default**. Turn it on with `--sandbox`, `[sandbox] profile` or `GROK_SANDBOX`.

| Profile | Files | Network |
|---|---|---|
| `workspace` | Reads everything, writes the project, `~/.grok/` and temporary folders | Open |
| `read-only` | Reads everything, writes only `~/.grok/` and temporary folders | Closed |
| `strict` | Reads the project and system folders, writes like `workspace` | Closed |

Four gaps are stated. Closing the network for child processes works only on Linux. No built-in profile promises to protect folders such as `~/.ssh`; list them under `deny` in a custom one. `~/.grok/` stays writable. Calls to the model and Grok's own web tools are not covered.

### The desktop app decides differently
Its three run modes are Auto-review (the default since version 3.6), Allowlist, and Run Everything. In Auto-review, listed calls run at once and outside the sandbox. Other shell commands run inside the sandbox where possible. The rest goes to a classifier, Gemini 3.5 Flash Lite with Claude 4.5 Haiku as a reserve. The page says plainly that this is not a security boundary. The sandbox there allows a long default list of sites, including `github.com` and `*.googleapis.com`, and agents may read files outside the project. Cloud Agents have no run modes and never ask.

### Subagents and messages
Subagents are on by default, in three types: `general-purpose`, `explore` and `plan`. Each has its own context and returns a summary. They **inherit the permission mode**, including `always-approve`. The text implies that they can start their own subagents; no maximum depth or number is stated. A separate copy of the files is optional.

Agents can also message each other, on by default. After 16 messages to the main agent, or 64 in the session, further ones are refused until you write. A message from an agent never counts as your approval. `active_agent_messages = false` turns this off.

### Long work
- **`/goal`** works for many rounds until the objective looks met. The same agent then audits its own work. It pauses after several rounds without progress. No limit on spending is described.
- **`/loop [interval]`** repeats a prompt until you ask it to stop. An end date, a cap and the effect of a restart are not stated.
- **Workflows** are JavaScript files that start many subagents. There is no cap unless you pass `--agent-budget N` (1 to 1,024). At the budget the run pauses and can continue with a higher one. A stopped run cannot be continued, and quitting Grok stops runs.

### Changing its own setup: `/learn`
This workflow reads your past sessions on the same computer. It proposes a skill for a prompt you keep typing, a correction to a skill you keep correcting, and the removal of unused skills, plugins and MCP servers (outside tool servers). It first shows an estimated cost and asks how far back to read. Nothing changes before you see its report, and by default only the items you pick are applied. Testing the proposals is not mentioned.

### Sessions
Every prompt, answer and tool call is saved on disk. `grok --resume` reopens a session, `--fork-session` branches it. `/compact` shortens the history, and this also happens by itself at an unstated point. Whether a tool may run twice after resuming is not stated.

**Sending work to the cloud** (`&` or `grok cloud send`) uploads the whole conversation, including files it read. It also pushes unsaved work to a temporary branch on `origin`. Ignored files and a fixed list of credential names, such as `.env` and `*.pem`, are left out. Secrets under other names go along.

### Settings that do less than their name says
| Setting | What it really does |
|---|---|
| Plan mode | Stops the edit tools; the shell can still write files |
| Ask mode | Stops edits and shell; MCP tools stay free to act |
| `PreToolUse` hook | Blocks only while it works, unless `failClosed` is set |
| `read-only` and `strict` on macOS | Child processes keep the network |
| `allowed-tools` in a skill | Neither grants nor limits tools |
| `model` and `effort` in a skill | Accepted and ignored |
| `/rewind` | Cuts the conversation; changed files stay changed |
| `.cursorignore` | Hides files from some tools; terminal and MCP can read them |
| `block_instructions` in Auto-review | Advice to the classifier, not a ban |

## Results
No measurements reported.

## Limits
The pages admit that the allowlist and Auto-review are best effort, and that the classifier can make mistakes.

**Our caution:**
- This is a vendor describing its own product. No error rate is given for the classifier that decides most actions.
- **The pages contradict each other.** The desktop security page says terminal commands need your approval by default, while the run-modes page says Auto-review is the default and runs many without asking.
- The security page also says agents cannot reach arbitrary sites by default, yet the terminal sandbox is off.
- One page claims full Claude Code compatibility, while others list fields that are ignored.
- Workflows are called "bounded" on one page, and without a default cap on another.
- A long `/goal` run is judged by the agent that did the work, so give it a check that a program can decide (our reading).

## Use it
- **Set `"failClosed": true` and a larger `timeout` on every `PreToolUse` hook that protects something,** then make it crash once to see that the action is refused.
- **Start with `--sandbox strict`, or a custom profile with `deny` for `~/.ssh` and cloud credentials.** On macOS, close the network by other means.
- **Write `deny` rules for actions that must never happen.** They hold even in `always-approve`.
- **Pass `--agent-budget` to every workflow,** and give `/goal` an end state such as passing tests.
- **Look for secrets in untracked files before `grok cloud send`.**
- **Read the `/learn` report item by item,** and try each changed skill on an old task.

## Quotes
> Everything else—timeouts, crashes, malformed output—is fail-open: the failure is recorded in the session but the tool call proceeds.

> Plan mode gates edit tools, not the shell—bash can still write via redirection.

> The allowlist is best-effort, not a security boundary.

## Related
- [Grok Build Agent SDK](docs-grok-agent-sdk.md) uses the same loop for agents you build. Its hooks cannot block at all, and its self-improvement goes through a pull request.
- [Grok API for long runs](docs-grok-api-long-runs.md) explains cache and compaction prices underneath.
- [Grok Build Cloud Agents](../persistent-agents/docs-grok-cloud-agents.md) covers the machine that `grok cloud send` hands over to.
- [Claude Agent SDK](docs-claude-agent-sdk.md) differs on one point: a `PreToolUse` hook that times out blocks the call. A crash lets it continue there too.
- [Claude Code auto mode](claude-code-auto-mode.md) measured a similar classifier: it let 17% of 52 overeager actions through.
- [How we contain Claude](how-we-contain-claude.md) argues for hard limits first, because approvals and classifiers fail some of the time.
