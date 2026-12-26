---
title: "Cloud Agents, and 14 more pages of the Grok Build manual"
authors: "xAI"
publisher: xAI
date: 2026-12-26
url: https://docs.grok.com/build/agents-window/cloud-agent
kind: docs
theme: persistent-agents
source: gk/docs-grok-cloud-agents
read: 15 pages in full as served on 2026-12-26, which is the date read because no page prints a "last updated" date (overview, setup, best practices, choosing where agents run, settings, capabilities, automations, security, secrets and network, HTTP secrets, webhooks, PR routing and approval, TypeScript SDK, background commands, evals); figures known only from their captions; the API endpoint, hooks, run modes, pricing, Builds, self-hosted, Projects and `/goal` pages they link to are not in the cached text
---

# Cloud Agents, and 14 more pages of the Grok Build manual

**In one line:** Grok Build runs a coding agent in its own cloud machine, where it runs every command unasked with the internet open by default, so its real limits are the network list, the type of secret and the review of its pull request.

## Abstract
Cloud Agents are coding agents that work in a separate virtual machine (VM) for each agent, on xAI's servers, and hand back a branch or pull request. Schedules and outside events can start them, and a waiting agent can be woken again. These pages explain setup, security and the TypeScript SDK, and contain no measurements. They are useful for their exact defaults, several of which are wide open. For the cloud they describe no approval step for commands, and the SDK cannot restrict the tools there. These pages mention a spend limit once and name no time limit for a run.

## Problem
An agent that works without a person nearby needs a machine, credentials and a reason to wake up. A prompt hidden in something it reads could turn all three against the owner, so teams must know what limits it.

## What they did

### Names and plans
Cloud Agents were once called Background Agents. Much of Grok Build still has Cursor names: the packages `@cursor/sdk` (TypeScript) and `cursor_sdk` (Python), the key `CURSOR_API_KEY` and the folder `.cursor/`. Free and Plus do not include Cloud Agents. Premium and higher, Teams, Enterprise and older paid plans do.

### Who runs what
| Option | Agent loop | Commands and files |
|---|---|---|
| Managed Cloud Agent | xAI's cloud | A separate VM for each agent |
| **My Machines** or **Pools** | xAI's cloud | Your computer, or your team's workers |
| SDK with `local` | Your own Node process | Your disk; the model is still hosted |

A managed machine is prepared by a **Build**, a saved disk state made by your `baseInstall` and `install` scripts. `start` runs each time an agent starts. If a new Build fails, agents keep starting from the last good one.

### What the agent may do without asking
In the cloud it runs all terminal commands, unlike the version on your desktop. It can use a browser and desktop, push a branch and open a pull request. It reaches only repositories that the person who started it could already reach. No approval step for risky commands is described, though one page mentions approval prompts that go to the person who sent the message. Policy goes into **hooks**, scripts in `.cursor/hooks.json` that run at points such as `preToolUse` or `beforeShellExecution`. They are skipped in early read-only turns.

On Teams and Enterprise, agents also try to repair failing GitHub Actions on their own pull requests. They stop after 10 attempts on one request, or when a person pushes a commit. `@cursor autofix off` in a comment ends it for that pull request.

### Network and secrets
Network access has three modes: **Allow all network access**, **Default + allowlist** and **Allowlist only**. Internet access is on by default. An environment's own setting wins over the user's, and the user's over the team's, unless an Enterprise admin turns on **Lock Network Access Policy**.

| Secret type | What the agent can get |
|---|---|
| Environment Variable | The value |
| Runtime Secret | An ordinary variable in the shell, replaced by `[REDACTED]` in tool results, transcript and commits |
| Build Secret | Nothing; it exists only while a Docker image is built |
| HTTP secret (early access) | A placeholder; a proxy outside the machine inserts the real value for one exact host |

Running agents keep the secrets they started with, so replacing a leaked one means starting new agents. MCP servers (a standard way to connect tools) keep their credentials outside the machine when they use HTTP, but not when they use stdio.

### Waking up: subscriptions
An agent can end its turn and be woken in the same conversation by an event: comments or test results on GitHub, Slack replies, Linear changes, or a timer (once or by cron). You describe the wait in words or use `/subscribe`. Several events close together may wake it only once, and it reads the source again before acting. Agents owned by a service account, including automations that run as one, cannot subscribe.

### Automations
An automation starts a cloud agent on a schedule or on an event from GitHub, GitLab, Bitbucket, Slack, Linear, Sentry, PagerDuty or a webhook. A late start is possible, an early one is not. Three tools are on by default: opening pull requests, computer use and **Memories**.

**Run as** decides whose access and money are used. **Me** uses your sign-ins and usage. **Service account** gives the automation its own identity and bills the team.

An automation can continue on the same agent later, and nothing marks the last run. The manual's advice is to keep asking for 10 minutes after a run ends.

### Memory
Memories are named notes (`MEMORIES.md` by default) kept outside the agent's files and shared by all runs of one automation. The agent can write and delete them. People can view, edit, delete or switch them off in the tool's settings. The manual warns that untrusted input may plant misleading or malicious notes that affect later runs. It describes no review of a new note.

### Teammates
Teammates with access to the repository can view an agent. **Team Followups** decides who may instruct it. If no admin chooses, Enterprise gets **On Service Account Agents** and every other team gets **On All Team Member Agents**. The manual warns that the second lets a colleague tell your agent to print your personal secrets.

