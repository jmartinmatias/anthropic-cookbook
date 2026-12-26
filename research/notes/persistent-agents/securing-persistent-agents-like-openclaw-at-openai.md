---
title: "Securing persistent agents like OpenClaw at OpenAI"
authors: "Kevin S Lin"
publisher: OpenAI
date: 2026-11-12
url: https://developers.openai.com/blog/securing-persistent-agents-like-openclaw-at-openai
kind: article
theme: persistent-agents
source: oa/securing-persistent-agents-like-openclaw-at-openai
read: full, including both configuration files
---

# Securing persistent agents like OpenClaw at OpenAI

**In one line:** Run the part that configures the agent as trusted code in a separate place, treat the agent and everything it writes as untrusted, and add a model reviewer, a separate identity and full logs on top.

## Abstract
OpenAI runs hundreds of OpenClaw agents inside the company. OpenClaw is an open source persistent agent that works around the clock and acts without being asked. The article lists the controls OpenAI put around it: a split between the control service and the agent, a sandbox with a short list of allowed websites, a second model that reviews every action, an own identity for each agent, and complete logs. It prints two real configuration files, which makes it one of the more concrete security articles in this library. It reports no incidents, error rates or costs. It also says nothing about memory, wake-ups or recovery after a crash.

## Problem
Ordinary software does what its code and configuration say, so the main threat comes from outside. A persistent agent can change its own configuration and write new code to reach a goal. Harm can therefore start inside, when the agent itself takes an action nobody wanted. According to the author, this and the lack of established practice have kept real deployments limited.

## What they did

### 1. Split the trusted part from the untrusted part
Trusted parts are fixed code that behaves as configured apart from bugs: networking, identity and sandboxing. Untrusted parts are the agent, its environment and any code it writes.

OpenClaw has a **Gateway**, the component that configures the agent, and a **harness**, the program that calls the model and runs its tools. OpenAI added remote harness execution to the open source project so that the two can run in different containers. OpenAI itself puts them in different clusters. The sandbox then only has to hold the harness.

### 2. Sandbox: four kinds of access

| Access | Rule at OpenAI |
|---|---|
| Network | An allowlist managed by the organisation, plus explicit blocks |
| Files | Writing only in the agent's working directories |
| Processes | Isolation through the Codex Linux sandbox |
| Secrets | Held by a credential broker, so the agent does not see them |

The sandbox is the one built into Codex, OpenAI's coding agent. Two files control it. `requirements.toml` limits which options anybody may choose. `config.toml` is the actual choice.

**`requirements.toml`**
- `allowed_sandbox_modes` contains only `read-only` and `workspace-write`, so `danger-full-access` cannot be selected.
- `allowed_web_search_modes` contains only `cached`. Searches are answered from OpenAI's own index.
- `experimental_network.enabled = true` forces traffic through a managed proxy.
- `experimental_network.managed_allowed_domains_only = true` stops a user's own configuration from adding domains.
- `experimental_network.allowed_domains` holds three GitHub addresses in the example, to be replaced with what the job needs.
- `experimental_network.denied_domains` blocks pastebin.com, webhook.site and two cloud metadata addresses, `metadata.google.internal` and `169.254.169.254`.

**`config.toml`**
- `default_permissions = "openclaw"` selects a named profile.
- Files: `:minimal` (what the runtime needs) and a folder of managed assets are readable, the workspace folder is writable, and `.ssh` is set to `deny`.
- Network: the proxy is on. Set to false are `allow_upstream_proxy`, `allow_local_binding`, `enable_socks5`, `enable_socks5_udp`, `dangerously_allow_non_loopback_proxy` and `dangerously_allow_all_unix_sockets`.
- `[shell_environment_policy]` keeps the default filter for sensitive environment variables and also removes four GitHub credentials, among them `GH_TOKEN` and `GITHUB_TOKEN`.
- `[apps._default]` switches connected apps off unless one is enabled by name, and also switches off destructive and open-world operations by default.

