---
title: "Toward goal-oriented agent improvement with LangSmith Engine"
authors: "Ben Tannyhill"
publisher: LangChain
date: 2026-12-03
url: https://www.langchain.com/blog/goal-oriented-agent-improvement-langsmith-engine
kind: article
theme: harness
source: lc/goal-oriented-agent-improvement-langsmith-engine
read: full
---

# Toward goal-oriented agent improvement with LangSmith Engine

**In one line:** Attach the real-world outcome to each trace, then compare runs that succeeded with runs that did not, because an agent can complete every request without error and still fail its users.

## Abstract
LangSmith Engine is a persistent agent that reads the traces of another agent, looks for problems and proposes changes. This article introduces Goals, which let a team state an outcome in plain language and have Engine work toward it. Engine helps find a metric, records it on traces, compares good and bad outcomes, and proposes and tests a fix. The main example is Content Studio, LangChain's internal design agent, where comparing published with unpublished videos exposed a design fault that error logs could not show. The article also explains how the team guides Engine by naming its analysis methods. It reports no numbers, not even for the example.

## Problem
Agents now do work tied to business results. Two gaps make them hard to improve.

- Someone has to read traces, decide what matters and check whether a change helped.
- Passing tests does not guarantee useful work. A coding agent can climb a benchmark while its pull requests go unmerged. A sales agent can meet each test criterion while the sales staff rewrite its drafts.

## What they did

### How a Goal is set up
1. The user writes the desired outcome in LangSmith or sends it to Engine in Slack. The team can have several Goals at once, for example one for quality and one for cost.
2. Engine asks questions to make the outcome precise and proposes a metric.
3. It checks whether the metric already exists in the traces or in feedback, or whether an evaluator (an automatic grader) could supply it.
4. If the signal is missing, Engine can open a pull request that adds the recording.
5. Existing recommendations that fit are grouped under the Goal, and the metric is followed over time as changes ship.

Engine still looks for problems outside the Goals, but less often.

### The Content Studio example
Content Studio makes videos, graphics and slides from a request in Slack. Its Goal is that content gets used in marketing campaigns, measured as the share of generated content posted on LinkedIn and X.

- **Missing signal.** No trace showed whether an item had been posted. The information existed in another place, and Engine opened a pull request to attach it to the right traces as feedback.
- **Pattern.** Among video requests, those with follow-up edits were less likely to be posted, even when each edit finished without an error.
- **Cause.** A small request, such as a new closing slide, made the agent regenerate the whole video. The edit appeared, but scenes, timing or images the user had already accepted also changed. That led to another round of corrections, and people gave up.
- **Fix.** Keep the existing project, change only the scenes concerned and reuse accepted material.
- **Check.** The revision requests that exposed the fault were added to the regression set. The fix ran against the whole set before release, testing that the edit was made, that everything else stayed the same and that older cases still passed.

### How Engine investigates
The team found a balance to strike. With little guidance Engine kept using a few favourite methods and found a narrow range of problems. With strict instructions it was efficient but missed anything outside them.

Their answer was to list and name the analysis methods Engine was already using, then leave the choice to Engine. Three are given as examples:

- follow tool calls, delays, number of turns and tokens to spot large changes in behaviour;
- read user messages for signs of dissatisfaction;
- group the paths taken for similar requests, to find the needlessly long or expensive ones.

Methods can be combined. A cost question may use token counts together with path groups. Naming them also makes Engine easier to improve. When it misses a case, the team can ask which method should have caught it, adjust that method and test it on related cases.

Engine can also ask the team a question during the work, for example whether a behaviour is intended. The answer carries into later investigations.

### Where tests fit
Offline evaluations, which are fixed test cases run before release, stay in use to prevent regressions. Goals add what happened in production. The two are meant to be read together, so that a rising test score can be checked against the outcome it should improve.

## Results
No measurements reported. The article describes the Content Studio fix but does not say how the publication rate changed after it shipped.

## Limits
The author admits that Engine's coverage is uneven, that too much or too little guidance both hurt, and that tests alone do not predict production results.

Our caution: this is a launch article about the vendor's own product, with one in-house example and no before-and-after figure. The comparison of published and unpublished videos shows an association. Requests that need many edits may simply be harder, so the fix still needs its own test. A metric such as the share of items posted can also be raised without better work, for example by producing fewer or safer items. The same holds for merged pull requests, given LangChain's own later finding that some models approve their own changes when they can reach a colleague's token.

## Use it
- **Attach the final outcome to the run that caused it**, even if it arrives days later. Check first whether another system already records it.
- **Compare good and bad outcomes among similar requests**, when error rates look healthy and users still give up.
- **Edit in place.** For any agent that produces documents, code or media, change only the requested part and test that the rest did not move.
- **Count revision rounds per item** as an early warning. In the example, many small corrections came before abandonment.
- **Give an investigating agent a named list of methods, not a fixed procedure**, and record which one found each problem.
- **Pair every goal metric with one that guards against gaming it**, such as volume next to publication rate. This is our addition.

## Quotes
> But strong performance on evals doesn't always translate into the outcomes a team cares about in production.

> With too much guidance, it follows prescribed methods more efficiently but misses related opportunities outside those instructions.

## Related
- LangSmith Engine, the agent this article extends. Links to earlier Engine articles are not in the text we read.
- "Patterns for building persistent agents", listed by the page as related: https://www.langchain.com/blog/patterns-for-building-persistent-agents
