---
title: "Tuning Deep Agents to Work Well with Different Models"
authors: "Vivek Trivedy, Mason Daugherty"
publisher: LangChain
date: 2026-04-29
url: https://www.langchain.com/blog/tuning-deep-agents-different-models
kind: article
theme: harness
source: lc/tuning-deep-agents-different-models
read: full
---

# Tuning Deep Agents to Work Well with Different Models

**In one line:** The same harness should not serve every model: following each maker's prompting guide in a per-model profile raised scores by 10 to 20 points on hard tasks from tau2-bench.

## Abstract
Deep Agents, LangChain's open source harness, used one set of prompts, tools and middleware for every model. The authors asked how much a model gains when those parts follow its own maker's prompting guide. They built harness profiles, which are small sets of overrides selected by model or provider name. On a selected group of hard tau2-bench tasks, GPT 5.3 Codex rose from 33% to 53% and Claude Opus 4.7 from 43% to 53%. The Codex profile changed tool names, the edit tool and the prompt, while the Opus profile changed only the prompt. The main limit is the test itself: a chosen subset of unstated size, run by the vendor. Profiles for OpenAI, Anthropic and Google models ship with the library, but the post gives no Google result.

## Problem
Builders could swap models, add tools and extend the system prompt, but the base prompts, tools and middleware were fixed. Two facts made that costly.

First, the makers' guides disagree. OpenAI's Codex guide asks for specific tools by name, `apply_patch` and `shell_command`. Anthropic's guide uses other conventions, and even the move from Opus 4.6 to 4.7 calls for prompt changes. Second, public leaderboards show the same model scoring very differently in different harnesses. The post says that Claude Code ranks last among the Opus 4.6 entries on Terminal-Bench 2.0. It also recalls LangChain's own earlier gain with `gpt-5.2-codex` from harness changes alone.

## What they did

### The harness profile
A harness profile is a declarative layer that overrides only the parts that differ per model:
- the start or the end of the system prompt;
- which tools are included and what they are called;
- which middleware runs;
- how subagents are configured;
- skills.

You register a profile for one model or a whole provider. `create_deep_agent` then applies it when that model is chosen, so the code that creates the agent stays the same.

### Registering one in Python
`register_harness_profile` takes a key such as `openai:gpt-5.4` and a `HarnessProfile`. The example sets:
- `system_prompt_suffix`, a short instruction about answer length;
- `excluded_tools`, here `execute`, the shell tool;
- `excluded_middleware`, here `SummarizationMiddleware`.

### Registering one in YAML
The same fields work in a file, for example `openai.yaml`. The post also shows `base_system_prompt`, a full import path to exclude your own middleware, and `general_purpose_subagent` with `enabled: false` to switch off the default helper agent. Profiles can also be packaged as plugins through Python entry points. Precedence and merging rules are left to the documentation.

### What the Codex profile changes
- **Edit tool:** the default `edit_file` is replaced by `apply_patch`, the patch format that OpenAI recommends for these models.
- **Shell tool:** `execute` is presented to the model as `shell_command`.
- **Prompt:** new text on planning and tool calls. It tells the model to work out all needed files and resources first, and then send independent reads and searches together in parallel.

### What the Opus profile changes
Only the prompt changes, through two tagged blocks:
- one, `tool_result_reflection`, asks the model to judge the quality of tool results and plan before the next action;
- the other, `tool_usage`, asks it to look at files, tests and system output directly instead of relying on memory, for example to run tests before saying that they pass.

### How it was tested
tau2-bench checks tool use over many turns together with following instructions. The authors chose harder tasks that top models do not already solve, so that harness changes would be visible. They compared the generic harness with the profile for each model.

## Results

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Score, generic harness | 33% | GPT 5.3 Codex, chosen hard subset of tau2-bench |
| Score, with its profile | 53% | GPT 5.3 Codex, same subset |
| Score, generic harness | 43% | Claude Opus 4.7, same subset |
| Score, with its profile | 53% | Claude Opus 4.7, same subset |
| Earlier harness-only gain, repeated here | 52.8% to 66.5% | gpt-5.2-codex, Terminal-Bench 2.0 |

## Limits
The authors say that the task set is a curated, harder subset. They present profiles as a tool to manage, version and compare configurations, and not as a finished answer for every model.

**Our caution:** LangChain measured its own feature. The post gives no number of tasks, no repeated runs and no error range, and does not say whether the profiles were adjusted on the same tasks. The Codex profile changed tools and prompt together, so the effect of each is unknown. Google profiles are included without a score. Later pages revise the details. "Deep Agents v0.7" (July 2026) removed the hidden base system prompt and shortened tool descriptions, so the generic harness measured here no longer exists. It also added in-place replacement of a default middleware, which is a better fit when you only want other thresholds. The current documentation adds a restriction: `FilesystemMiddleware` cannot be removed with `excluded_middleware`; you hide its tools with `excluded_tools` instead.

## Use it
- Keep model-specific prompt text, tool names and tool choices in one file per model, outside the agent's main code. Apply this as soon as you support two models.
- Read the maker's prompting guide when you adopt a model, and copy its tool names and edit format first. It matters most for models trained with a specific tool.
- Add an instruction to batch independent reads into parallel calls for models that call tools one at a time.
- Add an instruction to look before claiming, for files, tests and symbols, when traces show statements made from memory.
- Compare harnesses on tasks your model currently fails. Tasks it already solves will not show a difference.

## Quotes
> A single harness can't be optimal for every model.

> Active investigation with tools is the default mode of working, not a fallback.

## Related
- [Improving Deep Agents with harness engineering](https://www.langchain.com/blog/improving-deep-agents-with-harness-engineering), LangChain.
- [Codex prompting guide](https://developers.openai.com/cookbook/examples/gpt-5/codex_prompting_guide), OpenAI.
- [Claude prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices), Anthropic.
- [tau2-bench](https://github.com/sierra-research/tau2-bench), Sierra Research.
- [Profiles documentation](https://docs.langchain.com/oss/python/deepagents/profiles), LangChain, for all fields and merging rules.
- [Terminal-Bench 2.0 leaderboard, Opus 4.6 entries](https://www.tbench.ai/leaderboard/terminal-bench/2.0?models=Claude+Opus+4.6).
