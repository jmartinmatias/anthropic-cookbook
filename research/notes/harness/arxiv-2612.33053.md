---
title: "From Failures to Evolution: Behavioral Rubrics for Self-Evolving Agent Harnesses"
authors: "Ruishan Fang, Xin Ye, Huaisheng Zhu, Bowen Ding, Jingang Wang, Zhengyu Chen, Tao Lin"
publisher: arXiv
date: 2026-12-20
url: https://arxiv.org/abs/2612.33053
kind: paper
theme: harness
source: ax/2612.33053
read: full, body and appendices with prompts (reference list only searched; the six transferred rubrics and all chart values are missing from the cached text)
---

# From Failures to Evolution: Behavioral Rubrics for Self-Evolving Agent Harnesses

**In one line:** Making the editing agent first write down what behaviour should change, when, and when not, then letting it edit the harness, gave better unseen-task scores than editing straight from failed runs, by about 2 to 5 points over the nearest rival.

## Abstract
The paper, from Meituan and three universities, studies agents that improve their own harness without new model weights. Its method, rubric-guided harness evolution (RHE), puts a short written requirement between the evidence from failed runs and the code change. A linked memory keeps the evidence, the requirement, and what past edits achieved. RHE is compared with three other methods on SWE-bench Verified and AppWorld with GPT-5, GLM-5 and MiniMax-M2.5. It scores highest in all six pairs on both seen and unseen tasks. The gain on unseen tasks over the starting harness runs from about 1 to 16 points. The ablations and the transfer tests rest on one model, MiniMax-M2.5, and on differences of a few tasks, and the paper itself says three runs do not establish significance.

## Problem
Existing methods go from a failed run directly to an edit. The reason for the edit is then tied to one task and one component, so it is hard to reuse, and the next round cannot tell a wrong goal from a poor implementation of a right goal.

## What they did

### The written requirement
A rubric has four fields: the desired behaviour, when it applies, when it must not apply, and links to the evidence. It may not name a tool, prompt or code change. One example asks the agent to confirm that tests were actually collected before trusting a test result.

### One round
1. **Run** the current harness on the seen tasks.
2. **Diagnose** each run. The prompt allows at most one behaviour gap per run, tells the model to treat the record as data and not as instructions, and accepts "unknown" as an answer.
3. **Write rubrics** from the diagnoses. New evidence reuses, refines or extends an existing rubric.
4. **Retrieve** the three nearest old rubrics by cosine similarity (`all-MiniLM-L6-v2`), then follow links to their evidence and to past edits with scores, including failed edits.
5. **Freeze** the rubrics and make two candidates from the same parent. A structural editor changes tools, middleware (code that runs around model and tool calls), execution control or subagents. A guidance editor changes prompts, tool descriptions, skills or stored memory. Either may decline.
6. **Combine** the two only if they complement each other and fit mechanically. The integrator must reject repository paths, unique test names and hard-coded failure text.
7. **Select.** Each candidate runs once on all seen tasks. The best one becomes the parent; if none beats the current harness, it stays.

Ten rounds are run. An editor may use 48 model requests and 96 tool calls per candidate. Graders, task definitions and the model are out of reach.

