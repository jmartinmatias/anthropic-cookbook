---
title: "The Anatomy of an Agent Harness"
authors: "Vivek Trivedy"
publisher: LangChain
date: 2026-03-10
url: https://www.langchain.com/blog/the-anatomy-of-an-agent-harness
kind: article
theme: harness
source: lc/the-anatomy-of-an-agent-harness
read: full
---

# The Anatomy of an Agent Harness

**In one line:** Everything in an agent that is not the model is the harness, and each harness part should exist because it fixes one named thing the model cannot do alone.

## Abstract
The article asks what the word "harness" means and which parts a harness needs. It defines an agent as a model plus a harness, where the harness is all the code, configuration and execution logic around the model. It then works backwards: it names a behaviour that people want from an agent, notes that a bare model cannot do it, and derives the component that supplies it. That gives six groups of components: a filesystem, code execution, a sandbox, memory and search, context management, and support for long tasks. It also argues that training models inside one harness makes them depend on that harness's tools, yet that harness is not always the best one for them. The article is a definition and a design argument, not an experiment, so it reports no new measurements.

## Problem
Builders used "harness" loosely, so it was hard to say which part of an agent to change when it failed. A bare model takes in text, images, audio or video and mostly gives back text. It cannot keep state between interactions, run code, look up current information, or set up a working environment. Even a chat window already needs a harness: a loop that stores earlier messages and adds the new one.

## What they did

### The definition
The harness is defined by exclusion: whatever is not the model belongs to it. The article lists:
- system prompts;
- tools, skills and Model Context Protocol (MCP) servers, including the descriptions the model reads;
- bundled infrastructure, such as a filesystem, a sandbox and a browser;
- orchestration logic: starting subagents, handing work over, choosing which model gets a request;
- hooks, also called middleware, which are code that always runs at a fixed point, for example to compact context, to make the agent continue, or to run a lint check.

### Filesystem
The filesystem is presented as the most basic component, because three other needs rest on it:
- the agent has a workspace holding data, code and documentation;
- intermediate results can leave the context window and outlive one session;
- several agents and people can coordinate through shared files.

Git on top adds history, so an agent can undo mistakes and try something on a branch.

### Bash and code execution
The usual agent loop is ReAct: the model reasons, calls a tool, reads the result, and repeats. A harness can only run tools that somebody wrote. Giving the model a bash tool removes that limit, because the model can write the tool it needs as code. Other tools still ship beside bash.

### Sandbox and verification tools
Agent-written code should not run on a local machine. A sandbox is an isolated environment that can be created on demand, copied for many tasks and thrown away. For tighter control the harness can allow only listed commands and cut network access. The harness is also responsible for what is installed in it: language runtimes, packages, command-line tools for git and tests, and a browser. Logs, screenshots and test runners let the agent check its own work.

### Memory and search
A model knows only its weights and its current context, so new knowledge has to be injected. The memory pattern is a file such as `AGENTS.md`: the harness loads it at the start, the agent edits it, and the next session loads the edited version. Web search and tools such as Context7, which serves current library documentation, cover facts newer than the training data.

### Managing context
Context rot is the drop in reasoning quality as the context window fills. Three defences are named:
- **Compaction:** near the limit, older context is offloaded and summarised so that work can go on.
- **Tool result offloading:** above a token threshold, only the beginning and the end of a result stay in context, and the full output goes to a file. The article does not give the threshold.
- **Skills:** the model sees only a short header for each skill at the start and loads the full instructions when it needs them. This avoids filling the context with tool descriptions before work begins.

### Long tasks
Models stop early, split problems badly and lose coherence across several context windows. The article combines earlier parts to handle this:
- files and git hold progress, so a fresh agent can catch up;
- a **Ralph Loop** is a hook that catches the model's attempt to stop, then sends the original prompt again in a clean context, with state read from the files, until a completion goal is met;
- a plan file is kept in the filesystem, with reminders on how to use it;
- after each step a hook runs a fixed test suite and sends failures back to the model, or the model is asked to review its own work.

### Training and harness together
Products such as Claude Code and Codex train their models with the harness in the loop. Models therefore become good at that harness's actions and can become worse when a tool's logic changes. The example given is the `apply_patch` file-editing tool for Codex-5.3. The article then points to Opus 4.6 on Terminal Bench 2.0, a coding-agent benchmark, where it says other harnesses score far above Claude Code.

### Open problems listed
Running hundreds of agents on one codebase, agents that read their own traces to repair the harness, and harnesses that pick tools and context for each task instead of being configured in advance.

## Results
No measurements reported. The article repeats one earlier result without scores:

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Rank after changing only the harness | From Top 30 to Top 5 | LangChain's coding agent, Terminal Bench 2.0; details are in an earlier post |

## Limits
The author admits that harnesses partly cover for weaknesses in today's models, and expects planning, self-checking and long-task coherence to move into the model over time.

**Our caution:** LangChain sells an agent platform and maintains the `deepagents` harness, so the argument that harnesses matter suits it. No component is tested on its own here, so the article does not show which ones earn their cost. Two later LangChain posts pull in different directions. "Your harness, your memory" (April 2026) says outright that models will not absorb the scaffolding. "Deep Agents v0.7" (July 2026) removed the built-in system prompt and the default planning tool, and measured rewards held steady, which weakens the planning advice here.

## Use it
- Write down, for every harness part you own, the model failure it fixes. Remove a part when you cannot name one, or when an evaluation shows no loss without it.
- Start with files plus a bash tool in a sandbox before writing many narrow tools. This applies when tasks vary and you cannot foresee every action.
- Offload large tool results to a file and keep the beginning and the end in context. Apply it to any tool whose output length you do not control.
- Add a stop hook that checks a completion goal before the agent may finish. Use it for unattended tasks, together with a limit on turns.
- Test a new model with the edit tool it was trained on before judging it. This matters when you switch between model families.

## Quotes
> If you're not the model, you're the harness.

> Harnesses today are largely delivery mechanisms for good context engineering.

## Related
- [Improving Deep Agents with harness engineering](https://www.langchain.com/blog/improving-deep-agents-with-harness-engineering), the measured result that this article refers to.
- [The Ralph Loop](https://ghuntley.com/loop/), Geoffrey Huntley.
- [Context Rot](https://research.trychroma.com/context-rot), Chroma.
- [Codex prompting guide, apply_patch section](https://developers.openai.com/cookbook/examples/gpt-5/codex_prompting_guide/#apply_patch), OpenAI.
- [Terminal Bench 2.0 leaderboard](https://www.tbench.ai/leaderboard/terminal-bench/2.0).
