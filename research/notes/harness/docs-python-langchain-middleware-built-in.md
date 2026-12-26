---
title: "Prebuilt middleware"
authors: "LangChain"
publisher: LangChain
date: undated
url: https://docs.langchain.com/oss/python/langchain/middleware/built-in
kind: docs
theme: harness
source: lc/docs-python-langchain-middleware-built-in
read: full page text, plus the Middleware overview page; skipped the navigation menu, the embedded page code and code samples repeated for each provider
---

# Prebuilt middleware

**In one line:** The 22 ready-made pieces of control code for a LangChain agent, with their defaults; several defaults do less than their names suggest, so set them deliberately.

## Abstract
Middleware is code that runs at fixed points of an agent's loop, whatever the model decides. This documentation page lists the pieces that LangChain ships and that work with any model provider, and it gives each one's purpose, settings and defaults. They cover errors and retries, call limits, human approval, private data, context size, tool choice, subagents, grading and testing. This note is a working reference: it groups all 22 by the problem they solve and states what happens when you change nothing. The page has no date and names version requirements up to `langchain` 1.7.0. It reports no measurements. The main risk for a reader is trusting a default, for example a summariser that never starts by itself or a shell with full access to the host.

## Problem
An agent loop needs behaviour that must not depend on the model: stopping at a budget, asking a person, retrying a failed call, or clearing old output. Writing each part from scratch is slow and easy to get wrong. The builder needs to know which part exists, its exact name, what it does by default and how two of them interact.

## What they did

### How middleware attaches
The loop calls a model, runs the tools it chose, and ends when it asks for no more tools. Middleware goes in the `middleware=[...]` list of `create_agent`. The hooks run inside the compiled LangGraph graph, so an agent placed as a node in a larger graph keeps them all.

**Hook names.** The overview page says that there are hooks before and after each step, but it shows them only in a figure. This page uses one by name, `wrap_model_call`. Two other LangChain posts name the rest that we could confirm: `before_model`, `wrap_model_call`, `wrap_tool_call` and `after_model` in "The Runtime Behind Production Deep Agents", and `before_agent` in "How to Build a Company Coding Agent with LangSmith".

**Order matters.** An item later in the list sits closer to the model or tool call. An error passes the later items first and then reaches the earlier ones.

### Group 1: errors and retries

**`ToolErrorMiddleware`** (`langchain` 1.3.14 or later)
- Turns an exception raised by a tool into an error message that the model can read.
- `on_error` receives the exception and the request. Return text to handle it, or `None` to let it stop the run. `aon_error` is the asynchronous version. `tools` limits it to some tools; the default is all.
- Use it when the model can correct its own input. Return the type of the exception, not its raw text, which may contain private details. It does not retry.

**`ToolRetryMiddleware`**
- Repeats a failed tool call, waiting longer each time.
- Defaults: `max_retries` 2 (three attempts in total), `initial_delay` 1 second, `backoff_factor` 2.0, `max_delay` 60 seconds, `jitter` on (varies the wait by 25% either way), all tools. `on_failure` is `"continue"`, which gives the model an error message; `"error"` raises the exception.
- Use it for network calls. Set `retry_on` to temporary errors only.

**`ModelRetryMiddleware`**
- Does the same for model calls, with the same defaults. From `langchain` 1.3.16, errors marked as not retryable are no longer repeated.
- With `on_failure="continue"` the run goes on with an assistant message that contains the error. Use `"error"` when a caller must know that the run failed.

**`ModelFallbackMiddleware`**
- Tries other models in the given order when the main one fails.
- `fallback_on` (`langchain` 1.6.0 or later) limits which errors cause the switch. By default any exception does.
- Use it for outages, and list a second provider.

**`ModelRefusalMiddleware`** (`langchain` 1.4.9 or later)
- Raises `ModelRefusalError` when the model declines. Without it, a refusal ends the run as if it had succeeded.
- It recognises the refusal blocks of OpenAI, Anthropic and Gemini, not a refusal written as normal text. `ModelRetryMiddleware` does not retry refusals.
- Use it in any run that nobody watches.

### Group 2: limits, approval and private data

**`ModelCallLimitMiddleware`**
- Stops after a number of model calls. `run_limit` counts one invocation; `thread_limit` counts the whole conversation and needs a checkpointer, the part that saves state.
- Neither limit is set by default. `exit_behavior` is `"end"`, which stops quietly, or `"error"`.
- Use it in every production agent.

