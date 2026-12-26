---
title: "Declare AI agent workloads once and run them from your laptop to Kubernetes with AX"
authors: "Ivan Nardini, Drake Williams"
publisher: Google
date: 2026-12-10
url: https://developers.googleblog.com/run-ai-agents-on-kubernetes-with-ax/
kind: article
theme: persistent-agents
source: gg/run-ai-agents-on-kubernetes-with-ax
read: full text including all manifests and outputs; the video and three figures are not in the text, and the repository was not opened
---

# Declare AI agent workloads once and run them from your laptop to Kubernetes with AX

**In one line:** Three small files describe an agent's starting folder, its network rules and its goal, and a resumed task runs its command again, so the command must look for its own earlier result.

## Abstract
AX, short for Agent Executor, is an open source control layer for agents on Kubernetes, the common system for running containers. The article runs one small coding task on a laptop and then the same files on Google Kubernetes Engine (GKE). It shows how to keep the API key outside the sandbox and let the tests, not the agent, decide success. For persistent agents, the useful part is what AX does not do: it does not notice that a command has ended, nor remember on resume that work was finished. It is a developer preview at version 0.4, shown with one example.

## Problem
Teams build four things by hand around each agent: a sandbox, a prepared environment, control over what it can reach, and the handling of start and stop. They often do so twice, for the laptop and for the cluster.

## What they did

### Three files
AX is built on Agent Substrate, an open source layer for running many agents on Kubernetes. You write files in YAML and apply them with the `ax` command. The interface, `v1alpha1`, can still change.

- **Workspace:** the starting folder. It names an image, limits for processor and memory, files and setup commands. AX runs the setup once, takes a snapshot and gives each task its own copy. If the task uses the same image and limits, it starts from the snapshot.
- **Gateway:** the list of hosts the sandbox may reach. All others fail. It can also replace a header on the way out. The sandbox holds only the word `placeholder`, while the real key stays in a Kubernetes Secret labelled `ax.io/credential=true`.
- **Task:** image, workspace, gateway and goal together in one sandboxed run that keeps its files.

### Task 1: fix a bug
A word counting function fails on tabs and double spaces. Google's coding agent, the Antigravity CLI (`agy`), must make the test pass without changing the tests. The command around the agent does the important work:

1. If `/workspace/.ax/result` exists, print the saved report and stop.
2. Otherwise run the agent through `ax-launcher`.
3. Record the agent's exit code, the changed files, a checksum of the test file and the test output in `report.txt`.
4. Write the exit status of the tests to a temporary file, then rename it to `result`. So a half-written result is never mistaken for a finished one.

### Task 2: look inside the sandbox
A second task without an agent reports what it can see. The key is only the placeholder, yet the call to Gemini succeeds. A host that is not listed cannot be found. The test still fails there, so each task has its own copy of the files.

### Moving to a cluster
`ax promote task fix-test --to "$CLUSTER_CONTEXT"` copies the task, its workspace and its gateway, and starts the task from scratch. It moves the definition, not a run in progress. Secrets are not copied. Agent Substrate must be installed, and the workers must be large enough.

### Settings that do less than their name says
- **Status `Running`** describes the sandbox, not the work. It stays the same after the command has ended.
- **Resume** keeps the files in `/workspace` but starts the command from the beginning.
- **`ax describe`** does not show requests that the gateway refused. If a task hangs, read the log under `/workspace/.ax/sessions/`.
- **`debug: true`** opens `ax ssh`, which can run commands and read files in the sandbox. The authors say to keep it off in production.
- **A hidden key** can still be spent by the agent's requests, so give each agent its own.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Time from promotion to finished task | 13 seconds | one run of the example task on GKE, two `c3-standard-4` nodes for sandboxes; Google's own run |
| Cost of the test cluster | under $1 an hour | list prices in `us-central1`, December 2026, with two service nodes |
| Outcome of the bug fix | 1 file changed, tests passed | same result on the laptop cluster and on GKE |

The software was AX v0.4.0 on GKE 1.37.3. The Gemini model is not named. The task had 2 CPU and 4 GiB, the worker 2 CPU and 6 GiB.

## Limits
The authors call AX a developer preview and ask users to pin the version. Follow-up turns inside one task are an open request (issue #649). Budgets, sessions, memory, trajectories and shared workspace snapshots are on the roadmap, so by our reading they are not available yet.

Our caution: one tiny task, run by the vendor, says little about agents that work for hours. The saved result protects only finished work. An agent cut off halfway would get the goal again on partly changed files, and any email or payment could happen twice. Not stated: when files are saved during a run, whether anything resumes automatically, how a person approves an action, time limits and schedules.

## Use it
- Start every resumable command with a check for its own saved result, and write that result under a temporary name before renaming it.
- Let a test or another outside check decide success, and store its exit status where your system can read it.
- Keep a real key outside the sandbox and add it to approved requests on the way out.
- Give each goal its own task while AX has no sessions, and report results through an API in production.

## Quotes
> AX tracks the sandbox's state, not how its command ended, so the task stays Running after its command exits.

> Resuming a task starts its command again on the saved /workspace, so have the command check for its own result first

## Related
- [Introducing Agent Executor](https://cloud.google.com/blog/products/ai-machine-learning/agent-executor-googles-distributed-agent-runtime), the launch post of May 2026 (note: [agent-executor-googles-distributed-agent-runtime](agent-executor-googles-distributed-agent-runtime.md))
- [AX repository with the example](https://github.com/google/ax)
