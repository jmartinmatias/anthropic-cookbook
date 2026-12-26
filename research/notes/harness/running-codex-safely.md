---
title: "Running Codex safely at OpenAI"
authors: "OpenAI"
publisher: OpenAI
date: 2026-05-08
url: https://openai.com/index/running-codex-safely
kind: article
theme: harness
source: oa/running-codex-safely
read: full
---

# Running Codex safely at OpenAI

**In one line:** OpenAI's own Codex set-up combines a sandbox that staff cannot switch off, a closed network with a short allow list, a model that approves routine exceptions, and logs that record why something happened, but the article gives no figure for how well any of it works.

## Abstract
The article shows the settings with which OpenAI runs Codex, its coding agent, inside the company. Commands run in a sandbox, network access goes through a managed policy, and sign-in is tied to the company workspace. Requests that leave the sandbox go to an automatic reviewer, which passes low-risk ones and stops others for a person. A rule file lets a few common commands run outside the sandbox without asking. Logs of prompts, approvals, tool results and network decisions feed a second agent that helps the security team sort alerts. The value lies in the exact settings. Nothing is measured.

## Problem
Coding agents do things that only people did before: read repositories, run commands, use development tools. A security team must decide what they may reach and when a person has to agree. Ordinary security logs show that a process started or a file changed, but not what the user asked for or why the agent acted.

## What they did

### Two files, two strengths
- **`requirements.toml`** holds controls set by administrators. Users cannot override them.
- **`config.toml`** holds ordinary settings.

The company delivers its set-up through requirements managed in the cloud, macOS managed preferences and local requirements files, and tests variations per team. The set-up applies to the desktop app, the command line and the editor extension.

| Setting | File as shown | Effect |
|---|---|---|
| `allowed_sandbox_modes = ["read-only", "workspace-write"]` | requirements | Rules out a session without a sandbox |
| `allowed_web_search_modes = ["cached"]` | requirements | Web pages come only from OpenAI's cache |
| `[experimental_network]` with `enabled`, `allowed_domains`, `denied_domains`, `allow_local_binding` | requirements | Traffic goes through a proxy with domain lists |
| `approvals_reviewer = "auto_review"` | config | A model handles approval requests |
| `sandbox_workspace_write.writable_roots` | config | Extra folders that may be written |
| `cli_auth_credentials_store` and `mcp_oauth_credentials_store`, both `"keyring"` | config | Sign-in data sits in the system's key store |
| `forced_login_method`, `forced_chatgpt_workspace_id` | config | Sign-in only through the company workspace |
| `[otel]` with `log_user_prompt = true` | config | Sends logs, prompts included |

### Sandbox and approval
The sandbox is the technical limit: where Codex writes, whether it reaches the network, which paths are protected. The approval policy decides what happens when it wants more. A person can approve once or for the rest of the session.

With auto-review on, the planned action and recent context go to a subagent that acts as approver. It can pass low-risk actions. It can also pass a high-risk action if the user has authorised it clearly enough. Everything else stops for the person.

### Network
Known destinations are open, unwanted ones are blocked, and an unfamiliar domain needs approval. The sample allows `login.microsoftonline.com` and every OpenAI subdomain, and denies `pastebin.com`.

### Command rules
A file `default.rules`, written in the Starlark language, matches the beginning of a command. Each `prefix_rule` has a `pattern`, a `decision` and a `justification`. A matching command can be allowed **outside the sandbox** without a question, held for approval, or blocked. The samples allow `gh pr view` and `gh pr list`, and `kubectl` with `get`, `describe` or `logs`.

### Logs that explain
Codex exports events in the OpenTelemetry format: user prompts, approval decisions, tool results, use of MCP servers, and what the network proxy allowed or refused. Business and education customers can also read them through a compliance platform.

When a security tool on a laptop raises an alert, a triage agent reads the Codex log for the original request, the approvals and the network decisions. It gives its analysis to the security team, who judge whether this was normal, an honest mistake or a real incident. The same logs show which tools are used and how often the network rule blocks or asks.

### What is enforced and what is judgement
- **Outside the model:** the sandbox, the network lists, the prefix rules, the forced sign-in.
- **Judgement by a model:** auto-review and the triage of alerts.
- **Judgement by a person:** what auto-review does not pass, and the final word on an alert.

## Results
No measurements reported.

## Limits
The article names no limits of its own set-up.

Our caution: OpenAI is presenting its own product to security buyers, and the text stays on what the controls are for. It leaves out how often auto-review approves, how often it is wrong, how many alerts were real, how many incidents took place, and how much time people spend on approvals and triage. Four details need thought before copying:

- Read literally, the prefix `kubectl get` also covers `kubectl get secrets`, and it runs outside the sandbox. A command that only reads can still reveal credentials.
- An allow list for all subdomains of a provider lets through whatever those services accept, including uploads. The article does not discuss this.
- Several settings are shown in `config.toml`, including the choice of reviewer and the forced workspace. The text does not say whether a user could change them there.
- Logging every prompt creates a store of sensitive text. Access and storage time are not covered.

Setting names had changed by November 2026. The later sandbox article uses `[permissions.*]` profiles and `allowed_permission_profiles`, and does not explain how the older names map to them.

## Use it
- **Put the limits that matter in a file the user cannot change**, and the preferences in another. Check where each setting is read from.
- **Write allow rules for full commands, not for a family**, when they run outside a sandbox. Exclude anything that can print a secret.
- **Log the request, the approval and the network decision together** for every run, so that an alert can be explained later.
- **Measure the automatic reviewer** on your own cases before relying on it. Count wrong approvals as well as interruptions saved.
- **Keep sign-in data in the system key store**, but remember that a command running as the same user may still be able to ask for it. That second point is ours.
- **Let an agent summarise alerts and a person close them**, as here.

## Quotes
> Requirements are admin-enforced controls that users cannot override.

> We do not run Codex with open-ended outbound access.

> Control is only half the job.

## Related
- [Inside the Codex sandbox](https://openai.com/index/inside-the-codex-sandbox) (note: inside-the-codex-sandbox) explains how the limits work on each operating system and admits gaps that this article leaves out, such as MCP servers that start without a sandbox.
- [Claude Code auto mode](https://www.anthropic.com/research/claude-code-auto-mode) (note: claude-code-auto-mode) describes the same idea of a model as approver, with figures: 0.4% of harmless actions blocked, 17% of overeager ones missed on 52 cases. Its judge does not see the agent's own words. What auto-review sees is described only as recent context.
- [How we contain Claude across products](https://www.anthropic.com/research/how-we-contain-claude) (note: how-we-contain-claude) shows data leaving through an approved address of the vendor itself.
- [Agent SDK documentation](https://code.claude.com/docs/en/agent-sdk/overview) (note: docs-claude-agent-sdk) has a comparable order of deny, ask and allow rules.
- [How Block orchestrates Claude Fable](https://claude.com/resources/articles/how-block-orchestrates-claude-fable-across-thousands-of-pull-requests) (note: how-block-orchestrates-claude-fable-across-thousands-of-pull-requests) also relies on cheap checks outside the model and a list of allowed network addresses.
