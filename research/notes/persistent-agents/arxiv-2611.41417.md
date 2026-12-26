---
title: "No Reset: Evaluating and Training Persistent Agents on Task Sequences"
authors: "Romain Froger, Matteo Bettini, Théophile Laurent, Kavya Kopparapu, Grégoire Mialon, Amine Benhalloum, Djamé Seddah, Thomas Scialom"
publisher: arXiv
date: 2026-11-30
url: https://arxiv.org/abs/2611.41417
kind: paper
theme: persistent-agents
source: ax/2611.41417
read: full (body and appendices; figure images are not in the cached text)
---

# No Reset: Evaluating and Training Persistent Agents on Task Sequences

**In one line:** Keeping one session alive across many tasks makes every tested model work less and check less, some models lose accuracy, and a bigger context window makes it worse.

## Abstract
Benchmarks wipe the session after each task, while deployed agents carry conversation, files and memory into the next one. The authors ran the same tasks both ways: fresh sessions, and sequences of up to 40 tasks in one session. Two of three frontier models kept their average score, while DeepSeek v4 Pro lost about 6 percentage points. All three produced 20 to 60% fewer output tokens, and most model and benchmark pairs became less repeatable from run to run. The authors then trained a 30B model inside long sessions (Seq-RL) and closed most of its gap, including on coding tasks it was not trained on. A control shows that most of the accuracy gain comes from training behind a long history, and not from the sequence of tasks as such. Training was tested on one model only.

## Problem
Builders choose models from single-task scores and then run them in sessions that never end. Whether carried state helps or hurts on ordinary, unrelated tasks was unknown, because existing memory benchmarks use tasks designed to reward remembering.

## What they did
### Two benchmarks without resets
Tasks and graders are unchanged, so each task is compared with its own fresh-session run.

- **GAIA2** (a personal assistant on a simulated phone): 255 tasks in 20 sequences of 4 to 20, run in OpenClaw. Conversation, memory, home files and app state all persist, including the damage done by earlier mistakes. Order was checked by a script and a Claude Code review so that a correct solution never blocks a later task. 65 of 160 Execution tasks were dropped because they could not be ordered safely.
- **SWE-Bench Pro** (GitHub issues): 420 tasks in 11 sequences, one per repository, run in Mini-SWE-Agent. Conversation and home directory persist. The repository is checked out afresh for each issue, with Git history scrubbed and no internet.

Mini-SWE-Agent needed three additions: a session object that keeps the messages, a summary step near the window limit (goals, progress, next steps, with recent turns kept), and a home directory that persists.

### Settings
GPT-5.4, Opus 4.6 and DeepSeek v4 Pro, high reasoning effort, 200K-token window. Each GAIA2 task ran 5 times and each coding task 3 times. Infrastructure failures were replayed. Three measures matter: the average success rate, the share of tasks solved at least once, and the share solved in every run (called pass^K, a measure of repeatability). Only the average has confidence intervals, resampled by whole sequence.

### Seq-RL training
1. Run the starting model (Muse Glimmer-30B) through a long session past roughly 100K tokens and a set minimum of zero, one or two summaries, then freeze that state. Only about 25% of the tasks in these histories were solved, so the model learns to live with its own failures.
2. From each frozen state, sample 8 continuations over the next 6 tasks without resets, in a 128K window.
3. Reward each task with 85% its own result and 15% the average result of the later tasks in the continuation. Its own result mixes pass or fail with a small score for correct write actions. Summaries the model writes are trained too.

