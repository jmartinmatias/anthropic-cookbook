---
title: "Introducing Grok Bot"
authors: "xAI (no person named)"
publisher: xAI
date: 2026-08-11
url: https://grok.com/news/introducing-grok-bot
kind: article
theme: persistent-agents
source: gk/introducing-grok-bot
read: full text; the launch film and the expandable example runs are not in the text
---

# Introducing Grok Bot

**In one line:** The launch post presents agents that work in the user's own apps from a cloud computer, learn a job by watching it once, and return only for approval, and it backs this with staff praise instead of data.

## Abstract
xAI (SpaceXSI in the text) launches Grok Bot in beta: persistent agents, called Bots, that sign into a person's tools and keep working while the person is away. Several can work together, with one managing the rest. A Bot can learn a workflow by observing it and repeat it as a saved routine. Independence is described as something that grows with habit. The post does not say which actions need approval and gives no success or error rate, so it is useful as a picture of use and weak as evidence.

## Problem
According to the post, other AI tools stop before the job is finished, or ask people to build automations first. Work stalls when the person steps away, and someone still has to carry results between agents and apps.

## What they did
- **A computer in the cloud.** Bots sign into apps and websites there, including those without a usable API or MCP connection (MCP is an open protocol that lets agents use tools). Work should end in the real tool, such as an updated customer record.
- **Work by message.** A person writes to a Bot from desktop or phone and continues the same thread on either.
- **Several Bots.** Staff often run one Bot for each kind of work, with a "chief of staff" above them. Bots message each other and share context in threads. In a group chat they pass on work, decide who owns it, and call the person in for judgement.
- **Teaching by showing.** The Bot follows along while the user does a job, saves the steps as a routine, accepts corrections, and runs it alone the next time.
- **Growing independence.** Bots remember preferences and special cases. The post says that after a few tasks they know when to ask and when to go on, and later pick up work unasked. One employee first checked every 15 minutes and then stopped.

### Where people decide, in the sales examples
| Example | Done by the Bot | Left to a person |
|---|---|---|
| Outreach | Research overnight, scoring, drafts in the seller's voice | Approving the drafts |
| Demo preparation | Checks and repairs the demo environment overnight | Nothing named |
| Pipeline upkeep | Cleans customer records, flags stalled deals, posts a weekly scoreboard | Nothing named |

The split is our reading. Only the first example states an approval.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Own efficiency, as felt by one employee | "2-3x" | a quotation from one person in sales, who no longer reviews the work; no method |

No model is named.

## Limits
The product is a beta, and business customers had to join a waiting list. The authors admit no failure.

Our caution: the named voices appear to be the vendor's own staff. The strongest quotation praises a Bot because its work is no longer checked, so an error could go unnoticed. The claim that a Bot learns when to ask is untested, and nothing says how a user sets that limit. A routine learned from one demonstration may break when a screen changes, and the post does not say what happens then. It says that Bots share a computer, while the [design article](designing-grok-bot.md) three weeks later says each has its own. That matters, because sign-ins on a shared computer reach every Bot.

## Use it
- **Teach a routine by demonstration, then review the first runs**, when a job is easier to show than to describe. Review again after the app changes.
- **Write down which actions always need a yes**, such as sending, paying, deleting and publishing. Do not leave that line to what the agent has picked up.
- **Put the finished draft in the tool where it will be sent**, so that approval is quick.
- **Keep checking a sample after trust has grown.** A person who no longer looks cannot tell whether the agent is still right.

## Quotes
> They finish jobs end to end, and only come back when something needs your approval.

> it does it without me verifying and reviewing.

## Related
The post links to no other publication. Closest in this library:
- [Introducing Grok Bot 1.0](https://grok.com/news/grok-bot-1-0) (note: [grok-bot-1-0](grok-bot-1-0.md)) lists what changed three months later, including approvals.
- [What We've Learned Building Proactive Agents](https://www.langchain.com/blog/what-weve-learned-building-proactive-agents) (note: [what-weve-learned-building-proactive-agents](what-weve-learned-building-proactive-agents.md)) ties more autonomy to corrections that have stopped, which is firmer than habit.
