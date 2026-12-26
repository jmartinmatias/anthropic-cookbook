---
title: "How Much of a Harness Does a Strong Agent Need for Autonomous ML Engineering?"
authors: "Kirill Brilliantov, Alejandro Hernández-Cano, Emmanuel Abbé"
publisher: arXiv
date: 2026-09-30
url: https://arxiv.org/abs/2609.40303
kind: paper
theme: harness
source: ax/2609.40303
read: full, body and appendices (reference list only searched; chart values are not in the cached text)
---

# How Much of a Harness Does a Strong Agent Need for Autonomous ML Engineering?

**In one line:** With strong models, one long coding-agent session with a shell and three small tool sets matched or beat four published machine-learning harnesses, and no search tree, subagent or parallel worker added on top gave a measurable gain.

## Abstract
The authors, from EPFL and Apple, ask which layers of a machine-learning-engineering harness still help once the model can run code by itself. They rebuild the usual layers in one codebase and switch them on one at a time with the same model, hardware and time. Moving from a chat interface to a coding-agent session is the largest change they see. Letting one session run for the whole budget beats every hand-written search rule on medal rate. Delegation, parallel workers, skills, reminders and stricter prompts then give no significant gain, and three additions do significant harm. Their single session, called Malena, also matches or beats four released harnesses on the strong models tested. On the weakest model a tree-search harness wins, so the result depends on model strength. Seeds per task are few (3 to 4), and most evidence is one benchmark.

## Problem
Harnesses for autonomous machine-learning work have grown search trees, program populations, memory layers and agent teams. Published scores nearly always change the model and the hardware at the same time, with three seeds or fewer. A builder therefore cannot tell whether a gain came from the harness or from a newer model.

## What they did

### Set-up shared by all runs
- **Benchmark:** MLE-bench, which turns old Kaggle competitions into agent tasks. The authors use about 30 of its 75 tasks. Results are the share of runs that earn any medal, and the percentile against the human leaderboard.
- **Task repairs:** four tasks had broken preparation scripts (three leaked test answers, one lacked test data). They were fixed for all comparisons with outside harnesses. The first ablations used 29 unrepaired tasks.
- **Hardware:** one A100 80GB, 12 CPU cores, 144GB of RAM, for 24 hours unless stated.
- **Models:** GLM 5.2 by default; also Kimi K3, DeepSeek V4 Flash and Pro, and Gemma 4 31B. All are served with vLLM at maximum reasoning effort.
- **Two scores:** "self-select" is the submission the agent itself rated best on validation data. "Oracle" is the best hidden-test score among all its submissions. The difference is the selection gap.
- **Statistics:** 95% bootstrap intervals that resample seeds while the task set stays fixed, plus paired differences per task.

### Step 1: give the model an environment
"Chat" gets a data overview and must return a whole script; errors are pasted back. "Oneshot" is one coding-agent session in OpenCode v1.15.6 with file and shell tools, limited to six hours. It must leave `main.py`, `submission.csv`, `design.md` and `score.txt`, and the harness asks again until all four are valid.

### Step 2: add a search rule
Oneshot sessions were chained for 24 hours in four ways: always continue the latest attempt, continue the best one, choose by an explore-or-exploit formula (UCB1), or start fresh each time (Best-of-N).

### Step 3: remove the search rule
Malena is a single session for the whole budget. When the model ends a turn early, a short message states the time left and asks it to continue. Default OpenCode tools stay, including `task` for subagents and `todowrite`. Three sets are added:
- `submissions_register` and `submissions_list`, which record a file with its validation score and never reveal test scores;
- a system tool that returns hardware use and remaining time;
- job tools (`job_submit`, `job_wait`, `job_queue`, `job_info`) for background commands, with other shell calls capped at 10 minutes.

The replaced `bash` tool also prints run time and peak memory, and a watchdog kills commands before memory runs out.

### Step 4: add layers back
They tested encouraged delegation to background subagents, three parallel sessions, a `broadcast` tool between those sessions, time messages at 25%, 50%, 75% and 90%, messages when hardware use drops under 50%, Hugging Face search, strict validation rules and eight skills. One test cut the context from 1M to 64k tokens and relied on automatic summaries.

