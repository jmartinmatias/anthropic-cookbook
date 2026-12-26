---
title: "What We've Learned Building Proactive Agents"
authors: "Sydney Runkle"
publisher: LangChain
date: 2026-11-17
url: https://www.langchain.com/blog/what-weve-learned-building-proactive-agents
kind: article
theme: persistent-agents
source: lc/what-weve-learned-building-proactive-agents
read: full text; figures not viewed (two described from their captions on the live page), linked talk not read
---

# What We've Learned Building Proactive Agents

**In one line:** Once agents start their own work, human attention is the scarce resource, and memory plus a fast review screen are what protect it.

## Abstract
The author draws lessons from two agents LangChain runs internally: GTM Agent for sales and Robin for engineering. Both act on outside events, on schedules set by developers, and on schedules they set themselves. The argument is that each unasked message costs a person attention, so the agent must learn what matters and present it well. Memory supplies the first, drawn from past examples, present feedback and later outcomes. Interface design supplies the second, through few interruptions, quick reviews and presence in tools people already use. The article reports one usage figure and no measure of whether the agents' messages were worth receiving.

## Problem
A proactive agent has no prompt telling it what the person wants at the moment it wakes. It can fetch fresh facts from an inbox or calendar, but it cannot see preferences there. If it speaks too often it is ignored or muted. As agents take on more goals, the person who approves their work becomes the bottleneck.

## What they did

### What wakes the agents
- **Outside events:** Robin reviews a pull request when one opens.
- **Schedules set by developers:** a nightly memory update, or a weekly search for stale pull requests.
- **Schedules set by the agent:** a reminder to return to a thread tomorrow. GTM Agent creates its own schedule for a daily brief after a user asks for one.

### Where memory comes from
The article uses an inbox assistant as its example and ties each signal to a point in time.

- **Seed, from the past.** The sent folder can be loaded before the first run, so the assistant already knows how the person writes and with whom.
- **Feedback, from the present.** A rewritten draft, or a rejection with a reason, teaches voice and judgement.
- **Outcomes, from the future.** Whether a sent email gets a reply shows what works.

### Keeping memory useful
Storage is easy, since a file is often enough. Three upkeep problems remain: deciding what is worth saving and how important it is, noticing when something has expired, and merging new information so that a second copy does not later contradict the first. The common answer is "dreaming", a scheduled background job that reads recent traces and updates memory before the next run.

To judge whether memory helps, the author suggests choosing outcomes that good memory should improve and following them. For the inbox assistant these are the time until a draft is approved and the share of its emails that get replies. For any proactive agent, the author adds the share of its check-ins that the person acts on.

### Earning autonomy
Autonomy should follow evidence. When the person has stopped changing the meeting times the assistant proposes, it can be allowed to book meetings alone. Memory is what makes this possible, because a corrected mistake is not repeated.

### Designing for limited attention
**Only useful interruptions.** GTM Agent's review screen sorts conversations into those waiting on the person, those needing a draft reply, and those needing none. For Slack, Robin uses Jev as a decision model for when to join a conversation (the article does not explain Jev further). It can then watch a thread and speak when it has something to add. A caption on the live page describes a figure with four cases: useful action, useful silence, noise, and missed opportunity.

**Quick to review.** Review is the route by which taste and judgement, rarely written anywhere, reach memory. A backlog of email drafts was slow to clear in Slack, so the team built a separate screen for that work.

**In the usual place.** People can message the agents or tag them in a channel, where colleagues also see how they are used. An agent invoked in a thread can schedule follow-ups and post back into that thread. Posts are short. Robin leads with a headline of one or two sentences and puts detail in a reply. Its review requests carry a one-line summary, the size of the change and a button to claim the review.

### What broke
Slack was slow for clearing many drafts at once, which led to the separate screen. The author also calls an agent that joins a conversation unannounced annoying, which is why Robin has a decision model.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Runs started by a schedule instead of a person's prompt | more than 70% | Managed Deep Agents, the platform both agents use; vendor figure with no period or sample given |

## Limits
The author calls memory upkeep hard and judging its value another hard part. The suggested measures are proposals; no values are given for LangChain's agents.

Our caution: these are lessons from one company's two agents, written by the vendor of the platform. The 70% figure can be read as covering all users of the platform or only these agents, and it shows how runs begin, with no sign of whether they were useful. The steps for loosening approval are an idea with no thresholds, and nothing is said about taking autonomy back after a mistake.

## Use it
- Record what share of the agent's unasked messages people act on, from the first day of a proactive agent.
- Load memory from existing work, such as sent mail, before the first run.
- Date every memory entry that can expire, and merge new facts into old entries.
- Widen permission for one kind of action at a time, once people have stopped correcting it.
- Build a separate review screen when more than a few approvals arrive together, and keep chat for single ones.
- Lead each message with the result in one or two sentences, and put the detail in a reply.

## Quotes
> People have a finite context window too, with only so much time and attention to give.

> It has to be proactive without being annoying.

> When your direct reports get really good at their jobs, you might find that you've become the bottleneck, and the same is true for agents.

## Related
- Goal Engineering, quoted in the article: https://www.langchain.com/blog/goal-engineering (note: [goal-engineering](goal-engineering.md))
- Why aren't you building proactive agents yet?: https://www.langchain.com/blog/proactive-agents
- Agents are going async: https://www.langchain.com/blog/agents-are-going-async
- New context engineering challenges in late 2026: https://www.langchain.com/blog/context-engineering-challenges-late-2026
- The five components of building a "company harness": https://www.langchain.com/blog/components-building-company-harness
- Anthropic, components of agent memory: https://www.anthropic.com/research/components-of-agent-memory
- Hone, introducing Engines: https://hone.com/blog/introducing-engines/
