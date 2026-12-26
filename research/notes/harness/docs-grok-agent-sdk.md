---
title: "Grok Build Agent SDK: 44 manual pages"
authors: "xAI"
publisher: xAI
date: 2026-12-26
url: https://docs.grok.com/build/agents-window/agent-sdk
kind: docs
theme: harness
source: gk/docs-grok-agent-sdk
read: 44 pages in full as served on 2026-12-26, which is the date read because no page prints a "last updated" date (start pages, tutorials, guides including self-improvement and hillclimbing, hosting, reference, troubleshooting); we did not run the code, and the linked Slack, Teams, Linear, PagerDuty and Origin guides were not in the cached text
---

# Grok Build Agent SDK: 44 manual pages

**In one line:** an agent is a folder of files that can ask for changes to its own source, but only through a pull request a person merges, while almost every other limit (shell, turns, money) is open until you set it.

## Abstract
The Agent SDK is xAI's framework for building your own agent on the loop that also runs Grok Build, its coding agent. You describe the agent in Markdown and TypeScript, run it yourself, or deploy it to xAI's hosting. The self-improvement guide is short and clear about who merges: a person, never the agent. It says nothing about which files the agent may touch or which tests must pass. The defaults favour ease. Shell commands run without approval and see the host's credentials, and we found no limit on steps, money or total time. Hooks in this SDK only watch. The manual contains no measurements.

## Problem
A team that wants its own agent has to rebuild sessions, tools, schedules, tests and hosting around a model. The SDK supplies them, and the builder must learn what each part does unasked.

## What they did

### Names
The company appears as SpaceXSI or xAI. The npm package is `@grok/agent-sdk`, earlier `@cursor/bdk`, and older names remain in `CURSOR_API_KEY`, `cursorAccount`, `.cursor/` and the command `bdk`.

### The folder
`bot/` holds `agent.ts`, `instructions.md` and folders for tools, skills, hooks, channels (Slack, GitHub, HTTP), schedules, reminders, subagents and extensions. `evals/` sits beside it. The default model is `grok-4.7`, with high reasoning effort and `fast=true`. The local server `agent-sdk serve` listens on 127.0.0.1:3000 and accepts only callers on the same machine.

### Who decides on a tool
- **Built-in tools:** leaving out `tools` gives the model all of them, shell included. A list is an allowlist, and `[]` turns them off.
- **Shell:** `local.sandbox` is off by default, so commands run without a question and inherit the credentials of the server process. With it on, the shell has no network and cannot write outside the session's workspace, but commands and file tools can still read any file the server can.
- **Your own tools:** `execute` runs inside the server process with the full `process.env`. The sandbox does not cover it.
- **Approvals:** `needsApproval` is mentioned only in passing. Slack buttons need `slackChannel({ toolApprovals: true })`. Default and rules are not stated.
- **No shell at all:** the `fs` option gives the agent a file tree you compose, for local turns only. Do not make an unknown checkout its `workspace`, because the `AGENTS.md` and rules inside would load.

### Hooks watch, they do not block
Files in `bot/hooks/` use `defineHook` and run after an event is recorded. If a handler crashes, the error is logged and the action has already happened. Events missed during a restart are not replayed. Hooks also fire during tests.

To stop something, use code inside the tool, a channel hook that returns `null`, or the `disallowedTools` filter of a connection. The desktop app's separate `.cursor/hooks.json` files can block, but run only in local sessions with a shell.

### Limits and retries
- **Parallel turns:** `concurrency.maxRunningTurns` accepts up to 200. Left out, there is no limit.
- **Steps, tokens, money, run time:** no setting found. `agent-sdk run` has no default timeout. Dollars appear per session at `GET /v1/session/:id/cost`, where `source: "unavailable"` comes with a cost of 0.
- **Retries:** a tool declares `effect`. After a passing fault, `"read"` and `"idempotent"` (safe to repeat) are tried up to 3 times. `"write"` and undeclared tools run once.

### Sessions and endings
A session is a stored list of events plus a workspace, and survives a restart. Only the caller who created it can continue it.

| | `chat` | `task` |
|---|---|---|
| Ends in | `session.waiting` | `session.completed` or `session.failed` |
| Follow-up | allowed | refused with 409 |

A turn ends as `turn.completed` or `turn.failed` (status `error` or `cancelled`). A new message to a busy session **interrupts the running turn** by default (`admission: "preempt"`). Slack instead uses `"coalesce"`, which adds it to the work. Whether an interrupted turn resumes after a crash, and whether a tool may then run twice, is not stated. Older history is summarised at an unstated threshold; if that fails, a shortened transcript is kept and marked `fallback: true`.

### Memory
`agent-sdk init` sets up memory: a hook, a `recall_memory` tool and a section in the instructions. The scopes are `perUser`, `perChannel` or your own function. The newest 256 KiB per scope is kept, and recall returns 20 records by default. The manual warns that records are untrusted, that anyone who can message the agent writes memory, and that an agent with a shell can read other people's scopes. Changing the scope does not delete old records.

### Subagents and other agents
Subagents live in `bot/subagents/<id>/`, start through the `task` tool, and share the workspace. They take the parent's model unless one is set. Subagents inside subagents are ignored with a warning, so there is one level. A maximum number is not stated. The Cloud agents extension starts separate coding agents that spend the account's budget, and stops waiting for one after 24 hours.

### Schedules
Schedules use five-field cron in UTC, up to 64 per deployment, and a `run` handler gets 26 minutes. Hosting starts at most one run per scheduled time. If you host yourself, exactly one process may own the schedules, or each fires them. Reminders, created during a session, survive restarts.

