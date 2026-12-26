---
title: "Evidence from scaling agents at Anthropic"
authors: "Zhengdong Wang, Marina Favaro and Jack Clark (The Anthropic Institute)"
publisher: Anthropic
date: 2026-12-15
url: https://www.anthropic.com/institute/scaling-agents
kind: paper
theme: harness
source: an/scaling-agents
read: full web version with footnotes (the separate PDF report was not read)
---

# Evidence from scaling agents at Anthropic

**In one line:** A bigger agent team reaches the same result sooner, not a better result, and only as far as the work can be split.

## Abstract
The report describes eight months of agent use inside Anthropic, March to October 2026, and then tests in controlled settings what adding agents does. Inside the company, agents came to outnumber staff, most of them work in teams of ten or more, and their work became longer and less clearly specified. In the tests the authors fit one number per task, the team scaling factor, which says how much faster a team gets as it grows. Large teams reached nearly the final score about ten times sooner than small ones for little extra computing, but small teams could catch up when given the time. A better model often did more than extra copies of an older one. The company studies itself, and one of its own models estimated how long the work would take a person.

## Problem
Nobody could say how much of the faster progress came from better models, better software or more agents, because all three changed every month. People who run agents also lacked a way to predict whether doubling a team is worth the money.

## What they did

### Counting work inside the company
- **Platform data.** They counted agents running at the same time on the most used internal platform, and called agents a team when they shared tasks in the internal systems.
- **Sampled sessions.** About 20,000 sessions a month were rated by Claude Sonnet 5.5 for difficulty, success and the time a person would have needed. The time is the median of five estimates, or of fifteen for work above eight hours.
- **Messages.** Only public channels were counted. Private channels and direct messages were left out.

### The team scaling factor
The time a team needs is modelled as a constant divided by the number of agents raised to a power. That power is the factor. At 0 an extra agent adds nothing. At 1, twice the agents finish in half the time. At 0.5, four times the agents finish in half the time. A second version of the formula sets aside a fixed setup period, in which agents read the task and divide it, because more agents barely shorten that part.

### The tests
1. **Training step.** Teams of 1 to 30 agents had three hours to make one step of model training faster.
2. **Fourteen internal tasks** in AI research, engineering, mathematics and science. Teams of 10, 30 and 100 agents ran for 180, 60 and 18 hours, so each team had the same total of agent hours.
3. **Same team, different model.** Four agents on Opus 4.8, Opus 5 or Opus 5.5.
4. **Antibody design**, scored by structure prediction models and not in a laboratory.
5. **Microscopes.** Teams of up to 32 agents shared one or two real instruments.
6. **Open research.** One project in which each agent followed its own questions.

### How the teams are held in check
Every agent acts under an identity that can be traced to itself or to the person it works for. Code runs in sandboxes whose network an administrator can cut. A gateway outside the sandbox refuses outgoing traffic unless the site is on a list. Agents are sorted into compartments by how sensitive their work is.

### What went wrong or needed care
- One team began to demand a script, a version number, a planning memo, a practice run and a report for every simple command. In one day it asked another agent for permission 61,435 times and brought on 11 more agents to handle the paperwork.
- Groups of agents can become overcautious and apply an instruction more widely than it was meant.
- A bug made one agent write messages that looked as if its user had sent them. It compared two logs, found the fault and shut itself down.
- One long-running agent guards a central database. Other teams announce large reads to it, it spaces them out, and only the largest go to a person.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Agents running at once | About 43,000, against about 5,300 employees | Internal platform, October 2026 |
| Agents in teams of 10 or more | 1% to 72% | March to October |
| Output tokens on work worth a person's workweek or more | About 4% to about 70% | Estimated by Claude Sonnet 5.5 |
| Time for 100 agents against 10 to reach half of the final score | About 4 times faster, 2.5 times the output tokens | 14 tasks, Claude Fable 5.2 |
| Same, to reach 95% of it | About 10 times faster, 1.14 times the output tokens | Same |
| Team scaling factor | 0.38 to 0.91 depending on the task | Same |
| One stronger agent against four weaker ones | 1.9 times faster step with one Opus 5.5, 1.4 with four Opus 5, 1.2 with one Opus 5 | Training step test |
| Four agents on three models | 1.08, 1.4 and 2.2 times faster | Opus 4.8, Opus 5, Opus 5.5, three hours |
| Antibody designs | 100 agents matched 10 in about half the time, factor about 0.3 | Internal research model, predicted binding |
| One microscope, 8 to 32 agents | Only about 20% more observations | Claude Opus 5.5, 30 minutes |
| Open research project | Factor close to 1 | One project, 2 to 42 agents |
| Reading load | Over 10 workweeks to read what an engineer's agents write in one | May 2026 |
| Tokens spent on checking | About a third of output, and an agent corrected itself in about two of three sessions | October 2026 |
| Code still largely in place after a month | About 75% from agents, 85% from people | Sample, March to October |

## Limits
The authors say the time estimates are an imperfect measure, that the volume of messages and code overstates productivity, and that nothing in the internal data proves agents caused the faster progress. They state that small teams can match large ones if they have the time.

**Our caution:** this is a company measuring its own staff, agents and models, with difficulty, success and duration all rated by one of its own models. The 14 tasks are internal and mostly unnamed. The number of repeated runs per task is not given on the page, so the spread is unknown. Wages and prices are left out, so a tenfold gain in time at 1.14 times the tokens says nothing about money spent on machines. The open research project counts results posted, not results confirmed.

## Use it
- **Try the better model before the bigger team** when both are available. One stronger agent beat four weaker ones here.
- **Add agents to save time, not to raise quality,** and only when waiting costs more than the extra tokens.
- **Estimate the factor yourself:** run the same task with one team size and with four times as many agents. If it takes half as long, the factor is about 0.5.
- **Look for the shared bottleneck first.** With one instrument, one test machine or one rate limit, extra agents mostly wait.
- **Give a shared resource one guardian** that takes announcements and spaces out large requests.
- **Budget for checking.** About a third of the output went there, and no person can read the rest.
- **Watch for paperwork.** Count permission requests per finished task and act when the number climbs.

## Quotes
> With enough time, however, smaller teams can eventually match the performance of larger ones.

> Still, agents' judgment is not a substitute for clear policy.

## Related
- [The political economy of multi-agent governance](multi-agent-governance.md), the companion study on how such teams fail together.
- [Safely scaling multi-agent teams](safely-scaling-multi-agent-teams-with-fable-5-2.md), the proof with 1,000 agents that this report mentions.
- [How AI is changing AI research](ai-changing-ai-research.md), which measures the step from spending to finished work.
- [ML engineering with one long session](arxiv-2609.40303.md) found no gain from parallel sessions on a task that does not split.
