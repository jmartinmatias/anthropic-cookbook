---
title: "Goal Engineering: How to Design Goals"
authors: "Harrison Chase (LangChain), Mihir Garimella and Anshul Gupta (Actively AI)"
publisher: LangChain
date: 2026-11-14
url: https://www.langchain.com/blog/goal-engineering
kind: article
theme: persistent-agents
source: lc/goal-engineering
read: full
---

# Goal Engineering: How to Design Goals

**In one line:** Draw an agent's responsibility around work that one person can review in one sitting, because feedback is how it learns what nobody wrote down.

## Abstract
The article asks how to set the scope of an agent that pursues an open goal. Its answer is to choose the scope that makes human feedback easiest to give, because agents mostly fail for lack of context, and the hardest context to supply is unwritten taste and judgement. The evidence is one case, Actively AI, which builds agents for sales teams. Its first design gave each prospective customer an agent; the second gave each kind of job an agent working across many customers. The authors say the second made reviewing easier and let a lesson from one case apply to the rest. They report no figures, so this is a well argued design lesson resting on one company's account.

## Problem
An agent pointed at the wrong scope wastes tokens. As agents move from work that can be checked automatically to subjective work done beside people, they need to learn matters such as how bold a brand can be. That knowledge sits in people's heads. If the agent cannot take in feedback well, it soon becomes useless.

## What they did

### The argument
1. Agents often fail because context is missing.
2. Documents and service access are relatively easy to supply. Unwritten expertise is hard, and it reaches the agent only as feedback from an expert.
3. So the main constraint on performance is often learning from feedback.
4. So the scope, and the review screen, should be designed to make feedback easy, frequent and good.

The article also points to Hone, where choosing metrics for the agents to improve is a central part of setup.

### First design at Actively: one agent for each account
An account is a prospective customer. Each agent had the goal of moving its account forward, and proposed actions for a salesperson to approve. This looked sensible, because the goal was narrow and the account's facts seemed the most important context.

Two things broke:

- **Too much switching.** Each agent did many kinds of work spread over time, so only a few items were ready for review at once, and salespeople kept moving between agents.
- **Lessons stayed in one place.** How to write outreach, reply, or judge how forceful to be applied to every account, but each agent learned it separately. Sharing across agents was awkward.

### Second design: one agent for each job
The new agents, called motions, are built on Deep Agents, LangChain's open-source harness. A motion covers one job, such as first outreach or early progress of a deal, across many accounts. How to do that job is poorly defined and partly depends on the salesperson's own preferences.

Because the tasks in a motion are alike, a salesperson can review them together, and a correction to one applies to the others.

### Splitting the two kinds of context
Facts about an account are mostly written down already and are objective. Separate background agents gather them for each account, and a motion pulls in what it needs. The working agent is therefore organised around the knowledge that has to be taught, and the gathered facts are treated as a supply.

### The review screen
The authors recommend investing heavily in a review experience that people enjoy, since the ease and quality of feedback limit how fast the agent improves. They expect human review to stay valuable, because it extracts knowledge in a form that agents can use, and over time it allows more autonomy.

## Results
No measurements reported.

## Limits
The authors do not list limits. They accept that human review takes a lot of time.

Our caution: this is a single case, told by the company that built it together with the vendor of its harness. There is no comparison of correction rates, review time or sales before and after. The article does not say how a correction is stored, how conflicting preferences from two salespeople are handled, or how a wrong lesson is removed once it affects every account. Sharing lessons widely also spreads mistakes widely. The closing prediction, that prompt and context engineering will disappear, conflicts with LangChain's own articles from the following weeks, which still treat context as central.

## Use it
- List what the agent must be taught by a person, and scope the agent so that all of it is learned in one place.
- Prefer one job across many cases when the way of working is the hard part, and the facts of each case are already recorded.
- Gather case facts with separate background agents, and pass them in when needed.
- Group similar items for review when each agent produces only a few at a time.
- Count how often the same correction is repeated; a repeat across agents is a sign that the scope is wrong.
- Record who gave a correction and what it covers before applying it to every case.

## Quotes
> The trickiest context to give the agent is context that is not written down anywhere already.

> The bottleneck for agents performing is often them learning from feedback.

> Prompt engineering and context engineering will disappear, but goal engineering will remain.

## Related
- From tasks to goals: https://www.langchain.com/blog/from-tasks-to-goals (note: [from-tasks-to-goals](from-tasks-to-goals.md))
- Actively AI: https://www.actively.ai/
- Hone's launch post: https://x.com/hone/status/2108218574926176490
- Deep Agents: https://github.com/langchain-ai/deepagents
