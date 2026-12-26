---
title: "Shell + Skills + Compaction: Tips for long-running agents that do real work"
authors: "Charlie Guo"
publisher: OpenAI
date: 2026-02-11
url: https://developers.openai.com/blog/skills-shell-tips
kind: article
theme: harness
source: oa/skills-shell-tips
read: full article (the site's navigation menus before it were skipped)
---

# Shell + Skills + Compaction: Tips for long-running agents that do real work

**In one line:** Put procedures and templates in skills, write each skill's description as a rule for when to use it and when not to, and give a container network access only to the few addresses that one job needs.

## Abstract
OpenAI released three parts for long agent runs in February 2026: skills, an improved shell tool with hosted containers, and automatic compaction of the history. This post skips the reference material and gives ten tips and three patterns for using them together. The advice comes from OpenAI's work on Codex and internal agents, and from Glean, an early customer. The most useful finding is a negative one: adding skills first made Glean's agent choose correctly less often, until the descriptions said when not to use each skill. The main limit is the evidence. All measured results come from one customer, without sample sizes or test details.

## Problem
Agents are moving from single answers to work that lasts: reading large data sets, changing files, building applications. Their system prompts fill up with procedures and examples, their runs reach the limit of the context window, and they need a real machine to work on.

## What they did

### The three parts
- **Skill:** a folder with a `SKILL.md` file, which has a short header and instructions. The model sees only the name, description and path, and opens the file when it decides to use the skill.
- **Shell tool:** a terminal for the model, in a container hosted by OpenAI or on your own machine. The way of calling it is the same in both.
- **Compaction:** replacing older history with a shorter version. It can run by itself during a response once the context passes a threshold, or on request through `/responses/compact`.

### Tips on skills
1. **Write the description as a routing rule.** It should say when to use the skill, when not to, and what comes out. A short "use when / don't use when" block with concrete inputs, tools and files works well.
2. **Add negative examples.** List cases in which the skill is wrong and what to do instead, above all when several skills look alike.
3. **Move templates and worked examples from the system prompt into the skill.** They then cost tokens only when the skill is opened.
4. **Name the skill in the prompt when a production job must use it.** By default the model decides.

### Tips on long runs
- Reuse one container across steps, so that installed packages, cached files and partial results stay available.
- Pass `previous_response_id` to stay in the same thread.
- Plan for compaction from the start and do not treat it as an emergency measure.
- Write results to `/mnt/data`, the agreed place for files that you or a later step will collect.

### Tips on network access and secrets
- Skills combined with open network access are named as a high-risk route for data theft. The suggested default is to allow skills and shell, and to open the network only per request, for a narrow task, with a minimal list.
- Two lists apply. An administrator sets the list for the organisation. The `network_policy` of each request must be a subset of it, or the request fails.
- With `domain_secrets`, the model sees a placeholder such as `$API_KEY`. A helper process outside its view inserts the real value, and only for approved addresses.
- Treat everything a tool returns as untrusted.

### Local first, hosted later
The post recommends starting on your own machine for quick changes and easy debugging, then moving to hosted containers for repeatable, isolated runs. In local mode your program runs each `shell_call` and returns a `shell_call_output`. The skills stay the same.

### Three patterns
- **Install, fetch, write.** The agent installs libraries, gets data and leaves one file. That file is a clear point for a person to review.
- **Skill plus shell.** Once a shell job works, its steps, checks and templates move into a skill, so that the result does not drift with the prompt.
- **Skills as company procedures.** Glean uses them for account planning, sorting escalations and on-brand writing, where a task needs several tools in the right order.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Correct triggering after skills were added | down about 20% at first, then recovered with negative examples and edge cases | Glean, targeted evals; model and size not given |
| Accuracy with a Salesforce skill | 73% to 85% | Glean, its own eval; model and size not given |
| Time to first token with that skill | 18.1% lower | Glean, same |

Glean also credits templates inside skills with some of its largest quality and speed gains in production, without a figure.

## Limits
The author admits that skills can lower correct triggering at first, and that skills with network access are risky. No other limits are stated.

Our caution:
- **This is a vendor writing about its own new product**, with one customer as evidence. It leaves out sample sizes, the model, the comparison set-up, prices and any case where the parts failed.
- The Salesforce gain came with several changes at once: routing, negative examples and embedded templates. The post does not separate them.
- The post says automatic compaction means never reaching the context limit. It does not say what the summary loses or how to notice a loss.
- Telling the model to use a skill is called deterministic. It is still an instruction the model can fail to follow. OpenAI's later guide says only "more deterministic".
- Templates are free only until the skill is opened. After that they are part of the history and are read again on each call (our reading).

## Use it
- **Rewrite skill descriptions as rules** with at least one "do not use" case, whenever two skills could match the same request.
- **Measure triggering before and after adding a skill**, with requests that should and should not start it. A drop is easy to miss if you test only the skill's own task.
- **Move long templates out of the system prompt** when most requests do not need them.
- **Set the network list per request**, starting from empty, and keep credentials in a proxy or in `domain_secrets`.
- **End each job with a file in a fixed folder** when a person or another step has to check it.
- **Keep your own log of the run** before relying on automatic compaction for work that must not lose details.

## Quotes
> making skills available can initially reduce correct triggering

> tools write to disk, models reason over disk, developers retrieve from disk

> Use compaction as a default long-run primitive, not an emergency fallback.

## Related
- [Responses API for long runs](docs-responses-long-runs.md): the reference pages for the same features, read ten months later. They add that skills rank as user input and that the compacted item cannot be read by people.
- [Rethinking skills and prompts for GPT-6 Astra](rethinking-skills-and-prompts-for-gpt-6-astra.md), OpenAI's later advice, pulls the other way in part: keep descriptions as short as possible and drop detailed recipes.
- [Testing Agent Skills with Evals](eval-skills.md) supplies the test this post skips, including prompts that must not start the skill.
- [How Much of a Harness](arxiv-2609.40303.md) disagrees on benefit: eight added skills gave no significant gain in its machine-learning tasks.
- [MiniMax Code](arxiv-2612.13801.md) tested compaction: starting earlier saved cost, but the better score came from letting the agent search the old transcript.
- [Self-Induced Livelock](../persistent-agents/arxiv-2612.29384.md) shows that automatic compaction can trap an agent in an endless loop.
- [How we contain Claude](how-we-contain-claude.md) adds a warning about allow lists: an approved address was itself used to carry files out, with an attacker's key.
