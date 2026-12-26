---
title: "Improving Deep Agents with harness engineering"
authors: "Vivek Trivedy"
publisher: LangChain
date: 2026-02-17
url: https://www.langchain.com/blog/improving-deep-agents-with-harness-engineering
kind: article
theme: harness
source: lc/improving-deep-agents-with-harness-engineering
read: full
---

# Improving Deep Agents with harness engineering

**In one line:** With the model fixed, a forced check before finishing, injected facts about the environment, and more reasoning only at the start and the end raised a coding agent from 52.8 to 66.5 on Terminal Bench 2.0.

## Abstract
LangChain asked how far a coding agent can improve when only the harness changes. It kept the model, `gpt-5.2-codex`, fixed and ran its `deepagents-cli` agent on the 89 tasks of Terminal Bench 2.0. It read the recorded runs with an automated analysis skill, found repeated failures, and changed the system prompt, the tools and the middleware. The score rose by 13.7 points, which moved the agent from outside the Top 30 to the Top 5 of the leaderboard at that time. The most common failure was an agent that wrote code, reread it, judged it fine and stopped without testing. The post does not say how much each change contributed, and all tuning and scoring used the same benchmark.

## Problem
A model has uneven abilities, and builders cannot see inside it. They can see its inputs and outputs. The practical question was how to turn thousands of recorded steps into a small number of harness changes that raise the score without fitting single tasks.

## What they did

### Setup
- **Benchmark:** Terminal Bench 2.0, with 89 tasks in areas such as machine learning, debugging and biology.
- **Runner:** Harbor, which starts sandboxes from Daytona, drives the agent loop, then verifies and scores the outcome.
- **Records:** every agent action goes to LangSmith, LangChain's tracing product, with latency, token counts and cost.
- **What could change:** only three things were allowed to vary, namely the system prompt, the tools, and the middleware (their word for hooks around model and tool calls). Skills, subagents and memory were left out on purpose, to keep the search small.

### The improvement loop
The team packaged trace reading as an agent skill called the Trace Analyzer. It works in three steps:
1. fetch the traces of an experiment from LangSmith;
2. start several error-analysis agents in parallel, and let a main agent combine their findings into suggestions;
3. collect the feedback and make targeted harness changes.

Each round concentrates on the mistakes of the previous one, which the author compares to boosting in machine learning. A person is optional in step 3 but useful, because a change that fits one task can harm others.

### Change 1: make the agent build and verify
The system prompt now describes four stages:
- **Plan:** read the task, look through the code, and decide how the solution will be verified.
- **Build:** write the solution and, if there are none, its tests, covering normal and edge cases.
- **Verify:** run the tests, read the whole output, and compare it with the request, not with the agent's own code.
- **Fix:** study the errors, return to the specification, and repair.

Prompting alone was not relied on. `PreCompletionChecklistMiddleware` catches the agent when it tries to finish and tells it to make one verification pass against the task specification. It resembles a Ralph Wiggum Loop, where a hook makes an agent continue when it tries to exit.

### Change 2: tell the agent where it is
- `LocalContextMiddleware` runs at the start. It lists the working directory and nearby directories, and uses bash commands to find installed tools such as Python. This replaces searching that the agent often got wrong.
- The prompt says that the work will be scored by automated tests, that file paths in the task must be followed exactly, and that edge cases count.
- Warnings about the remaining time are injected, because models estimate time badly and the benchmark has strict timeouts.

### Change 3: break repeated failure
Some traces showed ten or more small variations of the same broken fix. `LoopDetectionMiddleware` counts edits per file through a hook on tool calls. After N edits to one file it adds a note suggesting a different approach. The value of N is not given. The model may ignore the note.

### Change 4: spend reasoning where it pays
`gpt-5.2-codex` has four reasoning settings: low, medium, high and xhigh. More reasoning can cost over twice the tokens and time, and the benchmark stops slow runs. The team used xhigh for planning, high for building and xhigh for the final verification, and calls this a "reasoning sandwich". They saw no large differences between ways of splitting the budget in trial runs.

## Results

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Default prompt, tools and middleware | 52.8% | gpt-5.2-codex, Terminal Bench 2.0, 89 tasks |
| Final harness, with xhigh, high, xhigh reasoning | 66.5% (13.7 points more) | Same model and benchmark |
| Reasoning at high throughout | 63.6% | Same model and benchmark |
| Reasoning at xhigh throughout | 53.9%, lowered by timeouts | Same model and benchmark |
| Claude Opus 4.6 with an earlier harness version | 59.6% | Terminal Bench 2.0; the improvement loop was not run for this model |

## Limits
The author calls loop detection and similar guards short-term fixes that better models will make unnecessary. Time warnings suit the benchmark more than ordinary coding. The Claude result is lower because the harness was not tuned for Claude.

**Our caution:** LangChain measured its own product. The changes were found and scored on the same 89 tasks, and the post mentions no separate test set, no repeated scoring runs and no error range. There is no breakdown per change. The two reasoning scores suggest that the setting alone moves the result by about ten points, so part of the gain may come from fitting the time limits. Later posts revise parts of this one. "Tuning Deep Agents to Work Well with Different Models" (April 2026) turned the need to tune per model into harness profiles. "Deep Agents v0.7" (July 2026) removed the built-in general prompt and the default to-do planning tool after wider tests.

## Use it
- Block the first attempt to finish and require one check against the original request. Apply it when nobody reviews the result; count the retries so that it cannot loop forever.
- Inject the working directory, installed tools, deadline and scoring rules at the start. This applies whenever the agent works in an environment it has not seen.
- Count edits per file and add a note after a set number. Choose the number from your own traces, since the post gives none.
- Raise the reasoning level for planning and for the final check, and lower it in between. Check timeouts first, because the highest level throughout nearly erased the gain.
- Run parallel agents over failed traces, then approve each harness change by hand, and keep a set of tasks that is never used for tuning.

## Quotes
> The purpose of the harness engineer: prepare and deliver context so agents can autonomously complete work.

> Models are biased towards their first plausible solution.

## Related
- [Terminal Bench 2.0](https://www.tbench.ai/) and [Harbor](https://harborframework.com/), the benchmark and its runner.
- [Ralph Wiggum Loop](https://ghuntley.com/loop/), Geoffrey Huntley.
- [Codex prompting guide](https://developers.openai.com/cookbook/examples/gpt-5/codex_prompting_guide/), OpenAI, and [Claude prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices), Anthropic.
- [Recursive language models](https://alexzhang13.github.io/blog/2025/rlm/), Alex Zhang, named as a next step for reading traces.
- [Tuning Deep Agents to Work Well with Different Models](https://www.langchain.com/blog/tuning-deep-agents-different-models), a later post that builds on this result.
- [The published trace dataset](https://smith.langchain.com/public/29393299-8f31-48bb-a949-5a1f5968a744/d?tab=2).
