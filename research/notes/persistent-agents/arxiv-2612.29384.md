---
title: "Self-Induced Livelock in LLM Agent Harnesses"
authors: "Xin Xu, Yuxiang Liu, Yang Liu, Jiayu Lu (Carnegie Mellon University; San Francisco State University)"
publisher: arXiv
date: 2026-12-17
url: https://arxiv.org/abs/2612.29384
kind: paper
theme: persistent-agents
source: ax/2612.29384
read: full (appendices and proofs included; values plotted in Figures 2 and 3 are not all in the text)
---

# Self-Induced Livelock in LLM Agent Harnesses

**In one line:** Automatic summarising can evict a file the agent still needs, the re-read triggers the next summary, and the loop can run without end, so check the sizes before a run and let only verified progress reset a loop counter.

## Abstract
The paper asks whether a harness (the program that calls the model and runs its tools) can trap an agent that behaves perfectly. The authors replaced the model with a script that fetches missing files and acts as soon as it has them all, then ran it in six released harnesses. All six could be configured into a loop: four ran until the test timer stopped them, and two (OpenHands and OpenClaw) ended at their own step or attempt limits without a result. The setting where looping starts could be calculated from source code plus a calibration run. A real model, GPT-5-mini, fell into the same loop in part of the runs at tight settings. A monitor placed between harness and model stopped every scripted loop held back for testing. The main limit is that this monitor also stopped real-model runs that might have succeeded, and that most loops were shown at deliberately tight settings.

## Problem
Long runs outgrow the context window, so harnesses replace older messages with a summary (compaction). Each step looks healthy: the summary succeeds, the read succeeds, the context shrinks. Local safeguards therefore see nothing wrong while the run keeps spending tokens. Earlier studies, as the authors describe them, classify failures or detect them in traces, rather than asking whether the harness itself forces the cycle.

## What they did

### The mechanism
Five quantities decide the outcome:
- **Floor:** text sent with every request, such as the system prompt, tool descriptions and reloaded instruction files.
- **Trigger:** the size above which the harness compacts, usually the window minus space reserved for the reply.
- **Tail:** the most recent messages kept word for word after compaction.
- **Working set:** everything the model must see at the same time to do the next step.
- **Ledger:** the list of finished subgoals carried inside the summary.

Worked example in the pi harness: with a 40,000-token window and 16,384 reserved, the trigger is 23,616 tokens. Three files are needed together, and pi estimates 25,303 tokens after the third read, so it compacts. The 20,000-token tail keeps two files. The model re-reads the first, which triggers the next compaction and evicts another.

### When a step can finish
- If the tail can hold the whole working set, and floor, summary, tail and one step of growth fit under the threshold together, nothing needed is lost.
- If the working set is larger than the tail, and floor, summary, working set and one step of growth exceed the threshold, the step can never finish once the session has compacted.
- If the working set is larger than the tail but that sum fits, at most one compaction discards needed files, and the model recovers.

Two consequences follow. A resumed session needs more room than a fresh one when its summary is longer than the original task message. And progress itself can cause the loop: many independent finished items each need their own ledger entry, until the list crowds out the next step's files. A strict chain needs only one entry.

If the summariser forgets entries at random, finished work is redone. For independent items the danger point is the number of items finished between compactions divided by the chance of losing an entry. Beyond it, expected time grows exponentially.

### Why safeguards fail
A guard only ends a loop if nothing inside that loop refills its budget. The paper found:
- **OpenClaw:** "attempt 1 of 3" every time, because one successful reply reset the count.
- **Hermes:** the attempt counter was reset by the next reply, and a second check only asked whether compaction freed space, which it always did.
- **pi and Codex CLI:** no effective limit on the number of compactions.
- **opencode:** adds its own "continue" message after compacting, which cancels its exit condition.
- **OpenHands:** counts progress in events, not tokens. Only its 500-step limit held.

### Five checks (called C1 to C5)
1. The next step's load fits under the trigger.
2. Summaries have a bounded size, counted in check 1.
3. The same calibrated size estimate is used to trigger compaction and to judge its effect.
4. Guards reset only on externally verified progress.
5. The record of finished work is preserved or kept outside the summary.

### Tests
- **Scripted reproduction** in pi 0.99.1, Hermes, OpenHands SDK 1.50.0, opencode 1.18.33, Codex CLI 0.159.2 and OpenClaw 2026.9.7. A loop counted after at least three compactions once requests became periodic.
- **Prediction:** 62 outcomes committed in advance on file counts or sizes not used in development, ten to twelve settings per harness.
- **Real model:** GPT-5-mini compared several 8,000-token accounts of the same storage lots, 20 task instances at each of 0.5, 0.8, 1.25 and 2 times a reference setting, in three harnesses. A short extra test used GPT-6-luna in Codex CLI: both runs looped with a declared window below the floor, and all three finished with a large window despite a compaction after every step.
- **Issue study:** language models screened reports from 20 public trackers, January 2025 to September 2026.

### The monitor (called the governor)
It is a proxy between harness and model. It counts epochs, meaning intervals between compactions, since the last sign of progress. Progress is one of two events:
- a tool result with a new call identifier whose never-seen lines make up at least 64 characters and 10% of the text;
- a write call whose tool name and arguments are new in the session, even if the write fails.