**`ToolCallLimitMiddleware`**
- Limits calls to all tools, or to one with `tool_name`. At least one of `thread_limit` and `run_limit` is required. You can add several instances.
- `exit_behavior` is `"continue"` by default: the extra call gets an error message and the model goes on. `"error"` raises `ToolCallLimitExceededError`. `"end"` works only when no other tool has calls waiting.
- Use it for paid searches and slow databases.

**`HumanInTheLoopMiddleware`**
- Pauses before listed tools so that a person can approve, edit or reject the call.
- `interrupt_on` maps each tool name to `True`, `False` or a list of `allowed_decisions`. It pauses once per model turn; `interrupt_mode="per_call"` pauses for each call. It needs a checkpointer.
- Use it for payments, sending messages and database writes.

**`AutoModeMiddleware`** (beta, `langchain` 1.5.0 or later)
- Asks a decision model how likely it is that a listed call is risky or was not authorised by the user. At a probability of 0.5 or higher the call is blocked and the model gets an error.
- `tools` and `classifier` are required. The classifier sees the call, the tool's description and up to 30 recent messages. If the classifier fails, its error is passed on and the tool does not run. Tools that are not listed are not checked.
- Use it when a person cannot approve everything.

**`PIIMiddleware`**
- Finds personal data and handles it by `strategy`: `redact` (default), `mask`, `hash` or `block`, which raises an exception.
- Built-in types: `email`, `credit_card`, `ip`, `mac_address`, `url`. Add your own with `detector`, as a pattern or a function.
- Only user messages are checked by default. Set `apply_to_output` and `apply_to_tool_results` for the rest. Arguments of tool calls and the model's reasoning are not checked, and traces still hold the original reply. Before `langchain` 1.7.0, streamed output was not cleaned.

### Group 3: size of the context

**`SummarizationMiddleware`**
- Replaces older messages with a summary written by the `model` you name.
- `trigger` takes a fraction of the window, a token count or a message count. One dictionary means that all its conditions must hold; a list means that any may hold. **There is no default trigger, so without it nothing is summarised automatically.**
- `keep` is the last 20 messages by default. `trim_tokens_to_summarize` is 4,000, so by default at most that much history is passed to the summariser.
- Images, audio and video in old messages survive only as summary text.
- Use it for long conversations, and raise the trim limit when old detail matters.

**`ContextEditingMiddleware`**, with the strategy **`ClearToolUsesEdit`**
- Replaces old tool results with a placeholder, without calling a model.
- Defaults: `trigger` 100,000 tokens, `keep` 3 most recent results, `clear_at_least` 0, `clear_tool_inputs` off, `exclude_tools` empty, `placeholder` `[cleared]`. Tokens are counted approximately unless `token_count_method` is `"model"`.
- Use it when tool output fills the window and can be fetched again.

**`FilesystemMiddleware`** (from `deepagents`)
- Gives the agent file tools, so that long results can leave the context.
- `backend` is `StateBackend` by default, which lasts for one conversation. `CompositeBackend` can send a path such as `/memories/` to a `StoreBackend`, which lasts across conversations. `tools` lists which file tools are allowed.
- Use it for long results and for memory.

### Group 4: choosing tools and models

**`LLMToolSelectorMiddleware`**
- Asks a model, by default the agent's own, to pick the relevant tools before the main call.
- `max_tools` has no limit by default; `always_include` names tools that do not count. `max_retries` is 1 for a malformed answer, and then `on_parsing_failure` applies, which is `"error"` by default.
- The page suggests it for agents with ten or more tools.

**`ToolSearchMiddleware`** (beta, `langchain` 1.6.0 or later)
- Hides listed tools until the model searches for them with `tool_search`, which returns up to five matches by keyword (BM25 ranking). `EmbeddingToolRetriever` searches by meaning.
- `loading` decides what happens next: `"bind"` (default) adds the tool to later requests; `"dispatch"` runs it through `call_tool`, which leaves the tool list unchanged and helps prompt caching; `"native"` uses the search of Anthropic or OpenAI; `None` only returns the schema.
- Use it for large catalogues. Hiding a tool is not access control.

**`ModelRouterMiddleware`** (beta, `langchain` 1.5.0 or later)
- Picks one model for a whole run by comparing the latest user message with the `criteria` text of each `ModelChoice`. The result is stored as `model_route`. If the classifier fails, the run ends.
- Use it to send easy requests to a cheaper model.

### Group 5: work environment and delegation

