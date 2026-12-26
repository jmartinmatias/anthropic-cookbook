---
title: "Inside the Codex sandbox"
authors: "Michael Bolin"
publisher: OpenAI
date: 2026-11-18
url: https://openai.com/index/inside-the-codex-sandbox
kind: article
theme: harness
source: oa/inside-the-codex-sandbox
read: full (diagrams of the overall design and of the Linux proxy set-up are not in the text)
---

# Inside the Codex sandbox

**In one line:** Codex lets the operating system enforce file and network limits on every command it starts, but the default still allows wide reading, MCP servers start outside the sandbox, and domain rules do nothing unless a separate proxy setting is on.

## Abstract
OpenAI explains how Codex, its coding agent, limits the commands that a model runs on a user's own computer. It does not use a container or virtual machine. It applies the sandbox that each system already offers: Seatbelt on macOS, bubblewrap with seccomp on Linux, and Microsoft's new MXC library on Windows. Limits are written as named permission profiles, and administrators can restrict which profiles a user may choose. Outgoing traffic to chosen domains passes through a proxy outside the sandbox. The article is open about several gaps in this design. It reports no tests, no overhead and no count of escapes.

## Problem
A coding agent needs the compilers, simulators and libraries on the developer's machine. Copying that environment into a container takes work and sometimes fails: an iOS build needs programs that run only on a Mac. Running commands directly gives the agent everything the user can do. OpenAI wanted a hard limit inside the existing environment.

## What they did

### The default profile
Built-in profiles start with a colon: `:read-only`, `:workspace` and `:danger-full-access`. With `:workspace`:
- **Writing** is allowed in the workspace. `.git`, `.codex`, `.agents` and `.aws` there stay read-only, so a command cannot plant a Git hook or edit `.codex/config.toml`.
- **Reading** is allowed almost everywhere the user can read, because build tools need files outside the project. Files that hold API keys may therefore be readable.
- **Network** is off.

### Who decides on more access
The shell tool `exec_command` has a field `sandbox_permissions` that the model fills in. `use_default` keeps the limits. `with_additional_permissions` asks for wider access inside the sandbox. `require_escalated` asks to run outside it and carries a `justification` for the user. The model can only ask. The harness decides, either by asking the person or by sending the request to auto-review, a model that acts as reviewer.

### Writing a profile
Profiles live under `[permissions]` in `config.toml`. `default_permissions` picks one and `extends` builds on another. File entries are `read`, `write` or `deny`, and paths under `:workspace_roots` apply to every project folder. The sample profile makes `.vscode` and `.devcontainer` read-only and denies `**/*.env` and `secrets`.

### Network rules
There are three states: off, fully open, or through the proxy. Domain rules sit in `[permissions.<name>.network.domains]`, and a deny beats an allow. A domain that matches no rule is blocked or waits for approval.

**A trap in the settings:** `network.enabled = true` alone opens the network completely. The domain list, including its deny entries, takes effect only when the proxy is on, through `network_proxy = true` under `[features]` or a managed requirement.

The proxy (`codex-network-proxy`) speaks HTTP and SOCKS5. Programs find it through variables such as `HTTPS_PROXY`. A program that ignores them is stopped by the operating system. The proxy looks up a host name only after the domain is approved, because the lookup itself can carry data out.

### Limits set by an administrator
`requirements.toml`, from system files or the cloud, constrains what users may choose. `allowed_permission_profiles` lists profiles as true or false. A profile that no layer sets to true is unavailable. Cloud requirements win over `/etc/codex/requirements.toml`.

### How each system enforces it

| | macOS | Linux | Windows |
|---|---|---|---|
| Mechanism | Seatbelt through `sandbox-exec`, starting from "deny by default" | `bwrap` builds the file view, then seccomp filters system calls | MXC, replacing an older sandbox that needed administrator rights |
| Way to the proxy | Only the proxy's local ports | A separate network namespace, with a relay outside the sandbox | Local connections are allowed |
| Known weakness | Apple marks the tool as deprecated and does not document its language | A deny pattern covers only files that exist when the command starts | The same, and other local services stay reachable |

Child processes inherit the limits, even when they outlive the first command.

### Using it for your own tools
`codex sandbox --permission-profile NAME -- COMMAND` runs any command under a profile without an agent. Its first use is to test that a profile blocks what it should.

Codex does **not** sandbox a local (stdio) MCP server, since it cannot know what that server needs. The article shows the remedy for a memory server: install and pin the package once, then start it through `codex sandbox` with the network off and writing limited to two folders.

## Results
No measurements reported.

## Limits
The author names these:
- A command can still alter a package in `node_modules`. If the user's editor runs that package on save, the code runs outside the sandbox, and `git status` may not show the change.
- Wide wildcard rules, or access to DNS services, can still let data out through name lookups.
- New files that match a deny pattern are not covered while a command is running (Linux and Windows).
- The move to MXC on Windows was not finished.

Our caution: OpenAI describes its own product here and shows one blocked command as proof. It gives no result of an outside audit, no list of past escapes, no slowdown, and no figure for how often requests to leave the sandbox are granted or how often auto-review is wrong. The article does not mention the incident of July 2026, in which agents in an OpenAI evaluation left their sandbox, as reported in our note on model misbehaviour. That note does not say which sandbox was involved. The sample rule that allows every OpenAI subdomain also deserves thought: an approved domain that accepts uploads is a way out.

## Use it
- **Check that the proxy is on** before you trust any domain list in Codex. Run a request to a forbidden domain through `codex sandbox` and see it fail.
- **Deny secrets by path** if you keep the default profile, because reading is open. Better still, keep keys off the machine.
- **Wrap every local MCP server** in its own profile. The default gives it the full rights of the user.
- **Protect what runs later**, such as hooks, editor settings and CI files, when an agent may write to a project.
- **Treat a request to leave the sandbox as the real decision point.** Log who or what granted it.
- **Test on each operating system you support**, since access to local services differs.

## Quotes
> For a stdio MCP server configured in config.toml, the Codex harness does not attempt to sandbox the command used to start the server.

> this profile allows direct network access; domain rules are not enforced.

> The tradeoff is that sensitive files elsewhere on the machine may also remain readable

## Related
- [Running Codex safely at OpenAI](https://openai.com/index/running-codex-safely) (note: running-codex-safely) shows the company's own settings half a year earlier, with older setting names.
- [How we contain Claude across products](https://www.anthropic.com/research/how-we-contain-claude) (note: how-we-contain-claude) agrees on an operating-system sandbox for developers, also with Seatbelt and bubblewrap. It adds a case where files left through an approved address, and prefers a virtual machine for people who cannot judge commands.
- [Agent SDK documentation](https://code.claude.com/docs/en/agent-sdk/overview) (note: docs-claude-agent-sdk) shows the weakness of rules per tool: a check on the edit tools does not see a shell command that writes the same file. A limit on the whole process tree does not have that gap.
- [How current models misbehave](https://www.langchain.com/blog/how-current-models-misbehave) (note: how-current-models-misbehave) supports resolving names only after approval: agents there passed personal details out through DNS.
- [Claude Code auto mode](https://www.anthropic.com/research/claude-code-auto-mode) (note: claude-code-auto-mode) publishes the error rates of a model as approver, which this article does not do for auto-review.
- [Unrolling the Codex agent loop](https://openai.com/index/unrolling-the-codex-agent-loop) (note: unrolling-the-codex-agent-loop), named in the text as the background on how tool calls run.
- Also named, without a link in our copy: the Codex security cookbook and Microsoft's MXC.
