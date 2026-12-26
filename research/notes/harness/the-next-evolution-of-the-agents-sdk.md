---
title: "The next evolution of the Agents SDK"
authors: "OpenAI"
publisher: OpenAI
date: 2026-04-15
url: https://openai.com/index/the-next-evolution-of-the-agents-sdk
kind: article
theme: harness
source: oa/the-next-evolution-of-the-agents-sdk
read: full
---

# The next evolution of the Agents SDK

**In one line:** OpenAI's agent library gained sandboxes and file tools, built on the rule that the loop holding your credentials should not share a machine with code the model writes.

## Abstract
This is the release announcement for the version of the OpenAI Agents SDK that lets agents read files, run commands and edit code in a sandbox, a separate workspace with controlled access. It adds a harness modelled on Codex, a common description of the workspace called a Manifest, and support for several sandbox providers. The main argument is about design: keep the harness and the place where code runs apart, for security, for recovery after a crash and for scale. The article gives no measurement and one customer statement. At release the new parts existed only in Python. Read it for the reasoning, and the documentation for what the parts do.

## Problem
OpenAI describes three existing choices and a weakness in each:
- **Frameworks for any model** are flexible but do not use everything a leading model can do.
- **SDKs from model makers** sit closer to the model but often show too little of what the harness is doing.
- **Managed agent services** are easy to deploy but limit where agents run and how they reach private data.

Teams that moved from a prototype to production also had to assemble their own workspace for files, packages and commands.

## What they did

### A harness closer to Codex
The SDK now includes:
- memory that can be configured;
- orchestration that knows about sandboxes;
- file tools similar to those of Codex, OpenAI's coding agent.

It adopts parts that are becoming common across agent products: outside tools through MCP (the Model Context Protocol), skills that are read only when needed, `AGENTS.md` for custom instructions, a shell tool, and an apply-patch tool for editing files. OpenAI says it will keep adding such parts, and that a harness matched to the way its models work gives better results on long tasks. No test of that claim is shown.

### Sandboxes built in
You can bring your own sandbox or use one of seven supported providers: Blaxel, Cloudflare, Daytona, E2B, Modal, Runloop or Vercel.

A **Manifest** describes the workspace in the same way for all of them. It can mount local files, name output folders and connect storage from AWS S3, Google Cloud Storage, Azure Blob Storage or Cloudflare R2. The model then knows where to find its input and where to write.

The example needs `openai-agents` 0.14.0 or later. A `SandboxAgent` named "Dataroom Analyst" gets one folder of figures through `Manifest(entries={"data": LocalDir(...)})`. The run receives `SandboxRunConfig(client=UnixLocalSandboxClient())`, and the instructions tell the agent to use only files in that folder and to cite them.

### Why the harness and the computer are separate
1. **Security.** Design for prompt injection (hidden instructions in what the agent reads) and for attempts to steal data. If credentials stay with the harness, code written by the model runs in a place that does not have them.
2. **Recovery.** The state of the run is stored outside the container. If the container fails or expires, the SDK restores the state in a new one and continues from the last checkpoint.
3. **Scale.** A run can use one sandbox or many, start them only when needed, give subagents their own, and work in parallel.

### Availability
The features are generally available through the API at standard prices for tokens and tools. Python came first. TypeScript, a code mode and subagents were announced as future work for the SDK.

## Results
No measurements reported. One customer, Oscar Health, says that the SDK made it practical to automate a clinical records workflow which earlier approaches had not handled reliably enough. It gives no figures.

## Limits
The article admits that TypeScript support, code mode and subagents were still missing, and that more providers and integrations were to come.

**Our caution:** this is a vendor announcing its own product.
- It claims better reliability and performance without a test, a baseline or a number.
- The text around the example speaks of a controlled workspace, but the example uses the local Unix client. OpenAI's current documentation presents that client for quick local work and points to Docker for container isolation.
- In the same example, "use only files in this folder" is an instruction to the model and not a barrier.
- It does not say who pays for the sandbox provider, how often checkpoints are made, or what is lost between two of them.

**What changed later.** The [documentation read in December 2026](docs-agents-sdk.md) covers sandboxes in TypeScript as well. Its table of providers lists Databricks and no longer lists Runloop. It also says that snapshots leave out mounted storage, which this article does not mention.

## Use it
- Keep the loop, credentials and approval decisions in your own service, and send only commands and files to the sandbox. This applies as soon as the agent reads anything from outside.
- Write down the workspace as data (inputs, outputs, mounts), so that the same agent runs on a laptop and at a provider.
- Kill the sandbox in the middle of a test run and check what comes back. The promise of recovery is worth only what that test shows.
- Give each parallel subagent its own workspace when they write files.
- Replace the local client before the agent touches documents you did not write.

## Quotes
> Agent systems should be designed assuming prompt-injection and exfiltration attempts.

> When the agent’s state is externalized, losing a sandbox container does not mean losing the run.

## Related
- [How we contain Claude](how-we-contain-claude.md) supports the split from experience: Anthropic first ran the loop inside a virtual machine and then moved it out.
- [Building with Claude Managed Agents](../persistent-agents/building-with-claude-managed-agents.md) makes the same argument for a hosted service, which is one of the choices criticised here.
- [Claude Agent SDK](docs-claude-agent-sdk.md) starts a process that owns a shell and a folder, so isolation has to be placed around it.
- [Your harness, your memory](your-harness-your-memory.md) argues the opposite of "closest to the model is best": it prefers a harness that is independent of the model maker.
- [Tuning Deep Agents](tuning-deep-agents-different-models.md) agrees that a harness should fit its model, and reports a vendor's test of it.
