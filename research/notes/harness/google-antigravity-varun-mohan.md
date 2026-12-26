---
title: "How agents are reshaping software engineering"
authors: "News from Google Team (interview with Varun Mohan)"
publisher: Google
date: 2026-11-30
url: https://blog.google/innovation-and-ai/technology/developers-tools/google-antigravity-varun-mohan/
kind: article
theme: harness
source: gg/google-antigravity-varun-mohan
read: full; the page's AI-generated summary was not used, and two product pictures are known only by their captions
---

# How agents are reshaping software engineering

**In one line:** The head of Google Antigravity argues that a long task should move between a strong and a fast model while it runs, and that an agent is only as dependable as the quick, exact tests it can run on its own work.

## Abstract
This is an interview by Google's own news team with Varun Mohan, who leads Antigravity, Google's coding agent product, at Google DeepMind. Mohan describes three recent features: Orchestrator, which switches models inside one task, `/swarm`, which runs parallel agents with separate checkers, and Remote Agents, which work in cloud machines. The main advice is to make a code base easy to verify. One benchmark comparison is given, without the scores behind it. The text explains design reasons well and evidence poorly.

## Problem
People now hand over work that spans whole repositories, where early assistants completed a line. Mohan names three things that go wrong then: one model does not suit every step, a task can outgrow a single session, and slow or unreliable tests leave the agent unable to correct itself.

## What they did

### Orchestrator: change the model during the task
Mohan criticises tools that place a fixed router before the prompt, guess the difficulty at the first turn, and keep that model for the session. Difficulty changes along the way, as new dependencies appear.

Orchestrator switches between two models instead:
- **Gemini 4 Carbon**, the strongest at reasoning and checking, maps the architecture and writes the plan.
- **Gemini 4 Hydrogen**, the fast one, writes code, updates packages and runs tests. It has four thinking levels.
- Carbon steps back in when Hydrogen meets unexpected trouble. The plan can be revised in both directions.

What exactly triggers a switch is not stated.

### `/swarm`: parallel agents with checkers
For work such as a migration over dozens of files, `/swarm` coordinates several agents.
- Each agent has an isolated workspace, so their edits do not overwrite each other.
- Separate verifier agents run tests and challenge the changes.
- The user may put Carbon on architecture and checking while faster models make routine edits.
- A Swarm UI shows a message board, a list of agents and a graph of their steps. A person can inspect and steer any agent at any time, which Google's own engineers had asked for.

How the separate results are merged, how many agents may run and what they may spend are not stated.

### Remote Agents
These run in cloud virtual machines. You start a refactor or a feature, close the laptop, follow progress from a browser, and return to a pull request with passed tests. The person's check is therefore the review at the end.

### Tools and context
A Plugin Marketplace connects agents to more than 50 developer tools and services. The team also uses the product to monitor and improve its own harness.

### Make the code base verifiable
This is the most transferable part. Repositories used to be arranged for people. Teams that do well with agents invest in:
- fast tests that always give the same result;
- clean messages from compilers and linters;
- isolated test environments;
- written context in the repository, such as reusable skills and specifications that are kept current.

A test suite that needs 45 minutes, or a fragile local setup, is given as the example of what prevents self-correction.

### Benchmarks against real work
Mohan notes that benchmarks usually hold one isolated bug with a test already waiting. Real work has unwritten contracts between services, trade-offs at scale and vague requirements. Five weeks of internal testing on large migrations and cause-finding shaped `/swarm`.

His advice to a beginner: ask for something you think the agent cannot do, give it a clear way to check itself, and see how far it gets.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Orchestrator, success rate | "Near" that of Carbon; no figure given | Terminal-Bench 4.0; number of runs not stated |
| Orchestrator, time | 19% faster | Same; the comparison appears to be Carbon alone |
| Orchestrator, use | 24% less quota | Same; quota is the product's allowance, not tokens or dollars |
| Daily internal users | More than 100,000 | Google staff, the company's own count |

## Limits
The interview names no weakness of the product.

Our caution:
- **A vendor interviews its own product lead.** The single comparison has no score, no spread and no named baseline.
- **Switching models has a price that is not discussed.** Google's [manual pages](docs-gemini-long-runs.md) say a changed thinking level loses the whole saved prompt start. The "quota" figure may or may not include such effects.
- **Nothing is said about permissions, spending limits or failure** of remote and parallel agents.

## Use it
- **Speed up the tests first.** If the suite takes tens of minutes, give the agent a small, exact subset that it can run after each change.
- **Plan with the strong model, carry out with the cheap one,** and define in advance what sends the work back, for example two failed test runs.
- **Compare cost and success on your own tasks** before adopting a switch in mid-task, because the published figure cannot be checked.
- **Give parallel agents separate working copies,** and let a different agent, or better a script, judge each result.

## Quotes
> Today, an agent is only as reliable as the feedback loops you give it to verify its own work.

> That breaks down on longer tasks, because complexity shifts mid-flight as new dependencies surface.

## Related
- [How to Build Durable Agentic Systems](how-to-build-durable-agentic-systems-with-google-antigravity-from-instructions-to-loops.md), also from Google, assigns the models differently: there Carbon writes the code and Hydrogen only searches.
- [The Second Frontier of Intelligence](second-frontier-of-intelligence.md) reports the opposite experience with routing: one check on the first message cut the cost of an internal agent by 42%, with no measured loss.
- [How Much of a Harness](arxiv-2609.40303.md) found no significant gain from delegation or parallel sessions on machine-learning tasks.
- [Harness engineering](harness-engineering.md) describes an OpenAI team that turned its rules into checks in the build, the same advice from another vendor.