### Hosting
`agent-sdk deploy` builds a pushed Git version. Outbound network is closed except for platform hosts, declared channels and extensions, and `hosting.egressDomains`. Hosts of MCP servers (outside tool servers) must be added by hand. Each owner is limited to 20 deployments, and to 100 deploys in any 24 hours.

### Self-improvement: what the agent may change
The `improve` extension turns a request such as "change how you work" into a pull request.

1. You mount `cursorCloudAgents` with the agent's own repository, then `improve({ repo, path, ref, notes, deploy })`.
2. The agent writes a brief, using a skill named `improve__yourself`.
3. One Grok Build cloud agent edits a copy of the repository and opens a pull request against `ref`, which is `main` by default.
4. The agent reports the link, what changed and which checks passed.
5. **A team member reviews and merges.** The change goes live only with the next deploy. Then you repeat the original request to see whether it worked.

| Question | Answer in the text |
|---|---|
| Can it merge or deploy? | No |
| Which files are off limits? | Not stated, and nothing says tests or instructions are protected |
| Must tests pass? | Not stated; `notes` can add a required command to each brief |
| Who may ask for a change? | Not stated |
| What does validation check? | Only the shape of `repo` and `path` |

A related template, `agentic-owners`, reviews pull requests. Without policy files it **approves very low and low risk changes by itself**. `mode: hard` requires a person. It holds any request that edits the policy, so a change cannot loosen its own review.

### Hillclimbing: improving by measured steps
The `agent-sdk-hillclimb` skill gives a coding agent this routine. Agree on one to three fixed inputs, a measure, and behaviour that must stay. Run, read the full record, and name the main failure in one sentence. Change one thing, run the same inputs, then keep, revert or narrow it. Try causes in this order: evidence prepared by your code, its shape, instructions and skills, fewer or gated tools, and the framework last. Every kept gain needs a test that would have failed before, and existing tests may not be loosened. Repeating runs to measure chance is not discussed.

### Evals
Tests are `*.eval.ts` files with checks such as `t.calledTool`, `t.maxToolCalls` and `t.judge.factuality` (a model as judge). **They call your real tools** unless you add `stubs` or the tool checks `ctx.session.purpose === "eval"`. `iterations` repeats a case up to 100 times.

### Settings that do less than their name says
| Setting | What it really does |
|---|---|
| `defineHook` | Watches; cannot stop or change anything |
| `tools: []` | `"mcp"` stays, so your own tools and any server an enclosing checkout adds remain |
| `local.sandbox` | Does not stop reading host files through the shell, nor limit your own tool code |
| Tool `outputSchema` | Told to the model, but results are not checked |
| `memoryHook()` without a scope | One journal shared by all users |
| Reminder `until` | Text telling the model when to cancel, not a stop rule |
| Status `202` or `idle` | Accepted or quiet, not finished; wait for `turn.completed` |
| `continuationToken` reused in another hosted session | Caller gets `202`, the turn never runs |
| `.atLeast()` in an eval | Fails only under `--strict` |
| `deployment stop` | Leaves active runs going without `--cancel-runs` |

## Results
No measurements reported. The hillclimbing page prints one worked example, labelled as an illustration:

| What | Before | After |
|---|---|---|
| Tool calls | 14 | 5 |
| Seconds | 92 | 31 |
| Repeated reads | 6 | 0 |

## Limits
The pages admit that memory records can be late or lost, and that hosting does not remove duplicate requests.

**Our caution:**
- This is a vendor describing its own product, and the example above is not evidence.
- The review step is the only stated barrier in self-improvement. An agent could propose looser tests in the same pull request (our reading).
- **One passage is unclear.** With `local.sandbox` on, MCP calls are refused, yet your own tools reach the model over MCP. Test whether yours still work.
- The quickstart's `submit_review` tool lacks the guard for test runs, while the page suggests turning real pull requests into tests. That could post real reviews (our observation).

## Use it
- **Set `tools` to a short list and `local.sandbox` on before anyone else can message the agent,** and keep secrets out of the server's environment.
- **Put every rule that must hold inside the tool's own code,** since hooks cannot refuse.
- **Set `concurrency.maxRunningTurns` and count steps, time and cost yourself.**
- **Before mounting `improve`, protect the branch:** require an owner's review for `evals/`, `bot/hooks/` and `instructions.md`, and put `agent-sdk eval --strict` in both `notes` and the repository's required checks.
- **Set `agentic-owners` to `mode: hard` on the agent's own folder,** or one agent may approve another's change.
- **Declare `effect` on each tool and make writes safe to repeat,** because a retried request starts a second turn.

## Quotes
> The agent can open a pull request, but it can't merge or deploy.

> They cannot change the turn, the prompt, or the reply.

> Don't loosen an existing eval so that a new change passes.

## Related
- [Grok Build terminal and run modes](docs-grok-build-harness.md) covers the same loop as a finished coding agent, where two hook events can block.
- [Grok API for long runs](docs-grok-api-long-runs.md) has the cache and compaction rules underneath.
- [Grok Build Cloud Agents](../persistent-agents/docs-grok-cloud-agents.md) describes the machine that does the self-improvement edit: commands run without approval, with the internet open by default.
- [Claude Agent SDK](docs-claude-agent-sdk.md) lets a `PreToolUse` hook refuse a call.
- [OpenAI Agents SDK for Python](docs-openai-agents-python.md) stops after 10 turns by default.
- [Self-evolving AI in practice](self-evolving-ai-in-practice-six-emerging-enterprise-patterns.md) shows why to repeat runs: one unchanged skill scored between 47% and 68%.
