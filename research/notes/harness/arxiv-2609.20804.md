---
title: "An Empirical Study of Harness Design for Coding Agents"
authors: "Run-Ze Fan, Zihao Zhang, Simin Ma, Yebowen Hu, Shouju Wang, Kaiqiang Song, Fei Liu, Hamed Zamani, Xiaoyang Wang"
publisher: arXiv
date: 2026-09-17
url: https://arxiv.org/abs/2609.20804
kind: paper
theme: harness
source: ax/2609.20804
read: full, body and appendices (reference list only searched; prompt texts and charts are figures missing from the cached text)
---

# An Empirical Study of Harness Design for Coding Agents

**In one line:** Context management earns its place whenever the window can overflow, while a written plan and a set of file tools mainly rescue weak models; the strongest model tested did better and cheaper with only a shell.

## Abstract
The study asks which parts of a coding harness help, and for which model. The authors built a small harness, kept its loop fixed, and varied three parts: planning, the tool set, and context management. They ran four open models on 500 repository issues and 89 terminal tasks, 176 settings in all. Managing context mostly helps by preventing runs from dying when the window fills, so its value shrinks as the window grows. Shortening old tool results first and summarising only if needed was the cheapest policy at equal accuracy. Planning raised accuracy for the smallest model and mainly cut cost for the two strongest. A shell-only tool set was best for the largest model and very bad for two others on one benchmark. Each setting ran once per task, so small differences are not reliable.

## Problem
Studies usually compare whole harnesses. When one wins, nobody can say whether planning, tools or context handling did it, or whether the same part would help another model. Builders copy full designs without knowing which part their own model needs.

## What they did

### The fixed base
The harness is built on LangGraph. Each turn the model reasons, calls a tool and reads the result, for at most 300 steps. Harbor runs the task containers and the grading. Four supports stayed on in every run:
- a guard that rejects paths outside the project, including through symbolic links;
- a check that refuses to edit a file the agent has not read in this session, or that changed since;
- a fast Python check after each edit with `ruff`, `pyflakes` or a syntax test;
- stuck detection: a reminder after five identical calls in a row, and a stop after eight identical failing calls.

Tool results are cut at 24k characters, and up to eight read-only tools can run in parallel.

### Part 1: planning
With planning on, a system instruction, a first-turn reminder and an `update_plan` tool make the model keep a written plan. The current plan is added to each model input but never stored in the history. With planning off, all of this is removed.

### Part 2: the tool set
The full set is `read_file`, `write_file`, `edit_file`, `list_files`, `glob_files`, `grep_text`, `web_fetch` and `bash`. The shell-only set keeps `bash`. The change also removes the read-before-edit check and the automatic checks after edits, because those hang on the file tools. Web search is left out, since it could find the real fix.

### Part 3: context management
Three mechanisms are combined into five policies:

| Policy | Shorten old tool results | Keep originals readable through `recall_event` | Summarise old messages |
|---|---|---|---|
| T0 | no | no | no |
| T1 | yes | no | no |
| T2 | yes | yes | no |
| T3 | no | no | yes |
| T4 | yes | yes | yes |

T4 works in stages. At 0.6 of the usable window it replaces bulky old tool results with short stubs and saves the originals outside. At 0.85 it summarises the oldest events with a separate call to the same model. The system prompt, the task and the recent turns stay word for word. The recent part has a budget of 0.3 of the window and is never less than two turns. T1 to T3 act only at 0.85.

### Runs
- **Models:** Nemotron-3 at 30B, 120B and 550B, plus Mistral-Medium-3.5-128B, served with SGLang at temperature 0.
- **Benchmarks:** SWE-Bench Verified (500 Python issues) and Terminal-Bench 2.1 (89 command-line tasks).
- **Grid:** five policies at window budgets of 32k, 64k, 96k and 128k tokens. Planning and tools were each switched off once, only with T4 at 128k.
- **Test:** paired McNemar tests on the same tasks, with the false discovery rate held at 0.05.
- **Reading the runs:** GPT-5.5 labelled each step by purpose. Three people checked 200 runs and agreed with it about 94% of the time.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Runs lost to a full window with T0 | 78.7% at 32k, 8.7% at 128k; zero with any policy | SWE-Bench Verified |
| T0 against T4 at 64k | 29.40 to 63.40, significant | Nemotron 550B, SWE-Bench Verified |
| T0 against T4 at 128k | 59.8 to 65.8, significant | Nemotron 550B, SWE-Bench Verified |
| Same | 67.4 to 68.6, not significant | Mistral, SWE-Bench Verified |
| Cheapest of the four active policies | T4, in seven of eight model and benchmark pairs | averaged over window sizes |
| Adding `recall_event` to shortening | better in 15 comparisons, worse in 14; mean -0.36 points | 32 comparisons |
| Planning off, then on | 13.6 to 25.2, significant; cost $0.02 to $0.09 | Nemotron 30B, SWE-Bench Verified |
| Same | 46.6 to 44.0, not significant; $0.25 to $0.34 | Nemotron 120B, SWE-Bench Verified |
| Same | 67.8 to 65.8, not significant; $3.31 to $2.33 | Nemotron 550B, SWE-Bench Verified |
| Same | 69.0 to 68.6, not significant; $4.65 to $3.14 | Mistral, SWE-Bench Verified |
| Full tools, then shell only | 65.8 to 69.4, significant; cost $2.33 to $1.11 | Nemotron 550B, SWE-Bench Verified |
| Same | 44.94 to 50.56, not significant; $2.43 to $1.70 | Nemotron 550B, Terminal-Bench 2.1 |
| Same | 68.6 to 45.4, significant | Mistral, SWE-Bench Verified |
| Same | 37.08 to 43.82, not significant | Mistral, Terminal-Bench 2.1 |
| Same | 25.2 to 10.2, significant | Nemotron 30B, SWE-Bench Verified |