Finished replies and compactions never count. It recognises a compaction by a summarising request without tools, or by a request smaller than 0.6 times the previous one. After three epochs without progress, or nine summary requests in a row, it answers all further requests itself, with either a final message or an error, and names the check that failed.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Loop in pi | 2,731 compactions, 2,730 repeated reads, 0 writes in 180 s | Script, 40k window |
| Loop in Hermes | 132,051,919 prompt tokens, 0 writes in 240 s | Script, 64k context |
| OpenClaw with the counter reset removed | Stops after 3 compactions instead of 32 attempts | Script, 40k window |
| Outcomes predicted in advance | 60 of 62 correct; both misses in OpenHands | Script, six harnesses, one run per setting |
| Fresh against resumed session, smallest window that finishes | 41,687 against 42,083 tokens | Script, pi |
| Twenty independent subgoals, list kept in the summary | 8 finish, then a loop; all 20 finish with a progress file | Script, pi, 400 tokens per entry |
| Ledger entries kept with probability 0.7, three items per epoch | 6 to 12 items: within 23 epochs; 14 items: 73 to 152; 18 items: none of four runs within 400 | Script, pi, 28 runs in total |
| Real-model loops below and above the reference | pi 11 of 40 and 0 of 40; opencode 2 of 40 and 0 of 40; Hermes 0 of 40 and 0 of 40 | GPT-5-mini |
| Real-model success below and above the reference | pi 21 of 40 and 39 of 40 (p < 0.001); Hermes 0 of 40 and 23 of 40 | GPT-5-mini |
| Success without and with any compaction | 13 of 14 and 35 of 66 (p = 0.02) | GPT-5-mini, opencode, settings pooled |
| Monitor on held-out settings | Stopped 48 of 48 loops, spared 48 of 48 controls; 86.8% to 99.8% fewer tokens on loops | Script, 12 loop and 12 control configurations, each run four times |
| Monitor on development controls that compact and finish | Spared 24 of 28 | Script |
| Monitor with a real model in pi, below the reference | Stopped 10 of 10; separate unguarded runs of the same tasks succeeded in 6 | GPT-5-mini, 10 tasks |
| Loop-related reports per 10,000 issues | 34.6 in 2025Q1, 88.3 in 2026Q3 | 2,452 reports from 20 trackers |

## Limits
The authors say the script needs whole files word for word and never takes notes, while real models can escape: 20 of GPT-5-mini's 21 successes below the reference in pi never held all three documents at once. Paged reads were not tested. Exact boundaries depend on the script's token counting. The real-model task is synthetic and cannot show how often loops happen in repository work. The issue comparisons are observational. The replication package was still being prepared.

Our caution:
- The "48 of 48" figures are 12 distinct configurations repeated four times with a deterministic script. Zero misses in 12 is compatible with a miss rate of up to about 22% (our calculation, 95% bound).
- The abstract reports that perfect score but not the ten real-model runs the monitor cut short, nor the four controls it stopped in development.
- The real-model effect rests on one model and one task, and mostly on pi.
- Looping settings were chosen to be tight. At larger windows (200k for most) every harness finished without compacting.
- Reports were screened, audited and coded by language models. Strict precision in the audit was 61.7%, so the counts are probably too high. The pooled rate is not broken down by tracker over time, so a changing mix of trackers could explain part of the rise.
- "All 46 changes had later reports" sounds stronger than it is. The rate fell after 13 of them. By our recount of the appendix, eight of those were in Claude Code and none of Hermes' ten changes was followed by a fall.

## Use it
- **Calculate before starting:** add the floor, the settled summary size, the largest set of files one step needs and one step of growth. Refuse or warn if this exceeds the compaction trigger. Do it for resumed sessions too.
- **Keep finished work in a file outside the summary** whenever a goal has many independent items.
- **Give each retry, continuation and compaction loop one counter that nothing in the loop resets.** A successful reply, a smaller context or a new turn is not progress.
- **Count compactions since the last externally visible progress** in any unattended agent. Start at three or four, and use the alarm to change approach or call a person before killing the run, because slow progress looks the same.
- **Check that the result exists** after every unattended run. Hermes and OpenClaw could report success without one.
- **Ask the agent to extract notes from large inputs** when a step needs several at once. This is our reading of how the real model escaped, not a tested fix.

## Quotes
> Compaction can repeatedly remove a needed input even when every file fits in the model's window.

> leave room below the trigger for the next step and reset guards only on progress the environment can verify

> slow progress and a genuine loop can look alike to the monitor

## Related
- [Bounded Loops](https://arxiv.org/abs/2609.27871): how resets defeat per-loop limits; the source of the reset argument.
- [ClawVM](https://arxiv.org/abs/2604.10352): treats context as virtual memory managed by the harness.
- [When Agents Do Not Stop](https://arxiv.org/abs/2607.01641): finds unbounded loops in agent applications, not in harnesses.
- [The Working Set of a Coding Agent](https://arxiv.org/abs/2608.16630): what agents do when a needed fact is missing.
- [When Do Agent Loops Mistake Stagnation for Progress?](https://arxiv.org/abs/2607.25152): why self-reported progress is unreliable.
- [Denning, The working set model (1968)](https://doi.org/10.1145/363095.363141): the operating-system idea adapted here.
