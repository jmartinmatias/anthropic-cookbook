---
title: "Agents overview, and 7 more pages on Gemini Managed Agents"
authors: "Google"
publisher: Google
date: 2026-12-26
url: https://aistudio.google.com/docs/agents
kind: docs
theme: persistent-agents
source: gg/docs-gemini-managed-agents
read: 8 pages as served on 2026-12-26, which is the date read because no page prints a last-updated date (overview, quickstart, Antigravity agent, custom agents, environments, credentials, hooks, AI Studio); all prose, tables, JSON, Python and cURL samples in full; the JavaScript, Java, Go and C# versions of the same samples skipped except for their comments; linked pages (pricing, Interactions API, background execution, Deep Research, the CLI and its self-hosting guide) are not part of this source
---

# Agents overview, and 7 more pages on Gemini Managed Agents

**In one line:** Google runs the Antigravity agent loop and a Linux sandbox for you, but by default the network is open, no token cap is set, nobody approves actions, and a broken safety hook lets the action run.

## Abstract
Gemini Managed Agents is Google's hosted agent service. One API call starts a sandbox, runs a loop of reasoning and tools, and returns the result. The pages contain cost estimates but no benchmark. State lives in two places that you must carry forward yourself: the conversation and the files. The service is in public preview, sandbox compute is free for now, and schemas may change. Several settings do less than their names suggest, and where data is stored is not stated.

## Problem
An agent that works alone for long needs a loop, a machine, saved state, timers and safe access to secrets. Teams that rent these must know which protections are on and which stay their own job.

## What they did

### The main objects
| Object | What it is |
|---|---|
| Agent | `antigravity-preview-09-2026`, or your own saved agent built on it |
| Interaction | One request and the whole loop it triggers |
| Environment | The Linux sandbox with its files and packages |
| Trigger | A cron schedule that starts interactions |
| Credential | A stored secret, referenced by its ID |

The default model is `gemini-4-hydrogen`. Another can be set in `agent_config.model`. A saved agent's model is fixed when the agent is created and cannot be changed per run. Saved agents have no versions and no rollback, and subagents are not supported.

### Who runs what
Google runs the loop. Code runs in Google's Ubuntu sandbox or in a self-hosted one that connects outward through the `gemini-api` command-line tool. A self-hosted environment rejects `sources`, `network`, `env` and file snapshots with a 400 error, so network rules there are your job. Its local test mode runs shell commands directly on your computer unless you pass `--disable-bash`.

Custom functions always run in your application. The interaction stops with status `requires_action`, and you send the result in a new call with `previous_interaction_id` and exactly the same `tools` list.

### What survives between calls
Two things are kept separately, and you pass each one on yourself:
- **Conversation:** pass `previous_interaction_id`. Leave it out and the agent forgets the talk but keeps the files.
- **Files and packages:** pass the environment ID. Pass `"remote"` instead and you get an empty new sandbox.

After 15 minutes without activity the sandbox is saved and stopped, and the next request restores it. After 7 days without activity it is deleted for good, and its ID returns a 404 error. The pages promise files and packages, not running programs. A saved agent copies its base environment at every call, so each run starts clean unless you pass an existing ID.

Interactions are stored by default (`store=True`). How long is not stated here.

### Compaction and memory
Old context is compacted automatically at about 135,000 tokens. No setting for this is described, nor what gets dropped. No memory feature across conversations is described either. Knowledge carries over only as files in a reused environment, or as `AGENTS.md` and skills under `.agents/`.

### Background runs and how a run ends
`background=True` returns an ID at once. You then poll or stream, and can cancel. It requires `store=True`. These status values are printed:

| Status | Meaning |
|---|---|
| `in_progress` | Still running |
| `completed` | The loop ended. Nothing checked the result |
| `failed` | Ended with an error. No way to resume is described |
| `incomplete` | The token cap was reached. Continue with a new call and both IDs |
| `requires_action` | Waiting for the result of your function |

The status after a cancellation is not stated.

### Schedules
A trigger needs `schedule` (cron), `time_zone` and an `interaction`. All runs share one environment, so files from one run are visible to the next. Whether the conversation carries over too is not stated.

- `execution_timeout_seconds` defaults to 600, so a run gets ten minutes unless you change it.
- `max_consecutive_failures` defaults to 5. The trigger then pauses itself. No alert is described.
- A paused trigger can still be started by hand.
- Not stated: what happens when runs overlap, when a run stops at `requires_action` or `incomplete`, or when the gap between runs is longer than the 7 days an unused environment lives.

### Approvals and review
There is no approval step and no reviewing model, only advice to verify outputs. You can stop an action in two places: a hook and a custom function.

### Hooks
A hook is your own script or web address, called around a tool call. It is configured in `.agents/hooks.json`. `pre_tool_execution` can return `allow` or `deny`, and after a denial the model sees your reason. `post_tool_execution` cannot block or undo anything. The timeout defaults to 30 seconds per hook, and the agent waits meanwhile.

**If a hook crashes, times out, gets an HTTP error or prints something unrecognised, the action runs.** The failure is logged, but the pages do not say where.

Hooks cover `code_execution` and five file tools (`view_file`, `write_to_file`, `replace_file_content`, `list_dir`, `delete_file`). They never fire for custom functions or MCP tools (MCP is a standard way to connect outside tools). The agent can also edit the hook files, because they sit in its own sandbox. Google suggests mounting them from a read-only repository.

### Credentials and network
Outbound traffic is unrestricted by default. `network` takes either `"disabled"` or an `allowlist` of domains. A listed domain can carry a `credential`, and an egress proxy adds the secret to matching requests on their way out.

