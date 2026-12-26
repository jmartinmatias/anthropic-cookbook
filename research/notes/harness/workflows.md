---
title: "Workflows in Grok Build"
authors: "xAI (no person named)"
publisher: xAI
date: 2026-07-23
url: https://grok.com/news/workflows
kind: article
theme: harness
source: gk/workflows
read: full text; the terminal picture is a mock-up
---

# Workflows in Grok Build

**In one line:** For work that splits into many independent pieces, the agent writes a small script that sends out up to 1,024 subagents in phases, can have sceptics check each finding, and returns one report.

## Abstract
xAI adds workflows to Grok Build, its coding agent. The user describes a large job, the agent writes a script for it, and the script runs many agents in the background while the session stays free. Runs have a budget of agents, save their progress and can be stored as commands. The useful idea is that the plan lives in a script and not in a conversation. The post gives no quality, cost or speed figures.

## Problem
Some jobs do not fit in one conversation, such as reviewing every feature of a large pull request or sorting the last 100 issues.

## What they did
- **Plan.** The agent writes a script with phases, the agents in each phase and how results are combined. The person never writes it. It gets a quick check before launch and is improved between runs.
- **Agents.** Each starts with a clean context limited to its piece.
- **Checks.** The plan can include independent sceptics who examine every finding before it reaches the report. This is an option of the plan, not a fixed step.
- **Budget.** A run gets 128 agents, and up to 1,024 for big jobs.
- **Progress.** Finished work is saved, so a paused run does not repeat it. `/workflows` shows each phase live, with tokens per agent.
- **Reuse.** Scripts in `.grok/workflows/` are shared with the team, and those in `~/.grok/workflows/` follow the user. Each becomes a slash command with arguments.
- **Built in.** `/deep-research` sends questions to parallel investigators, checks each claim against its source and returns a report with citations.

## Results
No measurements reported. The numbers of agents are limits of the product.

## Limits
The authors name none, except that the method suits independent pieces that end in one report.

Our caution: "verify" here means that agents check agents. The post does not say whether sceptics use another model or how many wrong findings pass. The budget counts agents, not money or tokens. Permissions of the subagents are not mentioned, nor whether they may change files, and neither is approval of the script before it runs.

## Use it
- **Use a script when the pieces are independent** and the answer is one report. Keep connected work in one agent.
- **Set a limit in tokens or money** next to the number of agents, and try a small part first.
- **Give each finding to a checker that has not seen the reasoning**, and compare a sample with a human verdict.
- **Save a script that worked in the repository**, so that the team can review and repeat it.

## Quotes
> independent skeptics verifying every finding before it reaches the final report

## Related
The post links to no other publication. Closest in this library:
- [Designing Better Loops](https://cloud.google.com/blog/topics/developers-practitioners/designing-better-loops-how-to-build-reliable-guardrails-for-multi-agent-coding) (note: [designing-better-loops](designing-better-loops-how-to-build-reliable-guardrails-for-multi-agent-coding.md)) found that a second reviewer of the same model family let most missed errors through.
- [Cursor is now Grok Build](https://grok.com/news/cursor-is-now-grok-build) (note: [cursor-is-now-grok-build](cursor-is-now-grok-build.md)) brings workflows to the merged product.