**`ShellToolMiddleware`**
- Gives the agent one lasting shell session, `/bin/bash` by default, in a temporary directory unless `workspace_root` is set.
- `execution_policy` is `HostExecutionPolicy` by default, with full access to the host. `DockerExecutionPolicy` starts a container per run; `CodexSandboxExecutionPolicy` uses the sandbox of the Codex command-line tool. `redaction_rules` clean the output after the command has run, so they do not prevent leaks.
- It does not work with human approval pauses.

**`FilesystemFileSearchMiddleware`**
- Adds `glob_search` and `grep_search` under a required `root_path`. It uses ripgrep when available and skips files over 10 MB.
- Use it for code exploration without a shell.

**`SubAgentMiddleware`** (from `deepagents`)
- Adds a `task` tool that hands work to named subagents, each with its own context. Each needs a name, a description, a model and tools. `CompiledSubAgent` wraps an existing graph.
- Only the subagents you list exist; the general-purpose one comes with `create_deep_agent`.

**`TodoListMiddleware`**
- Adds the `write_todos` tool and planning instructions. `system_prompt` and `tool_description` can be replaced.
- Use it for long tasks with visible progress. Deep Agents stopped including it by default in v0.7.

### Group 6: quality and testing

**`RubricMiddleware`** (`deepagents` 0.6.5 or later)
- A grading model checks the work against a written definition of done, and the agent repeats until it passes or reaches `max_iterations`. The example uses a small model as grader and 3 iterations.
- Use it when "done" can be described but is rarely reached on the first attempt.

**`LLMToolEmulator`**
- A model invents tool results instead of running the tools. With no arguments it replaces every tool; `tools` limits it.
- Use it only for tests.

### Combinations the page prescribes
- Put `ToolErrorMiddleware` before `ToolRetryMiddleware`, and set the retry's `on_failure="error"`. With the default, the exception never reaches the error handler.
- Put `ModelFallbackMiddleware` before `ModelRefusalMiddleware`, so that a refusal moves on to the next model. A handler that replies to the user goes before both.
- Put `CodeInterpreterMiddleware` before `ToolSearchMiddleware`. Tools called from interpreter code skip the approval step for each tool.

### Provider-specific pieces
The page only names these: for Anthropic, prompt caching, a bash tool, a text editor, memory and file search; for Amazon Bedrock, prompt caching; for OpenAI, content moderation.

## Results
No measurements reported.

## Limits
The page marks tool search, model routing and auto mode as beta. It says that shell sessions do not work with approval pauses, and that redaction does not stop data from leaving through the host shell.

**Our caution:** The page describes every piece as ready for production but gives no cost, delay or error rate, although at least six of them call an extra model. The summariser here has other defaults than the one in Deep Agents, which starts at 85% of the window and saves the replaced messages to a file, according to LangChain's posts; this page mentions no saved copy. The section on `FilesystemMiddleware` lists four tools and describes `write_file` as writing a new file. The Deep Agents overview lists eight tools and says that `write_file` also overwrites, so follow that page. No default is given here for the number of rubric iterations.

## Use it
- Begin every unattended agent with `ModelCallLimitMiddleware`, `ToolCallLimitMiddleware` and `ModelRefusalMiddleware`, because the page presents all three as parts that you must add yourself.
- Set `trigger` and `trim_tokens_to_summarize` whenever you add `SummarizationMiddleware`, and save the original messages elsewhere.
- Try clearing old tool results before summarising. It needs no model call and suits agents whose results can be fetched again.
- Replace `HostExecutionPolicy` with a container unless the agent already runs inside one.
- Test the order of the list with a tool that always fails and a model that always refuses.
- Copy the behaviour, even in another framework: a limit that returns an error to the model, a retry with random waits, and a blocked call when the risk check itself fails.

## Quotes
> Deferring a tool does not restrict access.

> If trigger is not provided, summarization will not trigger automatically.

## Related
- [Middleware overview](https://docs.langchain.com/oss/python/langchain/middleware/overview), LangChain documentation.
- [Deep Agents overview](https://docs.langchain.com/oss/python/deepagents/overview), LangChain documentation.
- [Deep Agents v0.7](https://www.langchain.com/blog/deep-agents-v0-7), on replacing a default middleware in place.
- [The Runtime Behind Production Deep Agents](https://www.langchain.com/blog/runtime-behind-production-deep-agents) and [How to Build a Company Coding Agent with LangSmith](https://www.langchain.com/blog/how-to-build-a-company-coding-agent), LangChain, used here for hook names.
