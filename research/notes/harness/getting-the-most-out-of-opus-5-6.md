---
title: "Getting the most out of Opus 5.6"
authors: "Addy Osmani"
publisher: Anthropic
date: 2026-12-21
url: https://claude.dev/blog/getting-the-most-out-of-opus-5-6/
kind: article
theme: harness
source: web/getting-the-most-out-of-opus-5-6
read: full
---

# Getting the most out of Opus 5.6

**In one line:** Hand over the whole problem with a way to score it, leave the method open, say how much checking you want, and plan one precise follow-up.

## Abstract
This is a guide to prompting Anthropic's newest Opus model, written for its launch. It compares Opus 5.6 with Opus 5.5 and sometimes Fable 5.2 on the same prompts and prints many of those prompts. The pattern in them is constant: a goal, how the result will be judged, how much time there is, whether questions will be answered, and no recipe. The model checks itself more than its predecessor, which takes longer, so the guide shows how to ask for less or for a second round. It is advice from the vendor with small demonstrations, not a study of prompts.

## Problem
Prompts written for the previous model fit the new one badly. They spell out steps that it would have improved on, or leave open how much testing is wanted, so that small jobs take too long.

## What they did

### Give the full problem
State what good looks like and how it is scored: a target number, a failing test, a practice environment. Leave the route open. In the chess task nobody mentioned a neural network, and the model trained one in every run. In the circuit board task the prompt named three things the reader would look for, said how many minutes were left and which command shows them, and said that nobody would answer questions.

For ordinary code the printed example has four parts: the complaint (converting long documents is slow), measure first, fix the biggest cause, and keep a change only if it is clearly faster and every test passes, with the times before and after.

### Show, don't describe
Attach the drawing, the photo or the screenshot. With several sources, ask what in them does not match. That question gives insight and shows whether the model has read them.

### Change requirements midway
Send the marked-up picture, say that everything unmarked stays, refer to the earlier list of checks instead of repeating it, and have the result put in a new folder so the versions can be compared.

### Describe the controls
When the agent has to use a mouse, explain what each action does. It can find out alone, but each experiment costs screenshots.

### Decide how much it checks
- **More:** ask for a rough version first, then for most of the time to go into looking at it and fixing the worst part. Have a fresh subagent criticise it, take one more pass, and end with what is still weak or unchecked. Set a maximum number of rounds.
- **Less:** four lines for `CLAUDE.md`. Test what changed, once, and run the full suite once at the end. No benchmarks and no repeats of passing tests unless asked. Do only what was asked and list other ideas at the end. Check as much as needed for risky changes.
- **A time hint,** such as aiming for about 60 minutes, sped up long tasks, though a few stopped before they were done.
- **Follow-ups that name the change** work better than "improve it".

### Working beside other agents
The model may stop because another agent objects, even without good reason. The guide suggests a line in `CLAUDE.md` that asks for independent thinking, and says to write key rules there instead of letting another agent pass them on.

### Settings
- **Effort:** start at medium, the default. Levels do not carry over from Opus 5.5, so test them again.
- **For your own harness:** `max_tokens` of 128,000 with streaming, at least 16,000 tokens for compaction (64,000 at the top two effort levels), and a one-hour cache if the agent often waits more than five minutes. Never alter earlier messages, tools or the system prompt, or the request fails with error 400. Read `stop_reason` before parsing structured output.
- **For research agents:** ask for small tool outputs and narrow searches. The author warns against that line for coding agents.

### Which model
Opus 5.6 for pictures, screens, open problems with a score, and everyday code at medium effort. Fable 5.2 to lead large teams or for days of unattended work.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Quantities, windows and doors read from drawings | All 31 right, five times out of five | Opus 5.6, 12 pages of repair drawings |
| Chess engines | Won 98 of 100 games | Opus 5.6 against engines by Opus 5.5 |
| Changed circuit board passes all 70 checks | Three of five runs, four of five after another round; Opus 5.5 none | Max effort. Some checks were corrected after the runs began; on the original ones it was two of five after that round |
| Slowdown found in a Markdown library | 5 of 5 runs against 2 of 5 | Opus 5.6 against Opus 5.5, medium effort |
| Time for the example paragraph | 0.03 seconds against 3.96 | Same |
| Jigsaw of 144 pieces with a mouse | Five of five; Opus 5.5 none | Same prompt, tools and time |

## Limits
The author says the model had some training practice with chess engines, that several tests were chosen because the older model fails them, and that Opus 5.6 often takes longer.

**Our caution:** this is launch material. The demonstrations compare models, not prompts: no page shows the same model with a short and a long prompt. That leaving the method open caused the good results is the author's belief, stated as such. Samples are five runs or fewer in most cases.

## Use it
- **Write four things into every larger request:** the outcome, how it will be judged, the limit on time, and whether anyone will answer questions.
- **Say how much testing you want,** when a small change takes too long or a risky one gets too little.
- **Ask for the weak points at the end:** what is unfinished, and what could not be checked.
- **Ask what does not match** whenever you hand over more than one source.
- **Send a follow-up with named changes,** when people will see the result.
- **Test effort levels again** with each new model, starting at the default.

## Quotes
> Describe a good outcome, set up a way to score it, and leave how to get to the outcome open.

> At the end, tell me what's still weak or what you couldn't check.

> Do what I asked. If you notice other work worth doing, list it at the end and leave it alone.

## Related
- [Unhobbling agent harnesses](unhobbling-agent-harnesses.md) gives the measurements behind the shorter prompt.
- [Rethinking Claude Code best practices](rethinking-claude-code-best-practices.md) covers the setup around the prompt.
- [Rethinking skills and prompts for GPT-6 Astra](rethinking-skills-and-prompts-for-gpt-6-astra.md) is OpenAI's counterpart and agrees on most points.
