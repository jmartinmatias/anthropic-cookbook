---
title: "How Third Moment Research runs 10,000 agents for 36+ hours"
authors: "OpenAI"
publisher: OpenAI
date: 2026-10-14
url: https://openai.com/index/third-moment-research
kind: article
theme: persistent-agents
source: oa/third-moment-research
read: full
---

# How Third Moment Research runs 10,000 agents for 36+ hours

**In one line:** When agents work for days, shorten the slow tool they keep waiting for, and put a second program around them that decides whether an unfinished job is retried, ended or handed to a person.

## Abstract
This is a customer story by OpenAI about Third Moment Research, a start-up that uses agents for research in quantitative finance. It runs 10,000 agents at the same time, each on an investigation of 36 to 48 hours. The useful parts are two repairs. A trading test that took about three hours made agents ask for its status over and over, and speeding it up reduced that waste. Agents that stopped too early were placed inside an outer harness that reads what they did and decides what to do next. The numbers describe scale and speed. How many investigations succeed, what they cost and how often the outer harness steps in is not reported.

## Problem
The company wants agents that become better at one specific job through use. Finance was chosen as an early field because success is easy to define. Two things stood in the way of long runs. Agents spent tokens and context on waiting for slow computations. And some stopped before the task was complete.

## What they did

### The working environment
- The standard Codex harness, OpenAI's program for coding agents, runs inside a Docker container.
- Each agent gets a terabyte of data, documentation and a repository with modules for features, model training on graphics processors, trading strategies and simulation.
- The harness lets agents plan, set objectives, start subagents and compact their context, which means shortening the history when it grows too long.
- The job is to improve a baseline trading system written by the company's engineers. An agent tests an idea on historical data, judges whether a gain is real or noise, and chooses the next experiment from the result.

### Repair 1: the slow tool
A backtest, which replays a strategy on past market data, covered a year of order-level data on US shares and took hours. Agents asked again and again whether it was done. Each question cost tokens and filled the context with status messages.

The team gave Codex, then running GPT-5.6, thousands of recorded runs with timestamps, together with the code. Codex found the bottleneck, profiled the backtest, and proposed caching and a tighter way of packing data in memory. The change went into production.

### Repair 2: the outer harness
Codex is treated as a subagent of a second harness that runs on GPT-6 Sol or GPT-6.1 Sol. When a task is left unfinished, the outer harness reads the trajectory, the record of actions and responses. It then chooses one of three things: retry, end the job, or pass it to a person.

### Choosing models
- GPT-6.1 Sol is used most. The company says it needs the fewest tokens and performs about as well as GPT-6 Astra.
- GPT-6 Astra gave the largest gain on an internal test that asks agents to make a live scoreboard service faster while keeping its output the same.
- GPT-5.6 Terra does narrow work such as checking for specific weaknesses.
- New models are tested at their highest reasoning setting on finding their way in a repository, writing efficient code and keeping up an investigation.

### Security before launch
Daybreak, a cybersecurity platform, lets agents attack the research environment before simulations start. The question is whether an agent could break out and reach the wider network.

### The improvement loop
The system looks for recurring weaknesses in agent behaviour, creates thousands of artificial scenarios around them, improves the agents on these and repeats. The story does not describe how the improvement itself is made.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Agents running at once | 10,000 | Company figure, period not given |
| Length of one research session | 36 to 48 hours | same |
| Backtest time | from about 3 hours to about 3 to 5 minutes, a 97% reduction | One year of US order-level data; fix found by Codex with GPT-5.6 |
| Tokens in one day | 1 trillion | Company total, day and workload not given |

The company also reports that its baseline trading system improved and that one session found an unexpected effect of hidden trades on an exchange. Neither comes with a figure.

## Limits
The story names no weaknesses of the present system.

Our caution: a vendor presents a customer that praises the vendor's products, with quotes from two founders.
- **No success rate.** We do not learn how many of the 10,000 sessions produce something useful, or how many the outer harness retries, ends or hands over.
- **No crash or restart is described.** A run of 48 hours will meet failures, and the story does not say what is saved or how a session continues.
- **Polling became cheaper but was not removed.** The agents still wait. The story mentions no way for a finished job to wake the agent.
- **The judge can be the same model as the worker**, with no figure on how often it decides correctly.
- **Many tries raise the chance of false finds.** Thousands of agents testing strategies on the same past data will find some that work by luck. The agents are said to separate gains from noise, but not how.
- **Cost is missing.** By our calculation, a trillion tokens shared by 10,000 agents would be 100 million each in a day. The story does not say that the two figures belong together.

## Use it
- Look at timestamps in your traces for repeated status checks before you change prompts or models. The one measured gain here came from a faster tool.
- Make slow jobs start in the background and wake the agent with the result, for waits longer than a few minutes.
- Put a supervisor outside the agent with exactly three outcomes, retry, end or ask a person, once runs are too many to watch.
- Count retries, endings and handovers per week, because this story shows how easily those numbers are left out.
- Test the sandbox for escape before every large launch, using an agent as the attacker.
- Keep a final data set that no agent may touch when many agents search the same data.

## Quotes
> While waiting, agents repeatedly polled for completion, wasting tokens and filling their context with status checks.

> The outer harness examines the trajectory when a task is left unfinished and determines whether to retry, terminate the job, or escalate to human review.

> It completes tasks with the fewest tokens while delivering performance similar to GPT-6 Astra.

## Related
The source links no publications. Notes in this library that bear on it:
- [The Agent Board](arxiv-2611.04100.md) puts numbers on the waiting problem: in a simulation, polling with full history cost 152,025 tokens over 24 hours, against 923 when the agent ended its turn and was woken.
- [Unfinished-Bench](arxiv-2611.17460.md) warns about the retry option. Pushing agents to finish raised rule violations, so "blocked" should be an accepted ending.
- [No Reset](arxiv-2611.41417.md) found less effort in long sessions over many tasks. The founders report the opposite impression for one investigation, without data.
- [Harness design for long-running apps](../harness/harness-design-long-running-apps.md) also places judgement outside the working agent, and describes how that judge had to be tuned.
- [How we contain Claude](../harness/how-we-contain-claude.md) explains why the environment has to hold when the model fails, which is what the Daybreak tests check.
