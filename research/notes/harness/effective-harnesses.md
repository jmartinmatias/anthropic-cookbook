---
title: "Effective harnesses for long-running agents"
authors: "Justin Young"
publisher: Anthropic
date: 2025-11-26
url: https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents
kind: article
theme: harness
source: an/effective-harnesses
read: full
---

# Effective harnesses for long-running agents

**In one line:** When work spans many context windows, let the first session write down the full list of requirements and the way to run the project, and make every later session finish one item and leave the project clean.

## Abstract
The article asks how an agent can build a web application over many sessions when each session begins without memory. Its answer is two prompts for the same agent: an initializer that sets up files once, and a coding prompt used in every later session. State lives in a JSON feature list, a progress log, git history and a start script. Browser testing before a feature is marked as done improved results considerably. The article describes one kind of task and reports no figures. Later Anthropic work dropped parts of this design as models improved, but the files that carry state between sessions remain a good starting point.

## Problem
Each new session is like an engineer arriving for a shift with no knowledge of the last one. Even Opus 4.5 in a loop on the Claude Agent SDK, with compaction (summarising older turns to free space), did not produce a production-quality application from one general sentence. Two patterns were common:
- The agent tried to build everything at once, ran out of context in the middle and left half-finished work without notes. The next session had to guess.
- Later in the project an agent saw that much had been built and declared the job finished.

Two further failures were marking features as done without real testing, and spending time in each session working out how to start the application.

## What they did

### One agent, two prompts
The system prompt, tools and harness are the same in both cases. Only the first user prompt differs.

- **Initializer (first session only):** creates `init.sh`, which starts the development server, `claude-progress.txt`, a log of what agents have done, the feature list, and a first git commit.
- **Coding agent (all later sessions):** makes progress on one feature and leaves a structured update.

### The feature list
The initializer expands the user's prompt into a file of testable requirements. For a copy of claude.ai this meant more than 200 features. Each entry is a JSON object with a category, a description, a list of steps a user would take and `passes: false`. Coding agents may change only the `passes` field. The prompt says in strong terms that removing or editing tests is unacceptable. The team chose JSON because the model was less likely to overwrite it than Markdown. All items start as failing, which gives later sessions a definition of the finished product and prevents an early declaration of victory.

### One feature at a time, clean at the end
Working on one feature was decisive against the tendency to do too much. At the end of a session the code must be fit to merge: no major bugs, orderly and documented. The agent commits to git with a descriptive message and writes a summary in the progress file. Git also lets it undo bad changes.

### Testing like a user
Without instructions Claude ran unit tests or `curl` requests and missed that a feature did not work from start to finish. Told to use browser automation (the Puppeteer MCP server) and to act as a person would, it found faults that were not visible in the code.

### How every session starts
1. Run `pwd` to confirm the working directory.
2. Read the progress file and recent git log.
3. Read the feature list and choose the most important unfinished feature.
4. Run `init.sh`, open the application and do a basic check, such as starting a chat and receiving an answer.
5. Repair anything broken before starting new work.

Step 4 matters because new work on top of a broken state makes the repair harder.

### Failures and answers

| Failure | Set up once | Done every session |
|---|---|---|
| Declares the project finished too early | JSON feature list | Read it and pick one item |
| Leaves bugs or missing notes | git repository and progress file | Check first; commit and write notes at the end |
| Marks features as done too soon | JSON feature list | Test as a user before changing `passes` |
| Works out again how to run the project | `init.sh` | Read and run the script |

## Results
No measurements reported. The text says that testing tools improved performance strongly and that working on one feature was critical, without figures. The more than 200 features describe the size of the example, not a score.

## Limits
- Claude's vision and the browser tool miss some faults. Native browser alert windows cannot be seen through the Puppeteer MCP server, and features using them had more bugs.
- The design is tuned for full-stack web applications. The author expects that it carries over to research or financial modelling but has not shown it.
- It was open whether one general agent or several specialists (testing, quality, clean-up) work better.

Our caution: this is an experience report on a demonstration, without a baseline, a success rate, a cost or a duration. The agent that builds a feature also decides that it passes. As described, only the prompt stops it from changing the feature list.

**What later pages changed.** The March 2026 article on harness design reports that context resets were not needed with Opus 4.5 and removes the one-feature division with Opus 4.6. It also replaces self-checking with a separate evaluator, which partly answers the open question above. The April 2026 pages call the resets dead weight. The November 2026 article on memory found that strict rules about what to write can weaken stronger models. What has not been withdrawn is keeping state in files and git, checking the project before new work, and testing like a user.

## Use it
- Write requirements as a list of checkable items, all marked as failing, before the first line of work, for any goal that takes more than one session.
- Limit who may change the list: enforce in code that a worker can only alter the status field, and preferably let a separate checker do it.
- Begin each run with the same short routine: read the log, read the list, test the current state, repair, then start.
- End each run in a state another worker could take over, with a commit and a short summary.
- Put the start-up steps in a script so no session has to rediscover them.
- Retest the one-item limit when you change models, since newer ones may do larger pieces safely.

## Quotes
> each new session begins with no memory of what came before

> It is unacceptable to remove or edit tests because this could lead to missing or buggy functionality.

## Related
- Quickstart with the code: https://github.com/anthropics/claude-quickstarts/tree/main/autonomous-coding
- Prompting guide, section on work across several context windows: https://docs.claude.com/en/docs/build-with-claude/prompt-engineering/claude-4-best-practices#multi-context-window-workflows
- Claude Agent SDK: https://platform.claude.com/docs/en/agent-sdk/overview
- Harness design for long-running apps, the follow-up: https://www.anthropic.com/research/harness-design-long-running-apps (note: harness-design-long-running-apps)
