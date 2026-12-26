---
title: "OpenAI Agents SDK for Python 0.30.0: 17 manual pages"
authors: "OpenAI"
publisher: OpenAI
date: 2026-12-24
url: https://openai.github.io/openai-agents-python/
kind: docs
theme: harness
source: oa/docs-openai-agents-python
read: 17 pages from the 0.30.0 source package on PyPI (running agents, agents, context, handoffs, multi-agent, guardrails, human in the loop, results, sessions, usage, config, tracing, tools, MCP, and the sandbox guide, clients and memory), repeated code samples skimmed; release notes, streaming, models and providers, realtime, voice, testing and the API reference were not read; the date is the upload date of the package
---

# OpenAI Agents SDK for Python 0.30.0: 17 manual pages

**In one line:** the manual prints the defaults that the shorter guide pages leave out, and most of them favour speed: checks run beside the agent, approvals are off, and local commands inherit your secrets.

## Abstract
This is the manual that ships with the Python version of OpenAI's Agents SDK, a library that runs the agent loop inside your own program. It explains each setting, its default and what happens when a part fails. A run stops after 10 model turns unless you say otherwise, but we found no ready-made limit on money, tokens or total time. An input check runs in parallel by default, so a tool may already have acted when the check says no. The manual is unusually frank about what its own settings do not do. It contains no measurements, and we did not run the code.

## Problem
OpenAI's guide pages, covered in [our note on them](docs-agents-sdk.md), show how to start but leave several safety defaults unstated. A builder who guesses them will guess wrong in places.

## What they did

### Limits, failures and retries
- **Turns:** `max_turns` is 10. Each model call counts as one turn. Going over raises `MaxTurnsExceeded`, and `None` removes the limit. Tools may have finished before that; `exc.run_data.new_items` lists what ran.
- **Money, tokens, total time:** we found no limit. `result.context_wrapper.usage` only counts, and it can miss a request after a connection error. `ModelSettings.timeout` covers one model attempt.
- **Error handlers:** `error_handlers` accepts `"max_turns"`, `"model_refusal"` and `"invalid_final_output"`, and returns a fallback answer without retrying. Without a handler, a refusal raises `ModelRefusalError`. The turn-limit fallback is saved in the history unless you set `include_in_history=False`.
- **Retries:** the runner itself retries only a `conversation_locked` error. For more, set `ModelSettings.retry`. The text also mentions retries by the provider without explaining them. MCP servers (outside tools through the Model Context Protocol) have `max_retry_attempts` at 0.
- **Persistent reasoning** (beta) gives the model a deadline of `"24h"`, the only value allowed. At the deadline the run returns a checkpoint with no final answer. Your code must check `checkpoint_reason`, because `interruptions` is empty too.

### Tools
- **Errors:** by default a failing function tool sends an error text to the model and the run goes on. `failure_error_function=None` raises instead. A call to an unknown tool raises `ModelBehaviorError`, unless `tool_not_found_behavior="return_error_to_model"`.
- **Timeouts:** `timeout` is set per tool and works only for `async` functions. No default value is given. When it expires, the model gets a message (`timeout_behavior="error_as_result"`); `"raise_exception"` stops the run.
- **Parallel calls:** all local function calls of one turn start together. Cap them with `ToolExecutionConfig(max_function_tool_concurrency=...)`. `parallel_tool_calls` is something else: it decides whether the model may ask for several at once.
- **Computer use:** without `on_safety_check`, `ComputerTool` carries on even when OpenAI's API flagged the action.

### Hooks
`RunHooks` watch a whole run and `AgentHooks` one agent: start and end of agents, model calls and tools, plus handoffs. The manual presents them for observing. It describes no way for a hook to refuse an action. To block, use a guardrail, an approval or code inside the tool.

