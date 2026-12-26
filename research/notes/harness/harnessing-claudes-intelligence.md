---
title: "Agent Harness Design: 3 Patterns for Harnessing Claude's Intelligence"
authors: "Lance Martin"
publisher: Anthropic
date: 2026-04-02
url: https://claude.com/resources/articles/harnessing-claudes-intelligence
kind: article
theme: harness
source: an/harnessing-claudes-intelligence
read: full (one benchmark chart is only captioned in the text)
---

# Agent Harness Design: 3 Patterns for Harnessing Claude's Intelligence

**In one line:** Give the model general tools it already knows, hand it decisions the harness used to make, and keep code only for limits on security, cost and user experience.

## Abstract
The article gives rules for building an agent harness, meaning the loop, tools, context handling and safeguards around a model, that does not hold back newer models. Its three patterns are to rely on familiar tools such as a shell and a text editor, to keep asking which harness work can stop, and to keep a few carefully chosen boundaries. Each is supported by scores from Anthropic's own benchmark runs, mostly on web research tasks. The scores suggest that recent models gain more from controlling their own context and memory than older ones did. The article collects results from other documents, so test details are thin.

## Problem
A harness contains guesses about what the model cannot do. When the model improves, the guesses become wrong, and the code built on them costs money and can hold the model back. Builders need a way to decide what to keep.

## What they did

### Pattern 1: use what the model already knows
Claude Code is built on two general tools, `bash` and a text editor that views, creates and edits files. Claude knows them well and improves with each version. Other features are combinations of these two: skills (folders of instructions read on demand), programmatic tool calling and the memory tool.

### Pattern 2: ask what you can stop doing
**Let the model connect its own tool calls.** Many harnesses put every tool result into the context window. If the agent needs one column of a large table, it pays for every row. With a code execution tool the model writes code that calls tools, filters results and passes them on, and only the final output enters its context. The decision moves from the harness to the model.

**Let the model load its own context.** Long system prompts with rarely needed instructions use up attention. With skills, only a short description from the YAML header is always present, and the model opens the full text when a task needs it. Context editing does the reverse and removes old tool results or thinking blocks. Subagents give a separate window for one task.

**Let the model decide what to keep.** Two simple mechanisms are preferred to retrieval systems around the model: compaction, in which Claude summarises its own past, and a memory folder, to which it writes files and from which it reads later. In Pokémon, Sonnet 3.5 copied down what characters said and had 31 files after 14,000 steps, two of them nearly identical, while still in the second town. Opus 4.6 at the same step had 10 files in directories, including one with lessons from its failures, and three gym badges.

### Pattern 3: keep a few firm boundaries
**Order the context for the prompt cache.** The API has no memory between calls, so the harness sends everything each time. Cached input costs 10% of the normal price. The rules are:
- Put stable content first (system prompt, tools) and changing content last.
- Add updates as a message, for example in a `<system-reminder>` tag, instead of editing the prompt.
- Do not switch models within a session, since each has its own cache. Use a subagent for a cheaper model.
- Do not add or remove tools in the middle. Tool search appends new ones without breaking the cache.
- Move the cache breakpoint to the latest message, or use automatic caching.

**Turn certain actions into dedicated tools.** A shell gives the harness only a string of text, the same form for every action. A dedicated tool has typed arguments that code can stop, show, log or replay. Good reasons are:
- Security: actions that are hard to undo, such as calls to outside services, can wait for confirmation. An edit tool can refuse to write if the file has changed since it was read.
- User experience: a question can appear as a dialog and pause the loop.
- Observability: structured arguments can be traced.

This choice should also be reviewed regularly. In Claude Code's auto mode a second model judges shell commands, which reduces the need for dedicated tools. The author limits that to tasks where the user trusts the general direction, and keeps dedicated tools for high-stakes actions.

### The standard example of removal
Sonnet 4.5 ended work early when it felt its context limit approaching. The team added context resets. With Opus 4.5 the behaviour disappeared, and the resets were useless weight that could even limit the model.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Coding with only a shell and an editor | 49% | Claude 3.5 Sonnet, SWE-bench Verified, late 2024 |
| Model filters its own tool outputs | from 45.3% to 61.6% | Opus 4.6, BrowseComp (web research) |
| Ability to start subagents | 2.8% better than the best single-agent runs | Opus 4.6, BrowseComp |
| Compaction, older model | 43%, whatever the budget | Sonnet 4.5, BrowseComp |
| Compaction, same setup | 68% | Opus 4.5, BrowseComp |
| Compaction, same setup | 84% | Opus 4.6, BrowseComp |
| Adding a memory folder | from 60.4% to 67.2% | Sonnet 4.5, BrowseComp-Plus |
| Price of cached input | 10% of base input price | Claude API |

SWE-bench Verified scores of later models are shown in a figure, values not in the text.

## Limits
- The author repeats that every one of these choices has to be tested again with each large step in model ability.
- Auto mode was still in a research stage when the page was written.

Our caution: all scores are the vendor's, for its own models, and the text gives no sample sizes, costs or settings. Most come from one family of web research tasks. The comparison of compaction changes the model and nothing else, so it shows that newer models do better with it, not how much compaction itself adds. The Pokémon comparison looks at one folder per model.

**What later pages add or revise.** The postmortem of 23 April 2026 shows the danger in one piece of this advice: a feature that cleared old thinking blocks had a bug and made Claude Code forgetful. The October 2026 article on folding subagents builds on this page and recommends skills and tools in place of many subagents. The November 2026 article on memory repeats the Pokémon comparison with other models and adds a separate pass that checks notes.

## Use it
- Start with a shell, a file editor and a memory folder, and add special tools only when a measured failure calls for them.
- Give the agent code execution when tool results are large and only a part of them matters.
- Make a dedicated tool for every action that is hard to undo, so that code outside the model can require approval and log it.
- Arrange prompts so the stable part comes first and never changes within a session. This matters most for long-lived agents that resend a long history.
- List the assumption behind each harness part and switch that part off in a test after each model change.
- Prefer files the model organises itself to a retrieval system, until your own tests show that retrieval does better.

## Quotes
> agent harnesses encode assumptions about what Claude can’t do on its own, but those assumptions grow stale as Claude gets more capable

> The orchestration decision moves from the harness to the model.

> the structure or boundaries in our applications should be pruned based on the question: what can I stop doing?

## Related
- Harness design for long-running apps, on outdated assumptions: https://www.anthropic.com/engineering/harness-design-long-running-apps (note: harness-design-long-running-apps)
- How we built Claude Code auto mode: https://www.anthropic.com/engineering/claude-code-auto-mode (note: claude-code-auto-mode)
- BrowseComp benchmark: https://arxiv.org/abs/2504.12516
- Improved web search with dynamic filtering, source of the filtering result: https://claude.com/resources/articles/improved-web-search-with-dynamic-filtering
- Effective context engineering for AI agents: https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents
- Context editing documentation: https://platform.claude.com/docs/en/build-with-claude/context-editing
- The Bitter Lesson: http://www.incompleteideas.net/IncIdeas/BitterLesson.html
