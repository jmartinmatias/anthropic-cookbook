---
title: "Using Grok Bot to detect and respond to incidents"
authors: "xAI (no person named)"
publisher: xAI
date: 2026-10-20
url: https://grok.com/news/incident-sweep
kind: article
theme: persistent-agents
source: gk/incident-sweep
read: full
---

# Using Grok Bot to detect and respond to incidents

**In one line:** An agent can send hundreds of messages that cannot be taken back if a person sets the rules, approves the exact batch and wording, and the agent may then neither add to the batch nor carry on after a failure.

## Abstract
The support team at xAI (SpaceXSI in the text) runs two persistent agents for product incidents. IncidentWatch looks for sudden groups of similar support tickets and alerts an engineer. IncidentSweep closes the related tickets once the incident is over, in a batch that a person has approved. A third agent, Support Bot, answers customers while the incident lasts. The article is short but precise about who decides at each step, which makes it a good pattern for irreversible work in volume. It reports one incident and no error rate.

## Problem
Customers may report a fault before internal alerts fire or anyone has declared an incident, and support does not yet know what is wrong. After the fault is repaired, hundreds or thousands of people may be waiting. Answering one by one takes hours. A bulk macro is fast but gives little chance to spot a ticket that should not get the message.

## What they did

### During the incident
1. **IncidentWatch** runs every five minutes and reads the last 15 minutes of tickets, looking for a spike around one problem.
2. If the pattern matches no known incident, it alerts the support engineer on call with the apparent issue, the number of tickets and examples.
3. The engineer decides whether it is an incident and investigates with engineering. Meanwhile IncidentWatch holds the tickets that clearly match.
4. The team confirms the incident and posts it on the public status page.
5. **Support Bot** checks the held tickets against the confirmed incident and replies to those that match. It can return later with updates. No approval of these replies is mentioned.

### After the incident
1. An engineer tells **IncidentSweep** which tickets to consider, which to leave out, and the exact message.
2. It reviews each matching ticket and sets aside any it cannot connect to the incident with confidence.
3. It shows the proposed batch and the exact message. The engineer can check samples and make changes.
4. After approval it sends in small batches and records every action.
5. It never adds a ticket after approval. If anything fails, it stops and reports.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Tickets cleared after an incident | 204 in about 10 minutes | one incident on September 18, by the company's own account; one support engineer reviewed and approved the batch |

The comparison is a description: the same replies one by one would have taken hours.

## Limits
The authors name none. They say other teams are looking for similar workflows.

Our caution: it is one incident, chosen by the vendor. The text does not say how many tickets IncidentSweep set aside, how many customers received a wrong message, or whether the 10 minutes include setting the rules and checking samples. The claim that IncidentWatch notices problems before internal alerts do comes with no count of early, late or false alarms. The approval covers a sample, so its worth depends on how well the agent sorts out doubtful tickets, and that is not measured. How the rules against adding tickets and carrying on are enforced, in code or in the prompt, is not said.

## Use it
- **Approve a frozen list and exact text**, when an agent sends or changes many things at once. Anything found later needs a new approval.
- **Make the agent show what it left out**, not only what it included, and let doubtful cases go to a person.
- **Send in small batches, log each action and stop at the first failure**, whenever an action cannot be taken back.
- **Separate noticing from deciding.** Let an agent raise an alarm with examples, and let a person declare the incident.
- **Enforce the freeze in code**, with the approved ticket numbers as the only ones the sending tool accepts. This is our addition.

## Quotes
> It never adds tickets after approval, and if anything fails, it stops and reports what happened.

## Related
The article mentions an earlier post about Support Bot without a link in our copy. Closest in this library:
- [Production monitoring with Codex](https://developers.openai.com/blog/production-monitoring-with-codex) (note: [production-monitoring-with-codex](../harness/production-monitoring-with-codex.md)) handles the technical side of an incident, also with a person who approves one specific action.
- [Claude Code auto mode](https://www.anthropic.com/research/claude-code-auto-mode) (note: [claude-code-auto-mode](../harness/claude-code-auto-mode.md)) reports that people accept nearly all single questions, a reason to prefer one careful approval of a batch.
