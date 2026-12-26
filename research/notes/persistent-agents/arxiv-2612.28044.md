---
title: "Ageval: Composable and Durable Framework for Evaluating Long-Running Agents"
authors: "Junhao Zhuo, Yuchen Yan, Luhao Zhu, Xinyin Ma, Kaitao Song, Xudong Cai, Xinyu Dong, Weiming Lu, Jun Xiao, Yueting Zhuang, Yongliang Shen"
publisher: arXiv
date: 2026-12-17
url: https://arxiv.org/abs/2612.28044
kind: paper
theme: persistent-agents
source: ax/2612.28044
read: full (body and appendices; figure images and some symbols in Table 1 are not in the cached text)
---

# Ageval: Composable and Durable Framework for Evaluating Long-Running Agents

**In one line:** Save the workspace files first and the log entry that points to them second, and a crashed agent run can continue from a matching pair instead of starting over.

## Abstract
Ageval is an open-source framework for testing agents whose single tasks last hours. It keeps the task script apart from the model, harness and sandbox, so any of them can be swapped by configuration. It also stores an activity log paired with file snapshots, which allows a run to be resumed, branched to another model or replayed. The authors compared seven models on five kinds of benchmark, then injected faults into nine self-built long tasks. With 10% of model requests failing, resumed runs completed 75.6% of the time, against 33.3% and 37.8% for two ways of starting from scratch. Those tests switched off ordinary request retries and used one model, so they show the value of resuming after a run has died, and not how often a normal harness would die.

## Problem
Test frameworks often tie the conversation logic to one harness, so changing harness means rewriting the task. Many also keep only the final score. When a run of several hours is interrupted, both the conversation and the state of the files are gone, and the run starts again at full cost.

## What they did
### Swappable parts
- **Task script:** Python code that drives turns, branches and several agents, calling each by role and never by product name.
- **Grading script:** separate, with reference answers hidden until solving ends. Solver sessions are sealed before grading, and grading can use a fresh container.
- **Environment plugins:** local, Docker, SSH, E2B and Daytona behind one interface.
- **Executors:** command-line harnesses through the Agent Client Protocol (ACP), direct HTTP model calls, mini-SWE-agent, OpenHands and others.

Before anything starts, the core checks that each part offers what the others need, then freezes the configuration and records a digest (a fingerprint). Automatic recovery needs the same digest. A manual `--resume` may use a changed configuration and records the differences.

### Durable state
Each run of one task is called an Attempt. While it runs, the core keeps:

- an **activity log** of role calls, tool calls and results, in order;
- **snapshots** of the workspace files.

A recovery point is a completion record in the log plus the snapshot it names. The snapshot is always written first, so a crash can leave an unused snapshot but never a log entry pointing at nothing.

### What happens on resume
1. Read the log and check that the Attempt may be resumed.
2. Look at the original environment. If it is still busy, postpone.
3. If it is idle and its identity token matches, and a tool call finished while the controller was away, adopt that call's exit record instead of running it again.
4. If the environment's position matches the last recovery point, reattach.
5. Otherwise rebuild: redo the recorded set-up steps and restore the snapshot.
6. Re-enter the task script, answering already completed calls from the log.

**Fork** starts a new Attempt from a recovery point, for example with another model. **Replay** runs the recorded commands again from a clean start. Fork is limited to one session under a fixed harness, and replay to mini-SWE-agent terminal commands and MCP tool calls.

### Two experiments
**Capability:** seven models on Deep-SWE, a tool-dialogue benchmark (τ³-bench), Terminal-Bench 2, Humanity's Last Exam and AutomationBench, one final result per task.

