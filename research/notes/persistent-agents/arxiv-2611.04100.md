---
title: "The Agent Board: Kanban for Machines; Durable Coordination for Agents That Outlive the Conversation"
authors: "Tyler Hunt, Donald Nguyen, Gurbinder Gill (Corvic AI Research)"
publisher: arXiv
date: 2026-11-03
url: https://arxiv.org/abs/2611.04100
kind: paper
theme: persistent-agents
source: ax/2611.04100
read: full (the diagrams in Figures 1, 5 and 7 are described only by their captions)
---

# The Agent Board: Kanban for Machines; Durable Coordination for Agents That Outlive the Conversation

**In one line:** An agent that must wait should end its turn, leave a note listing the exact facts it will need, and be woken by a shared task table; but this paper's own data show a plain script is cheaper for simple waits and that dead workers get recorded as done.

## Abstract
Corvic, a company with an agent product for data work, describes how its agents coordinate over hours or days. The Agent Board is a shared table of tasks: a few exact fields that the system routes on, and free text that only models read. An agent posts a task, watches it, ends its turn and costs nothing until a matching post wakes it. A system agent, the Board Keeper, turns events such as a finished pipeline into posts and creates new agents on demand. In three small simulations, waiting cost stayed flat with time, event matching missed 3.6% of real wakes, and a resume note worked reliably only with a checklist of facts. None of this was measured on the production system.

## Problem
Most harnesses assume one agent, one history and one sitting. Real work waits on a twenty-minute load, a nightly pipeline or a sleeping reviewer. The usual answers fall short in the authors' view:
- **Subagent as a function call:** pins the parent for the child's whole life and vanishes on restart.
- **Shared scratchpad:** never notifies anyone, so agents must poll.
- **Agent-to-agent protocols such as MCP and A2A:** need a known receiver and leave no record of who owes what.
- **Workflow engines such as Airflow, Temporal and LangGraph:** solve waiting, but need the graph written beforehand.

They also argue that giving each agent its own computer, as Meta's Muse, OpenAI's dots and Grok Bot do, solves survival but not waiting or handoff.

## What they did

### The task row
| Field | Read by | Purpose |
|---|---|---|
| Identifier, topic | system, exactly | name and grouping |
| Priority | not stated | rank within the topic |
| Status | system, exactly | planned, waiting, in progress, done or failed |
| Assigned agents | system, exactly | a named agent, or a kind of agent to be created |
| Agents involved, last updated | system | who has posted, and when |
| Content | models only | the brief, what is awaited, what happened so far |

A post without an identifier creates a task. A post with one replaces the whole row, so an agent that forgets a field erases it. Done and failed tasks leave the board after a day.

### Waiting and waking
- An agent watches one task, a topic or the whole board. A watch fires once, on the next matching post.
- The agent then ends its turn. No process, connection or poll remains, only its stored history and its watch.
- A matching post sends the agent a message that starts its next turn.
- Agents are never woken by their own posts, and get one notification per post however many watches match.
- Before stopping, the agent writes into the task what it awaits and what it will do next, for a reader who has nothing else.

### The Board Keeper
A model-driven system agent with three abilities: look at the environment, read the board, post to it. It cannot run code or reach the network, on purpose. It does the following:
- When a pipeline ends, it reads the waiting tasks' prose and posts the outcome into those that match.
- It is also woken whenever a watch is set, and re-checks past events, so an event that finished before the watch is not lost.
- When a watched task names a kind of agent, it creates one and rewrites the assignment.
- Its turns run one at a time. If it cannot run, for example because quota is gone, the harness posts that fact to the board.

### Policy kernels
A kernel is a set of instructions loaded into an agent's context: statuses, roles, which role may make which move, and what a task must contain in each status. Nothing enforces it. Five are described:
1. **Pipeline wait:** one agent and the Keeper.
2. **Delegation:** asker and worker, with the complete brief in the task.
3. **Swarm:** a coordinator posts shards and counts completions from the board, not from memory.
4. **Escalation:** a task written for a person, whose answer wakes the agent.
5. **Kanban:** a planner alone assigns and readies tasks, workers do them, a reviewer accepts or sends back with what is missing.

### What is and is not guaranteed
The paper lists as guaranteed: no self-waking, one notification per post, no lost wake-up, one-at-a-time Keeper decisions, no repeated news, and attribution. Left to convention: exclusive assignment, legal status moves, protection from overwriting, finishing at all, and freedom from deadlock. According to the paper, a worker that dies leaves its task in progress for ever; its own trace below shows delegated tasks instead marked done.

### Three simulations
All use one unnamed small commercial model and a simulated clock.
- **Waiting cost:** five strategies for jobs of 10 minutes to 24 hours, 400 runs. Polling was every 15 minutes. Holding the call open was assumed to time out at 60 minutes.
- **Matching:** 300 synthetic boards with four to seven waiting tasks, each including a similar decoy.
- **Resuming:** after migrating 10, 50 or 200 tables, a new turn must state the job identifier, the count done, the next table and a flag.

