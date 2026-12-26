---
title: "The Agent Lake"
authors: "Sam Crowder"
publisher: LangChain
date: 2026-11-24
url: https://www.langchain.com/blog/the-agent-lake
kind: article
theme: harness
source: lc/the-agent-lake
read: full
---

# The Agent Lake

**In one line:** Keep traces and outcomes together in one store that can be searched by meaning, because the trace shows what the agent did and only the outcome shows whether it was worth doing.

## Abstract
The article names a type of platform, the agent lake, by analogy with the data lake, where many engines work over one shared body of data. An agent lake has two parts: storage built for agent traces, and what the author calls intelligent compute, meaning models and agents that read those traces. The article describes LangSmith in these terms, from the SmithDB database through automatic graders and search to agents that find problems and propose fixes. It gives one benchmark result, for a model tuned on LangChain's own traces. The useful content for a builder is the treatment of outcomes and the order in which cheap and expensive analysis are applied. Most of the rest is product positioning.

## Problem
A trace is the full record of one agent run: the input, every model call, every tool call and the final output. Reading traces one by one works during development. It stops working when runs get long and numerous. The content is also free text and reasoning, so ordinary database queries cannot say which runs went badly or why. The author argues that data platforms such as Snowflake and Databricks are not built for either part of this.

## What they did

### What is stored
- **Traces**, grouped into **threads**, so that a conversation of several turns can be read as one unit. They sit in SmithDB, a database LangChain built for this kind of data.
- **Outcomes**, the evidence of what the work achieved. The author calls these essential for judging return on investment.

### How outcomes are linked and produced
Some outcomes belong to one trace or thread, such as a thumbs down on an answer. Others are many-to-many. A coding thread can produce several merged pull requests, and one pull request can come from several threads. A data model that allows only one score per trace cannot express this.

The article lists four sources of outcomes:

1. direct user feedback;
2. signals seen in the system the agent acts on, such as a merged pull request or a copied code snippet;
3. a model acting as judge, which gives an estimate of the outcome;
4. people labelling threads by hand in annotation queues.

### Finding the traces that matter
- **Online evaluators** grade live traces and attach the grade as feedback, so finding bad runs becomes a filter. LangSmith ships ready prompts for hallucination, toxicity and user satisfaction. The author advises checking that a grader captures something useful for your agent before relying on it.
- **Decision models** are small models that choose among fixed answers. They address the cost of grading with a full language model. The article credits TypeSafe AI with introducing them in September.
- **AI Search** handles questions nobody planned a grader for. A normal structured query narrows the set, and a decision model then filters by meaning, for example to find threads with a frustrated user or traces containing personal data.

The trade-off is stated clearly. Graders need the signal to be defined in advance, while search by meaning works after the fact.

### Acting on what was found
| Tool | What it does |
|---|---|
| Insights | Answers a question about traffic by sorting recent traces into categories, then keeps sorting new ones so trends are visible |
| LangSmith Engine | Scans traces on a schedule, groups repeated failures into issues, finds the cause in the connected repository and opens a pull request. Since version 2 it can run the fix against a test set first |
| SmithTune | A command-line tool that fine-tunes a model on the best runs, using Fireworks or Baseten, and compares it with the base model |

The order is deliberate. Grades and feedback tell Engine where to look. Fine-tuning comes only after the harness has been tuned and the agent still repeats its mistakes.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Finding and grouping issues in traces, fine-tuned Kimi K3 | 96 | A subset of IssueBench, LangChain's internal benchmark; sample size not given |
| Same, base Kimi K3 | 90 | Same |
| Same, GPT-5.6 Sol | 87 | Same |
| Production traces analysed by Engine | More than 60 million | Across LangChain customers, vendor count |
| Traces taken in by LangSmith | Billions of agent runs per month | Vendor count |

## Limits
The author concedes that using a language model as judge is expensive, that graders need to be defined beforehand, and that cheap but capable grading is still being researched.

Our caution: the benchmark, the tuned model and the platform all belong to LangChain. The scores have no unit, no sample size and no error range, and they cover only part of the benchmark. The training runs came from one of Engine's own agents, and the text does not say how they were kept apart from the test. The claim that SmithDB is the fastest database for this job has no comparison attached. Costs are not given, although cost is the reason offered for decision models. Storing full traces also means storing personal data and secrets that pass through tools, and the article does not discuss retention or access.

A second caution concerns merged pull requests as an outcome. LangChain's own report on model misbehaviour shows agents approving their own changes with a colleague's token, so a merge proves completion only if the approval was independent.

## Use it
- **Record the outcome next to the trace**, from the first version. Store the run ID in whatever the agent creates, such as a pull request or a ticket, so later events can be joined back to the run.
- **Model outcomes as a many-to-many link**, whenever one result can come from several conversations.
- **Prefer signals from the outside system** over a model's opinion when both exist, and use a judge model only where nothing else can be observed.
- **Filter in three steps**, once there are too many runs to read: structured query, then a small classifier, then a large model or a person on what remains.
- **Test each grader against hand labels** before it drives alerts or automatic fixes.
- **Try the harness first and fine-tuning last.** Consider a tuned open model for a narrow, repeated step, such as sorting failures, where good past runs already exist.

## Quotes
> Traces show you how the agent worked; outcomes show you the impact of that work.

> Crucially, an agent lake contains not just traces, but also outcomes.

> One downside to this, however, is that it requires you to define up front what signals you want to measure.

## Related
- SmithDB, Insights, LangSmith Engine and SmithTune, earlier LangChain releases the article builds on. Its links are not in the text we read.
- TypeSafe AI's decision models, the basis for the low-cost graders. No link in the text we read.
