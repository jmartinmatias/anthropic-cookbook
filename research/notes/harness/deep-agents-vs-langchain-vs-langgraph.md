---
title: "Deep Agents vs LangChain vs LangGraph"
authors: "Sydney Runkle"
publisher: LangChain
date: 2026-08-06
url: https://www.langchain.com/blog/deep-agents-vs-langchain-vs-langgraph
kind: article
theme: harness
source: lc/deep-agents-vs-langchain-vs-langgraph
read: full
---

# Deep Agents vs LangChain vs LangGraph

**In one line:** Choose the layer by how much the model may decide: a ready harness for open-ended work, a bare agent loop for control over context, and a graph when the steps are known.

## Abstract
LangChain maintains three open source packages, and this post explains when to use each. LangGraph is a runtime that executes a graph of steps durably. LangChain is a framework with model and tool integrations and a minimal agent loop. Deep Agents is a complete harness built from that loop plus middleware. The post advises starting with Deep Agents and moving down only when you need more control or fixed steps. It illustrates each choice with an example: a sales agent, a documentation question bot, and a rental application pipeline. The layers can be combined, so the choice is not final. It is guidance from the maintainer, with usage figures for one internal agent and no comparison of quality, speed or cost.

## Problem
The three packages overlap, and their names do not explain the difference. A builder can choose too little, and rebuild context management by hand, or too much, and give a model freedom in a process that should always run the same steps.

## What they did

### The three layers
| Layer | Role | Entry point | What it gives you |
|---|---|---|---|
| Deep Agents | Harness | `create_deep_agent` | Agent loop with context management already chosen |
| LangChain | Framework | `create_agent` | Minimal loop, integrations, middleware hooks |
| LangGraph | Runtime | a graph you define | Durable execution, streaming, human approval, recovery from faults |

Control increases as you go down the table, and ready-made behaviour decreases.

**Deep Agents** includes four main things: a filesystem for material that should not sit in the context window; subagents for specialised work; skills, meaning instructions and scripts loaded on demand; and memory that carries over between runs. The example passes a model, tools, a system prompt and `skills=["./skills/"]`.

**LangChain** offers a model that runs in a loop and calls tools. Middleware changes that loop at set points, usually to add fixed behaviour such as summarising when the context is nearly full or running a check at the end. The post notes that Deep Agents is this same agent with a set of middleware added.

**LangGraph** lets you write the steps as a graph. Both other packages run on it.

### When to use Deep Agents
Use it when you want a capable agent quickly. The example is LangChain's own sales agent. It keeps a memory for each sales representative, has skills for recurring jobs such as preparing a quarterly review, and uses subagents to research an account across call transcripts, news and customer records.

### When to use LangChain
Use it to build your own harness, or when you must control exactly which tools and context reach the model at each step. Applications that need very low latency often do. The example is a bot that answers questions from documentation: it searches a vector store in a loop until it has a good answer, and it needs neither subagents nor files.

### When to use LangGraph
Use it when the work does not fit a simple loop, or when fixed and model-driven steps are mixed. The example handles rental applications:
1. a model extracts income, credit and rental history;
2. fixed code scores them against the landlord's criteria;
3. fixed code approves clear cases, rejects clear failures and sends borderline ones to a person.

Only the first step uses a model, and that model has no tools, so it cannot act by itself. The advice for teams already on LangGraph is to stay if the value lies in the shape of the graph and its fixed steps, and to consider Deep Agents if the graph mostly lets the model decide.

### Combining them
An agent from `create_agent` or `create_deep_agent` can be one node in a LangGraph graph. A LangGraph graph can also be a subagent of either. When a mostly free agent needs one approval step, a compliance check or a business rule, middleware is enough. A custom graph is for cases that the hooks cannot express.

### How the layers came about
LangChain started in October 2022 as a quick way to run applications on language models. LangGraph followed in January 2024 because chains gave too little control. When models became good enough for one standard loop, `create_agent` was built on LangGraph. Deep Agents came in July 2025, inspired by Claude Code and Manus.

## Results
No comparison between the layers is reported. The post gives usage figures for one agent:

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Requests | Almost 10k per week | LangChain's own sales agent on Deep Agents |
| Active users | Over 150 | Same agent |
| Who starts the work | 26% users, 74% scheduled or triggered by events | Same agent |

## Limits
The post admits the basic trade: more freedom for the model gives more possible value and less reliability. It recommends fixed steps for sensitive work and for tasks that need no agent at all.

**Our caution:** All three packages belong to the author's employer, and the advice to begin with the largest one also leads towards its hosting product. No alternative outside LangChain is discussed. The usage figures show adoption, not quality. The post gives no numbers for overhead, although "Deep Agents v0.7", published a week earlier, puts the harness's fixed prompt at about 2,000 tokens per turn. Planning is absent from the list of built-in features because that release made it optional, so older descriptions of Deep Agents that present planning as standard are out of date.

## Use it
- Write the process as numbered steps first. If you can list them all, build a pipeline with fixed code and call a model only where text must be interpreted.
- Give a model no tools when it only extracts or classifies. This applies to any step that handles sensitive decisions.
- Start with a complete harness when the number and order of steps is unknown, and remove what you do not need.
- Put an approval or a compliance rule in a hook around the loop, not in the prompt, when it must always run.
- Send borderline cases to a person, and let code decide the clear ones.

## Quotes
> More autonomy gives an agent more potential value, at the cost of reliability.

> The core agent abstraction is pretty simple: an LLM, running in a loop, calling tools.

## Related
- [How middleware lets you customize your agent harness](https://www.langchain.com/blog/how-middleware-lets-you-customize-your-agent-harness), LangChain.
- [How we built LangChain's GTM agent](https://www.langchain.com/blog/how-we-built-langchains-gtm-agent), the sales agent in the example.
- [3 years of graph engineering with LangGraph](https://www.langchain.com/blog/3-years-of-graph-engineering-with-langgraph), LangChain.
- [Deep Agents overview](https://docs.langchain.com/oss/python/deepagents/overview), documentation.
- [Deep Agents v0.7](https://www.langchain.com/blog/deep-agents-v0-7), the release from the week before.