Beside these, a simple cost argument says blocking takes two agent turns however long the wait, while polling grows with it. In the simulation the board used about three model calls, because the Keeper also runs.

### A real trace
Two rows from a live board show a chat agent delegating a LaTeX compile to a sandboxed worker, then posting a second task to a new worker. The second brief carried what the first run had learned about package sources, so knowledge passed between agents that never met. The first worker had in fact ended in a format error, leaving files but no report, yet its row says done.

### A proposed benchmark
The authors also propose WaitBench, nine scenario families that hold the model fixed and vary the harness. It is a design; the race, approval, failure, swarm, scale and foreign-requester families have not been run.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Board, tokens per task | 915 at 10 min, 922 at 1 h, 923 at 24 h | Simulation, 20 runs per duration |
| Polling with full history | 273 at 10 min, 925 at 1 h, 152,025 at 24 h | Same, 10 runs per duration |
| Polling with current status only | 198 at 10 min, 626 at 1 h, 11,881 at 24 h | Same, 10 runs per duration |
| Plain script that calls the agent once | 203 at 10 min, 212 at 24 h; wakes in 1.4 s against the board's 3.8 s | Same, 20 runs per duration |
| Keeper, missed wakes | 9 of 250 (3.6%, 95% interval 1.9 to 6.7%) | Synthetic boards |
| Keeper, wrong wakes | 0 wrong tasks; 0 false wakes in 50 negative trials | Synthetic boards |
| Keyword baseline, missed wakes | 132 of 250 (52.8%, interval 46.6 to 58.9%) | Synthetic boards |
| Resuming from full history | 20, 19 and 20 of 20 after 10, 50 and 200 tables | Same model |
| Resuming from the agent's own free note | 20, 15 and 1 of 20 | Same model |
| Resuming from a note with a fact checklist | 20, 20 and 20 of 20 | Same model |
| Size of the resuming prompt after 200 tables | 639 tokens with the checklist note, 8,308 with history | Same model |
| Total tokens after 200 tables, one resume | 10,978 with the note, 9,401 with history | Same model |
| Real delegations in one Corvic room | 13 of 16 ended normally; all 3 failures were marked done | Authors' own deployment |

The free notes failed by omission: 17 of the 19 failures after 200 tables lacked only the count of tables already done. The false "done" arises because the system marks a delegated task done when the worker stops, whatever its exit status was.

## Limits
The authors admit that the simulations are small, synthetic and use one model; that production cost, queueing, wake volume and kernel violations are unmeasured; that boards with hundreds of waiters or ambiguous conditions are untested; that Keeper cost grows with the text on the board; and that deadlocks cannot be detected.

Our caution:
- This is a vendor describing its own product. The comparison with other designs is a table of the authors' judgements, with no run against Temporal, LangGraph or the Hermes kanban board.
- "No lost wakeup" is listed as guaranteed by the mechanism, yet a model decides the match and missed 3.6% on easy boards. It is a design intention, not a guarantee.
- "Polling grows about 165-fold" really means that polling costs 165 times the board at 24 hours. Polling's own growth is about 557-fold (our calculation). At 10 minutes both kinds of polling are cheaper than the board.
- Waiters were compared with keyword matching, but not with the obvious alternative of naming the exact job identifier.
- The checklist listed the same four facts the test asked for, so it shows that known fields work, not that a checklist covers unforeseen needs.
- Sixteen delegations are a case study, not a failure rate.

## Use it
- **End the turn when waiting on anything of unknown length,** and store the wait durably. If the condition is "job X finished", use a plain script to wake the agent once. Keep model matching for conditions that cannot be an identifier.
- **Define required fields for the resume note** (job identifier, count done, next item, settings discovered on the way) and reject the end of a turn if one is empty.
- **Re-check past events whenever a wait is registered,** so an early finish is not missed.
- **Set status from the exit code and the presence of the result,** never from "the worker stopped".
- **Put a deadline on every wait and every task in progress,** and surface it when it passes. The paper has no such mechanism and expects silent stalls without one.
- **Make assignment a check-then-set operation** when more than one worker can claim a task. If rows are replaced whole, a version number would catch overwrites (our addition).

## Quotes
> An agent must be able to wait for an arbitrarily long time at a cost that does not grow with the wait

> All three failures appear on the board as done

> a note replaces history only when it says what the resumer needs

## Related
- [Hermes Agent kanban documentation](https://hermes-agent.nousresearch.com/docs/user-guide/features/kanban): the closest existing design, with a timed dispatcher and explicit task links.
- [Handoff Debt](https://arxiv.org/abs/2606.02875): the cost of rediscovery when an agent takes over interrupted work.
- [Gaia2](https://arxiv.org/abs/2602.11964): asynchronous agent benchmark whose simulated clock WaitBench borrows.
- [Temporal](https://temporal.io): durable execution, credited with solving free waiting for programs.
- [Agent2Agent protocol](https://a2a-protocol.org) and [Model Context Protocol](https://modelcontextprotocol.io): the transport layers it argues are not enough alone.
