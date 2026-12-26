---
title: "The evolution of agentic surfaces: building with Claude Managed Agents"
authors: "Gagan Bhat, Isabella He"
publisher: Anthropic
date: 2026-06-10
url: https://claude.com/resources/articles/building-with-claude-managed-agents
kind: article
theme: persistent-agents
source: an/building-with-claude-managed-agents
read: full
---

# The evolution of agentic surfaces: building with Claude Managed Agents

**In one line:** What separates a prototype agent from one in production is mostly infrastructure (hosting, session state, isolation, credentials, observability), and Anthropic offers to run that part.

## Abstract
Two members of Anthropic's Applied AI team describe the path from a plain model API to a hosted agent service. They list six production problems that remain even when a team has a good agent loop, and argue that several come from running the loop in the same container as the files and code it works on. Claude Managed Agents separates the two and keeps a server-side log of every event. The article explains its three building blocks, four reasons to use it and some customer examples. It is a sales-oriented page, but the list of problems is a useful checklist for any design. The only measured result is a latency figure already published in April 2026.

## Problem
Teams could get an agent to work on a laptop and then lose months on the parts around it. The authors name six questions a production agent must answer:

1. **Hosting and scaling:** where it runs, how long a process may live, what adds capacity.
2. **Session management:** where history and progress live, and whether a run survives an interruption.
3. **Filesystem:** where it gets a workspace and what happens to the files between runs.
4. **Execution isolation:** how much damage wrong code can do, and which boundary you would trust.
5. **Credentials:** how it gets access without exposing secrets to the code it writes.
6. **Observability:** whether you can reconstruct an hour of unattended work step by step.

## What they did

### Three stages of tooling
- **Messages API (2023 onward):** one request, one model turn. You write the loop, the tools and everything around them.
- **Claude Agent SDK:** the loop, tool execution, subagents and context management from Claude Code, as a library. Session state can be stored locally or outside, and traces can be exported with OpenTelemetry, a standard for monitoring data. You still host it.
- **Claude Managed Agents:** Anthropic hosts the loop as well and updates it as models change.

### The resource model
- An **agent** is a configuration: model, prompt, tools and guardrails.
- An **environment** is where it runs: container, network rules and preinstalled packages, in Anthropic's cloud or on your own infrastructure.
- A **session** is one run that pairs the two, with its own isolated sandbox instance. Event history, sandbox state and outputs are kept on the server, so a run can pause, resume and be inspected later.

You define an agent and an environment once and start many sessions from them.

### Four arguments for the service
1. **Credentials stay outside the sandbox.** Tokens for MCP servers (external tool connections), command-line tools and GitHub repositories live in a vault. A proxy fetches and decrypts them on demand. Stored credentials are encrypted, retrieval requires a signed request token, and the service tracks which end user the agent acted for.
2. **Less waiting.** Claude starts reasoning while the environment starts in parallel, and sessions that never use a tool skip the container.
3. **Sessions that last.** Every model call, tool call and result goes into a log outside the agent process. When a session goes idle its container is checkpointed, so files as well as history survive a pause. The log also feeds a visual timeline in the console, and dreaming (the pass that reviews sessions and curates memory).
4. **A choice of where code runs.** Self-hosted sandboxes keep code, files and network traffic inside your own network. MCP tunnels let Claude reach MCP servers inside a private network. The first controls where code executes and the second how Anthropic reaches your tools.

Other features mentioned are outcomes (grading against a rubric), multiagent orchestration, permission policies and webhooks. The `/claude-api managed-agents-onboard` command in Claude Code starts a guided setup.

### Why not maintain your own loop
The authors repeat the example of context anxiety. Sonnet 4.5 hurried to finish near its context limit, context resets were added, and on Opus 4.5 they were pure overhead. Their conclusion is that a harness has to be retuned for each model and that this work does not make most products different from others. Teams should spend their effort on context and domain knowledge.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Time to first token, median (p50) | roughly 60% lower | Anthropic's own testing |
| Time to first token, slowest cases (p95) | over 90% lower | Anthropic's own testing |

Customer statements: Notion described a prototype that turned about twelve hours of work into twenty minutes. Rakuten launched specialist agents in several departments, each within about a week. At Sentry one engineer built a patch-writing agent in weeks instead of months. None of these comes with a method.

## Limits
The page lists no limits. It does say that building your own loop makes sense when an agent needs full customisation.

Our caution: this is promotional writing by the vendor of the service. The latency figures match those in the April 2026 engineering article, so they are not independent confirmation. The page gives no prices, no failure rates and no account of what leaving the service would take, since agent settings, session logs and memory all live on Anthropic's side. A harness that updates itself with the model can also change behaviour without your doing anything. The April 2026 postmortem on Claude Code shows that such changes can lower quality, so keep your own evals.

Compared with the April article, this page adds two details: idle containers are checkpointed, and sandboxes can be hosted by the customer.

## Use it
- Go through the six production questions before launch and write one sentence of answer for each. A blank answer is a gap.
- Separate configuration (agent), place (environment) and run (session) in your own design, so many runs can share one tested setup.
- Checkpoint the workspace as well as the event log when runs may pause for hours, because a log alone does not bring back files.
- Record on whose behalf each action was taken if one agent serves several users.
- Run your own evals after every model or platform update, even when a vendor maintains the loop.
- Build your own loop only if you can name the behaviour that a hosted one cannot give you.

## Quotes
> infrastructure is what separates a prototype from a production agent

> For most organizations, maintaining a harness is overhead that doesn't differentiate their product.

> when the container dies, the run dies with it

## Related
- Scaling Managed Agents, the engineering article behind this page: https://www.anthropic.com/engineering/managed-agents (note: managed-agents)
- Harness design for long-running apps, source of the context anxiety example: https://www.anthropic.com/engineering/harness-design-long-running-apps (note: harness-design-long-running-apps)
- Vaults: https://platform.claude.com/docs/en/managed-agents/vaults
- Self-hosted sandboxes: https://platform.claude.com/docs/en/managed-agents/self-hosted-sandboxes
- MCP tunnels: https://platform.claude.com/docs/en/agents-and-tools/mcp-tunnels/overview
- Multi-agent coordination patterns: https://claude.com/resources/articles/multi-agent-coordination-patterns
- April 2026 postmortem, cited in our caution (not linked from this page): https://www.anthropic.com/research/april-23-postmortem (note: april-23-postmortem)
