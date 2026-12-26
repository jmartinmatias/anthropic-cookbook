---
title: "Exercised, Rarely Recovered: What Public Reports Say About Recovery in 50 AI Agent Harnesses and Runtimes"
authors: "Kaviru Hapuarachchi (University of Colombo School of Computing)"
publisher: arXiv
date: 2026-11-20
url: https://arxiv.org/abs/2611.27090
kind: paper
theme: persistent-agents
source: ax/2611.27090
read: full (figure images are not in the cached text)
---

# Exercised, Rarely Recovered

**In one line:** Public reports of resume and undo in real agent runs almost never describe a full recovery, and no surveyed harness can reverse what an agent has already done in outside systems.

## Abstract
The author asked what public evidence shows about recovery in 50 agent systems: 12 persistent runtimes, 26 coding harnesses and 12 research prototypes. Each was graded on eight recovery mechanisms, and every real-use case was marked as recovered, partly recovered, failed or unclear. Real use is documented for almost all shipped systems, yet only 19 of 128 cases describe a full recovery. Resume and rollback did worst and trace logs best. Research prototypes offer stronger guarantees, but none is backed by evidence from real operation. Most cases come from GitHub issues, which people file when something breaks, so the counts describe the public record and are not failure rates.

## Problem
People let agents run long tasks with side effects because they expect to be able to resume, undo, approve or read the log afterwards. Whether those mechanisms work outside a demonstration had not been compared across systems. The paper opens with three incidents: an "allow always" click that led Gemini CLI to delete home folders, an Aider `/undo` that also removed the user's own uncommitted work, and a Kilo Code revert that missed the edits made by sub-agents.

## What they did
### Systems
The protocol was fixed and hashed before the search began, with a cutoff of 9 November 2026. From 414 candidates the study kept:

- **S1:** 12 open-source persistent runtimes, such as OpenHands, Letta, Dify and n8n;
- **S2:** 26 coding harnesses that run the model loop and execute tools on the user's machine;
- **S3:** 12 research runtimes that propose a recovery or reliability mechanism.

### Eight mechanisms
M1 checkpoint and resume, M2 retry and timeout, M3 rollback of the agent's own state, M4 compensation (undoing effects already committed in outside systems), M5 validation gates, M6 human approval or interruption, M7 sandboxing, M8 trace logs usable for recovery.

### Two scales
Each system and mechanism pair gets its strongest public evidence: L0 not found, L1 documented, L2 demonstrated, L3 measured in a paper or benchmark, L4 used in a real run and reported by someone identifiable. A GitHub user filing an issue counts. Overall production use is graded from E0 (none) to E5 (sustained use in several organisations with a measured period).

One point matters when reading the numbers. The 128 "reports" are 128 system and mechanism pairs that reached L4, each with one outcome. They are not a count of every incident.

### Coding
Two AI coding agents on different models (Claude Opus 5.5 and GPT-6 Astra) graded all 50 systems separately. They gave the same mechanism level in 298 of 400 cases (weighted kappa 0.80, a measure of agreement beyond chance). AI agents also settled the 131 disagreements and rechecked key labels against archived sources. The author then checked every final label.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Outcome of real-use cases | 19 recovered, 54 partial, 45 failed, 10 unclear | 128 cases, 38 harnesses and runtimes |
| Checkpoint and resume | 1 recovered, 13 partial, 13 failed | 27 systems |
| Rollback or undo | 1 recovered | 15 systems |
| Human approval | 7 recovered, 9 failed | 22 systems |
| Trace logs | 7 recovered, 0 failed | 25 systems |
| Systems with at least one real-use case | 11 of 12 runtimes, 25 of 26 harnesses | S1 and S2 |
| Compensation of outside effects | 2 of 38 show anything, 0 in real use | S1 and S2; both only clean up the framework's own writes |
| Sustained production use (E4) | 7 systems, none at E5 | all 50 |
| Research guarantees | 56 stated, 12 with a formal definition or proof, none with evidence above L3 | 12 research runtimes |
| Cases resting only on GitHub issues | 98 of 128 | S1 and S2 |

What the cases describe:

- **Resume** typically failed because stale locks had to be deleted by hand or because the session came back without its settings.
- **Rollback** failures also discarded the user's own work.
- **Approval** stopped some runaway loops, but was elsewhere bypassed or, through "allow always", authorised the damage.
- **Logs** worked because someone could read what had happened and repair it.

The paper does not break down outcomes in the text for retry, validation gates and sandboxing. By subtraction, those three account for 3 full recoveries in 39 cases. None of the shipped systems offers inverse actions or a saga (a chain of steps, each with a defined undo). They rely on prevention and on restoring local state.

## Limits
The author is open about most weaknesses: issue trackers over-represent failure; a missing label means not found in a bounded search; six of the seven E4 systems rest on one operator's own account; the agreement scores compare models and not people; there was no second human coder; and the author co-wrote one of the research runtimes.

Our caution:
- The title and abstract invite reading 19 of 128 as a recovery rate. It is not one. Nobody posts an issue saying that resume worked, and there is no count of successful uses.
- Comparing mechanisms is also shaky. A log "recovers" a run when a person uses it for a repair, which is a different job from restoring state automatically.
- One outcome per system hides variety, and the paper does not say how it was chosen when a system had several reports.
- Agreement on the production-use grade was low, with 21 of 50 identical.
- The text gives sandboxing 22 and approval 12 real-use systems, while its Table II has them the other way round. We follow the table.
- Labels are a snapshot of products that change weekly.

## Use it
- **Test resume as a feature** before relying on it: kill the process mid-task, then check stale locks, settings, permissions and sub-agent state after restart.
- **Keep the user's uncommitted work out of the agent's undo.** Save it separately before the first edit, and make a revert cover sub-agents too.
- **Record a complete, durable log of every action** from the first version. It is the mechanism with the best public record and the fallback when others fail.
- **Limit "allow always"** to a named command and folder, and never let it cover deletion.
- **Write a compensating action for each tool that changes an outside system**, or require approval before it runs, because no surveyed harness will do this for you.
- **Publish successful recoveries and recovery rates** if you run agents at scale, since that evidence does not exist yet.

## Quotes
> a missing label means not found, not not used

> no harness measures its own recovery

> Labels hold at the cutoff and are tied to archived snapshots.

## Related
- [Replication package](https://doi.org/10.5281/zenodo.24122560), which also logs the 21 departures from the frozen protocol
- [ALAS](https://arxiv.org/abs/2511.03094), [Atomix](https://arxiv.org/abs/2602.14849) and [Cordon](https://arxiv.org/abs/2606.17573), research runtimes with transactional guarantees
- [Built to Remember, Shipped to Forget](https://arxiv.org/abs/2610.34620), the same gap studied for persistence in LangGraph deployments
- [Safe to Resume?](https://arxiv.org/abs/2608.29381), on why correct rollback can still be insecure
- [AgentStripes](https://arxiv.org/abs/2610.18603), graded evidence for maturity claims in agent repositories