### Guardrails
- **Input:** `run_in_parallel=True` is the default. `False` makes the check finish first. In both modes a [session](#sessions) keeps the rejected text, so a later run can send it to the model.
- **After a handoff:** `RunConfig(run_handoff_input_guardrails=True)` (default `False`) also runs the receiving agent's own input checks, and always before its first model call.
- **Whole run:** `RunConfig.input_guardrails` and `output_guardrails` apply without touching each agent.
- **Tool guardrails** cover function tools and local MCP servers. They skip handoffs, hosted tools, `ShellTool`, `ApplyPatchTool`, `ComputerTool` and agents used as tools.
- A check can itself crash. That raises a different exception from `InputGuardrailTripwireTriggered`.

### Handoffs and nested agents
After a handoff the new agent sees the entire earlier conversation. Change that with `input_filter`, or `RunConfig.handoff_input_filter` for all handoffs. Filters do not work when OpenAI holds the conversation.

An agent used as a tool runs its own loop with its own `max_turns`, and its turns do not count in the outer run. It does not inherit the outer conversation. We found no limit on depth or number.

### Approvals
- `needs_approval` is off for local `ShellTool` and `ApplyPatchTool`. A rule written as a function is not trusted with arguments it cannot read: those calls go to a person.
- **Sticky decisions:** `always_approve=True` and `always_reject=True` last for later calls and are saved with the run state. For function tools they stay with one agent.
- **Rejection text:** `rejection_message` for one call, or `tool_error_formatter` for all.
- **Saved state:** `RunState` is neither signed nor checked on loading, so keep it on your server. Older versions may refuse a newer one: 0.26.2 always saves in a format that 0.26.1 cannot resume.
- **MCP:** no default for `require_approval` is printed, for hosted or local servers. In the code of the same package, a local server without the setting asks for no approval.

### Sessions
| Session | Where history is kept |
|---|---|
| `SQLiteSession("id")` | In memory, gone when the process ends |
| `SQLiteSession("id", "file.db")`, `AsyncSQLiteSession`, `AdvancedSQLiteSession` | SQLite; the last adds branches and usage figures |
| `RedisSession`, `SQLAlchemySession`, `MongoDBSession`, `DaprSession` | Your own database or service |
| `OpenAIConversationsSession` | OpenAI's servers |
| `EncryptedSession`, `OpenAIResponsesCompactionSession` | Wrappers around another session |

All history is loaded every time unless `SessionSettings(limit=...)` is set. **A plain agent's history is not shortened for you.** The compaction session does it through OpenAI's API and then rewrites the stored history; if both the rewrite and its recovery fail, the old history can be lost. `ModelSettings.context_management` turns on compaction at the server.

### Tracing
Tracing is on and goes to OpenAI's dashboard. It includes model and tool inputs and outputs. It is unavailable under a Zero Data Retention agreement. Turn it off with `OPENAI_AGENTS_DISABLE_TRACING=1` or `RunConfig(tracing_disabled=True)`. Keep it without content through `trace_include_sensitive_data=False` or `OPENAI_AGENTS_TRACE_INCLUDE_SENSITIVE_DATA=0`. Local logs leave this content out by default.

### Sandboxes and memory
- **`UnixLocalSandboxClient`:** on Linux it adds no confinement at all. On macOS it limits files but not the network. By default commands receive your whole environment, which by our reading includes API keys. `inherit_host_environment=False` passes a short list instead.
- **`DockerSandboxClient`:** leaving out `network_mode` keeps Docker's own default. `"none"` is the only other value.
- **Hosted clients:** no network default is given.
- **Snapshots:** if you leave out `snapshot`, the SDK still tries to save the workspace in a local default place.
- **`Memory()`** reads, writes and updates notes by default. It keeps transcripts in `sessions/` and lessons in `memories/`, both inside the workspace. An invalid ID such as `team:42` means the run is not saved for memory, with only a log warning.

### Settings that do less than their name says
| Setting | What it does not do |
|---|---|
| `on_approval` on shell and patch tools | Nothing happens unless `needs_approval` is also set |
| `always_approve=True` on shell and patch tools | It is not tied to one agent; another agent's tool with the same name and type inherits it |
| An approval | It does not promise a single execution; after a crash the action can run twice |
| `require_approval={...}` listing tools | Unlisted tools, and ones the server adds later, can run without asking; `"*"` is not a wildcard |
| `is_enabled` | Hides a tool, but does not judge its arguments |
| `nest_handoff_history`, `remove_all_tools` | They do not redact; data can remain in messages and summaries |
| `EncryptedSession` | Accepts unencrypted items and does not notice missing ones |
| `SessionSettings(limit=N)` | Counts items, not turns, and can cut a turn in half |
| `set_tracing_disabled(True)` | Data already waiting is still sent |
| `add_trace_processor()` for redaction | The original still goes to OpenAI; use `set_trace_processors()` |
| `flush_traces()` | Can return normally although delivery failed |
| `SandboxRunConfig.cwd` | Changes relative paths, but confines nothing |
| `read_only=True` on a path grant | Does not stop shell commands in the Unix-local client on Linux |
| `on_tool_start` | Can fire although the function never starts |

## Results
No measurements reported.

## Limits
The manual says that local approvals are not a sandbox, that session storage does not detect tampering, and that crash recovery needs idempotency keys (an ID that lets the receiving service ignore a repeat).

**Our caution:** this is a vendor describing its own product. It does not present its defaults as risks in one place; the list above is ours, gathered from 17 pages. Absence of a limit means that we did not find one in these pages. The model page, which explains retries and compaction settings, was not read. Several behaviours are tied to a version number, so check again after an upgrade. The TypeScript version may differ.

## Use it
- Set these on the first day: `run_in_parallel=False` on input guardrails, `needs_approval=True` on shell and patch tools, `require_approval="always"` on MCP servers, `on_safety_check` for computer use, and `trace_include_sensitive_data=False`.
- Set `max_turns` on every run and every nested agent, and build the budget yourself. Our suggestion: stream the run, watch `context.usage` and call `result.cancel(mode="after_turn")` at your limit.
- Pass a file or database to the session whenever a conversation must survive a restart.
- Run untrusted commands in Docker with `network_mode="none"` or in a hosted sandbox, never in the Unix-local client alone.
- Give every tool that pays, sends or deletes an idempotency key, and look at `run_data` before repeating a failed run.
- Filter what a handoff passes on when the next agent or its model provider should not see everything.

## Quotes
> Approval permits a tool call to execute; it does not guarantee exactly-once execution.

> On Linux, this backend adds no OS-level confinement

> An `on_approval` callback alone does not enable approval.

## Related
- [Agents SDK guide pages](docs-agents-sdk.md) give the overview and the TypeScript side.
- [Claude Agent SDK](docs-claude-agent-sdk.md) lets hooks deny an action, which these hooks are not described as doing. It has no turn limit until you set one; here it is 10.
- [Prebuilt middleware](docs-python-langchain-middleware-built-in.md) for LangChain offers retries and call limits as parts, also with defaults that do less than their names suggest.
- [Agents API](../persistent-agents/docs-agents-api.md) is the version that OpenAI hosts, where the network is open and actions are not reviewed by default.
- [Responses API rules for long runs](docs-responses-long-runs.md) covers the compaction that the session wrapper uses.
- [How we contain Claude](how-we-contain-claude.md) treats isolation as the main barrier, where Unix-local offers none on Linux.
