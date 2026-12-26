---
title: "Agent SDK overview, and 14 of its guide pages"
authors: "Anthropic"
publisher: Anthropic
date: undated
url: https://code.claude.com/docs/en/agent-sdk/overview
kind: docs
theme: harness
source: an/docs-claude-agent-sdk
read: 15 of the 32 Agent SDK pages, as served on 2026-12-26 (overview, agent loop, permissions, hooks, sessions, session storage, hosting, subagents, secure deployment, file checkpointing, cost tracking, tool search, approvals, Claude Code features, system prompts); code samples skipped, the last three read in part; the Python and TypeScript references and 15 other pages were not read
---

# Agent SDK overview, and 14 of its guide pages

**In one line:** Claude Code's whole harness as a Python or TypeScript library, where the names of several settings promise more protection than they give.

## Abstract
The Claude Agent SDK lets a program run the same agent that powers Claude Code: its loop, tools, permissions, hooks, sessions and subagents. It is not a thin wrapper around the model. Every session starts a separate `claude` process that owns a shell, a working folder and files on disk. These pages explain what each part does, what is on by default and what happens when something fails. They contain no benchmark. Their value is the precise list of defaults, because an unattended agent built on assumptions will run without a turn limit, without a budget, and with checks that can be skipped. The pages change often and name the version in which many behaviours changed.

## Problem
A team that wants an agent inside its own product needs a loop, tools, approvals, saved state and limits. Writing them takes time. Taking them from Claude Code is quicker, but a tool made for a person at a terminal has to be set up differently when nobody is watching.

## What they did

### Four ways to run Claude
| Choice | Who runs the loop |
|---|---|
| Agent SDK | You, inside your own process, with Claude Code's parts included |
| Claude Code CLI | You, in a terminal, or from any language with `-p` |
| Client SDK | You write the loop yourself, or use its beta tool runner |
| Managed Agents | Anthropic, in its cloud, with tools in its sandbox or yours |

### The loop and how it ends
`query()` sends the prompt and streams messages until Claude answers without calling a tool. The last message is a `ResultMessage`. Its `subtype` is `success`, `error_max_turns`, `error_max_budget_usd`, `error_during_execution` or `error_max_structured_output_retries`.

`success` only means that the loop ended. A failed sign-in or a rate limit also arrives as `success`, with `is_error` set to true. A refusal shows in `stop_reason`. `max_turns` and `max_budget_usd` have no limit unless you set one, and a session never times out by itself. The budget is checked after each reply, so the bill can go past it by one reply plus whatever running subagents spend.

### Who decides whether a tool may run
Each call goes through six steps in this order:
1. **Hooks**, your own code. A denial is final. An `allow` does not skip steps 2 and 3.
2. **Deny rules**, from `disallowed_tools` or settings files. They hold in every mode.
3. **Ask rules**, which send the call to a person.
4. **Permission mode:** `default`, `acceptEdits`, `plan`, `dontAsk`, `auto` (a model reviews the action) or `bypassPermissions`.
5. **Allow rules**, from `allowed_tools` or settings files.
6. **`canUseTool`**, your callback for whatever is left.

Three names mislead:
- `allowed_tools` approves in advance. It does not limit the agent to those tools. With `bypassPermissions`, unlisted tools run too.
- `canUseTool` never sees a call that an earlier step approved. A check that must see every call belongs in a `PreToolUse` hook.
- A rule about one tool says nothing about another. A hook on `Write|Edit` that protects a file does not run when Bash writes the same file.

For an unattended agent the pages suggest `allowed_tools` together with `dontAsk`, which turns every question into a refusal.

