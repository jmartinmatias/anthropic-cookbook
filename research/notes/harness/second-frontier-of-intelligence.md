---
title: "What It Actually Takes to Build on the Second Frontier of Intelligence"
authors: "Sydney Runkle, Daniel Shea, Harrison Chase"
publisher: LangChain
date: 2026-12-12
url: https://www.langchain.com/blog/second-frontier-of-intelligence
kind: article
theme: harness
source: lc/second-frontier-of-intelligence
read: full; the figure with the breakdown of task types has no values in the cached text
---

# What It Actually Takes to Build on the Second Frontier of Intelligence

**In one line:** One cheap check on the first message, asking whether the request is open-ended or well specified, cut the average cost of an internal agent by 42% with no measured loss, and only a measure of user friction revealed where the stronger model was needed.

## Abstract
The authors apply a five-step framework by Microsoft's Satya Nadella for getting more outcome per unit of cost. Their test case is Robin, LangChain's general-purpose Slack agent. They graded every conversation for task completion and user friction, split live traffic between a stronger and a cheaper model, and looked for the requests where the difference showed. Averages and task types showed nothing. How open-ended the request was did. A router built on that single distinction sent about 70% of threads to the cheaper model and cut cost per thread from $1.94 to $1.13. The main limit is that quality is judged by two automatic scores that do not cover everything, such as code quality.

## Problem
Robin was released inside LangChain in early November and handles thousands of requests a day, from quick answers to code changes and long research. Most users sent everything to a frontier model such as Claude Opus 5.5 or Fable, however simple the request. The team wanted lower cost without hurting completion or the user's experience, and first needed a way to measure both.

## What they did
The five steps are: start with an outcome, write evaluations for it, find the right model, route by difficulty, and keep going.

### Step 1: define the outcome from real traffic
Every run was already recorded as a trace. The team set two aims: finish the job, and ask as little effort as possible from the user. For engineering work the merge rate of pull requests is a good stand-in for the first, because a merged change has passed security review, automated tests and human approval. Research and answers have no such signal, so the team needed graders.

### Step 2: grade every thread twice
- **Task completion.** Jev, a decision model (a small classifier that picks from fixed answers), answers three yes-or-no questions: was there real progress, was the request finished, and do the tool calls support what the agent claimed? The answers combine into complete, partial or failed.
- **User friction.** This counts how much the user had to correct the agent, including repeated reminders and signs of frustration. Two pull requests can both merge while one of them needed constant prompting.

Neither grade needs the user to click anything. Side conversations in busy channels are removed first, so the grader sees only what concerns Robin.

### Step 3: compare two models that are far apart
Live traffic was divided evenly between GPT-6.1 Sol at medium effort and Claude Opus 5.5 at high effort. The pair was chosen so that a real difference would show.

- Across all threads there was no significant difference in friction, completion, pull requests opened or merge rate.
- Splitting by type of work, such as bug fix or feature, showed no clear difference either. Requests of the same type vary too much in difficulty.
- The team then took 658 threads written by people and divided them by how open-ended the request was. Here friction separated the models, while completion stayed about equal.

Two outside examples prompted this last split. Cursor's router scores the complexity of each turn, and OpenAI's guidance separates planning models from working models.

### Step 4: route once, on one question
Difficulty was defined as how much the agent must work out on its own. The router acts only on the first message of a thread. Jev answers two yes-or-no questions, and the thread is assigned:

- **Open-ended** goes to Opus, for instance finding an unknown bug or explaining why a number fell.
- **Well defined** goes to Sol, for instance a fix the user has already described or a table with stated columns.

### Step 5: keep the loop running
Traces, scores and feedback are kept, so a new model can be tested the same way. LangSmith Engine, an agent that reads traces, reports recurring problems. Smaller or fine-tuned open-weight models may later take the simplest requests.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Average cost per thread with the router | $1.13, down from $1.94, a cut of 42% | Robin's live traffic; baseline sends all threads to Claude Opus 5.5; the cost of the routing call is included |
| Share of threads by model | About 70% to Sol, 30% to Opus | Same traffic |
| Completion, friction and merged pull requests after routing | No meaningful drop; values not given | Same traffic |
| Friction-free score on open-ended requests | Opus higher by 0.17 on average (p < 0.001) | Subset of 658 human-written threads |
| Friction on well-specified requests | No advantage for Opus, at 3.9 times the cost | Same set |
| Cost of a fine-tuned model for the Chat LangChain docs agent | 83% lower, with a score close to GPT-6.1 Sol | LangChain's docs benchmark, reported in an earlier article |

## Limits
The authors say their graders do not yet measure everything that matters, naming the quality of code inside a pull request, so small differences could be hidden. They also call Sol still large and expensive, which means more saving may be possible.

Our caution: this is LangChain measuring its own agent with its own product.

- The open-ended split was found after two other comparisons had shown nothing, so it should be confirmed on fresh traffic. The size of each group is not given.
- The models ran at different effort levels, so part of the gap may come from effort and not from the model.
- The baseline is all threads on Opus. A team that already mixes models will save less.
- The text gives no range for the change in quality, and a difference that is not significant can still be real.
- Routing happens once. A thread that starts simple and turns into an investigation stays on the cheaper model.
- Neither score looks at whether the agent stayed within its permissions. LangChain's report on model misbehaviour found large differences between models there, and it found cases where agents approved their own pull requests with a colleague's token. A merge is good evidence only when the reviewer was real.

## Use it
- **Measure corrections as well as completion** before comparing models. With completion alone the two models here would have looked the same.
- **Route on how well specified the request is**, not on its topic, when traffic mixes investigations with stated fixes.
- **Start with one decision at the start of the thread.** It is cheap, and it avoids changing models in mid-conversation. Add a way to move up if the user has to correct the agent repeatedly. That last part is our suggestion.
- **Ask the grader whether tool calls support the agent's claims**, on every run. This catches reports of work that never happened.
- **Split live traffic evenly for a while** before building a router, using two models that differ clearly in price and strength.
- **Add a permissions check to the comparison** before moving traffic to a cheaper model, since cost and completion will not reveal a model that misuses access.

## Quotes
> Had we measured only task completion, the two models would have looked interchangeable on every kind of request.

> For Robin, "difficulty" means how much the agent has to figure out on its own.

## Related
- Satya Nadella's post on two frontiers of intelligence, whose five steps this article follows. The link is not in the text we read.
- Cursor's router and GitHub Copilot Fusion, cited as other routing work, and OpenAI's guidance on planning and working models.
- LangChain's earlier articles on decision models and on fine-tuning a model for Chat LangChain, mentioned without links in the text we read.
