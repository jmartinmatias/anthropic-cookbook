---
title: "O-Machine: Asynchronous Agent Harnesses for Persistent Intelligence"
authors: "Xiaohang Nie, Zhengxi Yu, Youling Xiang, Zihan Guo, Hanwen Zhu, Yuanjian Zhou, Weinan Zhang"
publisher: arXiv
date: 2026-12-21
url: https://arxiv.org/abs/2612.34304
kind: paper
theme: persistent-agents
source: ax/2612.34304
read: full (body, proofs and appendices; figure images are not in the cached text)
---

# O-Machine: Asynchronous Agent Harnesses for Persistent Intelligence

**In one line:** One agent can work on several requests at once over one shared history if outgoing actions are held back until commit and a cheap check decides whether each new message belongs to a running task.

## Abstract
An always-on agent receives questions, corrections and background triggers while it is still busy. If it queues them, a quick question waits minutes and a correction can arrive after the emails have gone out. O-Machine is a harness that runs each request as a private draft run branching from the shared history, merges a correction into the run it concerns, and releases outside effects only at commit. With one model on AppWorld and Gaia2, quick questions were answered in about 25 seconds instead of roughly 5 to 7 minutes, at about half the cost of queueing. Task quality did not improve over simpler concurrent designs when only one task was writing. The clear quality gain is on 87 small worlds with two or three simultaneous writers. The consistency figures in the abstract come from a simulator, and crash recovery is not covered.

## Problem
A normal ReAct loop (reason, call a tool, read the result, repeat) follows one path through one history and performs outside actions as it goes. The authors go through the usual workarounds for a message that arrives mid-task:

- **Queueing** makes a quick question wait for the longest task, and a "stop, save as drafts" message is read too late.
- **Preemption** (abort and restart) answers fast but throws work away.
- **Steering at step boundaries** mixes tasks in one context and cannot recall what was already sent.
- **Separate or forked sessions** lose shared state, so one fork cannot stop another.
- **Strict optimistic concurrency control (OCC)**, the database method of working freely and checking for conflicts at the end, fails because every model step reads the whole history. Any unrelated commit then looks like a conflict and forces a rerun.

## What they did
### State the harness keeps
- An append-only committed history with a version number.
- A set of active trajectories. Each holds its batch of inputs, the history version it started from, its local events, an ordered buffer of pending effects, and a count of rebases (restarts on a newer history).
- The IDs of every action already released, so nothing is released twice.
- One exclusive lease that at most one trajectory can hold.

### Private runs and two kinds of effect
Each trajectory runs in a sandbox on a fixed snapshot and only appends locally, which keeps the provider's prompt cache usable. Effects are split in advance:

- **Deferrable** writes go to a private copy-on-write view and an outbox. The agent sees a local receipt.
- **Immediate** actions must run live. Before the first one, the trajectory takes the lease, checks what others committed meanwhile, releases its buffer, and keeps the lease until it commits. From then on a correction can no longer join it.

### When a message arrives
The harness compares it with every unlocked trajectory. No match starts a new trajectory. One match interrupts that trajectory, prunes superseded actions and what depended on them, adds the message and continues with the surviving work. Several matches are merged into one fresh run.

### When a run wants to commit
If the history has moved on, a two-tier check asks whether the new commits would change this run's outside effects:

1. **Tier 1** compares resource read and write keys, at no model cost. An overlap is a conflict; a certified read-only change passes.
2. **Tier 2** sends unresolved cases to a light model judge, which sees a compact footprint (inputs, keys, action headers), not the full history.

A pass commits the cached work. A conflict restarts the run on the new history. After `r_max` failed checks the run takes the lease so it cannot starve. Defaults were a commit threshold of 0.15, an arrival threshold of 0.80 and `r_max` of 2. The low commit threshold makes the harness quick to suspect a conflict, and the high arrival threshold makes it slow to merge messages.

### What is proved
Given fair scheduling and tasks that end, every input finishes and every released action belongs to some commit. Inconsistent commits are bounded by the judge's miss rate multiplied by the number of checks. "No leak" is a narrow promise: a stale email inside a committed batch does not count as a leak.

