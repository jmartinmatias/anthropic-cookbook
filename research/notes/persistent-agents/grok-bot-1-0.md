---
title: "Introducing Grok Bot 1.0"
authors: "xAI (no person named)"
publisher: xAI
date: 2026-11-11
url: https://grok.com/news/grok-bot-1-0
kind: article
theme: persistent-agents
source: gk/grok-bot-1-0
read: full text; the launch film is not in the text; the product documentation was checked for one point, named in Limits
---

# Introducing Grok Bot 1.0

**In one line:** Three months after its beta, Grok Bot moves from doing handed-over jobs to offering work unasked inside a team's chats and calls, with permission checks and fewer approval questions, and no figure for any of it.

## Abstract
xAI (SpaceXSI in the text) announces version 1.0 of Grok Bot, its persistent agents. Bots can now be shared with a team, join Slack, Microsoft Teams and video calls, notice work that needs doing and offer to take it on. They learn from everyone they work with. Three safeguards for shared spaces are named, and approvals are said to interrupt less because a Bot recognises permission already given. The post is a list of features. It shows which problems mattered after the beta and reports no test of the changes.

## Problem
In the beta a person handed work to a Bot. A team needs an agent that follows its discussions, sees unfinished work and knows who may see what. The list of improvements also suggests what bothered beta users: unreliable browsing, awkward sign-ins, too many interruptions.

## What they did

### Working among several people
- Team Bots, launched in September, can be shared with chosen people or groups.
- In a conversation a Bot follows who is involved, adds relevant information and offers to take on work.
- On a video call it takes part through the chat, brings in earlier conversations and keeps track of decisions. On Enterprise plans an administrator can switch meetings on.

### Taking initiative
A Bot monitors ongoing projects, notices what needs attention and suggests next steps from what it knows of the team's goals. It also follows up on unfinished work and coordinates with other Bots. The product launch examples show two degrees of freedom:
- It may prepare materials before a deadline without being asked.
- It raises research that contradicts the planned message, and has the campaign changed only after the team agrees.

### Learning
A Bot remembers preferences and decisions. If one person teaches it a better method, everyone who uses it can benefit. It can also suggest changes to how it works.

### Limits on what it does
- It respects each person's permissions.
- It asks before sensitive actions. The post does not list them.
- It checks whether information is fit for a public channel.
- It is said to recognise better when an action has already been authorised, so that it asks less often.
- New settings let people manage what a Team Bot knows, and analytics show how the team uses it.

## Results
No measurements reported. The claims of more speed, reliability and efficiency come without a figure or a comparison.

## Limits
The authors state no weakness, though the list of improvements implies some in the beta.

Our caution: the most important claim, that a Bot can tell what has already been authorised, is the riskiest and has no evidence. A Bot that wrongly infers permission acts without asking, and the post does not say how often this happens or how a person withdraws a permission. A method learned from one person and applied for all also lets one person's mistake reach everyone. The post mentions no review; the product documentation (note: [docs-grok-bot](docs-grok-bot.md)) says the owner or a manager of the Bot approves such lessons. For unasked offers there is no limit on frequency and no word on what happens when they are ignored.

## Use it
- **Let the agent prepare unasked and act after agreement.** Drafts and research are safe to start alone; changes others see are not.
- **Record each permission with its scope and end date**, if the agent is to ask less, so that it looks up a yes instead of inferring one.
- **Check the audience before every post**, once an agent carries knowledge from private to public channels.
- **Have one owner approve changes to shared behaviour**, when an agent learns from several people.
- **Count offers made, accepted and ignored** from the first day of unasked work.

## Quotes
> Bots respect each person's permissions, ask before taking sensitive actions, and check whether information is appropriate to share in a public channel.

> Bots better understand when you've already authorized an action and when they need to ask

## Related
The post links to no other publication. Closest in this library:
- [Team Bots](https://grok.com/news/team-bots) (note: [team-bots](team-bots.md)) explains the shared agents this version extends.
- [How we rebuilt LangSmith Chat into a persistent agent](https://www.langchain.com/blog/how-we-rebuilt-langsmith-chat-into-a-persistent-agent) (note: [how-we-rebuilt-langsmith-chat-into-a-persistent-agent](how-we-rebuilt-langsmith-chat-into-a-persistent-agent.md)) shows how permissions per person can work in a shared Slack thread.
- [Patterns for building persistent agents](https://www.langchain.com/blog/patterns-for-building-persistent-agents) (note: [patterns-for-building-persistent-agents](patterns-for-building-persistent-agents.md)) sets the limits on unasked offers that are missing here.
