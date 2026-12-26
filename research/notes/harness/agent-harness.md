---
title: "What is an agent harness?"
authors: "Google Cloud (no person named)"
publisher: Google
date: 2026-10-15
url: https://cloud.google.com/discover/agent-harness
kind: article
theme: harness
source: gg/agent-harness
read: full (the date is "last updated"; the first publication is not given; more than half of the copy is the website's menu, and the video is not included)
---

# What is an agent harness?

**In one line:** Google Cloud defines a harness as the software around a model that runs the loop, calls the tools, keeps the state and checks permissions; the rest of the page leads to Google products.

## Abstract
This is an introductory page for people who meet the term for the first time. The first half explains what a harness is, how it works and how it differs from an orchestration framework. A short guide in four steps describes how to build one. The second half lists uses on Google Cloud and the products to buy for them. The definition is sound and agrees with other vendors. There is no measurement, no code and no named author, and the claims about safety go further than the explanation supports.

## Problem
A language model only produces text. It cannot browse, query a database, send an email or remember an earlier step. Something else has to recognise its requests, carry them out and decide when the task is finished.

## What they did

### Definition (useful, independent of any product)
A harness is the software that runs around the model while it works. It has these duties:
- **Loop:** send the prompt, receive the answer, repeat.
- **Tools:** turn the model's text into real calls and return the result.
- **State and memory:** record the request, the tools used and their results.
- **Permissions:** check that a call is allowed before it runs.
- **Also named:** the context window, recovery from errors, approval by a person, and observation of long runs.

**Harness or framework?** A framework helps the developer write the program. A harness is the environment in which the agent runs.

**When you need none:** a chatbot that answers only from a fixed prompt or its training.

### The guide in four steps
1. Write a loop that runs until the model says it has finished.
2. Connect tools through an MCP server. MCP, the Model Context Protocol, is a shared standard for tools and data.
3. Add each tool result to the conversation and send it back.
4. Move the program to a production environment.

The page itself calls this walkthrough theoretical.

### Product promotion
- The section on use cases describes BigQuery, Spanner, Cloud Run, Agent Search and Pub/Sub, each with a harness added.
- The product section recommends Cloud Run, Google Antigravity and the Gemini platform (formerly Vertex AI).
- The four benefits (faster development, reliability, visibility, easier testing) are advertising claims without a figure or an example.
- The advice to move from a light harness to a "robust orchestration platform" leads to Google's own offer.

## Results
No measurements reported.

## Limits
The page names no limits.

**Our caution:**
- **"Finished" is left to the model.** Step 1 ends when the model says so. Google's [Harbor article](evaluating-sandbox-agents-with-harbor-on-gemini-platform.md) shows why that is not enough: an agent can report success while the file is wrong.
- **Step 3 only adds to the history.** The guide does not say what to do when the window is full, although the definition names this duty.
- **Safety is overstated.** A permission check decides which calls are possible. It does not stop a model from misusing data or tools that it is allowed to use, and instructions hidden in tool results are not mentioned.
- **No limits on rounds, time or cost** appear in the guide.

## Use it
- **Use the list of duties as a checklist** when you compare harnesses: loop, tools, state, permissions, context, errors, approval, observation.
- **Do not build from the four steps alone.** Add a check of the result, a maximum number of rounds, a plan for a full context window, and a sandbox.
- **Skip the harness** if your assistant only answers from fixed text.

## Quotes
> an agent harness turns that text generation into action

> the harness focuses on the runtime environment

## Related
The page names MCP as its standard for tools. Library notes:
- [The anatomy of an agent harness](the-anatomy-of-an-agent-harness.md) has a wider definition, everything that is not the model, and says that even a simple chat window needs a harness.
- [Agent Factory recap](agent-factory-recap-agent-harnesses-shifting-left-and-autonomous-coding.md), also from Google Cloud, uses that wider definition too.
- [Effective harnesses](effective-harnesses.md) shows what long tasks need beyond the basic loop.
