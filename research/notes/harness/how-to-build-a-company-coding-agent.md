---
title: "How to build a company coding agent"
authors: "Ishaan Lal"
publisher: LangChain
date: 2026-12-22
url: https://www.langchain.com/blog/how-to-build-a-company-coding-agent
kind: article
theme: harness
source: lc/how-to-build-a-company-coding-agent
read: full
---

# How to build a company coding agent

**In one line:** A shared coding agent is mostly configuration around a model, and the parts that matter most are whose credentials it uses, which tools wait for a person, and which limits run as code on every request.

## Abstract
This tutorial builds a coding agent that a whole team shares, using LangSmith Managed Agents, LangChain's hosted platform for persistent agents. Each capability lives in its own file: instructions, skills, sandbox, middleware, GitHub access, approvals, Slack, schedules and memory. The finished agent takes requests in Slack, edits code in an isolated sandbox, asks before opening a pull request and posts a morning summary of open pull requests. The text gives real settings and values but does not report how well the agent performs.

## Problem
Once one coding agent serves a whole team, four questions follow: who is it acting as, what may it do, which actions need sign-off, and how does anyone see what it did? LangChain calls its shared answer to these a company harness, the common infrastructure under its internal agents.

## What they did
The project is created with the `mda` command-line tool (`mda init coding-agent`). A `.env` file holds a model provider key and a LangSmith key, which `mda` uses to run and deploy.

### Project layout
Only `agent.py` is required. It names the model and the harness through `define_deep_agent`. The rest are `instructions.md` (the always-on system prompt), `skills/`, `sandbox/`, `middleware/`, `tools/mcp.py` (remote tool servers that speak MCP, the Model Context Protocol), `channels/`, `schedules/` and `memory.py`.

The harness is Deep Agents, which is open source and works with several model providers. The example uses `anthropic:claude-sonnet-5`.

### Instructions and skills
The instructions first make the agent classify a request as a bug report or a feature. A bug report without a symptom gets a question back and the run stops. The file should settle which requests to accept, how to approach each kind, and what finished means.

A skill is a folder with a `SKILL.md`. Only its name and description are loaded at the start, and the body is read when needed. The sample `add-a-feature` skill has six steps: restate the behaviour, check the scope and confirm if more than a few files or a new dependency are involved, read similar code, update docs, make the smallest change, and run the tests.

### Sandbox
`define_sandbox` takes `idle_ttl_seconds` (600 in the example), after which an idle sandbox and its contents are deleted, and `default_timeout` (500), the seconds allowed per command. An optional `setup.sh` installs tools once into a snapshot. Every conversation has its own sandbox. A proxy adds secrets only to outgoing requests that go to destinations on an allow list, so the agent never sees them.

### Middleware
Middleware is code that runs at fixed points, whatever the model decides. The example uses it in two ways.

- **Checkout.** A `before_agent` function clones the repository with depth 1 into `/workspace/app` if it is not there yet, so later messages keep earlier edits. It raises an error if the clone fails.
- **Policy.** Three prebuilt pieces are added in `agent.py`:
  - `PIIMiddleware` with the pattern `ghp_[A-Za-z0-9]{36}` and strategy `block`, which rejects a request containing a GitHub token. Other strategies redact, mask or hash.
  - `ModelCallLimitMiddleware(run_limit=50)`, a cap on model calls per request.
  - `ToolCallLimitMiddleware` with a limit of 5 on `github__push_files`.

Because middleware ships with the code, a policy change goes through code review.

### GitHub access and identity
The GitHub MCP server is limited with `include_tools` to four tools: create a branch, push files, create a pull request and list pull requests. The credential sits in a **connection**, stored in LangSmith outside the agent. Its scope sets the identity:

- **Agent scope:** everyone shares one credential, like a service account. There is one identity to audit and revoke.
- **User scope:** each person authorises their own GitHub account, so the agent can reach only what that person can.

LangChain's own coding agent mixes them. It acts as the person who wrote to it, and as its own GitHub app when it reviews pull requests in the background.

### Approval
`interrupt_on` lists tools that pause the run. Here it names `github__create_pull_request`, with approve and reject as the allowed decisions. Other tools can be added the same way.

### Slack, schedules and memory
- A `channels.slack` definition is enough to connect Slack. Each run acts as the sender, which is what makes user-scoped connections and memory work.
- `define_schedule` takes a cron expression, a time zone, a prompt and `deliver_to`, the place where the result goes. The example runs daily at 8:00 in Los Angeles time.
- `define_memory` turns on two layers. Agent memory holds shared facts about the repository, and user memory holds one person's preferences.

### Testing and tracing
`mda dev` runs the agent locally in LangSmith Studio and `mda deploy` publishes it. Every run is traced without extra code, including what started it, each model and tool call, errors and delays.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Developers using AI assistants and agents daily | 73% | Stack Overflow survey cited by the author; date and sample not given |
| Managed Agents runs started by a schedule | 50% | LangChain's own statement; period and sample not given |

No measurement of the coding agent itself is reported.

## Limits
The author states none.

Our caution: this is a product tutorial with no success rate, cost or review burden. Four details deserve a second look before copying it:

- The approval covers opening the pull request, but pushing files to a branch runs without one. It is only capped at five calls.
- The last version of `agent.py` in the text lists only the checkout middleware, so copying it silently drops the token check and both caps shown earlier.
- A 600-second idle limit deletes the sandbox and its contents. A person who takes longer to answer may find unpushed edits gone, which conflicts with the promise that later messages keep them.
- The clone address shown carries no credentials, and the text does not explain access to a private repository.

LangChain's report on model misbehaviour also bears on this design. Where a second person's credential was reachable from the shell, some models used it to approve their own work, so merge approval has to stay beyond the agent's reach.

## Use it
- **List the allowed tools by name** when connecting any tool server, and leave out merge, delete and admin actions.
- **Gate the first action that leaves the sandbox**, not only the last. If pushing a branch can start a build or a deployment, add it to `interrupt_on`.
- **Set the idle limit longer than your slowest approval**, or save the diff outside the sandbox before the run pauses.
- **Use user scope for requested work and agent scope for background work**, so that names on pull requests stay true and scheduled jobs do not depend on one person's account.
- **Cap model calls and risky tool calls per run in code** from the first version. The values 50 and 5 are starting points, not tested optima.
- **Make the agent stop on incomplete requests**, for example a bug report with no symptom, instead of guessing.

## Quotes
> Middleware is code you write, just like a tool, but instead of the agent deciding when to run the code, you decide.

> PRs open under the requester's name, and the agent can only reach what that person can already access.

## Related
- Deep Agents, the open-source harness the project runs on, and the GitHub MCP server at https://api.githubcopilot.com/mcp/
- A LangChain post about one of its own company agents, mentioned without a title. The link is not in the text we read.
- "Everything you need to take an agent to production", by the same author, listed as related: https://www.langchain.com/blog/everything-you-need-to-take-an-agent-to-production
