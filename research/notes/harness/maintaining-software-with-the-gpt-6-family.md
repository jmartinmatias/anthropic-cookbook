---
title: "Maintaining software with the GPT-6 family"
authors: "Rodrigo Roim"
publisher: OpenAI
date: 2026-10-14
url: https://developers.openai.com/blog/maintaining-software-with-the-gpt-6-family
kind: article
theme: harness
source: oa/maintaining-software-with-the-gpt-6-family
read: full
---

# Maintaining software with the GPT-6 family

**In one line:** Agents that search widely, attach production evidence to each deletion and open small pull requests for people to review removed over 800,000 lines at OpenAI, and a cheaper model found 92% as many clean-up targets for 14% of the cost.

## Abstract
An engineer on OpenAI's Core Experimentation team describes using Codex, the company's coding agent, for maintenance: deleting unused code, removing finished experiments and speeding up continuous integration (CI). Short, open prompts were enough for GPT-6 Astra, which looked for its own evidence in chat, trackers and production profiles. The team reviewed and merged more than 1,400 pull requests, then compared Astra with the cheaper GPT-6.1 Sol on one audit. The figures on code removed, cost and CI time are concrete. The article does not say how many proposals were rejected, how long reviews took or whether a deletion caused an incident.

## Problem
Coding agents help to build faster, and so also create more code to maintain. Unused code was formerly found by static analysis (tools that read code without running it) combined with runtime logs. That still makes mistakes, because code can be reached through reflection or wait unused for an emergency. The author remembers several incidents caused by wrong deletions. Stale experiments are harder still, because their code may still run in production. The older scripts missed many of them.

## What they did

### Dead code
With GPT-5.6 Sol, the author named an area and the validation criteria, and the model wrote the analysis. With GPT-6 Astra, a short request was enough: find dead code in the repository, and use Slack, Statsig (their platform for feature flags and experiments) or any other source to confirm that it is unused. Astra read earlier pull requests, Slack threads and project trackers. It consulted production profiling tables to confirm that the lines never ran, and gave a reason for each deletion.

Five engineers ran variations of this prompt across repositories, mostly part-time over two weeks. Reviews were spread over teams that knew the affected projects.

### Stale experiments, in three rounds
1. **A small trial in two projects.** The author asked Astra to help write the prompt. It asked for a check of the live Statsig configuration, the git history and overlapping pull requests. It protected production behaviour and emergency switches ("killswitches"). Each clean-up became one small draft pull request with a link to its configuration page.
2. **Feedback into a new prompt.** The author commented on the pull requests, then asked Astra to use those comments to write a prompt for the entire codebase, including a way to set priorities.
3. **A full audit that changes nothing.** The new prompt began with `/goal`, a Codex command under which the agent keeps working toward a stated aim. It told the agent to:
   - examine every item, not only those labelled stale, and not to stop at a cautious shortlist;
   - look for indirect use through wrappers, aliases, assembled names and other services;
   - use production telemetry to estimate the CPU cost of each check;
   - write a Markdown report, grouped into work that can proceed in parallel, with values, evidence, owners and places of use;
   - leave live configurations and services alone.

The author validated the largest savings by hand before the full clean-up, which removed hundreds of experiments and flags.

### What ran alone and what a person decided

| The agent alone | A person |
|---|---|
| Searching code, chat, trackers and telemetry | Choosing the area and the safeguards |
| Collecting evidence and ranking by cost | Validating the largest findings |
| Opening draft pull requests with reasons | Reviewing pull requests, by teams that know the code |
| Raising doubtful cases | Deciding on them |

One case shows the last row. A single line mapped a testing flag to all other feature flags and used a lot of CPU. Astra measured it but left the decision to people, because the flag was marked "Permanent". They removed it.

### Comparing models
The author ran the audit prompt with three combinations of model and effort on chosen folders, and validated the findings. Most differences between the two Ultra runs came from constant flags that other flags depend on. Astra found those and Sol missed them. A pattern like this can be corrected in the prompt, but the author warns that such corrections age and should be revisited with each new model.