### Step 5: compare with released systems
MLEvolve (tree search over single completions), AiScientist (one conversation with logs on disk and subagents), Arbor (a coordinator with an idea tree) and ScienceFlow (parallel workers) ran under the same limits. The authors fixed tool-calling bugs in two of them and tried a few settings. They also ran 40 NatureBench tasks, where an agent tries to beat a published result, for 8 hours.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Malena against each search rule, medal rate | +11.9 [5.6, 18.6] over Best-of-N; +6.6 [0.4, 12.9] over UCB1; +7.7 [1.1, 14.8] over latest-attempt | GLM 5.2, 29 tasks, 24h |
| Differences among the four search rules | none significant; largest 2.71 percentile points, interval -1.44 to 6.60 | GLM 5.2, 29 tasks |
| Selection gap in percentile points | 1.876 for Malena, 6.832 for Best-of-N | same runs |
| Encouraged delegation | medal rate 45.2 against 55.7 for the base; paired difference not significant | GLM 5.2, 14 harder tasks |
| Three parallel sessions | percentile 67.77 against 66.51; not significant | same |
| Parallel sessions plus `broadcast` | medal rate 33.3 against 55.7; base better by 22.4 [10.8, 33.7] | same |
| Time messages added | base better by 10.6 [3.7, 17.9] in medal rate | GLM 5.2, 29 tasks |
| Job tools removed | base lower by 2.6 [-10.2, 4.7]; not significant | same |
| Job tools and system tool both removed | base better by 8.9 [1.7, 15.9] in medal rate; percentile not significant | same |
| Eight skills added | 38.1 against 40.3 medal rate; not significant | GLM 5.2, 14 tasks, 12h |
| Context cut from 1M to 64k | medal rate 57.5 to 50.0, intervals overlap | GLM 5.2, 10 tasks, 40 runs per arm |
| Medal rate, Malena against outside harnesses | 62.5; AiScientist 47.1, Arbor 45.8, MLEvolve 39.2, ScienceFlow 24.4 | GLM 5.2, 30 tasks |
| Same | 60.0; Arbor 60.0, AiScientist 52.2, MLEvolve 50.0 | Kimi K3 |
| Same | 44.4; Arbor 50.0, AiScientist 45.6, ScienceFlow 34.4, MLEvolve 26.7 | DeepSeek V4 Flash |
| Percentile, Malena against MLEvolve | 32.35 against 42.88; paired -10.53 [-14.72, -6.36] | Gemma 4 31B |
| Tasks beating the published result | 21.7% Malena, 17.5% AiScientist, 10.8% MLEvolve | GLM 5.2, NatureBench, 40 tasks |
| Modelled token cost per run | $12.12 Malena, $1.95 AiScientist | GLM 5.2; 24h of GPU costs $24 to $85 |

The size of the chat-to-agent gain, the largest effect claimed, is shown in a figure and its values are not in the text.

## Limits
The authors name reliance on MLE-bench, wide intervals from 3 to 4 seeds at 24 hours, little work on coordination between agents, and possible extra tuning of their own system. They checked generated code for copied Kaggle solutions and flagged none.

Our caution:
- The intervals resample seeds, not tasks, so they do not cover how the ranking would move on other tasks. Many comparisons were run and no correction for that is described.
- "No advantage" holds for the strong models. The body says Malena matches or beats every harness on every pair, yet its own paired table shows a significant loss to MLEvolve on Gemma 4 31B.
- The time tool was never removed alone. Its value rests on one run that removed the job tools too, and on medal rate only.
- The base already contains `task` and `todowrite`, so this does not test having no subagents or no task list.
- Layer ablations of Malena use one model, GLM 5.2. The shorter Oneshot session did gain from all additions together (5.0 points of medal rate, significant), so "no layer helps" applies to the long session.
- On NatureBench the score is the best of unlimited graded attempts, and MLEvolve made half as many attempts.

## Use it
- **Start** from one long session with file and shell tools, and make every extra layer beat it at equal time, when the model is trained for agent work.
- **Keep** a tool that reports remaining time and hardware when runs last hours, but let the agent ask; scheduled reminders lowered results here.
- **Fix** one validation split at the start when an agent makes many candidates, because independent attempts score themselves on scales that cannot be compared.
- **Drop** messaging between parallel agents until you have measured it; it was the most harmful addition.
- **Budget** for cached input when a session never resets: the long session cost about six times the harness that starts fresh threads.
- **Test** hand-built search again if you run a small local model, since the weakest one still gained from it.

## Quotes
> A single long-running agent session with minimal machinery on top turns out to be a strong baseline

> weaker backbones still benefit from hand-crafted workflow priors, but as agentic capability grows, a plain coding agent loop closes the gap

## Related
- [Agentic Harness Engineering](https://arxiv.org/abs/2604.25850) and [rubric-guided harness evolution](https://arxiv.org/abs/2612.33053) disagree: both report gains of several points from adding tools, middleware or memory around strong models. They start from a single shell tool and use shorter coding tasks. This paper starts from a fuller agent and uses 24-hour tasks, so part of the difference may be the starting point.
- [An Empirical Study of Harness Design for Coding Agents](https://arxiv.org/abs/2609.20804) agrees that scaffolding helps weaker models most. The two pull apart on context: that study finds staged compaction costs no accuracy at 128k, while here a 64k limit with summaries scored lower than an uncut 1M session, though not significantly.
- [RSIBench](https://arxiv.org/abs/2612.41450) lets agents edit their own harness and finds uneven gains.
- Harnesses compared: [MLEvolve](https://arxiv.org/abs/2606.06473), [AiScientist](https://arxiv.org/abs/2604.13018), [ScienceFlow](https://arxiv.org/abs/2608.14354), and Arbor (Jin et al., 2026).
- Benchmarks: [MLE-bench](https://arxiv.org/abs/2410.07095), [NatureBench](https://arxiv.org/abs/2606.24530).
- [Sghaier et al.](https://arxiv.org/abs/2607.03691), cited for finding no significant gain across 35 harness releases on SWE-bench.
