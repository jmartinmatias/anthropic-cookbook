---
title: "Context Engineering: How Deep Agents Remember"
authors: "Jess Weng"
publisher: LangChain
date: 2026-10-14
url: https://www.langchain.com/blog/context-engineering-deep-agents-remember
kind: article
theme: harness
source: lc/context-engineering-deep-agents-remember
read: full
---

# Context Engineering: How Deep Agents Remember

**In one line:** Move information out of the context window into files, summaries or subagents, never delete it, and leave a path so that the agent can fetch it back.

## Abstract
This guide explains how Deep Agents, LangChain's open source harness, keeps a long run from filling the model's context window. It follows one example, an agent that researches five competitors every Monday and writes a report. Five techniques are described: offloading large results to files, summarising old messages, loading skills on demand, sending noisy work to subagents, and keeping long-term memory in a file. Each one is a piece of middleware with a stated trigger, such as 20,000 tokens for a tool result or 85% of the window for summarisation. The common rule is that everything removed can be read back. The post explains mechanisms and defaults but reports no measurements of quality or cost.

## Problem
Context rot is the loss of accuracy as a model carries more history, noise and tool output. In the example, by the time the agent formats the report it still carries five raw data exports, dozens of search results and two old drafts in every model call. Fetching only relevant data at the start does not solve this, because even a careful agent collects messages and intermediate work. The harness must therefore do two jobs: keep unneeded material out, and manage what is already in.

## What they did

### Where the techniques attach
An agent runs in a loop: the model decides, calls a tool, reads the result and repeats. Middleware is code attached to fixed points of that loop: before the agent starts, around each model call, and around each tool call. It can read and change the context there. All five techniques are middleware, and most are built in.

### 1. Offloading, by `FilesystemMiddleware`
- **When:** a tool result is larger than about 20,000 tokens.
- **What happens:** the full result is saved to `/large_tool_results/{tool_call_id}` before it enters the conversation. The model sees the first and last few lines and the path.
- **Getting it back:** the agent pages through the file with `read_file`.
- **Long user messages:** a pasted transcript, for example, is treated the same way above 50,000 tokens and is saved under `/conversation_history/`.

### 2. Summarisation, by `SummarizationMiddleware`
Offloading stops sudden jumps in size. Summarisation deals with the slow growth.
- **When:** checked just before each model call; the default is 85% of the model's context window.
- **What happens:** a separate model call turns the older messages into one summary. The model then sees the summary first, followed by the recent messages word for word.
- **Getting it back:** the replaced messages are written to `/conversation_history/{session_id}.md`.
- **Repeats:** the next summary includes the previous one.

The post adds that you may also summarise when the topic changes, and that the summary prompt is worth adapting.

### 3. Skills, by `SkillsMiddleware`
A skill is a folder with instructions in `SKILL.md`, and optionally scripts and reference documents. Two hooks are used:
- one runs before the agent starts and collects the header of every `SKILL.md`, not the body;
- one runs at each model call and puts the collected names and descriptions into the system prompt.

The full text is loaded with `read_file` only when the model judges the skill relevant. This is called progressive disclosure. In the example, the instructions for a quarterly business review are not carried while the agent does research.

### 4. Subagents, by `SubAgentMiddleware`
Use a subagent when you know beforehand that the work will be noisy. It has its own context window and returns only its final answer. The example defines `market-researcher` with a name, a description, a system prompt and one tool. Its prompt asks for three short points and forbids returning the raw report. The main agent never sees the report, not even a preview. Because such tasks are small, they can often run in parallel on a cheaper model.

### 5. Long-term memory, by `MemoryMiddleware`
Memory is a markdown file given to the agent with one argument, for example `memory=["/memories/AGENTS.md"]`.
- **Load:** the file is read when a run starts.
- **Inject:** its text joins the system prompt on every model call.
- **Update:** the agent edits the file when it learns something worth keeping, such as a preference for bullet points.

The file sits in a storage backend that you control, so a different provider's model can read it next week. The example switches to `openai:gpt-6` with the same backend.

### The rules drawn from this
Offload instead of cutting text off. Make compaction recoverable. Load know-how on demand. Isolate noisy work. Own the memory. Keep every threshold adjustable, because one setting rarely fits all tasks.

## Results
No measurements reported. The numbers in the post are default settings:

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Default size at which a tool result is offloaded | About 20,000 tokens | Deep Agents default, not a test result |
| Default size at which a user message is offloaded | 50,000 tokens | Deep Agents default, not a test result |
| Default point at which summarisation starts | 85% of the context window | Deep Agents default, not a test result |

## Limits
The post says that default thresholds rarely suit every task and that finding the right information in the first place is a separate problem, covered in another post.

**Our caution:** LangChain describes its own product, and nothing here shows how much each technique helps. Offloading and summarisation rely on the agent noticing that it needs a detail and opening the right file, and no failure rate is given. Memory is added to the prompt on every call, so an ever-growing memory file has the cost that skills avoid; the post does not discuss trimming it. No protection against bad or malicious content being saved to memory is mentioned. Several pictures are animations whose content is only partly in the text.

Compared with LangChain's posts from March and July 2026, this later one adds file paths and the token thresholds for offloading. It keeps the 85% trigger that "Autonomous context compression" (March 2026) criticised as badly timed, and mentions topic-based summarising as an option.

## Use it
- Save any tool result above a set size to a file named after the tool call, and show the model a short beginning, a short end and the path. Start near 20,000 tokens, and lower it for small context windows.
- Write messages to a history file before you summarise them, and put the path in the summary. This applies to any harness that compacts.
- Tell each subagent exactly what to return and what not to return. Use one when you expect many searches or long documents.
- Keep only names and one-line descriptions of skills in the system prompt, and load the rest on request.
- Keep the memory file short, in storage you own, and test it with a second model.

## Quotes
> Truncation is lossy; offloading keeps it retrievable.

> Compaction should be recoverable. After summarization, the agent can still get back the detail it needs.

## Related
- [Context management for Deep Agents](https://www.langchain.com/blog/context-management-for-deepagents), LangChain, which covers the first two techniques in more detail.
- [Context engineering starts with retrieval](https://www.langchain.com/blog/context-engineering-starts-with-retrieval), LangChain, the companion post.
- [Middleware overview](https://docs.langchain.com/oss/python/langchain/middleware/overview), LangChain documentation.
- [The comment cited for "context rot"](https://news.ycombinator.com/item?id=44308711#44310054), Hacker News.
