---
title: "Running LangGraph, Claude Agent SDK, and custom hooks with Agents CLI"
authors: "Pier Paolo Ippolito, Elia Secchi"
publisher: Google
date: 2026-12-16
url: https://cloud.google.com/blog/topics/developers-practitioners/run-langgraph-claude-agent-sdk-agents-with-agents-cli
kind: article
theme: harness
source: gg/run-langgraph-claude-agent-sdk-agents-with-agents-cli
read: full (two figures and the companion video are not in the text; the browser title of the page is slightly different)
---

# Running LangGraph, Claude Agent SDK, and custom hooks with Agents CLI

**In one line:** One command-line tool can test and deploy agents built with different frameworks, and a small file lets you add your own check before deployment, but anyone who sets one environment variable skips that check.

## Abstract
Agents CLI is Google's command-line tool for creating, testing and deploying agents on its cloud. Since version 1.15.0 it accepts extensions, so agents written with LangGraph or the Claude Agent SDK can use the same commands as agents written with Google's own Agent Development Kit (ADK). The article walks through both templates, shows how to fix versions, and adds a rule that stops a deployment. Everything is marked experimental. Generating test data and automatic optimisation still work only with ADK. The article is a guide with sample output, not a test, and it reports no comparison between the frameworks.

## Problem
Teams in one company use different frameworks. The platform team then maintains several pipelines, wraps the tool in scripts that coding agents forget to call, or keeps its own copy of the tool and merges every new release.

## What they did

### Why one tool can serve several frameworks
An agent that speaks A2A (Agent2Agent, a protocol over HTTP) looks the same from outside, whatever is inside. Infrastructure files, grading, deployment checks and identities can therefore be shared. Only six commands assume ADK, and an extension replaces them:

| Command | LangChain template | Claude template |
|---|---|---|
| `run` | Runs the graph locally | Runs locally or calls a URL |
| `playground` | `langgraph dev` on port 8080 | Refused: no local interface |
| `eval generate` | Writes traces | Writes traces |
| `publish gemini` | Over A2A, not on Agent Runtime | same |
| `eval dataset` | Refused: needs ADK | Refused: needs ADK |
| `eval optimize` | Refused: needs ADK | Refused: needs ADK |

An extension is a folder with a file named `agents-cli-extension.yaml`.

### The two templates
- **LangChain** (`core/langchain`) covers LangChain, LangGraph and Deep Agents, on Cloud Run or Kubernetes. With `--session-type cloud_sql` conversations are kept in PostgreSQL and survive a restart. Without database credentials it falls back to memory only, which is meant for local work.
- **Claude Agent SDK** (`core/claude`) runs on Agent Runtime or Cloud Run. Each conversation gets its own folder. `--memory-bank` adds long-term memory for each user: the agent recalls at the start of a turn, stores new facts at the end, and gets a `search_memory` tool. `scaffold enhance` converts an existing project and moves replaced files to `.agents-cli-original/`.

### Testing in the build
`eval generate` writes traces, and `eval grade` scores them. Add `--fail-under custom_response_quality=4.0` to make the build fail below that score. Without a threshold the tool prints `RESULT: NOT GATED` and does not claim a pass.

### Fixing versions
Extensions come from GitHub or from the PyPI package `google-agents-cli-extensions`. The exact version and a SHA-256 fingerprint are written to `agents-cli-extensions.yaml`. `agents-cli install` restores exactly that version and never moves it. Installing runs no code from the package, but its commands later run on your machine. The tool therefore asks for approval, except for Google's own package taken directly from PyPI and its GitHub releases at a fixed version.

### A rule before deployment
A manifest replaces `deploy` with a script that first looks for `uv.lock`, the list of fixed dependencies, and then calls the real command. Two details are useful:
- `on_incompatible: error` stops with a message when the tool's version does not fit, so the rule is never dropped silently.
- `info`, `login`, `setup`, `update`, `install` and `extension` cannot be replaced, so a bad extension can always be inspected and removed.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Length of the bundled skills for coding agents | 54% shorter | Google's own count; effect on the agents' work not given |
| Sample grading | 5.00 against a required 4.00 | One sample file; number of cases not given |

No other measurements reported.

## Limits
The authors say that extensions and the format of the manifest are experimental and may change, and they advise fixing a release.

Our caution: Google describes its own tool, and the target is Google Cloud.
- **The deployment rule can be avoided.** The article itself explains that `AGENTS_CLI_DISABLE_OVERRIDES=1` before a command runs the built-in version. A hurried person or a coding agent can use it. The rule is a reminder, not a barrier.
- **The sample check is thin.** It tests that `uv.lock` exists, not that it is committed or current.
- **Support is uneven.** Whoever wants automatic optimisation or simulated users has to use ADK.
- **Memory is written after each turn** without any mention of review.
- Costs, delays and experience from production are missing.

## Use it
- **Keep one set of commands for all frameworks** if several teams share a platform, so that people and coding agents need to learn only one.
- **Put the binding check in the build system or in the deployment account's permissions**, and use the command override as an early warning.
- **Set a threshold for every evaluation in the build.** Treat a result without one as not tested.
- **Fix extensions to a version and fingerprint**, and approve each change of version.
- **Protect the commands that inspect and repair** when you design your own extension system.
- **Test a restart** before relying on saved sessions, because the LangChain template also runs without a database and then keeps nothing.

## Quotes
> Because extension commands run local code when invoked, Agents CLI prompts for approval unless the source is verified.

> never advances a pin automatically

## Related
- [Claude Agent SDK documentation](docs-claude-agent-sdk.md) covers the SDK behind the second template.
- [Deep Agents, LangChain and LangGraph compared](deep-agents-vs-langchain-vs-langgraph.md) helps to choose inside the first template.
- [Tuning evaluation metrics to your agent's domain](tuning-evaluation-metrics-to-your-agents-domain.md) shows how to build the score that the threshold needs.
- [How current models misbehave](how-current-models-misbehave.md) explains why a rule the agent can switch off is not enough.
