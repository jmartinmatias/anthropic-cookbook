---
title: "Deep Agents v0.7"
authors: "Sydney Runkle"
publisher: LangChain
date: 2026-07-29
url: https://www.langchain.com/blog/deep-agents-v0-7
kind: article
theme: harness
source: lc/deep-agents-v0-7
read: full
---

# Deep Agents v0.7

**In one line:** Cutting 65% of the harness's own prompt text, including the planning tool, left measured performance steady, so old harness instructions should be removed and tested again as models improve.

## Abstract
Deep Agents is LangChain's open source agent harness. This release post asks whether the prompt text a harness adds by itself still helps current models. The team removed the built-in system prompt, shortened the built-in tool descriptions by 43%, and made the to-do list tool optional. Together these cut the fixed input per turn from about 6,000 tokens to about 2,000. They compared the new version with v0.6.12 on autonomous, conversational and long-context tasks with four models: reward held steady, and tokens and cost generally fell. One model, `claude-sonnet-4-6`, cost more. The release also lets users replace any default middleware, and it changes several file tools. Every reward difference is within statistical noise, so the evidence supports "no visible loss" and not "better".

## Problem
A harness assembles the prompt, but advice about good prompts changes with each model generation. The post notes that OpenAI, Anthropic and Google have all rewritten their prompting guides. It also cites Anthropic's report of removing over 80% of Claude Code's system prompt for Opus 5 and Fable 5 with no measurable drop in coding evaluations. A harness that never removes text keeps paying for instructions that models no longer need.

Users had a second problem. There was no supported way to change the default middleware, meaning the code that Deep Agents runs around each model and tool call. They asked to override the filesystem middleware, the summarisation thresholds and the base prompt.

## What they did

### Three cuts to the fixed prompt
1. **Built-in system prompt removed.** It held general guidelines and prose about tool use (pull request 4859).
2. **Tool descriptions shortened by 43%** (pull request 5009).
3. **To-do list made optional.** `create_deep_agent` no longer includes `TodoListMiddleware`, which adds the `write_todos` tool and a planning prompt (pull request 4929).

Two ideas from Anthropic's guide matched what the team saw. A clear tool schema teaches use better than examples, which can narrow what a model tries. Stating a rule in both the system prompt and the tool description adds nothing useful.

### How they tested it
The new version ran against v0.6.12 on three categories of benchmark:
- **autonomous:** complete tasks such as coding and data analysis;
- **conversational:** many turns with a simulated user;
- **long-context:** finding and reasoning over information in long inputs.

Four models were used: `claude-opus-4-8`, `claude-sonnet-4-6`, `gemini-3.6-flash` and `gpt-5.6-luna`. The benchmark names and the full table are in a linked report, not in this post.

### When to put the to-do list back
A separate test on three models found slightly better rewards and lower cost without it. The post still recommends it in three cases: long tasks with many steps, less capable models, and interfaces that show the plan to a user. The line is `middleware=[TodoListMiddleware()]`.

### Replacing default middleware
Pass an instance in `middleware=` whose `.name` equals the name of a default, and it takes that default's place. Earlier versions raised an error about a duplicate (pull request 4251).

The example is `SummarizationMiddleware`, which replaces old conversation with a summary. By default it runs once the conversation passes 85% of the context window, with a generic prompt. The post shows three settings to change:
- `model`: a different, possibly cheaper, model writes the summary;
- `trigger=("fraction", 0.5)`: summarise at half of the window, before quality drops;
- `summary_prompt`: for example, ask that file paths and decisions are kept word for word.

The same method applies to other defaults, such as how long a prompt cache lives.

### File tools
- `write_file` overwrites an existing file instead of returning an error (4109).
- `read_file` with pages now reports total lines, remaining lines and the next offset (4540).
- `grep` and `glob` return partial results with a `truncated` flag on large trees instead of hanging. `grep` also stops at 1,000 matches, streams its output and can show context lines (4063, 4570, 4706).

### Changes that break older code
- `TodoListMiddleware` must be added explicitly.
- Backend factories, deprecated in v0.5, are gone. Pass a concrete `BackendProtocol` instance, meaning the object that decides where files are stored (4541).
- A `delete` tool is now among the default file tools. `FilesystemMiddleware` accepts a list of allowed tools, so it can be left out (4325, 4698).

## Results

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Fixed input per turn (built-in prompt, tools, middleware) | 65% less, about 6k down to about 2k tokens | Default agent |
| Length of built-in tool descriptions | 43% shorter | Deep Agents built-in tools |
| Tokens, cost and reward | Tokens down 34%, cost down 15%, reward up 4% | gpt-5.6-luna, three categories |
| Reward, all models | Confidence intervals include zero for every model | Four models, three categories |
| Clear token reductions | Only Luna and Opus; a clear cost reduction only for Luna | gpt-5.6-luna, claude-opus-4-8 |
| Cost | Significant increase, mostly from two hard autonomous tasks | claude-sonnet-4-6 |

## Limits
The post says openly that no reward change is statistically clear and that one model became more expensive. It keeps the to-do list for weaker models and very long tasks.

**Our caution:** LangChain tested its own release, and the post gives neither sample sizes nor benchmark names. The three cuts were tested together, except the to-do list, so the share of each is unknown. A confidence interval that includes zero does not prove that nothing was lost. All four are commercial hosted models, so the result should not be carried over to small local ones; the post itself says that less capable models need more support. This post revises "Improving Deep Agents with harness engineering" (February 2026), which raised a score by adding planning and verification text, although that work tuned one model for one benchmark. The current Deep Agents documentation shows further changes after v0.7, such as a longer default page for `read_file`.

## Use it
- Measure the tokens your harness sends before the user says anything, and delete one block at a time while an evaluation set runs. Apply this at each model upgrade.
- Keep each rule in one place, either the system prompt or the tool description. This applies to every tool you own.
- Drop the planning tool by default, then add it for weaker models, long tasks, or a visible progress list.
- Trigger summarisation well before the limit, and tell the summariser to keep paths and decisions exactly. Use this for coding and research runs.
- Return partial search results with a flag that says they are cut, and give the next offset. This applies to any tool that reads files or lists.

## Quotes
> Assembling that prompt well is the harness's job.

> Reward confidence intervals span zero for every model.

## Related
- [The new rules of context engineering for Claude 5 generation models](https://claude.com/blog/the-new-rules-of-context-engineering-for-claude-5-generation-models), Anthropic.
- [How we benchmark Deep Agents](https://www.langchain.com/blog/how-we-benchmark-deep-agents), the evaluation suite.
- [Pull request 4929](https://github.com/langchain-ai/deepagents/pull/4929), the to-do list experiment, and [pull request 5009](https://github.com/langchain-ai/deepagents/pull/5009), the shorter descriptions.
- [Release notes for v0.7.0](https://docs.langchain.com/oss/python/releases/changelog#jul-24-2026).
- [Escaping the dumb zone with RLMs](https://random.qmx.me/posts/2026/01/14/escaping-the-dumb-zone-with-rlms/), cited for loss of quality in long contexts.