### Comparison
- **Start:** one shell tool for SWE-bench Verified, one `execute_code` tool for AppWorld (long tasks across simulated apps).
- **Split:** 150 seen and 350 unseen issues; 90 seen and 90 unseen AppWorld tasks. Unseen tasks never guide an edit or a choice.
- **Rivals:** AHE, the evolution loop of [Agentic Harness Engineering](https://arxiv.org/abs/2604.25850); ReasoningBank, which retrieves stored lessons; and ACE, which grows a written playbook.
- **Scoring:** the chosen harness is frozen and scored three times afresh on both halves. The main table uses one evolved harness per method. The ablations use three separate evolution runs.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Unseen tasks: start, AHE, RHE | 71.90, 71.05, 76.67 | GLM-5, SWE-bench Verified, 350 tasks |
| Same | 61.43, 64.57, 68.48 | GPT-5, same |
| Same | 74.00, 73.43, 75.14 | MiniMax-M2.5, same |
| Same | 76.67, 86.67, 92.59 | GLM-5, AppWorld, 90 tasks |
| Same | 89.63, 91.48, 93.33 | GPT-5, AppWorld |
| Same | 49.63, 55.19, 60.37 | MiniMax-M2.5, AppWorld |
| No rubrics, rubrics without memory, full method | 73.27, 74.70, 75.17 on unseen tasks | MiniMax-M2.5, SWE-bench Verified, three runs each |
| Prompt and memory edits only | 73.90 on unseen tasks | same |
| Code edits only | 74.60 on unseen tasks | same |
| Wrong rubric given to the editor | 72.29 unseen; no rubric 72.86; right rubric 75.14 | same |
| Edits kept | 7 of 26 generated | MiniMax-M2.5 |
| Prompt edits kept; tool edits kept; memory edits kept | 0 of 6; 4 of 12; 3 of 8 | MiniMax-M2.5 |
| AppWorld with none, 6 hand-picked, and all 40 rubrics imported from software tasks | 60.49, 61.60, 59.26 unseen | MiniMax-M2.5, three runs each |
| Tokens for ten rounds | 2,571,726,502 RHE; 2,377,006,919 AHE | MiniMax-M2.5, SWE-bench Verified |
| Unseen score with both capped at 2.40B tokens | 74.95 RHE; 73.05 AHE | one run each |

Nearly all tokens go to running candidates on tasks. Diagnosis, rubrics and edits used 6,566,458. One evolution took a little over 15 hours.

## Limits
The authors state that three runs do not establish significance, that their spread measures runs and not tasks, and that benchmark results do not show safety in production. They advise sandboxed tests and human review before use.

Our caution:
- Every ablation uses MiniMax-M2.5 on SWE-bench Verified, where the full method beats the untouched harness by only 1.17 points on unseen tasks, about 4 of 350. Editing without rubrics, and editing only prompts and memory, both ended below the untouched harness on unseen tasks.
- In that setting the seen score rose 6 points and the unseen score about 1, which is what fitting to the seen tasks looks like. GLM-5 and GPT-5 do not show such a gap.
- Transfer "effectively", as the abstract puts it, is about one task of 90 on AppWorld and one task of 80 on SWE-Bench Pro. Importing everything made things worse.
- In the main table each rival is one evolution run. AHE was rerun by the authors of the competing method.
- For five of the six pairs, the spread between separate evolution runs is smaller than the noise inside each run would predict (0.04 against an expected 0.3 or so for MiniMax-M2.5). The paper does not comment on this.
- No outside harness from people appears in a table; those scores are only in a figure.

## Use it
- **Write** the desired behaviour, its scope and its exceptions before changing a harness, and keep that text apart from the code change.
- **Store** failed edits with their scores beside the requirement they served, so the next round does not repeat them.
- **Generate** one code edit and one guidance edit for the same requirement, and keep both only if the pair scores better.
- **Filter** lessons before moving them to another kind of task; six chosen ones beat all forty.
- **Report** seen and unseen scores side by side for each round, and distrust a gain that appears only on the seen half.
- **Plan** the budget around evaluation, which was over 99% of the tokens here.

## Quotes
> Three runs alone do not establish statistical significance.

> Our experiments use benchmark task environments and do not establish safety in production settings.

## Related
- [Agentic Harness Engineering](https://arxiv.org/abs/2604.25850) is the main rival, and the two papers disagree. That paper reports 7.3 points for its loop, scored on the tasks that guided it. In the rerun here, with separate unseen tasks, its loop fell slightly below the starting harness on SWE-bench Verified for two of three models and gained 3.14 points on GPT-5. Both find that prompt edits add least.
- [RSIBench](https://arxiv.org/abs/2612.41450) also keeps test tasks apart, but finds average transfer between domains near zero or negative when the harness code itself is moved, and more regressions after acceptance.
- [How Much of a Harness Does a Strong Agent Need](https://arxiv.org/abs/2609.40303) disagrees on the value of such work for strong models. It tests long machine-learning tasks from a richer starting agent.
- [An Empirical Study of Harness Design for Coding Agents](https://arxiv.org/abs/2609.20804) finds that extra tools can hurt a strong model, while new tools were among the edits most often kept here.
- Also compared or built on: [ReasoningBank](https://arxiv.org/abs/2509.25140), [ACE](https://arxiv.org/abs/2510.04618), [Meta-Harness](https://arxiv.org/abs/2603.28052), [SWE-Bench Pro](https://arxiv.org/abs/2509.16941).
