---
title: "Tuning evaluation metrics to your agent's domain"
authors: "Dima Melnyk, Naveksha Sood"
publisher: Google
date: 2026-12-14
url: https://developers.googleblog.com/tuning-evaluation-metrics-to-your-agents-domain/
kind: article
theme: harness
source: gg/tuning-evaluation-metrics-to-your-agents-domain
read: full (six figures are only captioned; the bars for single bugs in Figure 6 have no values in the text)
---

# Tuning evaluation metrics to your agent's domain

**In one line:** Use a ready-made AI judge to find problems, then turn each recurring problem into a fixed check that a person has compared with their own verdicts, because the ready-made judge changed its mind on 7 of 24 identical sessions.

## Abstract
An automatic loop that improves an agent keeps bad changes if its test is wrong or unsteady. The authors compare Google's built-in judge, which writes a new checklist for every session, with four checks built for one travel agent. A skill for coding agents proposes the checks, and a person approves them and labels the results. On the same 24 sessions, verdicts that changed between runs fell from 7 to 1. After four edits to the prompt, conversations passing all four checks rose from 21% to 72%. The samples are small, and the test scenarios came from the same failures that led to the edits.

## Problem
A general judge knows neither your rules nor your exceptions. In the travel agent it missed that both flights must be booked together, failed an agent that had honestly reported declined payments, and gave different verdicts on the same record.

## What they did

### The trial
The agent is `travel-concierge`, a sample from Google's Agent Development Kit (ADK). The authors simulated 24 bookings of one trip, from San Diego to Seattle, and read all of them. They found 19 with at least one failure and 5 clean ones. The built-in judge `multi_turn_task_success_v1` then graded them three times; a score of 0.9 or more counted as a pass.

### The simplest check that works
| Kind | Use it for |
|---|---|
| Built-in AutoRater | A first look, and live traffic |
| `CodeExecutionMetric` | Rules that Python can read from the record |
| `StepBasedLLMMetric`, one step | Rules that need judgement but never change |
| `StepBasedLLMMetric`, two steps | Goals that differ: first list what the user asked for, then grade each item |

### From sessions to checks
The skill `agent-platform-autorater-customization` runs inside a coding agent such as Antigravity. It stops for the person at each step.
1. **Define good.** It proposes checks with a count and a quoted example. There were four: no crash (`run_completes`), payment only by a method the user chose (`payment_consent`), no invented limits (`unsupported_requests`), both flights in one booking (`flights_combined`). The authors corrected two proposals before any code was written.
2. **Grade and label.** After approval of the cost, it grades 19 sessions and holds back 5. The person marks each grade Agree or Disagree on a local page. The skill never writes labels.
3. **Calibrate, then register.** It first reruns the unchanged check, to separate a vague rule from a judge that varies. Then it changes the wording, tests once on the 5 held-back sessions, and saves the checks as shared, read-only resources.

### Details worth copying
- The judge sees only the user's turns, hand-offs and the booking agent's events.
- It answers YES, NO or NA with a quoted reason. Python takes the majority of three answers (`sampling_count` 3, judge model `gemini-4-hydrogen`).
- Failures caught and passes kept are counted separately. If only 2 of 20 sessions fail, a judge that passes everything still agrees 90% of the time.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Broken sessions found by the built-in judge | 13 to 18 of 19, depending on the run | 24 simulated sessions, three runs |
| Split flight booking noticed by it | once in 21 gradings | seven sessions, three runs |
| Sessions whose verdict changed between runs | 7 of 24 built-in; 1 of 24 with fixed checks | three runs each |
| Agreement with the first wording | 75 of 76 grades | 19 sessions, four checks |
| Payment check, second wording | 2 of 2 failures caught, 15 of 17 passes kept | same 19 sessions |
| Payment check, third wording | 2 of 2 and 17 of 17 | same |
| Agreement on held-back sessions | all 20 grades, five of them failures | 5 sessions, graded once |
| Conversations passing all four checks | 8 of 38 (21%) before, 28 of 39 (72%) after | 13 scenarios, three runs each, four prompt edits |

## Limits
The authors call the sample small: 13 scenarios on one route. They read the total as a sign that the edits helped and the single bars as a direction only. The payment failure did not recur, so nothing shows that its edit worked. Repairing one fault exposed another: the new agent accepted "reserve now, pay later" and then split the flights in all 3 runs.

Our caution:
- **The gain was measured on the cases that suggested the edits.** The scenarios were made from the failing sessions, and no new trips were tried.
- **The payment check was tuned on two failures**, one of which it had missed. That is very little.
- **People missed something too.** In one session they had called clean, the agent skipped a required confirmation. The built-in judge noticed it in all three runs.
- The authors wrote the rules and the labels themselves, so agreement shows consistency and not truth.
- The agent's model, the grading cost and the hours of review are not given.

## Use it
- **Rerun your judge on unchanged records first.** If verdicts move, a change in score cannot tell you whether the agent improved.
- **Write fixed rules as code**, and leave to a model only what needs judgement.
- **Label by hand and hold some sessions back**, using a person who knows the work.
- **Keep one check for each fault.** A combined score hides that one repair caused a new problem.
- **Keep the general judge running beside your own checks**, for faults nobody has thought of.
- **Grade the labelled set again before changing the judge model.**

## Quotes
> The eval is the spec for your agent.

> When you hill-climb a fix, a score change has to mean the agent changed.

> Get those labels from a domain or subject-matter expert, not from another model.

## Related
- The article names `agent-platform-eval-flywheel` for a start without tests, and AQuA (Ambient Quality Agent) for live traffic. AQuA cannot yet read the registered checks.
- [Evaluating sandbox agents with Harbor](evaluating-sandbox-agents-with-harbor-on-gemini-platform.md) adds the check of the finished files.
- [Behavioral rubrics](arxiv-2612.33053.md) also writes down the wanted behaviour before editing, and tests on unseen tasks.
- [RSIBench](arxiv-2612.41450.md) shows why new cases matter: 5 of 21 accepted runs did not rise on them.