Averaged over the four models, managing context gained 35.7 points at 32k, 15.9 at 64k, 5.5 at 96k and 2.7 at 128k on SWE-Bench Verified. On Terminal-Bench 2.1 the gains were 9.5, 7.5, 4.8 and 2.8 points.

How the changes work, from the step labels:
- Context policies make runs longer but do not change what the agent does at each stage.
- Without a plan, the 30B model stops after a median of 5 turns, and 68.6% of its runs end with no edit. With a plan the median is 40 turns.
- For the 550B model a plan shortens the median run from 108 to 74 turns, mostly by cutting repeated checks after the edit.
- With only a shell, the 550B model writes larger edits and re-patches the same file less often. The 30B model instead keeps calling tools that no longer exist. Mistral ends 32.8% of its runs on issues without editing a file.

## Limits
The authors say each setting ran once per task, most Terminal-Bench differences are not significant, planning and tools were tested only with T4 at 128k, only one prompt per part was tried, and the shell-only change is a bundle. They warn that the crossover points should be checked again before use with other models.

Our caution:
- The abstract speaks of "weaker" and "stronger" models, but the accuracy gain from planning rests on the 30B model alone. The 120B model gained nothing, paid more on issues, and stopped without an edit more often (24.4% against 15.6%).
- "Strong models do well with only a shell" rests on one model. Mistral, close to it in score with full tools, lost 23.2 points on issues.
- None of the four is a leading closed model, so carrying this to such a model is a guess.
- Costs are tokens times list prices, and the text never mentions cached input. Shortening old messages breaks a provider's prompt cache, so the real saving from T4 could be smaller.
- Part of the work was done during internships at Zoom Video Communications.

## Use it
- **Add** a context policy before anything else if runs can reach the window limit. On repository issues it gave the 550B model a significant gain at every window size, the most consistent effect in the study.
- **Stage** it: shorten old tool results at about 0.6 of the window, summarise at about 0.85, and keep the recent turns intact.
- **Skip** a recall tool for shortened results unless your logs show the model asking for them; more than half of the settings never used it.
- **Treat** a plan tool as a cost control on strong models and as a support on small ones, and measure turns as well as accuracy.
- **Try** a shell-only set on your own tasks before writing more tools, and check the share of runs that end without an edit.
- **Keep** the file tools when the model calls tools that do not exist, which is a sign that it depends on familiar names.

## Quotes
> lossless storage adds machinery most models seldom use

> Harness design is thus a conditional systems problem in which each component should be selected for the target model, task type, and resource budget

## Related
- [How Much of a Harness Does a Strong Agent Need](https://arxiv.org/abs/2609.40303) reaches a similar view on scaffolding for strong models. It differs on context: a 64k limit with summaries scored lower there than an uncut 1M session, though not significantly, and it kept a task list without testing it.
- [RSIBench](https://arxiv.org/abs/2612.41450) pulls the other way on checking. Its best model gained on software tasks by adding a forced review before finishing, while here a plan saved money by removing repeated checks at no significant loss.
- [Agentic Harness Engineering](https://arxiv.org/abs/2604.25850) and [rubric-guided evolution](https://arxiv.org/abs/2612.33053) report that added tools, middleware and lasting memory help strong models. Here the largest model gained from fewer tools. The memory differs too: they store lessons across tasks, while `recall_event` returns old output within one task.
- Earlier work it builds on: [Agentless](https://arxiv.org/abs/2407.01489), [AgentArch](https://arxiv.org/abs/2509.10769), [Liu on prompt scaffolding](https://arxiv.org/abs/2605.05716), and [Mehtiyev and Assunção on agent runs](https://arxiv.org/abs/2604.02547), whose step labels it extends.