**Recovery:** nine coding tasks (JSON parser, key-value store, CSV query, each with 10, 20 or 30 acceptance cases revealed one at a time) and five seeds, giving 45 campaigns per method and condition, 1,080 in all. The model was deepseek-v4.1-flash in mini-SWE-agent 2.4.6. A proxy returned HTTP 503 either at random or once at a fixed point. Retries at request level were set to zero on purpose, and each campaign had at most 5 reruns and 1,800 seconds. The three methods were ageval `--resume`, ageval from scratch, and the Harbor framework from scratch.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Completion, 10% of requests failing | resume 75.6%, ageval from scratch 33.3%, Harbor 37.8% | deepseek-v4.1-flash, 45 campaigns each |
| Completion, 6% failing | resume 95.6%, from scratch 60.0%, Harbor 66.7% | same |
| Completion, 3% failing | resume 100.0%, from scratch 97.8%, Harbor 97.8% | same |
| Hardest tasks (30 cases), 10% failing | resume 60%, both others 13% | 15 campaigns each |
| Tokens saved by resuming, random faults | 25.3% (interval 4.2 to 41.2) at 2%, 40.0% (28.8 to 48.8) at 6%, 19.4% (2.9 to 32.5) at 10% | 45 pairs each, against ageval from scratch |
| Tokens saved, one crash at 20%, 50% or 80% of the task | 14.6% (0.3 to 27.6), 27.0% (8.5 to 41.3), 42.8% (32.9 to 51.3) | same; every method completed 100% |
| Cost of keeping the log and snapshots, no faults | saving of -2.3%, interval -14.2 to 7.3 | 45 pairs |
| Changing harness from pi to opencode | gaps of 1.1 to 11.2 points, none significant; 20 to 33 of 89 tasks changed outcome per model | Terminal-Bench 2, five models |
| Failures that hit a time limit under opencode | 46% to 73% | the four models that ran slower there |
| Range of scores by benchmark | qwen4-max 79.2% on Humanity's Last Exam and 50.6% on Terminal-Bench 2 with pi | 573 and 89 tasks |

On Deep-SWE, more than half of each model's failures passed some target tests, and each of the six models rerun offline had 7 to 9 tasks that met every target but broke something that worked before.

## Limits
The authors say plugin capabilities are self-declared, only resume was tested under faults (fork and replay were not), each capability score rests on one result per task, and the self-built faults may not resemble production.

Our caution:
- With request retries on, most random 503 errors would never have ended a run. The 75.6% against 33.3% gap measures recovery after a run is lost, and overstates what a harness with ordinary retries would gain.
- One model, one harness and nine tasks, designed by the framework's authors. The intervals resample 45 pairs as if independent, though they come from nine tasks, so they are probably too narrow.
- The clearest number is the single-crash test: the later the crash, the more is saved. At 20% progress the interval nearly touches zero.
- Every injected fault was a refused model request, so no sandbox or controller was killed. The paper does not say how often resume reattached to a live environment and how often it rebuilt one from a snapshot.
- A snapshot covers workspace files. Emails sent, remote writes and running processes are not restored, and no test covers a tool call interrupted halfway through an outside effect.
- One model's Deep-SWE score mixes 17 offline reruns with 96 online results, while the others ran offline.
- "No significant difference between harnesses" rests on 89 tasks. An 11-point gap for one model had p = 0.064.

## Use it
- **Write the snapshot, then the log entry that names it**, in any harness with a workspace. This ordering is cheap and removes a whole class of broken checkpoints.
- **Retry at the request level first**, and use resume for what retries cannot absorb, such as a dead process, a lost sandbox or a long outage.
- **On restart, look for finished work before redoing it.** Check the old sandbox and adopt exit records, so a completed command is not run twice.
- **Store a configuration digest with each checkpoint** and refuse automatic resume when model, tools or prompts have changed.
- **Add your own handling for outside effects**, such as unique request IDs or a check of the remote system, before you resume an agent that sends or pays.
- **Kill your agent at 20%, 50% and 80% of a task** as a regular test, and compare cost and result with a run from scratch.

## Quotes
> Core strictly persists the file snapshot before appending the completion record that references it.

> Without zeroing, lower layers absorb the 503 and the task never interrupts.

## Related
- Code: [ageval](https://github.com/ZJU-REAL/ageval) and its [leaderboard](https://ageval.zjureal.com/leaderboard)
- Harbor, AgentCompass, Inspect AI and EvalScope, the frameworks it compares itself with
- Pi Durable, an engineering article on marking which tool calls are safe to retry (named without a printed link)
- [ReliabilityBench](https://arxiv.org/abs/2601.06112), the source of the random-fault design
- [Measuring session state recovery for crashed LLM agents](https://arxiv.org/abs/2612.00477), the source of the fixed-point crash design
- [Harbor Adapters and Harbor-Index](https://arxiv.org/abs/2609.04298)
