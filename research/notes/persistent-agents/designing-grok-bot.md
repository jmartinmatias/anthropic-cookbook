---
title: "Designing Grok Bot for a world of persistent agents"
authors: "xAI (no person named)"
publisher: xAI
date: 2026-09-03
url: https://grok.com/news/designing-grok-bot
kind: article
theme: persistent-agents
source: gk/designing-grok-bot
read: full text; figures and interface mock-ups known only from the words in them; the product documentation was checked for one point, named in Limits
---

# Designing Grok Bot for a world of persistent agents

**In one line:** Organise the product around named agents instead of chats, keep memory with each role and tools with the account, and show only as much of the work as people need to delegate it.

## Abstract
xAI (SpaceXSI in the text) explains the design of Grok Bot, a product in which people keep a group of long-lived agents. The team reduced the vocabulary of AI products to five objects and made the agent, called a Bot, the main one. It then decided how a Bot shows its state, how visible its computer is, what each Bot remembers, and how work starts without a prompt. The recurring lesson is that showing more of the work invites people to supervise it. The article is open about what was dropped, gives no measurements, and hardly says what a Bot may do without asking.

## Problem
Most AI products are built around a chat that a person opens, watches and leaves. That suits a question, but not an agent that should remember earlier work and carry responsibility while nobody is there.

## What they did

### Five objects
Everything else stays hidden until someone has a reason to care about it.

| Object | What it is |
|---|---|
| Bot | A persistent agent with its own identity, memory, runtime and tools |
| Chat | The place to talk with a Bot |
| Prompt | Context or instructions, used once, saved as a Skill, or started automatically as a Routine |
| Tool | Access to software, APIs, connectors, a shell or computer use |
| Artifact | A lasting output, such as a document, design, code or data |

The sidebar lists Bots, each with a name, avatar and title, because people rarely return to a chat beyond the last few.

### Showing state
- **Six states:** idle, thinking, working, waiting, blocked, done. The avatar's movement carries them.
- **Too little:** three animated dots did not tell people whether the Bot was working or stuck.
- **Too much:** one line about the current step made people ask for the other steps. User research found that they mainly wanted reassurance that the Bot was active and on track.
- **Final choice:** movement gives the reassurance, and hovering shows the current action.

### The Bot's computer
A Bot browses, handles files and runs software on a computer that is not the user's. The team tried a floating window, side by side, a modal and full screen, and found that prominence invited supervision. The result has three levels:

1. **Status:** an icon turns purple while the computer is in use.
2. **Preview:** a side panel shows the work beside the conversation.
3. **Takeover:** when the Bot needs help, the person opens it full screen, takes control and hands it back.

### Answers and actions in one transcript
Early versions answered nearly everything in prose, and users had to rearrange it. Now a Bot can reply with cards and widgets. Its own actions also appear in the conversation: creating a Routine, changing a setting, messaging another Bot. A sample card shows an email with buttons to send or discard it.

### Who knows what
- **Tools and Skills belong to the account**, because many Bots need the same abilities.
- **Memory and Routines belong to one Bot**, because one large shared memory would make it harder to give each role what it needs.
- **Group chats** give several Bots shared context for a project, while each keeps its own memory.
- **A coordinating Bot** came from users, some of whom made a "Chief of Staff" to direct the specialists. Dashboards, assignment boards and handoff controls were rejected as extra coordination work. Coordinating Bots do routine routing and fetch the user when a decision needs judgement.

### Work that starts without a prompt
A Routine is a standing job that starts on a schedule or an event. Sample triggers include a time of day, an opened pull request, failing checks, a new Slack message and a webhook (a call from another system). Routines began as a secondary setting and moved into the main interface once autonomous work depended on them. The transcript shows what ran, and the user checks results and handles exceptions there. Another Bot can also start a session.

### What was removed
Window and panel controls, viewing options for the computer, and details about the agent. An account can hold roughly 50 Bots and a group chat six. The test for each decision was whether it helped someone delegate or gave them another thing to manage.

## Results
No measurements reported. User research is mentioned without method, sample or figures.

## Limits
The authors say the line between operating and delegating keeps moving, and that this design shows where they place it today. They name no failure after launch.

Our caution: a vendor describes its own product, and the link between visibility and supervision rests on unpublished observation. The article does not say which actions need approval, how a person corrects a memory, what stops a Routine that has become useless, or how a coordinating Bot recognises a matter of judgement. A moving avatar proves activity, not correctness.

With tools shared across the account, a Bot that reads outside mail may have the same reach as one that handles money. The article says each Bot has its own computer. The product documentation (note: [docs-grok-bot](docs-grok-bot.md)) says all Bots of one user share a computer with its files, cookies and sign-ins, and that their separate screens are no security boundary. Trust the documentation on this.

## Use it
- **Make the agent the thing people return to**, with a name, a role and a memory, once work outlasts one conversation.
- **Keep memory per role and share skills**, when several agents serve one person. Limit tools per role as well, which this article does not discuss.
- **Show state first and steps on request**, and make "waiting for you" and "blocked" impossible to confuse with "working".
- **Write every self-made change into the transcript**, such as a new schedule, so that unattended work leaves a trail.
- **Put standing jobs where people see them daily**, with what ran, what came out and a way to pause.
- **Let one agent route work to the others** when a person has more agents than they can check, and write down which decisions must still reach the person.

## Quotes
> The more prominent we made the computer, the more the product encouraged users to supervise it.

> capabilities can be shared broadly while context remains with the role that needs it.

> Did this help someone delegate, or did it give them one more thing to manage?

## Related
The article links to no other publication. Closest in this library:
- [Goal Engineering](https://www.langchain.com/blog/goal-engineering) (note: [goal-engineering](goal-engineering.md)) also gives each agent one kind of job, but so that a person can review the work easily. Here the aim is that they need to look less.
- [What We've Learned Building Proactive Agents](https://www.langchain.com/blog/what-weve-learned-building-proactive-agents) (note: [what-weve-learned-building-proactive-agents](what-weve-learned-building-proactive-agents.md)) built a separate review screen for a backlog that this design leaves in the transcript.