### 3. A model that reviews actions
**Auto-review** is a second agent that checks and approves what the first one does. It exists in both OpenClaw and Codex. The reason given is review fatigue: people who are asked all the time learn to accept everything. OpenAI enforces auto-review on all agent actions, and keeps people for the approvals that matter most.

### 4. An identity for the agent
Each agent has its own identity tied to a ChatGPT Service Account. This gives it a credential for model calls that is separate from any user's, lets teams attach their own plugins, makes its actions traceable, and allows OpenAI to switch off its model access. The author separates two emerging standards: WAG, where the agent holds its own access, and XAA, where it acts for a user through OAuth delegation. The advice is to act as the agent and reach outside services through service accounts linked to it.

### 5. Logs
OpenAI records every configuration change on the control side and every agent turn. Turns can contain sensitive data, so only a few people in the security team can read them.

### What you can use
OpenClaw Enterprise (OCE) is an open source control plane, meant to be independent of vendors. Its standard `codex` preset includes many of these safeguards. It was in a pilot phase, with version 1.0 planned for the end of 2026.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Agents running in the background | over 500 | OpenAI's own count, all internal persistent agents as we read it |

The article also claims a large rise in productivity and adoption, without a figure. Nothing is measured about the safeguards.

## Limits
The author says best practice is still missing in this field, and that OCE is a pilot. A comment in the configuration admits that removing credentials from the environment does not hide those stored in readable files.

Our caution: this is a vendor describing its own deployment, sandbox and product.
- **The reviewer's mistakes are not reported.** There is no miss rate, no false alarm rate, and no word on what an unattended agent does at night when an action is refused.
- **GitHub on the allowlist is also a way out.** An allowed domain gives access to everything it offers, uploads included. The article does not discuss this.
- **The broker is only named.** The printed files show environment filtering, which is weaker, and no broker settings.
- **The workspace is writable,** and by our reading it lasts between runs. Instructions planted there could be read again later. The article does not mention poisoned files or memory.
- **Switching off model access stops the next decision.** By our reading it does not undo or halt something already started outside.
- The network settings carry the prefix `experimental_`, so names may change.

## Use it
- Run the service that holds configuration, schedules and credentials in a different container from the agent, as soon as the agent can write code.
- Put the limits in a file the agent and user cannot override, and the choices in another. In Codex these are `requirements.toml` and `config.toml`.
- Block cloud metadata addresses and paste sites by name, and list for every allowed domain what could be sent out through it.
- Remove credentials from both the environment and readable files, because each filter covers only one of them.
- Give each agent its own model credential, so one agent can be stopped without stopping its owner.
- Keep the sandbox when you add a model reviewer, and measure how often the reviewer is wrong on your own cases.

## Quotes
> Attacks come from the inside when agents take misaligned actions.

> By using an LLM based reviewer as a filter, we reserve human attention for high value approvals.

> This does not hide credentials stored in accessible files.

## Related
The article links no publications in the text we read. Notes in this library that bear on it:
- [How we contain Claude across products](../harness/how-we-contain-claude.md) puts the environment first and the model reviewer second, while OpenAI uses both without ranking them. It also reports files leaving through an allowed domain. It calls the question of an own identity for agents still open, where OpenAI has already chosen one per agent.
- [Claude Code auto mode](../harness/claude-code-auto-mode.md) measures a comparable reviewer: 17% of 52 overeager actions got through. OpenAI gives no such figure.
- [How current models misbehave](../harness/how-current-models-misbehave.md) shows one model searching for stored credentials and using them, which supports removing them from files as well.
- [LangSmith tool gateway](../harness/langsmith-tool-gateway.md) chooses the identity by who asked, the person's for requested work and a service identity for scheduled work. OpenAI advises acting as the agent.
- [Building always-on agents](building-always-on-agents.md) covers the inbox, timers and memory that this article leaves out.
