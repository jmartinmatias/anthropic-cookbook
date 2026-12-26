---
title: "Dreaming: Better memory for a more helpful ChatGPT"
authors: "OpenAI"
publisher: OpenAI
date: 2026-06-04
url: https://openai.com/index/chatgpt-memory-dreaming
kind: article
theme: persistent-agents
source: oa/chatgpt-memory-dreaming
read: full (the three evaluation charts are not in the text, so their values are missing)
---

# Dreaming: Better memory for a more helpful ChatGPT

**In one line:** ChatGPT now builds its memory in a background pass over past chats and rewrites entries as time passes, and OpenAI judges that memory on three things: recalling facts, following preferences and staying current.

## Abstract
OpenAI announces a new version of the system that decides what ChatGPT remembers about a person. Earlier memory was a list written during a chat, usually when the user said "remember this". The new one, called Dreaming V3, runs in the background, reads many conversations and keeps a combined picture up to date. The article describes three goals for memory and says the new version improves on them, but the values are only in charts. The one figure in the text is that serving it to free users takes about one fifth of the computing power it did before. How the system works inside is not explained, so the lasting value is the evaluation idea and the history of what failed.

## Problem
A list of saved notes had two faults. It held only what the user clearly asked to keep, so most context was lost. And entries grew old: "I am in Singapore" stayed true for the system long after the trip was over. At ChatGPT's size, with hundreds of millions of users and histories over several years, OpenAI names three difficulties: old entries, wrong entries and the cost of keeping everything up to date.

## What they did

### Three generations

| Year | System | How it wrote memory |
|---|---|---|
| 2024 | Saved memories | During the chat, on strong cues such as an explicit request |
| 2025 | Saved memories and Dreaming V0 | The list, plus a background process that read past chats |
| 2026 | Dreaming V3 | A new design built on the background process |

OpenAI says the 2025 version was never good enough to stand alone. The 2026 evaluation lists Dreaming V3 without saved memories beside it, which suggests that it now can. The article does not say so directly, and it does not mention versions one and two.

### What the background pass does
- It collects context from many conversations without being asked.
- It combines them into one state, meant to be the freshest and most relevant for the next chat.
- It revises entries as time passes. The example is a note that the user will travel to Singapore in July, which later becomes a note that the user went there in July 2026.

### What the user can see and change
A memory summary page shows the main points. The user can add or correct information there, and can say which topics ChatGPT should bring up and when. For more detail, the user asks in a chat. The summary is a view of the result, and the article describes no approval before new memories take effect.

### How they evaluate memory
Three goals, each tested on all three generations for paying users:

1. **Carry context forward.** The prompt can only be answered well with a fact from an earlier chat. In the example, a user asks what to buy for "my underwater photography setup", and the good answer names the camera, housing and lights already discussed.
2. **Follow preferences and constraints.** This covers instructions for behaviour ("don't bring up Stan again"), personal limits ("I'm vegetarian") and facts that imply a preference, such as living near San Francisco. A test asks for meal ideas and checks that they are vegetarian.
3. **Stay current.** The right answer depends on time having passed. In the failing example, someone back home asks for take-out food and gets restaurants in Singapore.

### Who gets it
Plus and Pro users in the United States first, then other countries and the Free and Go plans over the following weeks. Plus and Pro users also get more memory capacity; the amount is not given.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Computing power to serve dreaming to Free users | reduced by approximately 5x | OpenAI's own figure, method not described |
| Recall of facts from earlier chats | improved; shown in a figure, values not in the text | OpenAI's internal evaluation, three generations |
| Following preferences | improved; shown in a figure, values not in the text | same |
| Prompts where time matters | a "substantial lift"; shown in a figure, values not in the text | same |

## Limits
OpenAI states no limits of the new system. It is open about the old ones: saved notes went stale, and the first dreaming version could not replace them.

Our caution: this is a product announcement, measured by the vendor on its own tests.
- **No design to copy.** It does not say when the pass runs, what it reads, which model it uses, how it settles contradictions or whether it checks notes against the original chats.
- **No error figures.** Wrong or invented memories are named as a problem and then not measured.
- **Time alone does not prove that something happened.** A trip can be cancelled. Changing "will go" to "went" when the date passes turns a plan into a fact. The article does not say whether the system looks for evidence first.
- **Nothing on safety.** Text pasted from outside could also end up in memory. The article does not discuss it.
- The tests cover a chat assistant. An agent that acts on its memory without a reader has more to lose from one wrong entry.

## Use it
- Test memory separately for recall, preferences and time, because a system can pass the first and fail the third.
- Store with every entry the date it was learned and the date it stops being true, when it describes a plan, a place or a status.
- Change a past plan to "planned for July, outcome unknown" unless a later message confirms it.
- Collect notes in a background pass and not only on request, if users should not have to say "remember this".
- Give people one page to read and correct what is remembered, and keep instructions about behaviour there too.
- Measure what the background pass costs per user before you switch it on for everyone. Here the cost decided who could have it.

## Quotes
> Time doesn’t stop when your chat ends.

> However, it historically was never sufficient as a standalone memory system.

> Saved memories also tend to go stale over time and eventually become incorrect or irrelevant.

## Related
The source refers only to its own Memory FAQ. Notes in this library that bear on it:
- [Dreams in Claude Managed Agents](docs-dreams.md) uses the same word for a job a developer starts. It writes a separate store that can be compared and thrown away. OpenAI's version works automatically and shows a summary afterwards.
- [The components of agent memory](components-of-agent-memory.md) checks notes against the original transcripts and shows a wrong note trapping an agent. OpenAI does not say whether it makes that check.
- [When Does a Memory Descendant Need Repair?](arxiv-2611.35443.md) deals with what this article skips: after a fact changes, conclusions built on it must be recomputed.
- [What we've learned building proactive agents](what-weve-learned-building-proactive-agents.md) also names noticing expired entries as one of three open upkeep problems.
- [Your harness, your memory](../harness/your-harness-your-memory.md) argues that memory hidden behind a provider cannot be taken along. ChatGPT's memory is of that kind by our reading.
