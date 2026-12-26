---
title: "Your harness, your memory"
authors: "Harrison Chase"
publisher: LangChain
date: 2026-04-11
url: https://www.langchain.com/blog/your-harness-your-memory
kind: article
theme: harness
source: lc/your-harness-your-memory
read: full
---

# Your harness, your memory

**In one line:** The harness decides what an agent remembers and in what form, so if the harness is closed or sits behind a provider's API, you cannot take the agent's memory with you.

## Abstract
The article asks who owns the memory of an agent. Harrison Chase, who writes LangChain's column "In the Loop", argues that memory is not a separate service that you plug in. It is a kind of context, and the harness is the part that loads, changes, keeps and drops context. He describes three levels of dependence on a provider, from conversation state held on its server to a complete agent service where even long-term memory is hidden. Memory makes an agent improve with use, so losing it costs more than changing models does. His answer is an open harness with memory in storage that you control. This is an opinion piece with one personal story and no measurements, written by a vendor of such a harness.

## Problem
Teams have moved between model providers fairly easily, because requests carried no lasting state: change some prompts and send the calls elsewhere. That ends once an agent keeps state. Builders often pick a harness without noticing that they are also choosing where memory lives and whether it can move.

## What they did

### Claim 1: harnesses will stay
The author describes three stages in building with language models. First came simple chains that fetch documents and answer, then more complex flows as graphs, and now agent harnesses. His examples are Claude Code, Deep Agents, Pi (which powers OpenClaw), OpenCode, Codex and Letta Code.

He rejects the idea that models will absorb this layer. Scaffolding from 2023 did disappear, but other scaffolding replaced it, because an agent always needs a system that connects the model with tools and data. He gives two arguments:
- the leaked source of Claude Code had 512,000 lines, which shows how much a leading model maker invests in its harness;
- web search inside a provider's API is not part of the model. It is a small harness behind the API that uses ordinary tool calls.

### Claim 2: memory belongs to the harness
The article builds on an essay by Sarah Wooders of Letta. Short-term memory is the conversation and large tool results. Long-term memory is what carries over between sessions. The harness reads and writes both. The questions it quotes work as a checklist of memory decisions that every harness makes, knowingly or not:
- how the `AGENTS.md` or `CLAUDE.md` file gets into the context;
- how skill descriptions are shown, and whether in the system prompt or in system messages;
- whether the agent may change its own instructions;
- what survives compaction (shortening old context) and what is lost;
- whether past interactions are stored and can be searched;
- how information about the memory itself is presented to the agent;
- how the working directory is described, and how much of the filesystem is visible.

The author admits that the field is young. Long-term memory is often missing from a first version, there are no common abstractions yet, and separate memory systems may make sense later.

### Claim 3: three levels of lock-in
1. **Mild:** you use an API that keeps state, such as OpenAI's Responses API or Anthropic's server-side compaction. You cannot resume an earlier conversation with another provider's model.
2. **Bad:** you use a closed harness. The example is the Claude Agent SDK, which runs Claude Code underneath. Files may appear on your side, but their meaning is undocumented, so another harness cannot use them.
3. **Worst:** the whole harness, long-term memory included, is behind an API. You cannot see the memory, do not know how it is used, and may be unable to export it. The example is Claude Managed Agents.

He adds that open code is not enough by itself. Codex is open source, yet its compaction summary is encrypted and useless outside OpenAI's products.

### Claim 4: memory is the asset
Without memory, anyone with the same tools can copy your agent. With it, you collect a private record of users' interactions and preferences. The author's email assistant had learned from him for months and was then deleted by accident. A new one from the same template was much worse, because it had to learn his tone and preferences again.

### What he recommends
Keep memory and harness separate from the model provider. He presents Deep Agents as one way: open source, usable with any model, based on open formats (`AGENTS.md` and skills), with storage plugins for Mongo, Postgres, Redis and others, and possible to host yourself or on LangSmith Deployment.

## Results
No measurements reported.

## Limits
The author says that memory practice is at an early stage and that independent memory systems could become sensible once good patterns are known.

**Our caution:** LangChain sells products that compete with the services criticised here, so this is an argument from an interested party. The evidence is one anecdote and a line count of leaked code. The claims about Claude Managed Agents, the Responses API and Codex describe April 2026 and should be checked against current documentation. The post does not say how to move memory between two harnesses in practice; plain files are only portable if the second harness reads and uses them in the same way. It also contradicts "The Anatomy of an Agent Harness", published by LangChain a month earlier, which expects part of the harness to move into the model. LangChain's documentation now recommends starting with its own LangSmith Managed Agents, so ask that service the same questions. "Context Engineering: How Deep Agents Remember" (October 2026) gives the working example that is missing here: one memory file, read by two models.

## Use it
- Store long-term memory as plain files or rows in a database you control, and make a backup. This applies from the first user, because the content cannot be rebuilt later.
- Answer the seven checklist questions above in writing for your own harness, before choosing a memory product.
- Test portability early: stop a conversation, resume it with another provider's model, and note what is missing.
- Save the original messages yourself when you use server-side state or server-side compaction, so that a summary you cannot read is never the only copy.
- Ask any managed agent service how to export memory, and in which format, before you put users on it.

## Quotes
> Memory is just a form of context.

> Asking to plug memory into an agent harness is like asking to plug driving into a car.

## Related
- [Memory isn't a plugin (it's the harness)](https://x.com/sarahwooders/status/2040121230473457921), Sarah Wooders, Letta.
- [The Anatomy of an Agent Harness](https://www.langchain.com/blog/the-anatomy-of-an-agent-harness), LangChain.
- [Claude Managed Agents documentation](https://platform.claude.com/docs/en/managed-agents/overview), Anthropic, which the article argues against.
- [Agent Skills](https://agentskills.io/home) and [AGENTS.md](http://agents.md/), the open formats it recommends.
- [Context Engineering: How Deep Agents Remember](https://www.langchain.com/blog/context-engineering-deep-agents-remember), a later LangChain post with a memory file in practice.
