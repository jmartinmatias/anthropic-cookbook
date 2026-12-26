---
title: "Memory in Grok Build"
authors: "xAI (no person named)"
publisher: xAI
date: 2026-09-16
url: https://grok.com/news/grok-build-memory
kind: article
theme: persistent-agents
source: gk/grok-build-memory
read: full text; the terminal demonstrations are mock-ups, used here only for file layout and keys
---

# Memory in Grok Build

**In one line:** A coding agent reviews every finished turn in the background, writes what will still matter later into Markdown files by topic, and lets the present instruction overrule any note.

## Abstract
xAI (SpaceXSI in the text) adds memory to Grok Build, its coding agent. After each completed turn the agent saves conventions, decisions and project facts. A second process merges these notes into topic files, which later sessions read before they touch related code. The files are plain Markdown that a person can browse and correct. The post says clearly what is kept out, including secrets and unfinished conclusions. It claims that the agent improves with use and offers no evidence.

## Problem
A coding agent starts each session without what the last one learned. In the post's example, tests only pass with `just test`, which starts the database first. Without memory, the user has to correct the same wrong command again.

## What they did
- **Writing.** The agent reviews every completed turn in the background and decides alone what to save. No approval step is mentioned. It keeps coding and review habits, decisions with their reasons, and lasting facts, such as where a subsystem lives. It leaves out task state, guesses, secrets and whatever the repository already documents.
- **Storing.** Notes are Markdown files, one subject each, in a workspace scope per project and a global scope for preferences. The mock-ups show an index named `MEMORY.md` in each scope, topic files such as `topics/testing.md`, and small files for notes not yet merged. The index warns that Grok generates it and that people should not edit it directly.
- **Tidying.** `/dream` merges recent notes into the topic files. It also runs by itself from time to time; no interval is given.
- **Reading.** Before related work the agent reads the topics that cover the area, even if the user does not mention them. The current conversation takes precedence over a note.
- **Correcting.** `/memory` opens a browser of all files with search and preview. The text calls it read-only and says it helps a person find the file to edit. The mock-up also shows keys to delete a file and to switch something on or off, which the text does not explain.

Memory applies only to sessions started after the feature arrived.

## Results
No measurements reported.

## Limits
The authors name none beyond the start condition.

Our caution: the claim of getting better with use is untested. The post does not say how contradictions are settled, when old notes expire, how secrets are recognised, how large memory may grow or what reading it costs. It does not say whether text from a file or web page is treated differently from the user's own words. Sharing memory within a team is not mentioned, so colleagues may teach their agents different rules for one repository.

## Use it
- **Save after the turn, in a separate step**, so that note-taking does not interrupt the work.
- **List what must never be saved** before switching memory on. The post's exclusions are a good start.
- **Keep one file per subject** and let a scheduled job merge loose notes, once they pile up.
- **State that the current instruction beats memory**, in any agent that reads old notes.
- **Move a learned project rule into the repository** when several people work there, so that it is reviewed and shared.
- **Read the files after the first week**, because the agent writes them without asking.

## Quotes
> Task state, tentative conclusions, secrets, and anything the repository or its docs already cover are left out.

> Instructions in the current conversation take precedence over anything in a note.

## Related
The post links to no other publication. Closest in this library:
- [Components of agent memory](https://www.anthropic.com/research/components-of-agent-memory) (note: [components-of-agent-memory](components-of-agent-memory.md)) tests whether notes help, which this post does not.
- [Dreams](https://platform.claude.com/docs/en/managed-agents/dreams) (note: [docs-dreams](docs-dreams.md)) describes similar tidying, with a separate result that can be thrown away.
- [Patterns for building persistent agents](https://www.langchain.com/blog/patterns-for-building-persistent-agents) (note: [patterns-for-building-persistent-agents](patterns-for-building-persistent-agents.md)) adds merging rules missing here: dates, sources, and notes that can grant no authority.
