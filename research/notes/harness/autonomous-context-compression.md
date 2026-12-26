---
title: "Autonomous context compression"
authors: "The LangChain Team"
publisher: LangChain
date: 2026-03-11
url: https://www.langchain.com/blog/autonomous-context-compression
kind: article
theme: harness
source: lc/autonomous-context-compression
read: full
---

# Autonomous context compression

**In one line:** Give the model a tool to compact its own context at a good moment, such as between two tasks, and keep the automatic limit at 85% as the safety net.

## Abstract
Agent harnesses usually shorten the conversation when it reaches a fixed share of the context window. LangChain argues that this is the wrong signal, because the limit can arrive in the middle of a delicate edit. It added a tool to Deep Agents, its open source harness, with which the model decides for itself when to compact. The tool keeps the most recent 10% of the available context and summarises everything earlier, while the full history stays in files. In LangChain's tests the model used it rarely, and on Terminal-bench-2 not at all. When it did, the team judged the moments well chosen. The post gives no scores, so it supports the design idea but not a performance gain.

## Problem
Context compression replaces older messages with a summary, both to fit the window and to limit context rot, the loss of quality as context grows. Deep Agents did it at 85% of a model's limit, using model profiles, which are stored facts about each model. A fixed threshold ignores the state of the work. Halfway through a large refactor is a bad time to lose detail; the start of a new task is a good one. Coding tools offer a `/compact` command for this, but then a person must know about context windows and remember to type it.

## What they did

### The tool
The new tool lets the model start the compression itself. It uses the same settings as the existing summarisation middleware, the code that watches the token count before each model call:
- the most recent messages, equal to 10% of the available context, stay unchanged;
- everything before them becomes a summary;
- the call to the tool and its reply are among the messages that are kept.

The full conversation is still written to the agent's virtual filesystem, so details can be read back afterwards.

### When the model should use it
The system prompt contains guidance on good moments. The post groups them in five situations:
- **Between tasks:** the user moves to something new, or accepts a finished result.
- **After extracting a result:** a long piece of research has produced its conclusion, so the raw material matters less.
- **Before taking in or writing a lot:** a long draft or a large read is about to begin.
- **Before a long procedure:** a refactor, a migration, an edit over many files or an incident response is about to start, or a plan is finished and will now be carried out.
- **After a decision that replaces earlier context:** new requirements make old ones invalid, or dead ends can be reduced to a short note.

The authors do not try to list every case. They rely on the model to recognise similar moments.

### How it is switched on
- In the SDK it is optional and lives in its own middleware. Import `create_summarization_tool_middleware` from `deepagents.middleware.summarization`, call it with the model and the storage backend, and add the result to the `middleware` list of `create_deep_agent`. The example uses `StateBackend`, the default storage, and `openai:gpt-5.4`.
- In the Deep Agents command-line tool it is already on. A person can still type `/compact`.

### How it was tested
Three checks are described:
1. a custom evaluation that took real LangSmith traces and added follow-up prompts, some of which justified compaction and some of which did not;
2. Terminal-bench-2, a benchmark of coding tasks in a terminal;
3. the team's own coding work in the command-line tool.

The behaviour was tuned to be cautious, because an unnecessary compaction interrupts the work even when the history can be recovered.

### The wider argument
The authors want harnesses to step aside where models have become good enough, and to replace rules tuned by hand with control given to the model. They link this to the "bitter lesson", the observation that general methods tend to beat hand-built ones as computing improves.

## Results

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Compactions started by the model | None observed | Terminal-bench-2; model and number of runs not stated |
| Frequency and timing in practice | Rare, and mostly at useful moments, by the team's own judgement | Internal evaluation and daily coding; no counts given |

## Limits
The authors say that the feature is tuned to be conservative and that a wrong compaction is disruptive. They also say that no list of good moments can be complete.

**Our caution:** This is a vendor describing its own feature without a score, a count or a comparison with the fixed limit. Zero uses on Terminal-bench-2 means that the benchmark says nothing about benefit or harm there. The guidance text and the example trace are links and are not in the cached text. The 85% default is the same in later posts, but "Deep Agents v0.7" (July 2026) made the threshold and the summary prompt easy to change, with an example that summarises at half of the window. So the choice is no longer only between 85% and the model's own judgement. "Context Engineering: How Deep Agents Remember" (October 2026) also recommends summarising when the topic changes.

## Use it
- Add a compaction tool next to the automatic limit, never in its place. Use it for interactive or long-running agents that handle several tasks in one conversation.
- Put the five situations above in the tool's guidance, in your own words, and add the ones your traces show.
- Write the full conversation to a file before every compaction and tell the model where it is. This applies to any summarising step.
- Keep a share of recent messages unchanged, including the record of the compaction, so that the model does not repeat it.
- Build a small test with conversations that should and should not trigger compaction, and count both kinds of error.

## Quotes
> can we give agents more control over their own context to avoid tuning their harness by hand?

> an erroneous context compression step is disruptive

## Related
- [Context management for Deep Agents](https://www.langchain.com/blog/context-management-for-deepagents), the earlier LangChain post on compression.
- [Context rot](https://research.trychroma.com/context-rot), Chroma.
- [The Bitter Lesson](http://www.incompleteideas.net/IncIdeas/BitterLesson.html), Rich Sutton.
- [Source of the guidance prompt](https://github.com/langchain-ai/deepagents/blob/537ed6cf153f9f6e50546c9d8674c32587540942/libs/deepagents/deepagents/middleware/summarization.py#L91), Deep Agents repository.
- [Deep Agents v0.7](https://www.langchain.com/blog/deep-agents-v0-7), which later opened the threshold and prompt to change.