### Hooks
A hook is a function called at a fixed moment. Python has the main ones: `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `UserPromptSubmit`, `Stop`, `SubagentStart`, `SubagentStop`, `PreCompact`, `PermissionRequest` and `Notification`. TypeScript has 24 more, such as `SessionStart`, `PostCompact`, `TaskCompleted` and `PostModelSwitch`.

A `PreToolUse` hook can answer `allow`, `deny`, `ask` or `defer`, and can change the tool's input. If several hooks disagree, `deny` beats `defer`, which beats `ask`, which beats `allow`. `defer` ends the turn so that the process can stop and continue later from the saved session.

What happens when a hook itself fails:
- **It crashes or returns nothing:** by default the action continues to the normal permission steps. `onFailure: "block"` (`on_failure` in Python) stops the action instead.
- **It takes too long:** a `PreToolUse` call is blocked. A `Stop` hook counts as having no objection, so the agent stops.
- **`Stop`, `SubagentStop`, `TaskCompleted` and `TeammateIdle` ignore `onFailure`.** A completion check that crashes lets the agent finish.

### State
- **Sessions** save the conversation, not the files. You can continue the latest, resume one by its ID, or fork a copy. A fork shares the same files.
- **`SessionStore`** copies transcripts to your own storage so that another machine can resume. After at most three attempts it drops the batch, sends a `mirror_error` message and carries on.
- **File checkpointing** can return files to an earlier prompt. It covers changes made with Write, Edit and NotebookEdit by the main agent, and in general not changes made by Bash or by subagents. It cannot be combined with `SessionStore`: the SDK refuses to start.
- **Compaction** replaces old messages with a summary near the limit, so instructions in the first prompt may be lost. Lasting rules belong in `CLAUDE.md`, which is sent again with each request and can also say what the summary must keep.

### Subagents
Each starts with a fresh context unless it is a fork, and only its final report returns. They run in the background by default. Claude decides when to start one and how many. The defaults allow three layers and 64 at a time, set with `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` and `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS`. A subagent inherits `bypassPermissions` from the main session. Its report is scanned for text that looks like instructions before the parent reads it.

### What loads without being asked
If `settingSources` is left out, the SDK reads user, project and local settings, as the CLI does. In a folder you do not trust, that can run the folder's `SessionStart` hooks and start its MCP servers. `settingSources: []` prevents it, but auto memory still loads until `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` is set.

The system prompt goes the other way. If you set none, you get a minimal prompt without Claude Code's safety instructions. The `claude_code` preset brings them back.

### Tools and isolation
Tool search is on by default: definitions stay out of the context and up to five are loaded when needed. For fewer than about ten tools the pages recommend loading all of them.

For isolation the pages compare a light sandbox, containers, gVisor and virtual machines. Their main recommendation is a proxy outside the agent's boundary that adds the credentials, so that the agent never holds them.

## Results
No experiments. The pages print these figures without saying how they were measured:

| What | Figure | Where stated |
|---|---|---|
| Context used by tool definitions | 50 tools can use 10-20K tokens | Tool search |
| Tools loaded before choice gets worse | 30-50 | Tool search |
| Starting size for one agent | 1 GiB memory, 5 GiB disk, 1 CPU | Hosting |
| Cost of a small container | about $0.05 per hour | Hosting |
| gVisor slowdown | about 2× on simple system calls, up to 10-200× on heavy file work | Secure deployment |
| Firecracker virtual machine | starts in under 125 ms with less than 5 MiB extra memory | Secure deployment |

## Limits
The pages admit that there is no time limit per session or per subagent, that memory grows in long sessions, that `total_cost_usd` is an estimate and not a bill, and that the check for dangerous deletions can miss some commands.

**Our caution:** this is a vendor describing its own product. Nothing here shows that the harness performs better than another. Many behaviours changed between recent versions, so compare the version numbers on the pages with the version you have installed. We did not run the code.

## Use it
- Set `max_turns` and `max_budget_usd` on every unattended run, and leave room above the budget.
- Put checks that must never be skipped in a `PreToolUse` hook with `onFailure: "block"`, and test one that crashes on purpose.
- Do not rely on a `Stop` hook alone to prove the work is finished. Run the same check outside the agent after it ends.
- Treat a run as successful only when `subtype` is `success`, `is_error` is false and `stop_reason` is not `refusal`.
- Pass `settingSources: []` and turn off auto memory when the folder or the customer is not yours.
- Choose between file rewind and shared session storage early, because they exclude each other. Git covers what rewind misses.

## Quotes
> `allowed_tools` does not constrain `bypassPermissions`.

> Sessions persist the conversation, not the filesystem.

> A `PreToolUse` guard that crashes then lets the tool call reach the normal permission flow.

## Related
- [Claude Managed Agents overview](https://platform.claude.com/docs/en/managed-agents/overview), the hosted alternative.
- [How Claude Code's auto mode works](https://www.anthropic.com/research/claude-code-auto-mode), the model that reviews actions.
- [A harness for every task](https://claude.com/blog/a-harness-for-every-task-dynamic-workflows-in-claude-code), on scripts that run many subagents.
- [Hosting cookbook](https://github.com/anthropics/claude-cookbooks/tree/main/claude_agent_sdk/hosting), deployable examples in the repository this one was forked from.