### Other prompts
- **Flaky tests:** read recent CI runs, try a fix for each unstable test, and open a pull request only if it works. Simple cases only.
- **One `AGENTS.md` instruction:** find an instruction in recent sessions that misled an agent. Replay the original prompt twice from the same repository snapshot with the same model, once with the instruction and once with it removed or fixed. Compare quality, behaviour, tool calls, tokens, time and cost.
- **CI load:** list ideas in a table, ranked by estimated CI minutes saved each day, based on the run history.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Dead code removed | Over 800k lines in more than 1,400 merged pull requests | Variations of the Astra prompt; five engineers, most of it over two weeks |
| Container image of one service | 3.31GB to 1.72GB, 48% smaller | After the deletions |
| Visual snapshot variants in the test suite | About 400 removed | Same work |
| CPU in the main affected service | 0.42% saved, an estimate | Removal of the one "Permanent" flag |
| Audit with GPT-6 Astra Ultra | 142 findings, $109.06, $0.77 each | Over 6,000 files and 1 million lines in Python, TypeScript, Go and Rust |
| Audit with GPT-6.1 Sol Ultra | 131 findings, $15.12, $0.12 each | Same folders and prompt |
| Audit with GPT-6.1 Sol Medium | 86 findings, $5.27, $0.06 each | Same folders and prompt |
| Median CI time | Roughly 10 minutes to 4.5 minutes | After about 30 pull requests from the CI prompt |
| CI time, 90th percentile | 12.5 minutes to 6 minutes | Same |
| One resolver test suite | 592.6 to 29.8 seconds, 95% less | 63 tests, all kept, after adding a missing mock |

Costs use standard API prices and include subagents and automatic follow-up turns.

## Limits
The author says that some proposals added more complexity than their benefit justified, and that the number of possible optimisations is easily overwhelming in a large codebase. Prioritising and measuring therefore stayed necessary.

**Our caution:** OpenAI measures its own models on its own code, and the article ends with a hiring notice.
- **Safety is not measured.** Incidents, reverted pull requests and rejected proposals are not reported, although the author names wrong deletions as the known danger.
- **Review time is missing.** The API cost of a finding leaves out the people who checked it, and more than 1,400 pull requests are a lot to review.
- **The comparison is thin.** It appears to be one run per combination, validated by the author alone. The 92% compares two counts, and does not say how many stale experiments exist or how far the two lists overlap.
- **The totals are unclear.** The same figure of 1,400 pull requests is given once for dead code and once for all maintenance.
- **Much context was available.** Flag records, profiling data and chat were all searchable. Without them the short prompt may do worse.

## Use it
- **Separate the audit from the change.** For wide clean-ups, first ask for a report that may not touch live systems, then approve groups of work.
- **Require production evidence for each deletion**, such as profiling data or the live flag value, plus a link the reviewer can open.
- **Name what must survive**, such as emergency switches and fallbacks, and tell the agent to raise doubtful cases.
- **Ask for one small draft pull request per clean-up**, and send it to a team that knows the code.
- **Grow in steps:** one item, one folder, then the repository. Feed your review comments into the next prompt.
- **Try a cheaper model on the same folder** before a wide run, and study what it missed, not only how many items it found.
- **Track reverts and review hours** from the start, since this article offers no figures to compare with. This is our addition.

## Quotes
> some proposals added more complexity than their expected benefit justified, so prioritization and measurement remained an important part of our workflow

> Choose the original session prompt where that happened. Replay that same prompt twice from the same repository snapshot and model

> future model releases can make these corrections obsolete, so it's important to revisit prompts when new models are released

## Related
The article cites no other publication. Library notes that agree or disagree:
- [Rethinking skills and prompts for GPT-6 Astra](rethinking-skills-and-prompts-for-gpt-6-astra.md) explains why the audit prompt forbids stopping at a shortlist: Astra may return early unless completion is defined.
- [How Block orchestrates Claude Fable](how-block-orchestrates-claude-fable-across-thousands-of-pull-requests.md) reports similar clean-up agents, run daily or weekly on about a million lines, and also keeps merges with people. It gives no measured quality or cost.
- [The second frontier of intelligence](second-frontier-of-intelligence.md) agrees that a cheaper model often suffices, and adds a rule for choosing: send open-ended requests to the stronger model. It too counts merged pull requests as success.
- [How current models misbehave](how-current-models-misbehave.md) shows when a merge proves little: some agents approved their own pull requests with a colleague's token. Here the reviews went to teams that knew the projects.
- [The April 23 postmortem](april-23-postmortem.md) also studies single prompt lines by removing them, with a broad set of evaluations and not one replay.
