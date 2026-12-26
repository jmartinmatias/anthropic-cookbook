---
title: "Introducing Managed Agents in the Gemini API"
authors: "Ali Çevik, Philipp Schmid"
publisher: Google
date: 2026-05-19
url: https://blog.google/innovation-and-ai/technology/developers-tools/managed-agents-gemini-api/
kind: article
theme: persistent-agents
source: gg/managed-agents-gemini-api
read: full article including both code samples; the section with developer statements is announced but empty in the cached text, page navigation skipped; claims compared with Google's documentation as read on 2026-12-26
---

# Introducing Managed Agents in the Gemini API

**In one line:** Google opened the agent loop behind its Antigravity product to all API developers, so that one call starts an agent with its own Linux machine and a folder of text files turns it into your agent.

## Abstract
This is the launch announcement of Managed Agents in the Gemini API, published at the I/O 2026 conference. Google runs both the harness, meaning the software around the model that plans and calls tools, and the sandbox where code runs. Developers call one agent, Antigravity, or save their own version with instructions, skills and data. The main design idea is that an agent is described by files such as `AGENTS.md` and `SKILL.md`, which can be kept under version control. The article reports no measurements. It also leaves out network access, spending limits, approvals, storage time and what happens when a run fails. Some of its sample code no longer matches the current documentation.

## Problem
A dependable agent needs more than a model. Teams had to build a loop, set up isolated machines and keep both running as customers arrived. Google's argument is that this work distracts from the product itself and from how the agent should behave.

## What they did

### One call starts everything
A request to the Interactions API names the agent and an `environment`. With `environment="remote"`, Google creates a Linux sandbox in which the agent can:

- plan its work and call tools;
- run code and manage files;
- fetch and process live web pages.

The launch agent is `antigravity-preview-05-2026`, built on Gemini 3.5 Flash. The answer comes back as `output_text`. The first sample asks for a chart about solar energy and slides in HTML.

### Continuing later
Every interaction makes a new environment or receives an existing one. According to the article, passing it to a later call resumes the session with files and state kept.

### Your own agent as files
`client.agents.create` saves a named agent. The sample sets:

- `id`, the name used in later calls;
- `base_agent`, the Antigravity agent it extends;
- `base_environment`, with a list of `sources` that are placed in the sandbox. Here these are an `AGENTS.md` with the role and a `SKILL.md` describing how to make slides.

After that, a call needs only the agent's name and the task. No orchestration code is written.

### Where it is offered
The preview runs through the Gemini API and Google AI Studio, where ready-made templates can be tried in the Playground. Large companies get a separate preview on the Gemini Enterprise Agent Platform. Google also offers a skill that teaches coding agents how to set up these agents. Deep Research, launched the December before, is named as the first managed agent of this kind.

## Results
No measurements reported.

## Limits
The authors say only that the service is a preview.

Differences from the documentation as read in December 2026 (note: [docs-gemini-managed-agents](docs-gemini-managed-agents.md)):

- **Agent version:** the documentation accepts only `antigravity-preview-09-2026` as `base_agent`, with a Gemini 4 model as default. By our reading, the article's second sample no longer works as printed.
- **Skill folder:** the article puts the skill in `.agents/slide-maker/`. The documentation says skills are found under `.agents/skills/<name>/`.
- **Resuming:** the article suggests that the environment alone continues a session. The documentation separates the two. The environment brings back files and packages, while the conversation needs `previous_interaction_id`.
- **"Ephemeral" sandbox:** the documentation keeps an unused sandbox for seven days and then deletes it.

**Our caution:** this is a vendor's launch text. It calls the sandbox secure and isolated but does not say that outbound network access is open by default, which the documentation does. The agent's identifier contains a month and was replaced within months, so a system built on such an identifier must expect to move. The article does not say how long an old version stays available or whether behaviour changes with a new one.

## Use it
- Describe an agent in files that live in your repository, and mount them at the start of a run. This makes changes reviewable, and it matters more here because the service itself keeps no agent versions.
- Store the agent identifier in one configuration value, and rerun your own test tasks before switching to a new dated version.
- Save the interaction ID together with the environment ID after each call, because each one restores a different half of the state.
- Take code from the documentation rather than from this article when you start today.
- Set a network allowlist and a token cap before the first unattended run, since neither appears in the launch samples.

## Quotes
> A single API call to the Antigravity agent provisions a remote Linux environment

> Instead of writing complex orchestration code, you can define everything in markdown files like AGENTS.md and SKILL.md and register them as a managed agent.

## Related
- [Agents overview](https://aistudio.google.com/docs/agents), the documentation (note: [docs-gemini-managed-agents](docs-gemini-managed-agents.md))
- [Expanding Managed Agents in Gemini API](https://blog.google/innovation-and-ai/technology/developers-tools/expanding-managed-agents-gemini-api/), the follow-up seven weeks later (note: [expanding-managed-agents-gemini-api](expanding-managed-agents-gemini-api.md))
- For comparison in this library: [introducing-the-agents-api](introducing-the-agents-api.md), OpenAI's launch of a similar service
