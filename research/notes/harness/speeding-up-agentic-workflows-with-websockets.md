---
title: "Speeding up agentic workflows with WebSockets in the Responses API"
authors: "Brian Yu, Ashwin Nathan"
publisher: OpenAI
date: 2026-04-22
url: https://openai.com/index/speeding-up-agentic-workflows-with-websockets
kind: article
theme: harness
source: oa/speeding-up-agentic-workflows-with-websockets
read: full
---

# Speeding up agentic workflows with WebSockets in the Responses API

**In one line:** Once a model writes about 1,000 tokens a second, the slow part of an agent is the service around it, and keeping one connection open with the conversation in memory made agent loops up to 40% faster.

## Abstract
Two OpenAI engineers explain how they cut the waiting time of agent loops such as Codex. Every step of an agent is a new request, and the service used to process the whole conversation again each time. With slow models nobody noticed. With GPT-5.3-Codex-Spark, a coding model built for over 1,000 tokens a second, it became the bottleneck. A first round of fixes improved the time to first token by close to 45%. The larger change was WebSocket mode, a connection that stays open and keeps the previous response in memory, so that only new input is processed. OpenAI gives gains of 30 to 40% for itself and three customers, mostly as "up to" figures. The post covers speed only. It says nothing about price, answer quality or what happens when the connection breaks.

## Problem
A Codex task takes dozens of requests: the model picks an action, the user's computer runs it, the result goes back, and so on. The time goes to three places:
- the service that checks and prepares each request;
- the model producing tokens on GPUs;
- the client running tools and building the next request.

GPT-5 and GPT-5.2 produced about 65 tokens a second, so the model hid the other two. The service treated each request as independent, and the repeated work grew with the length of the conversation.

## What they did

### Round one: make a single request faster
From about November 2025 the team
- kept rendered tokens and model settings in memory, to avoid repeating tokenization (turning text into the model's units) and some network calls;
- called the inference service directly instead of passing through services in between;
- made some safety classifiers faster.

This was not enough for the new model.

### Round two: a prototype that changed the interface
The team chose WebSockets over gRPC streaming, because messages could keep the shape developers already used. An engineer produced a first version by letting a Codex agent run overnight.

It treated a whole agent run as one long response. When the model called a tool, the service paused, sent the call to the client in a `response.done` event, and continued when the client sent the result in `response.append`. The user's computer was handled like a hosted tool such as web search. Preparation and closing work happened once per run. It was very fast, but developers would have had to learn a new way of working.

### What was released
Developers still send `response.create` with the same body, and continue with `previous_response_id`. The difference is behind the interface. For as long as the connection lives, the server keeps in memory:
- the previous response object;
- earlier input and output items;
- tool definitions and namespaces (named groups of tools);
- reusable pieces such as tokens already rendered.

That allows four savings:
- some safety and validation checks look only at the new input;
- new tokens are appended to those already rendered;
- the choice and routing of the model is reused;
- closing work such as billing overlaps with the next request.

### Release
The build took two months. Selected coding-agent companies tried an early version first. Afterwards Codex moved most of its Responses API traffic to WebSocket mode.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Time to first token after round one | close to 45% better | OpenAI, Responses API; no absolute times |
| Agent loops from start to finish | 40% faster | OpenAI's own statement; model, tasks and baseline not given |
| Same, early users | up to 40% | Reported by early customers |
| Generation speed | target of 1,000 tokens a second met, bursts up to 4,000 | GPT-5.3-Codex-Spark, production traffic |
| Earlier speed, for comparison | about 65 tokens a second | GPT-5 and GPT-5.2 |
| Latency in the Vercel AI SDK | up to 40% lower | Reported by OpenAI with a link; method not given |
| Workflows over several files in Cline | 39% faster | Same |
| OpenAI models in Cursor | up to 30% faster | Same |

## Limits
The authors admit that the released version is a compromise: the prototype had less overhead but a less familiar interface.

Our caution:
- **This is a vendor describing its own product**, supported by customers who sell products built on it. No absolute times, sample sizes, task types or spread are given.
- **The opening says 40% faster, while the evidence below it says up to 40%.** Those are different claims. The build time also varies: a two-month sprint in one place, a few weeks in another.
- The post does not separate the gain from WebSocket mode from the gain of round one, which also helps ordinary requests.
- It leaves out price. The memory described here saves preparation work. The post does not claim that it lowers the token bill.
- It leaves out recovery. State lives only as long as the connection, and the post does not say what a client must resend after a break.
- The gain depends on the number of steps and the speed of the model. An illustration of ours: with half a second of overhead and 500 output tokens per step, overhead is about 6% of the time at 65 tokens a second and half of it at 1,000. Runs dominated by slow tools or slow models will gain much less.

## Use it
- **Measure three times per step** before changing anything: service overhead, generation, and your own tools. Change the transport only if the first one is large.
- **Try WebSocket mode for runs with many short steps** or with a very fast model. The request body stays the same, so a comparison is cheap.
- **Keep your own full history** even when the server holds the state, so that a dropped connection does not end the run.
- **Send only new input to your own checks** when you host the loop yourself. Checks that reread the whole history get slower at every step.
- **Reduce the number of round trips as well**, for example by batching tool calls. This helps on any transport.

## Quotes
> we treated each Codex request as independent

> as model inference gets faster, the services and systems that surround inference also need to speed up

## Related
- [Responses API for long runs](docs-responses-long-runs.md): later guides build on this connection. Steering a running response requires it, and it is recommended for subagents that use many tools. They also warn that queued steering does not outlive the connection.
- [Unrolling the Codex agent loop](unrolling-the-codex-agent-loop.md) shows the state three months earlier: Codex sent complete requests and did not use `previous_response_id`, partly so that OpenAI stored no customer data.
- [Managed Agents](../persistent-agents/managed-agents.md) removed a different delay, container start-up, and reports a median time to first token roughly 60% lower. It also keeps the session record outside the process, a safeguard this post does not discuss.
- [MiniMax Code](arxiv-2612.13801.md) attacks the number of requests instead: letting the model write small programs that call tools cut requests by 28% on 150 internal coding tasks.
- [Frames](arxiv-2612.25352.md) covers the cost side: how much of an agent's input spend goes to writing the prompt cache, and why.
- [WebSocket mode guide](https://developers.openai.com/api/docs/guides/websocket-mode), OpenAI's reference page (not read here).
