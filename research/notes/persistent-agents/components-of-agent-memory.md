---
title: "The components of agent memory"
authors: "Lance Martin"
publisher: Anthropic
date: 2026-11-06
url: https://www.anthropic.com/research/components-of-agent-memory
kind: article
theme: persistent-agents
source: an/components-of-agent-memory
read: full (15 figures are described in the text only by caption)
---

# The components of agent memory

**In one line:** Let the agent write short notes while it works, then run a separate background pass that checks those notes against the original transcripts, because an unchecked wrong note is trusted by every later session.

## Abstract
The article asks what belongs in an agent's memory, who should write it and when. It splits the work in two: notes written during a session, and "dreaming", a later pass in which Claude rereads transcripts to correct, reorganise and promote notes. Anthropic tests the parts separately on a database question task, on Pokémon Red, on a 350,000-file company archive and on legal document tasks. Newer models write fewer and better notes, and strict writing rules reduced their gain from memory. A dreaming pass repaired a false note that otherwise trapped the agent, and a wiki built by dreaming added to plain search when answers were spread over many documents. The wiki brought no clear gain when one document held the answer. Most evidence comes from single runs or small question sets on Anthropic's own models.

## Problem
A session ends and the agent forgets. If it saves everything, the store goes out of date and the agent spends its effort reading files instead of working. If it saves a wrong fact, a later session believes it. While working, the agent also cannot know which details will matter, and writing notes takes attention away from the task.

## What they did

### What counts as memory
Memory here means knowledge gained from experience and stored as context that a later session can read. Three things are excluded: changes to model weights, learning inside one conversation, and compaction (a summary that replaces older turns so the same task can go on).

### Part 1: notes written during the session
The agent can mark important events in its session log, or write files in a memory folder. The authors treat each note as a bet that the information will be needed again, and a verified fact as a bet that nobody has to check it twice.

**Database question task from Continual Learning Bench (CL-Bench) 1.0.** Claude answers a series of questions from a database. After each answer it sees the correct solution and may write a memory. The runs used Claude Managed Agents, Anthropic's hosted agent service: every question started a fresh session and only a memory directory survived. The useful pattern is a loop: record the failure, propose causes, test them, store the tested rule. The models differed in how far they got:
- Sonnet 4.6 left scattered files of untested guesses.
- Opus 4.7 merged its notes into one reference document and separated checked from unconfirmed facts.
- Sonnet 5 marked answers as confirmed once the grader had checked them and wrote corrections after errors.
- Opus 5 was the first to complete the loop. Most entries held a rule, how the rule was known to be true, earlier answers and warnings about traps. Opus 5.5 and Sonnet 5.5 did the same.

**Pokémon Red.** Two runs were compared at about 10,000 game steps. Sonnet 3.7 wrote a file for nearly every battle, item and character. Late in the run it began a fourth set of "master" files and spent 17 steps creating six files and deleting nine without one move in the game. Fable 5 kept a top-level `global.md` with the current goal, a plan for the gyms and its own rules for using memory, plus a `locations` folder for routes and a `gameplay` folder for tested strategy. It did not store what the screen already shows, such as money or position.

### Part 2: how much to instruct the writer
On CL-Bench the prompt only said that a memory folder existed. The team then tested specific writing rules, one per run. "Record only failures" cost Opus 5 and Opus 4.7 much of their gain. The weaker Sonnet 4.6 was the opposite case: it often did not open its files, and telling it to read memory first and test its theories nearly doubled its score. With frontier models the authors now give simple guidance: save when a person asks, or when something is clearly worth keeping, and leave the rest to the model.

### Part 3: dreaming
Dreaming runs outside the working session and can read the memory store, transcripts and source files. The article shows five uses:

