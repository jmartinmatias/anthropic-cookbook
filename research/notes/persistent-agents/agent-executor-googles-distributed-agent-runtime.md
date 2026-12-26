---
title: "Introducing Agent Executor, Google’s distributed Agent Runtime"
authors: "Jaana Dogan, Ethan Bao"
publisher: Google
date: 2026-05-20
url: https://cloud.google.com/blog/products/ai-machine-learning/agent-executor-googles-distributed-agent-runtime
kind: article
theme: persistent-agents
source: gg/agent-executor-googles-distributed-agent-runtime
read: full article; the embedded demo is not in the text and the GitHub repository was not opened
---

# Introducing Agent Executor, Google’s distributed Agent Runtime

**In one line:** Google released an open source runtime that promises to log, snapshot and resume any agent on your own machines, but the announcement gives no detail on how a resume behaves.

## Abstract
This is the launch announcement of Agent Executor, an open source runtime for agents that run for hours or days. A runtime is the layer below the agent that keeps it alive, isolated and reachable. The post names five abilities: durable execution, isolation, consistent sessions, reconnection of clients and branching from checkpoints. It introduces a companion project, Agent Substrate, which places very large numbers of mostly waiting agents on Kubernetes. The software is in preview. There are no measurements, no settings and no code, so the article shows intentions more than evidence.

## Problem
Agents take on tasks of hours or days, and such runs are fragile. A process can die, a person may need to approve something, a client can lose its connection, and several parts may write to the same session at once. Teams also differ in where agents may run: some need their own data centre, others want a hosted service.

## What they did

### Five built-in abilities
- **Durable execution.** An event log and snapshots, meaning stored copies of a state, let work continue after an outage or a pause for human approval. This is said to be automatic for any "actor": an agent, a harness (the software around the model), a skill, a tool or a sandbox.
- **Isolation.** Each component runs in a sandbox, so that generated code or one customer's data cannot harm the rest.
- **Session consistency.** Only one writer at a time may change the shared session state. This avoids damage when several components work in parallel.
- **Connection recovery.** A client that drops out can reconnect and receive what it missed, starting from the last sequence number it saw.
- **Branching.** A run can split at a checkpoint, so that two paths are tried without losing the shared history.

### Mixing hosted and own agents
Agent Executor is meant to connect several kinds of agents:

- Google Antigravity, the harness for Gemini;
- agents built by Google, such as Deep Research;
- custom agents hosted by Google through Managed Agents in the Gemini API;
- agents built with LangChain, LangGraph or ADK, and any agent that speaks the Agent2Agent protocol (A2A), a standard for calls between agents.

### Running it yourself
The post stresses control: your own infrastructure, any model, any harness, and tools, skills and MCP servers (a standard way to connect tools) on your own machines. You choose the computing service, the isolation and the rules. The stated benefits are no dependence on one supplier, control over where data is stored, and control over cost.

### Agent Substrate
Standard Kubernetes, the common system for running containers, is built for thousands of long-running services. Agents behave differently. They wait a lot and then make very short tool calls in huge numbers.

Agent Substrate is a separate open source project made with the Google Kubernetes Engine team. It moves agents on and off prepared machines as they wake and sleep. It reuses existing sandbox and snapshot technology, adds a small control layer of its own, and stays inside Kubernetes with its declarative configuration. Google says the control layer is designed for hundreds of millions of registered agents.

## Results
No measurements reported. The figures for scale are design goals, not test results.

## Limits
The authors say the software is in preview and that they want to validate the design with outside developers.

Our caution: this is a vendor announcement of its own product. It leaves open the questions that matter most for an agent that runs unattended:

- **What a resume repeats.** Not stated. A log and a snapshot do not by themselves prevent a second email or payment when a step was cut off halfway.
- **When snapshots are taken, where they are stored and for how long.** Not stated.
- **How long a wait for a person may last, and how the answer arrives.** Not stated.
- **Schedules, memory across sessions, spending limits and prices.** Not mentioned.
- **What a branch does about effects outside the system.** Not stated.

There is also a gap between this post and a later one. In December 2026 Google described the same project, now called AX, at version 0.4 as a developer preview. That article has a resumed task start its command again on the saved files, and tells users to check for an earlier result themselves. It also lists sessions and trajectories as planned work. Treat the five abilities above as a direction, and test each one before you depend on it.

## Use it
- Use the five abilities as a checklist when you compare runtimes, and ask each supplier what exactly happens to a half-finished tool call.
- Allow only one writer for each session when several agents or tools share state.
- Number the events you stream to clients, so that a client can reconnect and ask for everything after the last number it saw.
- Try Agent Executor when agents must stay on your own infrastructure and you already run Kubernetes. Wait for a stable release before critical work.
- Make tools with outside effects safe to repeat, whichever runtime you choose.

## Quotes
> long-running agent workflows are fragile and incredibly hard to manage reliably and efficiently in production

> agents are nonlinear programs that wait for external inputs

## Related
- [The December 2026 article on AX](https://developers.googleblog.com/run-ai-agents-on-kubernetes-with-ax/), read in this library as [run-ai-agents-on-kubernetes-with-ax](run-ai-agents-on-kubernetes-with-ax.md)
- Agent Substrate, the companion project announced in the same post (link not in the text)
- For comparison: [the runtime behind production deep agents](runtime-behind-production-deep-agents.md)
