---
title: "Which ADK runtime control to choose and when"
authors: "Aniket Agrawal"
publisher: Google
date: 2026-12-17
url: https://cloud.google.com/blog/topics/developers-practitioners/which-adk-runtime-control-to-choose-and-when
kind: article
theme: harness
source: gg/which-adk-runtime-control-to-choose-and-when
read: full (one figure, the order of the controls inside a turn, is only captioned)
---

# Which ADK runtime control to choose and when

**In one line:** loops, spending, growing context and bad tool arguments each need their own limit in code, because the model cannot see its bill.

## Abstract
A short guide by a Google engineer for people who run agents built with the Agent Development Kit (ADK), Google's open source library. It matches four common failures in production to four controls, and says when each control does harm. The argument is that rules in a prompt work in testing and break under real load. It is practical advice for one library with one recommended retry limit. It reports no measurements.

## Problem
An agent that gets stuck in a loop, or fills its context, is usually "fixed" with a sentence in the system prompt. The author gives three reasons why this stops working:
- After a vague error message, the model simply tries again.
- The model does not know how many tokens the session has used, so asking it to stay within a budget does little.
- The system prompt, the tool descriptions and the earlier tool results are sent again on every turn, so cost and delay grow.

## What they did

### Four failures, four controls
| Failure | Control in ADK | Do not use it as it is when |
|---|---|---|
| The same tool call again and again | A circuit breaker in `before_tool_callback`: make a fingerprint of the tool name and its sorted arguments, keep it in `temp:` state, stop the third identical call | A tool is polled while a long job runs. Exempt it and give it its own waiting times |
| Spending without end | A token ceiling: count in `after_model_callback`, refuse the next call in `before_model_callback` | A transaction is half done and needs cleaning up. Hand over in an orderly way first |
| Cost that grows with each turn | `ContextCacheConfig` for the stable start of the prompt, from the second turn on, and `EventsCompactionConfig` to shorten old turns | There is only one turn, the prompt is below the model's minimum size, or the model is Gemini 4, which caches by itself |
| Wrong tool arguments | `ReflectAndRetryToolPlugin`: catch the error, tell the model how to correct it, stop at `max_retries=3` | The tool pays, orders or writes and has no idempotency key (an ID that lets the receiver ignore a repeat), or the error is a 503 that needs waiting |

### Used together
The author expects production agents to combine them in one turn of an `LlmAgent`: check the budget, use the cache, count the spending, break loops, limit retries, and shorten the history after the run.

### Where to start
Google offers skills for coding agents through `agents-cli`, a recipe for a long-running harness (budgets for iterations, stops after repeated failures, compaction and checks on the cache), and samples for the retry plugin and for measuring cache hits.

## Results
No measurements reported.

## Limits
The author names no limits beyond the "skip or guard" column.

**Our caution:** the advice comes from the maker of the library and is not backed by data. The loop breaker compares exact arguments, so an agent that changes one word each time passes it. The token ceiling is code you write yourself; the article does not present it as a ready-made setting. It stops the next call, so the call that crosses the limit is still paid for.

## Use it
- Put the budget check before the model call and the counter after it, in any harness that lets you run code at those points.
- Stop the third identical tool call, and keep a list of tools that are allowed to repeat.
- Never retry a payment, an order or a message automatically without an idempotency key.
- When a limit is reached in the middle of a transaction, run the clean-up step before stopping.
- Return errors that say what to change. A vague one invites another attempt.

## Quotes
> The model can't see the bill.

## Related
- [ADK manual](docs-adk.md) describes the callbacks and plugins used here.
- [Prebuilt middleware](docs-python-langchain-middleware-built-in.md) offers comparable limits for LangChain as ready-made parts.
- [OpenAI Agents SDK for Python](docs-openai-agents-python.md) has a turn limit by default but also no limit on tokens.
