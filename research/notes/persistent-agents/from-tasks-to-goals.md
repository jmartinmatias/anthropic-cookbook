---
title: "From tasks to goals"
authors: "Harrison Chase"
publisher: LangChain
date: 2026-11-16
url: https://www.langchain.com/blog/from-tasks-to-goals
kind: article
theme: persistent-agents
source: lc/from-tasks-to-goals
read: full
---

# From tasks to goals

**In one line:** Giving an agent a goal hands it the decisions about what to do and when, so it needs triggers, stopping rules, tool limits, a way to ask questions and memory that a task never required.

## Abstract
The author asks what changes in an agent's design when people hand it a goal instead of a task. A goal states an outcome and is an ongoing responsibility, while a task states an action and ends. From that difference the article derives six practical needs: visible task lists, tighter control of tools, a channel for questions, a source of feedback, triggers with rules for doing nothing, and memory across runs. It works as a short checklist for a first design. It is an opinion piece without data, and it names each need without showing how to build it.

## Problem
Agents built for tasks rely on a person being there. The person supplies context, answers questions in the chat, and sees when the work is finished. With a goal such as maintaining a blog, or reducing someone's coordination work, the agent runs in the background and none of that happens by itself.

## What they did
The article compares tasks and goals point by point and gives a practical consequence for each.

### The agent chooses its own tasks
It breaks the goal into tasks, does some, and revises the list. It has to think of varied tasks, since suggesting the same ones again and again has little value. The builder should expose the agent's task list and prompt it to be inventive.

### Tool use becomes hard to predict
A request to send an email needs a mail tool and perhaps a calendar. A goal to reduce coordination work might need mail, texts, search, a browser or something nobody foresaw. The builder needs stronger control over which tools may be called.

### Questions need a place to go
With a task, the person is already in the chat. A background agent needs another way to ask, through Slack or a dedicated screen.

### Progress needs feedback
There are two sources. A metric can be followed automatically, and explicit human feedback can correct the agent's view of success. The author likes metrics because the agent can track them itself, but warns against optimising one blindly and says human feedback may be better. The goal should be designed so that feedback is easy to give. Builders should define how the agent judges its progress and let people correct that judgement.

### What wakes it, and when it should stay still
Four triggers are listed:

- a heartbeat at a fixed interval;
- a repeating schedule;
- a single scheduled reminder;
- a stream of events.

Each needs a counterpart: a way to stop, pause or ignore it. An agent that wakes every thirty minutes and asks the same unanswered question each time gives a terrible experience. The prompt must let the agent decide that nothing needs doing.

### Memory begins to matter
For single tasks the person can supply the context every time, so memory was seldom needed unless the same task was repeated. With an ongoing responsibility, the agent must carry decisions and feedback forward. If a person rejects a blog topic, that should shape later topics as well as the current draft.

### The person's new role
The person sets direction, defines boundaries and reviews progress, and no longer specifies each piece of work.

## Results
No measurements reported.

## Limits
The author does not list limits beyond warning about metrics and noisy triggers.

Our caution: this is a short opinion piece published by a company that sells agent tooling. It gives no example of a goal agent succeeding or failing, and the heading promises stopping rules that the text covers only in general terms. It leaves open how a goal ends, how to choose between competing tasks, and how to check that feedback changed later behaviour. The choice between a metric and human feedback is also left open, while the later [Building Persistent Agents](building-persistent-agents.md) calls a measurable target best practice.

## Use it
- Write a stop or pause rule beside every trigger you add to a goal agent.
- Keep a list of open questions with the date each was asked, and never ask again on a later wake-up while one is unanswered.
- Show the agent's current task list to the person who owns the goal, before it runs unattended.
- Limit tools by an explicit list when the goal is open, because the plan cannot be predicted.
- Save every rejection with its reason, and read those reasons when choosing the next task.
- Pair any metric with a regular human check of whether it still represents success.

## Quotes
> Sometimes doing nothing is the right action.

> Giving an agent a goal isn’t simply giving it a bigger prompt.

> Define how the agent will assess progress, and give people a way to correct its interpretation of success.

## Related
- Goal Engineering, on designing goals for easy feedback: https://www.langchain.com/blog/goal-engineering (note: [goal-engineering](goal-engineering.md))
- Building Persistent Agents, a later article that develops the same shift: https://www.langchain.com/blog/building-persistent-agents (note: [building-persistent-agents](building-persistent-agents.md))
