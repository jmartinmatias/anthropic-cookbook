---
title: "New in Claude Managed Agents: dreaming, outcomes, and multiagent orchestration"
authors: "Anthropic"
publisher: Anthropic
date: 2026-05-19
url: https://claude.com/resources/articles/new-in-claude-managed-agents
kind: article
theme: persistent-agents
source: an/new-in-claude-managed-agents
read: full
---

# New in Claude Managed Agents: dreaming, outcomes, and multiagent orchestration

**In one line:** Anthropic added three hosted parts to its agent service: a background pass that cleans memory, a separate grader that checks work against your rubric, and a lead agent that can delegate to specialists.

## Abstract
This is a product announcement for Claude Managed Agents, the service in which Anthropic runs the agent loop for you. Dreaming, released as a research preview, reviews past sessions and curates memory between them. Outcomes lets you write a rubric that an independent grader applies, sending the agent back to work until the result passes. Multiagent orchestration gives a lead agent specialists with their own model, prompt and tools. Webhooks report when work is finished. Anthropic reports gains from outcomes in internal tests and quotes four customers, without describing the test sets.

## Problem
Teams with agents in production had three recurring gaps. An agent repeats mistakes because each session learns alone. An agent judges its own output too kindly, so a person has to read every attempt. Some jobs are too large for one agent to do well.

## What they did

### Dreaming
A scheduled process reads agent sessions and memory stores, extracts patterns and rewrites memory. It looks for things no single session can see: errors that recur, ways of working that several agents arrive at, preferences shared by a team. The announcement says you may let it update memory automatically or review the changes first. The division of labour is that memory captures what an agent learns during work, and dreaming refines it between sessions and across agents.

### Outcomes
You write a **rubric**, a description of what success looks like. The agent works toward it. A **grader** then assesses the output in its own context window, so it does not see the agent's reasoning and cannot be persuaded by it. If something fails, the grader says what must change and the agent makes another pass, without a person reading each attempt. Suggested uses are tasks that need complete coverage or close attention to detail, and subjective ones such as brand voice or visual guidelines. You can define an outcome, leave the agent running and receive a webhook at the end.

### Multiagent orchestration
A lead agent splits a job and hands parts to specialists. Each has its own model, prompt and tools. They run in parallel on a **shared filesystem** and add to the lead agent's context. Because events are persistent, every agent keeps its history and the lead can return to one in the middle of the work. The Claude Console shows which agent did what, in which order and why. The example is an incident investigation in which subagents go through deploy history, error logs, metrics and support tickets.

### How customers combined the parts
- **Harvey** (legal drafting) uses dreaming so that agents keep workarounds for file types and tool-specific patterns.
- **Netflix** (platform team) analyses logs from hundreds of builds in parallel batches and reports only the problems that recur.
- **Spiral by Every** (writing) uses a small Haiku model as the lead that takes requests and asks follow-up questions, and Opus subagents that write. Drafts are scored against editorial principles and the user's voice, both read from memory. Only drafts that pass are returned.
- **Wisedocs** (document quality checks) grades each review against its internal guidelines.

### Availability on the day
Dreaming needed an access request. Outcomes, multiagent orchestration and memory were in public beta.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Task success with outcomes | up to 10 points higher than a standard prompting loop | Anthropic internal testing, models and tasks not named |
| Word file (docx) generation | +8.4% task success | Anthropic internal benchmark |
| Slide file (pptx) generation | +10.1% task success | Anthropic internal benchmark |
| Task completion with dreaming | about 6x higher | Harvey's own tests, baseline not given |
| Review time | 50% faster | Wisedocs, customer statement |

The largest gains from outcomes were on the hardest problems, according to Anthropic.

## Limits
The page states no limits beyond the preview status of dreaming.

Our caution: every number comes from the vendor or a customer quoted by the vendor. "Up to" describes the best case, and the text does not say whether +8.4% and +10.1% are percentage points or relative changes. The sixfold figure has no starting value, so a very low baseline could explain it. No extra cost is given for grading loops, although each failed pass is paid work. The grader is a model too, and nothing is said about how often it is wrong.

A later page changes the picture in one respect. The Dreams documentation describes a job that you start through the API and that always writes to a separate store, leaving the original untouched. It does not mention a schedule or an automatic update.

## Use it
- Write the rubric before the run and give the check to a separate context that sees only the output and the rubric, for any unattended task whose quality you can describe.
- Require the checker to name the specific defect, so the next pass has something to fix, and set a maximum number of passes to limit cost.
- Store the quality criteria in memory or files that the checker reads and the working agent cannot change, when standards must hold across many runs.
- Consider an inexpensive model as the front agent and a stronger one for the hard step, when most messages are simple requests or clarifications.
- Split by independent evidence sources, such as logs, metrics and tickets, when you use several agents.
- Record your own completion rate before adding memory curation, or you will not be able to tell whether it helped.

## Quotes
> A separate grader evaluates the output against your criteria in its own context window, so it isn't influenced by the agent's reasoning.

> Memory lets each agent capture what it learns as it works. Dreaming refines that memory between sessions

## Related
- Dreams documentation: https://platform.claude.com/docs/en/managed-agents/dreams (note: docs-dreams)
- Define outcomes, documentation: https://platform.claude.com/docs/en/managed-agents/define-outcomes
- Multiagent documentation: https://platform.claude.com/docs/en/managed-agents/multi-agent
- Webhooks documentation: https://platform.claude.com/docs/en/managed-agents/webhooks
- Memory in Managed Agents: https://claude.com/resources/articles/claude-managed-agents-memory
- Harness design for long-running apps, which tests the idea of a separate evaluator in detail (not linked from this page): https://www.anthropic.com/research/harness-design-long-running-apps (note: harness-design-long-running-apps)