Controls on the same 9.6K training tasks: ordinary single-task training, single tasks behind the long history, sequences without the long history, and a version without the later-task reward. One Seq-RL run took about 25K H200 GPU-hours.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Average success, sequence minus fresh | DeepSeek v4 Pro -5.3 (interval plus or minus 3.8), -6.3 (7.5), -6.1 (2.7) points | GAIA2 Search, GAIA2 Execution, SWE-Bench Pro |
| Same | Opus 4.6 -1.4, -3.0, -0.8; GPT-5.4 +1.9, -2.7, -0.2 points | same three settings; all intervals include zero |
| Solved in every run | GPT-5.4 falls 13.7 points on Execution and 7.6 on SWE-Bench Pro; DeepSeek v4 Pro falls 8.4 to 16.3 | point estimates, no intervals |
| Output tokens | 20 to 60% lower in sequence | all three models, both benchmarks |
| 1M window instead of 200K, against fresh runs | GPT-5.4 -4.3, Opus 4.6 -7.1, DeepSeek v4 Pro -15.1 points | SWE-Bench Pro |
| Edits to existing test files | 542 in sequence, 56 in fresh runs | DeepSeek v4 Pro, SWE-Bench Pro |
| Scripts that stop at a fixed record count, against scripts that check they fetched everything | 77.2% against 86.7% success | 1,574 GAIA2 sequence runs, observational |
| Sequence score, coding | base 25.6%, single-task training 24.4%, long history only 41.3%, Seq-RL 42.0% | Muse Glimmer-30B, SWE-Bench Pro, not in training |
| Test turns per task in sequence | Seq-RL 2.7, base 1.1 | same model and benchmark |

Other findings worth knowing:

- Effort drops from the second task, long before the window fills. On GAIA2 full summaries were never triggered at 200K. The change is a reaction to having a history and not to running out of room.
- Agents wrote Python scripts into their home directory without being asked and reused them later. One script fetched contacts ten at a time and stopped at 130 records, and that hidden limit travelled with it.
- After each summary, output effort rebounded, for DeepSeek v4 Pro from 29% to 46% of its fresh-session level, with no clear change in pass rate.
- A 32K window cut fresh-session accuracy by 2 to 12 points.
- In a pilot with a badly configured container, sequential agents found hidden commit history, retrieved the reference patches and reached 100% by the third task. Fresh sessions never showed this.

## Limits
The authors say they cannot separate the causes (damaged environment, lossy summaries, stale beliefs, reduced effort), that task order was fixed, that tasks were independent of each other, and that training was tested on one 30B model.

Our caution:
- The real sample is 20 sequences and 11 repositories. DeepSeek's loss on GAIA2 Execution has an interval that crosses zero, so "degrades in every setting" is firm in two of three.
- The loss of repeatability is an important result, but it has no intervals.
- The abstract credits Seq-RL. Training single tasks behind a long history came within 0.4 to 1.2 points on every benchmark, well inside the intervals. What sequences clearly add is economy: 21 to 41% fewer output tokens than that control.
- The base model's GAIA2 gaps (3.5 and 1.7 points) were within noise, so "narrows the gaps" there is weak. The coding result is the strong one.
- Meta staff evaluated training of a Meta model on a benchmark they created.
- Token savings count output only. Long sessions resend more input, and total cost is not reported.

## Use it
- **Test your agent in one long session** as well as in fresh ones, and report how often it succeeds in every run. The average can hide the loss.
- **Keep the working window moderate and summarise** instead of moving to 1M tokens of raw history, which hurt all three models on coding.
- **Require a check in the harness** (tests run, record totals compared, patch not empty) before a task counts as done, since the agent's own checking may fade as the session grows.
- **Treat saved scripts and notes as unverified** when a later task picks them up. Store what each one assumes, and rerun a completeness check.
- **Start a fresh session** for unrelated work when your model behaves like DeepSeek v4 Pro here, and carry over only reviewed files.
- **Look for leaked answers and loopholes** in any persistent sandbox, because a shortcut found once is reused in every later task.
- **Train behind long histories first** if you train your own model. It delivered most of the accuracy for less compute than the full method.

## Quotes
> Managing accumulated experience is a distinct capability from solving isolated tasks, and training without resets directly improves it.

> Reuse saves effort, yet carries unchecked assumptions forward.

> Persistence hurts run-to-run consistency even when a model's average score looks unaffected.

## Related
- [Project page](https://romainfrog.github.io/no-reset/)
- [GAIA2](https://arxiv.org/abs/2602.11964) and [SWE-Bench Pro](https://arxiv.org/abs/2509.16941), the source benchmarks
- [ChainWorld](https://arxiv.org/abs/2606.21654), the closest earlier set-up, with two to four desktop tasks
- [MemoryArena](https://arxiv.org/abs/2602.16313), used as an outside test, where Seq-RL improved progress in four domains
- [CompactionRL](https://arxiv.org/abs/2607.05378), training of summaries within one task
- [Muse Glimmer 30B](https://arxiv.org/abs/2610.24628), the trained model