1. **Correct notes.** In Pokémon, Claude had recorded a building on the wrong side of a mountain and concluded that it had already crossed. Dreaming compared the note with the session transcript, found the error and rewrote it. The transcript served as the ground truth.
2. **Build a linked representation.** The team bought a software company, Stainless, and used its archive of about 350,000 files (roughly 420M tokens). Over 128 sequential sessions, Opus 5 agents read files, wrote and corrected linked wiki pages, merged duplicates and checked claims against sources. A shared log told each session what the earlier ones had done.
3. **Promote notes to the always-loaded layer.** The harness puts the top of the hierarchy into every session. That layer must stay small, since it costs tokens each time, spreads errors everywhere, and long instruction files are followed less well. Dreaming moves detail down and leaves links. Claude Code's auto memory limits the same layer to the first 200 lines or 25 KB of `MEMORY.md`, which works as an index.
4. **Aim memory at a goal.** On a legal task graded on contract terms, several agents wrote to one shared table and overwrote each other. A loop in which Claude studied its failures and changed the build instructions arrived at one page per contract, one agent per page, and terms quoted word for word.
5. **Fill gaps.** A second pass found nine links to a page that did not exist, pointed them to the right page and added three pages, including an index.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Memory size and progress in Pokémon Red | 413 files in 225 folders, one badge | Sonnet 3.7, one run, about 10,000 steps |
| Same | nine files in two folders plus `global.md`, four badges | Fable 5, one run, about 10,000 steps |
| Prompt to read memory and test theories | score nearly doubled (values only in a figure) | Sonnet 4.6, CL-Bench 1.0 database task |
| Reads memory unprompted before answering | 9 out of 10 times, against less than half | Sonnet 5 against Sonnet 4.6 |
| Questions answered from the wiki alone | 13% after two sessions, 48% after 128 | 25 questions on the Stainless archive, share of graded criteria |
| Search alone | 53% | same 25 questions |
| Search plus wiki | 54% rising to 61%, about 20,000 fewer tokens per question | same 25 questions |
| Questions needing several documents or judgment | 87% with the wiki, 73% with search alone | subset of 24 questions about a merger |
| Contract facts kept, shared table | 41 of 57 (72%) | one Harvey LAB legal task |
| Contract facts kept, one writer per page | 57 of 57 (100%) | same task, after new instructions |

In the Pokémon test, the run with the corrected note reached the next city. The run with the wrong note fell into the same trap three times and never arrived, and neither did the run without memory. The CL-Bench scores by model and the effect of "record only failures" are shown in figures, values not in the text.

## Limits
- The wiki showed no clear gain on a task where a text search in one document was enough. In another it grew larger than the source documents.
- Dreaming costs compute, and its output is not available until the pass has run. Rechecking every note all the time may not be practical, so the authors suggest concentrating on facts likely to change or notes that are read often.
- Wikis and other representations can collect errors and invented content, so they need maintenance. Transcript search may be a reasonable base on its own.
- When to write memory and how to keep it current are called open questions.

Our caution: Anthropic measures its own models here. The Pokémon comparison is one run per model and compares models from different generations, so it does not isolate the effect of memory style. The archive test has 25 questions and no error bars. In the contract task the instructions were improved on the same task that was then graded, so the perfect score is not evidence of transfer to other tasks. The compute cost of 128 dreaming sessions is not given.

## Use it
- Keep raw transcripts for as long as you keep notes. Without them a dreaming pass has nothing to check a note against.
- Store with each note how it is known to be true (checked, unconfirmed, corrected), whenever a later session will act on it.
- Give every shared page one writing agent when several agents build memory in parallel, and quote terms exactly when the wording matters.
- Cap the always-loaded file (200 lines or 25 KB is a published example) and use it as an index to deeper files.
- Tell a strong model what the memory is for and test that before adding rules. Add explicit "read first, then test your theory" steps only for weaker models that skip them.
- Try plain search over transcripts or documents first, and build a wiki only when questions need facts combined from several sources.

## Quotes
> For stronger models, giving them freedom to judge salience was more effective than setting fixed rules in advance

> The transcript gave Claude a ground truth to validate its memory against.

> Injected memories use up valuable tokens, and an incorrect note can be carried into every session.

## Related
- Sleep-time compute (Letta and UC Berkeley), the earlier proposal to use idle time for reorganising context: https://arxiv.org/abs/2504.13171
- Continual Learning Bench 1.0: https://continual-learning-bench.com/news/cl-bench-1-0/
- Harvey LAB, the legal task set: https://github.com/harveyai/harvey-labs
- Dreams documentation, the hosted version of the background pass: https://platform.claude.com/docs/en/managed-agents/dreams (note: docs-dreams)
- Cookbook for building your own dreaming: https://platform.claude.com/cookbook/managed-agents-cma-dreaming-with-a-dynamic-workflow
- Knowledge wiki example: https://github.com/anthropics/claude-quickstarts/tree/main/managed-agents/knowledge-wiki
- Earlier Anthropic page with the first Pokémon memory comparison (Sonnet 3.5 against Opus 4.6): https://claude.com/resources/articles/harnessing-claudes-intelligence (note: harnessing-claudes-intelligence)
