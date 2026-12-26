---
title: "From model to agent: Equipping the Responses API with a computer environment"
authors: "Bo Xu, Danny Zhang, Rohit Arunachalam"
publisher: OpenAI
date: 2026-03-11
url: https://openai.com/index/equip-responses-api-computer-environment
kind: article
theme: harness
source: oa/equip-responses-api-computer-environment
read: full
---

# From model to agent: Equipping the Responses API with a computer environment

**In one line:** OpenAI's model API can run the agent loop itself, with a shell in a hosted container, where the model sees placeholders and a proxy adds the real passwords on the way out.

## Abstract
The Responses API is OpenAI's interface for calling its models. This article explains how it became able to run a whole agent on OpenAI's side. Five parts work together: a shell tool, a loop inside the API, a hosted container for files and data, skills, and automatic shortening of long conversations. The authors describe the choices behind each part, of which the handling of network access and credentials is the most useful to copy. No measurement is given. A builder gives up control of the loop in return for less infrastructure, and the article does not discuss that price.

## Problem
A model can only propose an action. Somebody has to run it, return the result and repeat. Teams that build this themselves meet the same questions:
- where to put intermediate files;
- how to avoid pasting large tables into the prompt;
- how to allow network access without a security problem;
- how to handle timeouts and retries.

## What they did

### Shell tool
The model gets a command line with the usual Unix programs such as `grep`, `curl` and `awk`. The older code interpreter ran only Python; the shell can also run Go or Java programs or start a Node.js server. Models from GPT-5.2 onwards are trained to propose shell commands. The prompt must also mention using the shell tool.

### The loop inside the API
With your own custom tools, the API stops and hands control back to your code. With hosted tools it goes on by itself:
1. It assembles the prompt, the earlier state and the tool instructions.
2. The model answers with one or more shell commands.
3. The API sends them to the container and streams the output back to the model.
4. This repeats until the model answers without a command.

Two details keep it fast and small:
- **Commands can run at the same time,** each in its own container session.
- **Output is limited.** The model sets a cap for each command. The API keeps the beginning and the end and marks what was cut. The example uses 1,000 characters.

### Compaction
Compaction replaces old conversation with something shorter when the context window fills up. The model itself is trained to produce a compaction item, an encrypted and compact form of the earlier state. The next window holds this item and the most valuable parts of the old one. You can set a threshold and let the server do it, or call the `/compact` endpoint yourself. A request slightly over the limit is still accepted so that it can be compacted. Codex, OpenAI's coding agent, uses the same mechanism.

### The container
- **Files.** Put material into the container and let the model open what it needs. Filling the prompt with everything is called an anti-pattern.
- **Databases.** Store tables in SQLite, describe the columns, and let the model query the rows it needs.
- **Network.** All outgoing traffic passes through a separate proxy that applies allow lists and keeps the traffic visible.
- **Credentials.** The model and the container see only placeholders. The proxy inserts the real secret, and only for approved destinations.

### Skills
A skill is a folder with a `SKILL.md` file and supporting material. You upload it as a versioned bundle and refer to it by ID. The API reads its name and description, copies the bundle into the container, and tells the model the path. The model opens the instructions with ordinary commands when it needs them.

## Results
No measurements reported.

## Limits
The authors say that unrestricted internet access from a container is risky, because it can leak data and credentials or touch other systems. They present the proxy as reducing that risk, not as removing it.

**Our caution:** this is a vendor describing its own product.
- It claims that Codex works through long tasks without loss of quality thanks to compaction, and shows no test.
- It names timeouts and retries as a problem and never says how they are handled.
- It does not name the isolation technology, the default network setting, how long a container lives, its size or its price.
- It mentions no approval step before a command runs, no limit on the number of steps, and no way to insert your own check between two hosted commands.
- The model chooses the output cap, so it can also choose one that hides the important middle of a log.
- An allow list limits where traffic goes, not what is sent there.
- The shortened state is encrypted, so you cannot inspect what was kept.

## Use it
- Copy the placeholder design in any harness: the agent handles a name, and a proxy outside its reach adds the secret for named hosts only.
- Return the beginning and the end of long output with a mark for the cut, and save the full text to a file the agent can search.
- Load tables into SQLite and give the model the column descriptions when a table does not fit comfortably in the prompt.
- Use the hosted loop for work that may run without your approval. Use your own loop when a command needs a check or a person first.
- Review the scripts in a skill like code, because the agent runs them in the same container as your data.
- Save the original messages yourself when the server does the compaction.

## Quotes
> The model and container only see placeholders, while raw secret values stay outside model-visible context

> A common anti-pattern is packing all input directly into prompt context.

## Related
- [How we contain Claude](how-we-contain-claude.md) agrees on keeping credentials out of the agent's reach, and shows what an allow list misses: files left through an approved address.
- [Claude Agent SDK](docs-claude-agent-sdk.md) recommends the same kind of proxy for agents that you host yourself.
- [Building with Claude Managed Agents](../persistent-agents/building-with-claude-managed-agents.md) is Anthropic's hosted counterpart, with a vault and a proxy for credentials.
- [Three patterns for harnessing Claude's intelligence](harnessing-claudes-intelligence.md) agrees on a general shell and on context loaded when needed, and adds when a dedicated tool is safer than a shell.
- [Your harness, your memory](your-harness-your-memory.md) names state held by the Responses API as a mild form of lock-in.
- [Agents API](../persistent-agents/docs-agents-api.md) is OpenAI's later hosted harness. Its documentation says that the sandbox network is open by default, a point this article leaves out.
- [Unrolling the Codex agent loop](unrolling-the-codex-agent-loop.md) shows the same API used with the loop on your own machine.
- [Agents SDK documentation](docs-agents-sdk.md) covers OpenAI's library for running the loop in your application.
