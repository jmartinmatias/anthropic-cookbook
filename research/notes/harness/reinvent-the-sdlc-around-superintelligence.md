---
title: "Reinventing the SDLC around superintelligence"
authors: "xAI (no person named)"
publisher: xAI
date: 2026-12-14
url: https://grok.com/news/reinvent-the-sdlc-around-superintelligence
kind: article
theme: harness
source: gk/reinvent-the-sdlc-around-superintelligence
read: full
---

# Reinventing the SDLC around superintelligence

**In one line:** Agents copy whatever the codebase shows them, so a correction belongs in the code, a build check or a test the agent can run, and only as a last resort in a rule or a review comment.

## Abstract
This guide from xAI (SpaceXSI on its site) asks how a software team should work when agents write most of the code and people still review each change. Its answer has two halves. First, treat the codebase as the memory agents inherit: remove bad examples and make the wrong way impossible. Second, let agents run the software and bring back evidence that a person can judge quickly. It ranks five places to put a correction, from the design of the code down to human review. The advice is concrete, but it contains no measurement, no named project and no word on permissions.

## Problem
Agents produce more changes than people can read. If an engineer has to inspect every attempt, that person limits the output. If their corrections stay in review comments, the next agent makes the same mistake. SDLC stands for software development lifecycle, the path from idea to released and maintained code.

## What they did
The article gives a method in five parts.

### 1. Clean the examples agents learn from
An agent reads an old workaround as a model for today's problem, and its copy becomes a model for the next agent. The article shows this with a suppressed lint rule (an automatic style and error check) in TypeScript and in Rust: one reasonable exception from 2021, copied by an agent into another file.

- Take a recent agent change that had to be corrected, look at which files the agent read, and repair the example it followed before writing another instruction.
- Ask the best engineers what they would delete, given a week without feature work.
- Write a lint rule for the bad pattern, let agents remove every existing case, then enforce the rule in CI (the automatic build). Do not leave old cases under suppressions, because agents copy those too.
- For deeper problems, change the API or structure so that the wrong approach is hard to write.

### 2. Let the agent see the result
Without access to the running software, an agent cannot tell a good theory from a plausible mistake, and the engineer has to report back each time.

- Build one reliable path first: start the app, reach a feature that agents often change, record what happened. Test it with an agent that does not know the set-up.
- A small command-line tool that drives the app can be worth more than pages of instructions. Agents may also need a map of the features, or they test something next to what they changed.
- Decide before the fix which evidence would convince an engineer, and have the agent deliver it. A video of the repaired flow or a performance trace says more than a claim that tests passed.
- If the evidence is weak, improve the tools or give the agent less.

What counts as proof differs. A compiler can be checked against known inputs and outputs. A distributed service may need observation after release, and people may still have to decide with incomplete information.

### 3. Formal verification for hard parts
Formal methods prove that every reachable state obeys a rule. They used to cost too much effort, and the article argues that agents change this by writing the models themselves.

| Purpose | Tools named |
|---|---|
| Models of states and designs | TLA+, Alloy, P |
| Proofs of algorithms | Lean, Rocq, Isabelle |
| Checking source code | Dafny, Verus, Kani, CBMC |

This suits flows with many states and intricate algorithms. For simple product code the authors consider ordinary checks cheaper. A model drawn as a chart of states also lets an engineer review behaviour instead of a long diff.

### 4. Rank the places for a correction
The authors call this an inverted pyramid, strongest first:

1. The codebase: architecture, API design, refactoring.
2. Static analysis: lints, types, compilers, tests, CI.
3. Verification: formal and at run time.
4. Prose: rules, skills, `AGENTS.md` (the instruction file agents read).
5. Human review.

Prose is advice and can be ignored. The lower a recurring correction sits, the more often someone has to repeat it. Rule files also grow until they contradict each other. The remedy is ablation: run the same tasks with and without one rule, keep it if it helps, and otherwise delete it or turn it into a check.

### 5. Close a small loop first
A persistent agent such as Grok Bot can watch a feedback channel and pass faults to a cloud agent, which reproduces them, proposes a fix with evidence and checks after release whether it holds. Start with sorting reports only, and add proposed fixes once the findings prove reliable. Or let agents go all the way to release on one internal tool, then extend.

## Results
No measurements reported. The morning with 20 agent-written pull requests is an imagined scene.

## Limits
The authors say formal verification does not catch everything and rarely pays for simple code, and that shaping the codebase never ends.

Our caution: a vendor of coding agents argues for giving agents more work and offers no before-and-after data. The closing promise, from a handful of supervised agents to hundreds of trusted ones, is a claim. The article puts human review last as a way to teach agents, which is convincing, but it does not discuss review as a safeguard. Data migrations, access rights, spending and changes that cannot be reversed are absent. Evidence made by the working agent can also mislead, since the agent chooses what to record.

## Use it
- **Trace a bad change to the file the agent copied**, and repair that file before adding a rule. Do this for every repeated correction.
- **Clear all old cases, then switch the check on**, when you add a lint rule. Do not allow new suppressions without a reason.
- **Write the expected proof into the task**, such as a trace or a recording, when a change is hard to judge from its diff.
- **Test each important rule by removing it**, once the rule file is long or contradicts itself.
- **Widen the loop one step at a time**: sort, then propose, then fix, then release, each after the step before has proved reliable.
- **Keep a person's approval for changes that cannot be undone.** The article leaves this out.

## Quotes
> Fix that example before adding another instruction.

> Rules and skills can guide work that requires judgment, but they are advice, and advice can be disregarded.

> None of them remembers the correction, but the codebase does.

## Related
The article links to no other publication in our copy. Closest in this library:
- [Harness engineering](https://openai.com/index/harness-engineering) (note: [harness-engineering](harness-engineering.md)) reports a team that worked this way, with figures for volume and for clean-up time.
- [Designing Better Loops](https://cloud.google.com/blog/topics/developers-practitioners/designing-better-loops-how-to-build-reliable-guardrails-for-multi-agent-coding) (note: [designing-better-loops](designing-better-loops-how-to-build-reliable-guardrails-for-multi-agent-coding.md)) measures what this guide asserts: checks in the build worked better than instructions, and an agent's own tests often misled.
- [Maintaining software with the GPT-6 family](https://developers.openai.com/blog/maintaining-software-with-the-gpt-6-family) (note: [maintaining-software-with-the-gpt-6-family](maintaining-software-with-the-gpt-6-family.md)) shows agents deleting old code, with people reviewing each pull request.
- [Testing Agent Skills Systematically with Evals](https://developers.openai.com/blog/eval-skills) (note: [eval-skills](eval-skills.md)) gives a method for testing whether a skill helps.
