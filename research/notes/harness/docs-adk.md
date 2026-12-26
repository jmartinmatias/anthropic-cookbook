---
title: "Agent Development Kit (ADK) 2.x: 25 manual pages"
authors: "Google"
publisher: Google
date: 2026-12-26
url: https://adk.dev/
kind: docs
theme: harness
source: gg/docs-adk
read: 25 pages as served on 2026-12-26 (overview, agents, apps, runtime, event loop, RunConfig, cancel, callbacks, plugins, function tools, confirmation, tool performance and limitations, skills, graphs, dynamic workflows, retry, collaboration, model fallback, safety, evaluation criteria, optimize); the pages print no date, so the date above is the date read; prose and Python samples in full, TypeScript, Go, Java and Kotlin samples skimmed for differences; sessions, memory, compaction, resume, deployment, live agents, integrations and the API reference were not read
---

# Agent Development Kit (ADK) 2.x: 25 manual pages

**In one line:** ADK gives your code many places to stop an agent but fills none of them: tools run without asking, a run may make 500 model calls, and we found no limit on money, tokens or time.

## Abstract
ADK is Google's library for building agents in Python, TypeScript, Go, Java and Kotlin. It runs the agent loop inside your own program. These pages explain its parts, defaults and differences between the languages. Your code can refuse model calls and tool calls, for one agent or the whole application, and a graph can fix the order of steps. Approval by a person is opt-in and is not supported with the two session services that survive a restart. The pages contain no measurements, and we did not run the code.

## Problem
A team that puts an agent in its own product must know what is protected from the start. The answers are spread over many pages and differ by language.

## What they did
### The parts
Everything here is about Python unless another language is named. An `LlmAgent` has a model, instructions and tools. An `App` holds the main agent and shared settings. A `Runner` drives the loop. Each step is an event: the agent hands it over and waits until the `Runner` has stored it. A state change whose event was not yet stored is lost if the run fails.

