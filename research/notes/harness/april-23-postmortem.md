---
title: "An update on recent Claude Code quality reports"
authors: "Anthropic"
publisher: Anthropic
date: 2026-04-23
url: https://www.anthropic.com/research/april-23-postmortem
kind: article
theme: harness
source: an/april-23-postmortem
read: full
---

# An update on recent Claude Code quality reports

**In one line:** Three small harness changes (a lower effort default, a cache optimisation with a bug and one sentence in the system prompt) made Claude Code noticeably worse while the model itself had not changed.

## Abstract
Users reported for weeks that Claude Code had become less capable. Anthropic traced this to three separate changes in the software around the model, in March and April 2026. Each reached different users at a different time, so together they looked like a general, irregular decline. One change was a deliberate choice that users disliked, one was a bug that deleted the agent's earlier reasoning on every turn, and one was an instruction to write less. Reviews, tests and internal use did not catch them. All were reversed by 20 April, in version 2.1.116. The page is an account of causes with little measurement, and is valuable because it shows how a harness can fail silently.

## Problem
Claude Code, the Claude Agent SDK and Claude Cowork were affected, and the API was not. Early reports in March could not be told apart from normal variation in feedback. Neither internal use nor the existing evals reproduced the complaints at first.

## What they did

### Timeline

| Change | Introduced | Reversed | Models affected |
|---|---|---|---|
| Default reasoning effort from high to medium | 4 March | 7 April | Sonnet 4.6, Opus 4.6 |
| Older thinking cleared after an idle hour, with a bug | 26 March | 10 April (v2.1.101) | Sonnet 4.6, Opus 4.6 |
| System prompt line limiting length | 16 April | 20 April | Sonnet 4.6, Opus 4.6, Opus 4.7 |

### Cause 1: a lower default effort
Effort sets how long the model thinks. On high, Opus 4.6 sometimes thought so long that the interface seemed frozen. Internal tests showed medium effort to be slightly less capable and much faster for most tasks, so it became the default, with a notice in the product. Users noticed the loss. Start-up messages and an effort selector did not help, because most people never change a default. After the reversal the default is `xhigh` for Opus 4.7 and `high` for other models.

### Cause 2: reasoning deleted on every turn
Normally the agent's earlier reasoning stays in the conversation, so it can see why it made an edit. The API also keeps a prompt cache, which makes repeated input cheaper and expires after a period without use. The idea was reasonable: when a session has been idle for more than an hour the cache is lost anyway, so old thinking can be cleared once to make resuming cheaper. It used the API header `clear_thinking_20251015` with `keep:1`, which keeps only the latest block of reasoning.

The bug was that the setting stayed on for the rest of the session. Every later request deleted all but the last block. If the user wrote while a tool was in use, even the reasoning of the current turn was lost. The agent went on working without knowing why it had chosen its course, which appeared as forgetfulness, repetition and strange tool choices. Each deletion also changed the input and so missed the cache, which probably explains the reports that usage limits ran out too quickly.

**Why nobody saw it.** The change passed human and automated code reviews, unit tests, end-to-end tests, automated verification and internal use. It appeared only in sessions that had been idle. Two unrelated experiments, one of which changed how thinking is displayed, hid it further. Finding the cause took more than a week.

### Cause 3: one sentence about length
Opus 4.7 writes more than its predecessor. Among other measures, the team added a sentence to the system prompt with word limits for text between tool calls and for final answers (quoted below). Several weeks of internal testing showed no loss. Later the team removed prompt lines one by one and used a broader set of evals, and one of these showed a drop.

### What changed afterwards
- More staff use exactly the public version, not a test version.
- Every system prompt change runs a broad set of evals for each model, and the effect of each line is studied by removing it.
- Changes meant for one model are limited to that model, and `CLAUDE.md` now says so.
- Changes that could cost capability get a waiting period, more evals and a gradual release.
- Code reviews receive the other relevant repositories as context.
- Usage limits were reset for all subscribers.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Effect of the length sentence | 3% drop | one eval, for both Opus 4.6 and Opus 4.7 |
| Code review repeated on the faulty changes, with all repositories | Opus 4.7 found the bug, Opus 4.6 did not | the pull requests that caused it |

By the dates given, the effort default lasted 34 days, the thinking bug 15 days and the length sentence 4 days. The effect of the first two on quality is not quantified.

## Limits
- The company admits that its evals did not reproduce the problem at first and that internal versions differed from the public one.
- It does not say how many sessions were affected.

Our caution: this is the vendor's own account. The eval with the 3% drop is not named, and only one of a broader set showed it, so the size of the effect in real use is unknown. The review by Opus 4.7 was done with hindsight and with extra context, so it does not show that the bug would have been found in advance.

**How it relates to other pages.** Three weeks earlier, on 2 April, Anthropic's article on harness patterns recommended removing old tool results and thinking blocks as context becomes stale. This case shows the risk: removing reasoning is not a neutral saving. The effort lesson has a parallel in the interview with Block, which benchmarks every model at every effort level.

## Use it
- Treat each prompt line, default and context rule as a release: version it, test it per model and be able to reverse it alone.
- Test resumed sessions as their own case, with an idle gap longer than the cache lifetime and several turns after the resume. Agents that sleep between runs are always in this case.
- Keep the agent's reasons for its actions when you trim context, or write them to a file first.
- Log which harness version, effort level and prompt each run used, so that quality reports can be sorted by change.
- Watch the cache hit rate. A sudden fall can reveal a context bug before quality reports arrive.
- Remove prompt lines one at a time with a broad eval set, because a narrow set can show no effect.

## Quotes
> Length limits: keep text between tool calls to ≤25 words. Keep final responses to ≤100 words unless the task requires more detail.

> Claude would continue executing, but increasingly without memory of why it had chosen to do what it was doing.

> neither our internal usage nor evals initially reproduced the issues identified

## Related
- Lessons from building Claude Code: prompt caching: https://claude.com/blog/lessons-from-building-claude-code-prompt-caching-is-everything
- Code Review documentation: https://code.claude.com/docs/en/code-review
- Claude Opus 4.7 announcement, on its longer answers: https://www.anthropic.com/news/claude-opus-4-7
- Agent harness design, three patterns, which recommends context editing (not linked from this page): https://claude.com/resources/articles/harnessing-claudes-intelligence (note: harnessing-claudes-intelligence)