- The agent cannot read such a secret, but it can use it for everything the secret allows on that domain.
- An `environment_variable` credential shows the agent only a placeholder. The proxy inserts the real value for hosts in `trusted_domains` and rejects requests carrying it elsewhere.
- Literal `env` values are plain text to the agent.
- An `oauth2` credential renews itself. Changing any stored credential takes effect at the proxy's next lookup, without touching agents or triggers.
- For an MCP server, leaving out `allowed_tools` permits every tool.

### Money
You pay normal Gemini token prices plus tool fees. The only cap described is `max_total_tokens` in `agent_config`. No default is given, and the AI Studio page warns that usage is otherwise unbounded. No cap in money, per day or per trigger is described, and no limit on the number of steps.

### Settings that do less than their name says
- **A "security gate" hook** approves whenever it fails. By our reading, an HTTP hook whose address is missing from the allowlist therefore blocks nothing.
- **A hook on `view_file`**, as in Google's privacy example, does not match a shell command that prints the same file. The pattern `.*_file` misses `replace_file_content` and `list_dir`.
- **`tools: []`** leaves every default tool on. A shorter list does not remove the file tools either, because these come with `environment`.
- **`max_total_tokens`** ignores cached tokens, is checked only between model steps, and starts again with each continuation. Google says half or more of the input is usually cached, so by our estimate real traffic can be two or three times the cap.
- **An allowlist containing `{"domain": "*"}`** still permits everything. About half of Google's allowlist samples include that line.
- **`network: "disabled"`** is said to block all outbound access. Whether Google Search, URL fetching and MCP calls stop too is not stated.
- **`trusted_domains`** is called the control that limits a secret, yet the field is optional. The effect of leaving it out is not stated.

## Results
No experiments. Estimates and limits printed on the pages:

| What | Value | Conditions given |
|---|---|---|
| Tokens per interaction | 100k to 3M typical, 3 to 5 million for complex work | "based on runs"; model, tasks and number of runs not given |
| Cost, research | $0.30 to $1.00 | 100k to 500k input tokens, 10k to 40k output |
| Cost, documents | $0.30 to $1.30 | 100k to 500k input, 15k to 50k output |
| Cost, system design | $0.25 to $0.80 | 100k to 400k input, 10k to 30k output |
| Cost, data analysis | $0.70 to $3.25 | 300k to 3M input, 30k to 150k output |
| Highest cost named | about $5 | one complex interaction |
| Input served from cache | 50 to 70% | "typically" |
| New sandbox | up to about 5 seconds | longer with large repositories |
| Mounted sources | Git 500 MB, Cloud Storage 2 GB, inline 1 MB per file and 2 MB in total | API |
| Saved agents | 1,000 | per what is not stated |

## Limits
Google says that features may change, that hooks are guidance rather than tamper-proof control, and that the agent reads only text and images. Structured output, `temperature` and `thinking_level` are not supported.

Contradictions between the pages:
- The network is open by default in the API but restricted by default in AI Studio. An agent that behaved in the Playground gets more freedom in production.
- The budget section sets `max_total_tokens` in `agent_config` on each request. The reference table says `agent_config` cannot be overridden for saved agents. Whether a saved agent can be capped per run is unclear.
- The dashboard is said to create webhook triggers. The trigger API described here requires a cron `schedule`.
- The environments page says an inline `transform` secret never appears in your payloads, while its samples place the token there.
- Reusing an environment ID continues the same sandbox in the API, but the AI Studio page describes it as making a copy.

**Our caution:** this is a vendor describing its own preview, and we did not run it. Not stated on these pages: storage region, retention of conversations, use of data for training, zero data retention, sandbox CPU and memory, and the number of parallel runs. Google's Interactions API page, read separately (note: [docs-gemini-long-runs](../harness/docs-gemini-long-runs.md)), gives 55 days of storage for paid projects and 1 day for free ones.

## Use it
- Set `network` to an allowlist without `*`, and `max_total_tokens`, on every unattended run. Handle `incomplete` as its own case.
- Put actions that cannot be undone behind a custom `function`, and ask a person in your application before returning the result. Do not give the sandbox a credential that can do the same thing.
- Treat hooks as helpful checks. When a rule must hold, enforce it with the allowlist, a narrow credential or read-only access at the service itself.
- Raise `execution_timeout_seconds` for scheduled work longer than ten minutes, and watch `status` and `consecutive_failure_count` from outside.
- Save both IDs in your own database after each call, and copy important files out, because an unused environment is gone after 7 days.
- Add your own check of the result, since `completed` only says the loop ended.

## Quotes
> Tool execution continues normally so a broken script or unreachable telemetry server never deadlocks your application.

> Passing an empty list (`tools: []`) leaves all default tools enabled; only a non-empty list restricts the default set.

> This means a single prompt can result in unbounded token consumption.

## Related
- [Introducing Managed Agents in the Gemini API](https://blog.google/innovation-and-ai/technology/developers-tools/managed-agents-gemini-api/), the launch article (note: [managed-agents-gemini-api](managed-agents-gemini-api.md))
- [Expanding Managed Agents in Gemini API](https://blog.google/innovation-and-ai/technology/developers-tools/expanding-managed-agents-gemini-api/), the update (note: [expanding-managed-agents-gemini-api](expanding-managed-agents-gemini-api.md))
- [Antigravity SDK](https://antigravity.google/product/antigravity-sdk), the same loop for running in your own program
- For comparison in this library: [docs-agents-api](docs-agents-api.md) (OpenAI) and [managed-agents](managed-agents.md) (Anthropic)
