---
title: "Building a C compiler with a team of parallel Claudes"
authors: "Nicholas Carlini"
publisher: Anthropic
date: 2026-02-05
url: https://www.anthropic.com/research/building-c-compiler
kind: article
theme: harness
source: an/building-c-compiler
read: full
---

# Building a C compiler with a team of parallel Claudes

**In one line:** Sixteen agents without a manager wrote a working 100,000-line compiler, because the tests told each of them precisely what to do next.

## Abstract
A researcher on Anthropic's Safeguards team tested how far a group of Claude agents can go without supervision. Sixteen instances worked in parallel for two weeks on a C compiler written in Rust, coordinated only through a git repository and small lock files. The result builds Linux 6.9 for three processor families and passes 99% of most compiler test suites, for just under $20,000. Most of the author's effort went into tests and feedback, not into the loop. The project also shows a ceiling: near the end, new work kept breaking old work, and some parts could not be finished. It is one project with an unusually good set of existing tests.

## Problem
Coding agents such as Claude Code stop after a part of a large task and wait for a person. One session also does only one thing at a time. The question was which environment lets many agents make progress for days, and where that fails.

## What they did

### The loop
A shell script runs `claude --dangerously-skip-permissions` with the file `AGENT_PROMPT.md` in an endless loop and writes each session to a log named after the current git commit. The prompt says what to build and asks the agent to split the work, keep track of it, choose the next step and continue until the result is perfect. The author warns to run this only in a container. One agent accidentally killed its own shell and ended its loop.

### Sixteen agents in parallel
- A bare git repository is the shared state. Every agent runs in its own Docker container, clones the repository to `/workspace` and pushes back to `/upstream`.
- An agent claims a task by writing a text file into `current_tasks/`, for example `parse_if_statement.txt`. If two claim the same one, git rejects the second push and that agent chooses another task.
- After the work it pulls, merges, pushes and removes the lock. Merge conflicts were frequent and Claude resolved them.
- Then a new session begins in a fresh container.

There is no orchestrating agent, no messages between agents and no process for overall goals. Each agent picks what it considers the next obvious problem and keeps notes on failed approaches.

### What had to be designed around the agents
**Tests come first.** Agents solve whatever the test measures, so an imperfect test leads to the wrong product. The author collected strong test suites, wrote build checks for open-source programs and added tests for each failure pattern seen. When late changes began to break working features, the author added continuous integration with stricter rules.

**Tests are written for a model, not for a person:**
- Print only a few lines and put details in a log file. Write `ERROR` and the reason on one line so that `grep` finds it. Compute summary statistics in advance.
- The model has no sense of time and will run tests for hours. The harness reports progress rarely and offers `--fast`, which runs a random 1% or 10% of the tests. The sample is fixed for each agent, so it notices its own regressions, and differs between agents, so together they cover everything.
- Every session starts without context, so agents must keep README and progress files up to date.

**Work must be divisible.** With hundreds of failing tests each agent takes one. Building the Linux kernel was a single task: all sixteen hit the same bug and overwrote each other's fix. The solution was to use GCC, an existing compiler, as a reference. A script compiled most kernel files with GCC and a random remainder with the new compiler. If the kernel failed, the fault was in that remainder, so each agent could search a different part. Later, pairs of files that failed only together were found with delta debugging, a method that narrows down the cause step by step.

**Roles.** Some agents removed duplicate code, improved the compiler's speed, improved the speed of its output, reviewed the design as a Rust developer or wrote documentation.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Sessions and time | nearly 2,000 Claude Code sessions over two weeks | Opus 4.6, 16 agents, one project |
| Tokens | 2 billion input, 140 million output | same |
| Cost | just under $20,000 | API prices |
| Code size | 100,000 lines of Rust | no internet access, only the Rust standard library |
| Test suites | 99% pass rate on most, including the GCC torture tests | compiler test suites |
| Large programs | builds bootable Linux 6.9 on x86, ARM and RISC-V, and also QEMU, FFmpeg, SQLite, PostgreSQL, Redis and Doom | |

Earlier Opus 4 models could barely produce a working compiler. Opus 4.5 passed large test suites but could not compile large real projects.

## Limits
- A 16-bit x86 part needed to start Linux is missing. The output was over 60 KB against a 32 KB limit, so the compiler calls GCC for that step.
- Its own assembler and linker were still faulty, and the demonstration used GCC's.
- With all optimisations on, the generated code is less efficient than GCC's with none.
- The Rust code is acceptable but below expert level.
- The author tried to repair several of these points without full success. New features and fixes often broke existing ones.
- The author, a former penetration tester, is uneasy about software that nobody has personally checked: passing tests are easily mistaken for finished work.

Our caution: a C compiler is a favourable case. The specification is stable, large test suites exist and a correct reference compiler is available, which most projects lack. The cost figure leaves out the author's own time on tests and the harness. There was no comparison with fewer agents or with an orchestrator, so the text does not show that sixteen was a good number. The lock files have no expiry, and the article does not say what happens to the lock of an agent that dies.

## Use it
- Spend first on the check that decides whether work is right, before you add agents. Unsupervised agents follow the test, including its errors.
- Claim tasks through a shared store that rejects the second claim (git, or a database row), and add an expiry time so that a dead worker does not block a task.
- Keep test output short, put the reason on one searchable line and save the rest to a file, whenever a model reads it.
- Give each worker a fixed random sample of slow tests, different for each worker, to combine speed with coverage.
- Look for a trusted reference to compare with when one large failure blocks everyone, so that the failure can be divided.
- Run the loop in a container without real credentials, because this design skips every permission check.

## Quotes
> it’s important that the task verifier is nearly perfect, otherwise Claude will solve the wrong problem

> I had to constantly remind myself that I was writing this test harness for Claude and not for myself

> it is easy to see tests pass and assume the job is done, when this is rarely the case

## Related
- Source code and history of the compiler: https://github.com/anthropics/claudes-c-compiler
- GCC torture test suite: https://gcc.gnu.org/onlinedocs/gccint/Torture-Tests.html
- Long-running Claude for scientific computing, shown as a related article: https://www.anthropic.com/research/long-running-claude
- Effective harnesses for long-running agents, the same use of progress files with one agent (not linked from this page): https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents (note: effective-harnesses)
- Harness design for long-running apps, which lists this article as related: https://www.anthropic.com/research/harness-design-long-running-apps (note: harness-design-long-running-apps)