### Checks on the result
The agent attaches screenshots, videos and logs. The main check is a person reading the pull request. **PR Routing & Approval** is a separate agent that names reviewers and can approve low-risk changes.

- `APPROVAL_POLICY.md` files set the rules, and the one nearest the changed file wins.
- A pull request that edits its own policy is judged by the old version.
- If other review agents have not finished in about 8 minutes, it does not approve.

For your own tests, the evals page runs one task with `Agent.prompt()` and leaves the scoring to you.

### How a run ends
A run ends as `finished`, `error` or `cancelled`. The cloud also reports `EXPIRED`, which is not explained. None of these says whether the task was solved. For long work the manual points to `/goal`, on a page we did not have.

### SDK defaults
A `local` agent runs every tool call without asking. `sandboxOptions.enabled` is `false`, and `autoReview` (a model that allows or blocks calls) is `false`. A blocked call is denied, since nobody is there to ask. With the sandbox on, writing is limited to the working folder and the network is closed, but reading is not limited.

`Agent.resume()` restores the conversation from the cloud or a local SQLite store. It does not restore `tools`, `disallowedTools`, `systemPrompt` or `mcpServers` given in code.

### What survives
| Event | Result |
|---|---|
| Your program stops | A cloud run continues; a local agent can be resumed from its store |
| Run goes idle | The machine is later deleted; a disk snapshot remains |
| 30 days unused | The snapshot is deleted |
| Any time | Conversations stay until deleted; Enterprise can choose **90 days** |

A background command started by a local agent outlives its run and even a cancelled run. `agent.close()` stops it, `SIGKILL` does not, and a resumed agent cannot reach it. The agent is not told when it ends.

### Money
Usage is billed at the model's rate. You are asked for a spend limit on first use, but how it acts on running work is not stated here. `agent.getUsage()` reports cost after a run. For a time limit you call `run.cancel()` yourself.

### Settings that do less than their name says
- **`autoReview: true`** has no effect in the cloud. If the reviewing model is unavailable, every call runs. If the team has disabled it, the first mode still allowed is used, which can be **Run Everything**. Custom tools you add are called without asking.
- **Allowlist only** still permits Grok Build's own services and code hosts.
- **Lock Network Access Policy** does not reach self-hosted machines.
- **HTTP secret** does not add its host to the allowed list.
- **Archive** only hides an agent. **Delete** leaves its disk snapshots until they expire.
- **PR Routing & Approval** reports a passing check even when it declines, until you turn on **Fail Check When Not Approved**.
- **`FINISHED`** ends one run, not necessarily the automation.
- **`destructiveHint`** and similar labels on tools are not enforced.

## Results
No experiments. The limits printed on the pages:

| Limit | Value | Applies to |
|---|---|---|
| Subscription | at most 180 days | one waiting agent |
| Automatic repairs of failed tests | 10 | one pull request |
| Unused snapshot | 30 days | each agent's disk copy |
| Webhook delivery | 3 attempts, 3 seconds each | `ERROR` and `FINISHED` only |
| Repositories | up to 20 | one cloud agent |
| Agents at once | set by plan, value not given here | an extra one is refused, not queued |

## Limits
The manual admits that running commands unasked creates a risk of leaked code, that the SDK's reviewing model is no security boundary, and that memories can be poisoned.

Contradictions between the pages:
- The network page says secrets are visible only to the agent's user. The settings page explains how teammates can extract them.
- The network page opens by saying your code is never used for training. Further down, prompts and environments are collected to improve the product if Privacy Mode is off.
- The capabilities page rejects the SSE transport for MCP. The SDK accepts `"sse"` in its settings.
- The security page says a person reviews every change before merging. Another page offers an agent that approves some.

Our caution: this is a vendor's manual, and we did not run the product. Redaction hides a secret from the transcript, but a command can still use or send it. What happens to work under way when a managed machine fails is not stated.

## Use it
- Set **Default + allowlist** or **Allowlist only** before the first unattended run, and add only the exact artifact host, never a wildcard.
- Set **Team Followups** to **On Service Account Agents** on every team below Enterprise.
- Switch **Memories** off for automations that read public issues, mail or chat.
- Pass `disallowedTools`, `systemPrompt` and `mcpServers` again at each `Agent.resume()`, in one shared function.
- Turn on `sandboxOptions` together with `autoReview` for local agents, because the second can fall away without a warning described here.
- Judge a change to a policy file by the old policy, in any system where an agent approves work.

## Quotes
> Inputs may lead to misleading or malicious memories that unintentionally impact future automation runs.

> The classifier is best-effort convenience, not a security boundary

> The agent auto-runs all terminal commands, letting it iterate on tests.

## Related
- [Run modes](https://docs.grok.com/build/agents-window/agent/security/run-modes), the default network list and Auto-review (not read for this note)
- [Self-Hosted Machines](https://docs.grok.com/build/agents-window/cloud-agent/self-hosted) (not read)
- [Grok Build Cookbook](https://github.com/cursor/cookbook), example programs for the SDK
- [Risks of agent internet access](https://platform.openai.com/docs/codex/agent-network#risks-of-agent-internet-access), OpenAI's page that the manual cites
- For comparison in this library: [docs-grok-bot](docs-grok-bot.md), [docs-agents-api](docs-agents-api.md) and [managed-agents](managed-agents.md)
