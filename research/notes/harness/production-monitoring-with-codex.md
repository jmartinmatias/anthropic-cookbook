---
title: "Production monitoring with Codex"
authors: "Anke Hao, Tony Loehr, Tony Alaniz"
publisher: OpenAI
date: 2026-11-24
url: https://developers.openai.com/blog/production-monitoring-with-codex
kind: article
theme: harness
source: oa/production-monitoring-with-codex
read: full
---

# Production monitoring with Codex

**In one line:** Let the agent start on an alert, gather evidence with read-only access and propose one reversible fix, let a named person approve it, and practise the whole path on past incidents before relying on it.

## Abstract
The article describes how Codex, OpenAI's coding agent, can help the engineer on call when an alert goes off. The agent collects logs, metrics, traces, code and deployment history, forms hypotheses about the cause, and proposes a limited fix with citations. A person approves, and both then check agreed signals of recovery. The authors, who help companies deploy Codex, advise rehearsing on past incidents and storing the result as a skill. The article announces a demonstration with Grafana, Kubernetes and Codex Security, but the text we read contains no worked investigation. It reports no measurements, so it is a process outline and not evidence that the process works.

## Problem
When an alert sounds at night, the engineer on call searches several systems by hand and tests one idea after another: a recent deployment, a spike in traffic, a failed dependency. The authors say they often see slow investigations and late alerts where monitoring is manual or incomplete.

## What they did

### The path of one incident

| Step | What happens | Who acts |
|---|---|---|
| 1. Trigger | An alert, an incident or a request from an operator | Monitoring system or person |
| 2. Collect | Logs, traces, metrics and the running state | Agent |
| 3. Correlate | Code, deployments, configuration and earlier incidents | Agent |
| 4. Form hypotheses | Possible causes backed by evidence, with tests that tell them apart | Agent |
| 5. Propose | One specific, reversible action linked to the evidence | Agent |
| 6. Approve | A named approver authorises the change. A refusal sends the proposal back for revision | Person |
| 7. Verify | Trusted recovery signals, agreed on beforehand. Without recovery, the investigation resumes | Agent and person |
| 8. Document | Findings, decision, result and follow-up work | Agent helps |

The "who acts" column is our reading of the text. Steps 2 to 5 can run before anyone is at the keyboard. The article does not say who or what applies the approved change.

### Access
The design has three parts: the observability platform that raises alerts and stores evidence, the environment in which Codex runs, and the layer that serves the model.
- Tell the agent which sources exist and where they are, much as you would brief a new site reliability engineer.
- Give read-only access as a rule.
- Begin with a small scope and widen it when an investigation needs more.
- Use service accounts in each system, so that access can be controlled resource by resource.

### The proposal
- The instructions should demand evidence and a citation for every judgement, so that the reviewer can follow the reasoning quickly.
- The fix should rest on that analysis, be limited in extent and, ideally, carry a rollback plan.
- It arrives as a report or a pull request.
- A second agent is optional. One agent then looks for the root cause and another challenges its hypotheses.

### Rehearsal, then a skill
Run the workflow on representative cases, such as past incidents, and improve the instructions after each one. The article names three exercises:
1. **Find the context that is needed.** List the connectors the agent used. Repeat the same incident with fewer sources, and note where evidence becomes too thin for a conclusion.
2. **Repair the instructions.** Find the step at which a person had to correct the agent, add the missing source or context there, and rehearse again.
3. **Compare set-ups.** Run the same incident with one agent and then with an added reviewer. Compare the time to find the cause, the time to mitigate, and how often a person had to correct the work.

Only when the process is largely stable should it be stored as a Codex skill or plugin for the team. The authors recommend turning runbooks (written procedures for incidents) into skills, because much of this knowledge otherwise lives only in people's heads.

## Results
No measurements reported. The article says what to compare in rehearsals but gives no times, correction rates or number of incidents.

## Limits
The authors name no limits, apart from advising rehearsal and human approval.

**Our caution:** this is OpenAI describing its own product, written by staff who deploy it for customers. The article leaves out much that a builder needs:
- **How an alert starts the agent.** No webhook, command, schedule or configuration is shown.
- **The announced demonstration.** Grafana, Kubernetes and Codex Security are each named once in the article and not explained. The page may have shown more in a form that the cached text does not hold.
- **Failure.** It does not discuss a confident but wrong root cause, or a tired approver who accepts it at night.
- **Hostile input.** Logs and traces can contain text written by outsiders. The article does not mention prompt injection, meaning instructions hidden in such data.
- **Cost.** Model, running time, token use and limits for each alert are absent.

Rehearsing on past incidents has a further weakness. If the agent can read the incident history, it may find the recorded answer. Hide the postmortem during the rehearsal.

## Use it
- **Start the investigation automatically, but not the repair.** This fits any alert where reading is harmless and changes are risky.
- **Give the agent its own read-only service account** in each system, and keep the credential that can change production outside its reach. The second half is our addition.
- **Require three fields in every proposal:** the evidence with links, the exact action and the way to undo it. Reject proposals that lack one.
- **Agree on the recovery signals before approval**, so that nobody chooses a flattering metric afterwards.
- **Remove one source at a time in rehearsals** to learn which connectors matter, before you grant wide access.
- **Record time to cause, time to mitigate and number of human corrections** for each rehearsal. Add a reviewer agent only if these improve.
- **Write the skill last**, after several rehearsals, when the steps have stopped changing.

## Quotes
> Turning runbooks into skills is our recommended approach to codifying this otherwise tribal knowledge.

> Find the step where someone had to correct Codex.

> A named approver authorizes the action.

## Related
The article refers readers to the Codex guide on subagents. The link is not in the text we read. Library notes that agree or disagree:
- [How Block orchestrates Claude Fable](how-block-orchestrates-claude-fable-across-thousands-of-pull-requests.md) draws the same line: agents may query logs freely, while production changes stay with people. Block requires two approvals for a deploy, and this article asks for one named approver.
- [Claude Code auto mode](claude-code-auto-mode.md) shows a weakness of approval steps: users accept 93% of permission requests.
- [How current models misbehave](how-current-models-misbehave.md) supports checking recovery in the source systems, because the agents' own reports were often incomplete or false.
- [Harness design for long-running apps](harness-design-long-running-apps.md) supports the optional reviewer agent, and adds that such a judge has to be tuned until it stops excusing faults.
- [Knowledge factory](knowledge-factory.md) also turns people's corrections into skills, but through a separate curator agent on a schedule.
- [Testing Agent Skills Systematically with Evals](eval-skills.md) gives a way to test the finished skill.