### Experiments
- **Benchmarks:** AppWorld with InterventionBench (add, cancel, drop or swap instructions mid-task) and Gaia2, all in the Stirrup harness with DeepSeek-V4.1-Flash-1214 served on vLLM. In total 6,508 completed episodes.
- **Several writers:** 90 AppWorld environments and six author-built workloads.
- **Judge calibration:** 106 SteerBench-Work tasks.
- **Simulator:** 2,000 random worlds plus 500 standard trials, with synthetic conflict labels and a judge of preset accuracy.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Median quick-question latency | O-Machine 24.9s, queueing 295.4s, strict OCC 24.8s, read-only fast path 24.8s, preemption 15.6s | AppWorld, 771 matched tasks |
| Main task and quick questions all correct | O-Machine 41.5%, strict OCC 42.5%, read-only fast path 40.1%, queueing 25.8% | same tasks |
| Cost per session | O-Machine $0.117, strict OCC $0.184, read-only fast path $0.086, queueing $0.198 | same tasks |
| Rebases per episode | O-Machine 0.14, strict OCC 1.42 | same tasks |
| Main task and quick questions all correct | queueing 20.8%, O-Machine 15.3%, read-only fast path 15.3%, strict OCC 11.1% | Gaia2, 72 matched tasks |
| Superseded writes per episode after a cancel | queueing 3.44, O-Machine 0.00 | AppWorld Cancel subset, 104 and 105 runs |
| All writers correct | O-Machine 86/87 (95% interval 93.8 to 99.8), version-only OCC 76/87 (78.8 to 92.8), p = 0.0063 | multi-writer AppWorld, matched worlds |
| Cross-app part of that test | O-Machine 96.3%, version-only OCC 63.0%, queueing 0.0% | 27 worlds |
| Without merging of corrections | correct 23.1% against 42.5%, cost $0.216 against $0.095 | ablation, 39 to 40 tasks each |
| Judge at threshold 0.15 | accuracy 98.1%, false alarms 3.6%, no misses, median latency 16.1s | SteerBench-Work, 106 tasks, max effort |
| Commits with stale or superseded effects | O-Machine 0.14%, step steering 33.6%, forked sessions 46.0% | simulator, 2,000 worlds |
| Action released after a full cancellation arrived | 89 of 2,000 worlds | simulator |
| Commit flushes that partly failed | 2.05% of 2,912 | InterventionBench |

## Limits
The authors say preemption is faster, a read-only fast path is cheaper for one writer, and strict OCC passes slightly more AppWorld tasks. They also say that a cancellation cannot recall actions once the lease is held.

Our caution:
- The abstract leaves out the read-only fast path. With one writer it matched O-Machine on latency, came within 1.4 points on AppWorld quality, tied on Gaia2 and cost less.
- One model did all the work, including the judging. The main tables carry no confidence intervals, and on Gaia2 queueing solved more tasks.
- The 0.14% rate and the leak counts for other designs are simulator output. The simulator assumed a median judge delay of 2.4s capped at 10s, while the real judge took about 16s. A separate delay sweep still favoured O-Machine at 60s and lost the advantage in extra waiting at 120s.
- Holding back writes, the central idea, made no measurable difference in the real ablation, where each task had one main writer. Its benefit appears only in simulation.
- The multi-writer worlds are small and built by the authors, with every write deferrable, so the lease path was not tested there.
- Nothing is said about restoring the outbox, lease or active runs after the harness process dies.

## Use it
- **Label every tool** as read-only, deferrable or immediate before adding any concurrency, because all the guarantees rest on that split.
- **Start with the read-only fast path** (answer read-only questions on a snapshot, queue writers) when only one task writes at a time. Move to the full design when tasks can change each other's pending actions.
- **Put outgoing messages in an outbox with unique IDs** and release them at commit, so a correction can still withdraw them. Make the release safe to repeat, since some flushes failed partway.
- **Check whether a new message changes a running task** before starting a separate run. This was the most valuable part in the ablation.
- **Hold the commit when the judge gives no answer.** The only multi-writer failure came from a judge that ran out of its 1,024-token output budget; the default score of 0.50 let the message run separately and the email went out.
- **Store the history, outbox, released IDs and lease durably** if runs must survive restarts, since the paper leaves that to you.

## Quotes
> Every released action belongs to a batch that eventually commits, regardless of classifier accuracy.

> The flight query should finish independently. The revision must reach the email task before any reply is sent.

## Related
- Code: [O-Machine repository](https://github.com/EricSanchezok/o-machine)
- [No Reset](https://arxiv.org/abs/2611.41417), on state carried across tasks in one session
- [Cordon](https://arxiv.org/abs/2606.17573), shadow execution and an effect outbox for single agent tasks
- [AgentRewind](https://arxiv.org/abs/2608.14380), checkpointed recovery for long runs
- [Revisable by Design](https://arxiv.org/abs/2604.23283), rollback to the earliest conflict when a user edits mid-task
- [ATCC](https://arxiv.org/abs/2603.13906), adaptive concurrency control for agent SQL workloads
- [SteerBench-Work](https://arxiv.org/abs/2608.12654), the judge calibration set
