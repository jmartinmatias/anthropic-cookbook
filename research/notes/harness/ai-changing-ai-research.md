---
title: "How AI is changing AI research"
authors: "Jun Shern Chan, Francesco Mosconi and colleagues (Anthropic)"
publisher: Anthropic
date: 2026-12-21
url: https://www.anthropic.com/research/ai-changing-ai-research
kind: article
theme: harness
source: an/ai-changing-ai-research
read: full (charts are not in the text)
---

# How AI is changing AI research

**In one line:** From January to October 2026 agent spending at Anthropic grew about 100 times and finished work per person about nine times, while people still made most decisions about what to start and what to ship.

## Abstract
Anthropic measured how far agents have taken over its own AI research. It priced agent use, counted code, and had Claude rate the work on a scale of autonomy. By late November agents led about half of this work under human supervision, and no line of work was fully autonomous. Agents do most analysis and building, but little of the deciding. In October they were nearly always allowed to take on a job, but they often lacked context, initiative and the right to release. The main limit is that the newer dataset was labelled by models and not checked against human raters.

## Problem
Transcripts show what agents do, but not where a job came from or whether anyone used the result. Without that, a company cannot say which part of research still waits for people.

## What they did

### The scale of autonomy
Work is rated on six Automation Levels defined by Epoch AI. The text describes four:
- **AL0:** no AI involvement.
- **AL3:** AI works together with a person who directs it closely.
- **AL4:** the agent does most of the job from a general request. A person supervises, corrects and approves.
- **AL5:** the agent works from start to end with little or no human part. A line of work counts here only if that is its normal state.

### Two datasets
The **Automation Index** covers 542 lines of AI research and development, weighted by staff time in July 2026.

The newer, broader dataset uses **work traces**, the records that people and agents leave in internal channels:
1. About 200 employees are sampled each week, and agents list what each one worked on.
2. A model sorts these items into 5,597 **workstreams**, meaning ongoing lines of work. About 2,200 are AI research and development.
3. A model rates each workstream for January, April, July and October 2026, weighted by the human hours spent on it over the whole period.
4. Agents trace up to five **units of work** per workstream. A unit is one typical job, such as repairing one evaluation. A **task** is one step inside a unit.

### Six ingredients
For every traced unit, the raters asked whether a person had to supply one of six things: **initiative** (noticing the need, even within a broader request), **remit** (being allowed to take the job), **access** (systems and data), **context** (people's plans and preferences), **capability** (doing it well) and **authority** (releasing without approval). A workstream has an ingredient if nobody stepped in for it in at least four of five units.

### Clear and unclear goals
Claude ranked workstreams from "crisp" (the goal is fixed, only the route is open) to "fuzzy" (informed people could disagree about the goal). The ranking was split into five equal groups.

### Where people stay in the loop
Agents propose and test faster kernels (low-level code for AI chips), but people decide what ships. In another case Claude built many training environments over three weeks, and human review selected about 2% for a production training run.

### What the company decided
- Delay its next major pretraining run, mainly to secure model weights and advance alignment. Smaller runs continue.
- Move more than 100 further staff to safety and security.
- Hold a trial period before using new frontier models for capabilities research.
- Invest in formal verification: people review a specification, and AI writes code with a machine-checked proof.
- Keep people in charge of research direction and of how much authority agents receive.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Agent spending per day, median researcher | about 100 times January; 60 to 350 times under other price assumptions | Research, Safety and Inference staff, API list prices |
| Spending at the 90th percentile | 11 times the median in late November, four to five times in the first half-year | same staff |
| Lines of code per contributor | about 30 times, January to October | average; November was about 150 times the 2021 to 2024 average |
| Training runs per researcher per week | about six times | core training teams, against their 2025 average; month not stated |
| Completed work per person | about nine times, January to October; middle half of workstreams between three and 25 times | median of about 1,100 research workstreams; only units that were used and that a person requested, worked on or approved |
| Work at AL4 | under 1% in February, 26% in August, about half in late November | Automation Index |
| Tasks at AL4 or above, October | Analyze 78%, Build 74%, Communicate 70%, Run 64%, Design 32%, Decide 14% | average over the tasks of each type |
| Work at AL4 or above, October | 78% in the crispest fifth, 14% in the fuzziest | about 2,200 research workstreams |
| Agents have remit | about 10% in January, 96% in October | share of research workstreams, by staff time |
| Agents have access | near zero in January, 66% in October | same |
| Agents have the other four, October | capability 42%, context 29%, initiative 26%, authority 19% | same |
| Units with no person stepping in, October | about 14% of all units; high-stakes ones are 0.4% of all units | traced units, usually under a broad, low-stakes request |
| Jobs of two to four human hours finished alone | from about 20% to about 50% over the year; months not stated | only units the agent had the remit for; a person may have requested or approved them |
| Work at AL4 or above, October | model development 58%, risk mitigation 37% | the gap shrinks from 21 to about six points for equally fuzzy work |
| Staff time, January to October | risk mitigation up 191%, model development up 37% | human hours only |

Cross-checks agreed in direction, not in size: traces showed 11 times for software against 16 in system logs, and eight times for model experiments against four.

## Limits
- The new dataset's labels were not compared with human raters, and the printed intervals do not cover labelling mistakes. For the older index, Claude agreed with staff about as often as staff agreed among themselves.
- Private channels, direct messages and steps inside the agent harness are missing. More work leaves a trace now than in January, so some growth may only be better visibility.
- When a person did a unit alone, the agent was counted as lacking remit, access, context, capability and authority. Part of the early rise only shows that agents were given the work.
- Job lengths are estimates by a Claude model, and are not directly comparable with benchmarks or with OpenAI's similar figure.

Our caution: a company is measuring its own staff, with labels made by its own model, while arguing for a policy. The funnel compares a median researcher, an average contributor and a median workstream, so it gives no yield per dollar. The article reports no error rate, rework or review time. The ingredient shares say how often people stepped in, not whether the agent could have managed.

## Use it
- Log which of the six ingredients a person supplied whenever someone interrupts a run. The counts show whether to fix permissions, documents or the model.
- Check for missing context before buying a stronger model, when agents fail on work that depends on people's plans.
- Separate the right to start from the right to release, and keep the second with a person for anything that touches production.
- Automate jobs with a fixed goal first, and let a person settle the goal when informed colleagues would disagree.
- Count results that someone used, not tokens or lines, when you judge whether more agents help.
- Plan review time before you let agents produce many candidates, since most may be discarded.

## Quotes
> speeding up one part of a process sometimes moves the bottleneck somewhere else

> gaps in access and authority often reflect choices we make rather than limitations of the model

> humans usually still step in and decide what ships

## Related
- [Evidence from scaling agents](scaling-agents.md), listed by the source as a related article.
- [Human oversight of AI research](human-oversight-of-ai-research.md), not named in the source, tests how well OpenAI researchers follow their agents' decisions.
- [Can coding agents accelerate social science?](social-science-rct.md) finds the same gap between started and finished work outside Anthropic.
- Named without a link in our copy: Measurements for understanding the pace of AI development inside frontier labs (the first Automation Index), the December AI R&D Risk Update, and Epoch AI's O*NET for AI R&D.
