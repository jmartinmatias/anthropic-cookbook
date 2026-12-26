---
title: "The unreasonable effectiveness of ticketing systems for agents"
authors: "Harrison Chase"
publisher: LangChain
date: 2026-12-06
url: https://www.langchain.com/blog/unreasonable-effectiveness-of-ticketing-systems-for-agents
kind: article
theme: persistent-agents
source: lc/unreasonable-effectiveness-of-ticketing-systems-for-agents
read: full text; screenshots not viewed
---

# The unreasonable effectiveness of ticketing systems for agents

**In one line:** A list of tickets gives agents a definition of done, a place to wait for people, and a record of long work that survives outside the context window.

## Abstract
The author argues that communication is the hardest part of working with agents, and that ticketing systems, built for communication between people, already solve much of it. The article sorts uses by who creates a ticket and who completes it. People creating tickets for agents gives clear specifications and a way to measure success. Agents creating tickets for people handles approvals without blocking. Agents creating tickets for themselves and their subagents keeps long work organised. The examples come from conversations with Databricks and Factory and from LangChain's sales agent. No results are reported, and the article does not describe how to build such a system.

## Problem
Three needs recur when agents do real work: knowing what counts as done, keeping track of work that is too long for one context window, and getting help or approval from people who are not watching. Companies also struggle to see where agents could help, because their processes are specific to them.

## What they did
The article looks at each pairing of creator and worker.

### People create, people do
This is ordinary use in Linear, Jira and support desks. It organises long projects, tells others exactly what is needed, and shows afterwards what was done and by whom.

### People create, agents do
This section draws on a conversation with Ali Ghodsi of Databricks about how large companies adopt AI. The advice is to open a ticket for anything you want automated and close it when it is finished. It suits many similar and independent tasks that people can easily list and check. Customer support is the clearest example, partly because the tickets were already there. Where none exist, a company can create a ticketing system for the purpose. Closed tickets show how much was done, link it to business value, and give a number to improve the agent against. That is why the author says it solves specifications and evaluations.

### Agents create, people do
LangChain's sales agent (GTM Agent) runs all the time and helps with outreach, replies and accounts. Sensitive actions, such as sending an email or a LinkedIn message, still need a person. Each salesperson has a dashboard listing every task the agent cannot continue without them. This suits a background agent that does much of the work itself but needs help or approval at some points. It solves asynchronous approval: the request waits in a list, and the person answers when ready.

### Agents create, agents do
Factory's workstreams feature lets agents drive long goals, often by starting subagents. Keeping track of all that inside the context window would not work well, so the agents have their own ticketing system. They open tickets for themselves or for subagents, mainly for the system's own use. This suits autonomous agents with long goals. It solves two problems, lasting state and communication between agents.

### Summary of the three agent uses

| Direction | What the ticket carries | Best suited to | Problem it solves | Example |
|---|---|---|---|---|
| Person to agent | scope and what counts as done | similar tasks that are easy to check | specifications and evaluations | customer support |
| Agent to person | blockers and approvals | proactive agents needing sign-off | approval without waiting in a chat | GTM Agent |
| Agent to agent | a breakdown of the work | long autonomous goals | state over long periods | Factory workstreams |

### Moving between them
The categories can change over time. LangChain's sales team wants people to complete the first few tickets of a kind, let the agent learn from them, and then have it complete its own.

## Results
No measurements reported.

## Limits
The author presents the categories as fluid and says that GTM Agent is not fully autonomous.

Our caution: this is an opinion piece built on conversations, with company examples and no figures. It leaves out the working details a builder needs: what fields a ticket should have, who may close one, how two agents avoid taking the same ticket, how stale tickets are removed, and what the agent does while one is waiting. An agent that closes its own tickets also grades its own work, which weakens the claim that tickets provide evaluation unless something else checks the result. The plan for the agent to learn from completed tickets is an aim and has not been shown.

## Use it
- Write each ticket with one scope and one checkable finish condition when people hand similar work to an agent.
- Put blocked items in one list per person when an agent needs approvals, and let the agent carry on with other tickets.
- Store the work breakdown in a ticket list outside the context window once a goal needs several runs or subagents.
- Have someone or something other than the worker close the ticket when closed tickets are used as a measure.
- Track how often people approve a type of ticket unchanged before letting the agent complete that type alone.

## Quotes
> If you want to automate something, create a ticket for it, and then close it when it's done

> just doing it in context would not work well

> The hardest part of agent engineering is just communication

## Related
- How we built LangChain's GTM Agent: https://www.langchain.com/blog/how-we-built-langchains-gtm-agent
- How we build evals for Deep Agents: https://www.langchain.com/blog/how-we-build-evals-for-deep-agents
- Introducing ambient agents, on approvals for background agents: https://www.langchain.com/blog/introducing-ambient-agents
- Running subagents in the background: https://www.langchain.com/blog/running-subagents-in-the-background
- Factory workstreams documentation: https://docs.factory.com/workstreams/overview