### Defaults
| Setting | Default | What follows |
|---|---|---|
| `max_llm_calls` | 500 per run | 0 or a negative number removes the limit; `sys.maxsize` raises an error. The pages don't say what happens at the limit; in the code of package 2.17.1 the run stops with `LlmCallsLimitExceededError` |
| Money, tokens, total time | No setting found | `max_output_tokens` only caps one reply |
| `require_confirmation` | Must be switched on | Without it, a tool runs when the model asks |
| `streaming_mode` | `StreamingMode.NONE` | One complete answer; `SSE` sends partial events. `support_cfc=True`, which lets the model combine calls, is experimental |
| Parallel tool calls | On since Python 1.10.0 | Only `async` tools gain; one ordinary function holds up the others. No cap is stated |
| Retry and timeout of a graph node | None until set | See [Graphs](#graphs-retries-and-timeouts) |
| Gemini's adjustable content filters | Off | Google Cloud's fixed filters, for example against private data, stay on |

### Callbacks and plugins
A callback is a function on one agent. A plugin is a class listed in `App(plugins=[...])`, and it covers every agent, model call and tool of that runner.

- **Moments:** both have `before_` and `after_` hooks for agent, model and tool, plus `on_model_error_callback` and `on_tool_error_callback`. Plugins add hooks for the user message, the run, each event, and failed agents or runs.
- **Blocking:** a `before_` hook blocks by returning a value, which then counts as the result: `Content` for an agent or run, `LlmResponse` for a model call, a `dict` for a tool. `after_model_callback` and `after_tool_callback` can replace a result.
- **Order:** plugins go first, in list order. The first that returns something other than `None` ends the round, and the agent's own callback is skipped.
- **A crash in a plugin** reaches your program as a `RuntimeError`. In [our own test](../../experiments/crashing-check/README.md) the tool did not run.
- **A crash in an agent callback:** the pages don't state the result. In our test the run stopped before the tool. The pages advise catching errors inside the callback, but a guard that then returns `None` lets the action through, which we also saw.

### Tools
- **Errors:** if a tool raises, `on_tool_error_callback` can return a `dict` that the model sees as the result. Otherwise the exception continues, which by our reading ends the run. A missing required argument goes back to the model as an error. We found no timeout for a tool outside a graph.
- **Slow work:** `LongRunningFunctionTool` only starts a job elsewhere. The run pauses until your program sends the outcome with the same call ID.
- **Built-in tools:** code execution, Google Search and Agent Search generally cannot share an agent with other tools. For the two search tools, `bypass_multi_tools_limit=True` lifts that.
- **Skills:** `SkillToolset` loads folders with a `SKILL.md` step by step (experimental in TypeScript and Kotlin). Isolation of a skill's `scripts/` is not described.

### Asking a person first
`FunctionTool(f, require_confirmation=True)` pauses before the tool runs. Instead of `True` you can pass a function that decides from the arguments. A tool can also ask for data itself, with `tool_context.request_confirmation(hint=..., payload=...)`. The answer carries `confirmed`, true or false.

- `DatabaseSessionService` and `VertexAiSessionService` are not supported. These are the two that [survive a restart](../persistent-agents/docs-adk-persistence.md), so by our reading a waiting approval does not.
- The feature is experimental in TypeScript, Go and Kotlin. TypeScript has no switch, so you write the pause inside the tool.
- With your own request, your tool must check `confirmed`. The Python time-off sample never does; the TypeScript one does.
- In the reimbursement sample, the $100 approval limit exists only in the instructions; no code enforces it.
- What happens to an unanswered request, and how the sender is verified, is not stated.

### Subagents
| `mode` | Behaviour |
|---|---|
| `chat` (default) | Takes over the conversation, later messages included, until it transfers back |
| `task` | May ask the user questions, returns through `finish_task`, cannot have subagents |
| `single_turn` | No contact with the user, returns by itself, the only mode that can run in parallel |

The model decides when to delegate. `task` and `single_turn` agents see only their own branch of the history. `disallow_transfer_to_parent` and `disallow_transfer_to_peers` restrict transfers (defaults not stated). We found no limit on depth or number. `AgentTool` calls an agent while the caller keeps control; for Python the pages prefer `single_turn`.

### Graphs, retries and timeouts
A `Workflow` connects functions, agents and tools, so that code decides the order. Dynamic workflows do the same with ordinary loops and `ctx.run_node()`. After a pause, finished steps are skipped if the parent has `rerun_on_resume=True`. These features are experimental in TypeScript and Java.

- **`RetryConfig` defaults:** 5 attempts including the first, a wait of 1 second that doubles up to 60, jitter (random change of the wait) of 1.0, and all errors. When the last attempt fails, the workflow fails.
- **`timeout`** counts per attempt and raises `NodeTimeoutError`. If you list `exceptions`, add it there too.
- A retry runs the whole node again, so a payment can happen twice. A pause or restart resets the attempt count.
- **Parallel items:** TypeScript's built-in worker runs 8 at once. In Go, 0 means no limit, and in Java leaving the number out does.
- **Waiting steps in TypeScript:** `ctx.runNode()` returns normally without output. Check `interruptIds`, or the workflow continues without the person's answer.

**Model fallback** (experimental, Python and Go 2.9.0): `FallbackModel` tries each model once, on status 429, 500, 502, 503 or 504. Google does not recommend it for production.

### How a run ends
A run is over when the agent has no more events. The pages give no list of end states; we gathered these:
- **Finished:** the answer is an event for which `is_final_response()` is true. The persistence pages say a long-running tool that has only started also counts.
- **Waiting:** for a long-running tool, a confirmation or a `RequestInput`.
- **Stopped by your code:** `before_run_callback` returns content, or `end_invocation` is set.
- **Failed:** an exception. The samples also check `event.error_code`.
- **Cancelled:** documented for TypeScript only, with `abortSignal`. The stream ends without an error.

### Safety that is only advice
The safety page recommends limited identities, checks inside tools, a cheap model as a judge, sandboxed code without network, a closed cloud perimeter and escaped output in web pages. None is described as active from the start; the Model Armor plugin too must be added.

### Evaluation
**No default thresholds are given**, only values in samples:

| Criterion | What it scores | Sample |
|---|---|---|
| `tool_trajectory_avg_score` | Tool calls against a list; `EXACT` by default, or `IN_ORDER`, `ANY_ORDER` | 1.0 |
| `response_match_score` | Words shared with a reference answer | 0.8 |
| `final_response_match_v2` | A model judges whether the meaning matches | 0.8 |
| `rubric_based_final_response_quality_v1`, `..._tool_use_quality_v1`, `..._multi_turn_trajectory_quality_v1` | Your own yes/no questions | 0.8, 1.0, 0.7 |
| `hallucinations_v1` | Share of sentences the context supports or that need no support; final answer only by default | 0.8 |
| `safety_v1`, `multi_turn_task_success_v1`, `multi_turn_trajectory_quality_v1`, `multi_turn_tool_use_quality_v1` | Judged by a Google Cloud service, which needs a project | 0.8 |

`per_turn_user_simulator_quality_v1` checks the simulated user, not the agent. `response_evaluation_score` is listed without instructions. Counts of tool calls, model calls, tokens and seconds are always reported and never fail a test.

### What `adk optimize` changes
It rewrites the instructions of the main agent and nothing else, with the experimental `GEPARootAgentPromptOptimizer` (at most 100 evaluations, 3 examples at a time). It prints the new text; whether it edits your file is not stated. `GEPARootAgentOptimizer`, also experimental, rewrites skill instructions too. `SimplePromptOptimizer` does 10 rounds of 5 cases. Without `validation_eval_set`, the result is validated on its own training cases.

### Settings that do less than their name says
| Setting | What it does not do |
|---|---|
| `max_llm_calls=0` | It does not forbid calls; it removes the limit |
| `{}` returned by a `before_tool_callback` | Alone it blocks the tool. In a list, the next callback still runs and its answer counts |
| `after_agent_callback` | It cannot remove or replace the answer, only add to it |
| `on_agent_error_callback`, `on_run_error_callback` | They only watch; they cannot stop the error |
| `AgentTool(include_plugins=False)` | The child loses all of the parent's plugins, security checks included |
| Tool Call Integrity plugin | Does not check tools that run as graph nodes |
| `FallbackModel` | Does not switch on status 408, a dropped connection or an error after the first output |
| Node timeout in TypeScript and Kotlin | Work already started can continue |
| `RetryConfig{MaxAttempts: 3}` in Go | Unset fields are zero, so it retries without waiting |
| `output_schema` in Java and Kotlin | Rules such as `pattern` or `minimum` are not checked; an invalid answer is stored as raw text |

## Results
No measurements reported.

## Limits
The pages admit that content filters do not cover unsafe actions, and that identities and network perimeters are coarse controls.

**Our caution:** this is a vendor describing its own product. "Not found" means not in these 25 pages; the API reference has more defaults. Contradictions in the pages:
- The text says `after_agent_callback` adds to the answer, while the TypeScript and Java samples say it replaces it.
- The text allows `output_schema` with tools in Python, while the long sample calls that impossible.
- The text says code sees its stored state once an event is processed. A Go sample says only in the next run.
- The safety page recommends content filters, but its Python and Kotlin samples set the dangerous-content filter to `OFF`.

## Use it
- Set a small `max_llm_calls` on every run, and count tokens and time yourself in a plugin.
- Put checks that must always hold in one plugin on the `App`, let them raise when unsure, and keep `include_plugins=True`.
- Set `require_confirmation` on every tool that pays, sends or deletes. Check `confirmed` in custom flows, and test with the session service you will use.
- Give each graph node a `timeout` and a short list of `exceptions`, and make its side effects safe to repeat.
- Choose `single_turn` or `task` for subagents unless they should really take over the conversation.
- Write thresholds into your evaluation settings, and give `adk optimize` a separate `validation_eval_set`.

## Quotes
> Set to 0 or negative for unlimited calls, though this is not recommended for production.

> its return value is ignored and the original exception is still raised

> Nodes without a retry policy are not retried.

## Related
- [ADK persistence pages](../persistent-agents/docs-adk-persistence.md): sessions, resuming, memory and compaction.
- [Which ADK runtime control to choose](which-adk-runtime-control-to-choose-and-when.md): how to build a token limit and a loop breaker from these callbacks.
- [OpenAI Agents SDK for Python](docs-openai-agents-python.md): stops after 10 turns by default, but its hooks are not described as able to block.
- [Claude Agent SDK](docs-claude-agent-sdk.md): fixed permission steps, but no turn limit until you set one.
- The [Agent Skills specification](https://agentskills.io/specification) and [GEPA](https://gepa-ai.github.io/gepa/), which ADK's skills and two of its optimizers build on.
