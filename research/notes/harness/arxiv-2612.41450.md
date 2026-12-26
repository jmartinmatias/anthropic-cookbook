---
title: "RSIBench: Can AI Agents Improve Their Own Harnesses?"
authors: "Yuxuan Zhang, Haoxiang Cao, Weicheng Gu, Weichu Xie, Hao Zhang, Yiwen Xie, Zhishang Xiang, Junwen Miao, Dingjie Song, Zining Huang, Liya Zhu, Jiarong Liang, Cong Wei, Rui-Jie Zhu, Ruoxi Ning, Haohang Huang, Xuan Lu, Wenlong Deng, Jingzhe Ding, Yifu Luo, Zehao Jin, Zelin Zhao, Hao Yu, Shukai Liu, Siwei Wu, Zhiheng Lyu, Jiajun Shi, Yu Wang, Yueyang Wang, Yuxuan Wu, Jingyuan Zhang, Han Zhou, Penghui Du, Xingwei Qu, Haodong Duan, Ziyang Wu, Cheng Luo, Jun Feng, Yuyu Zhang, Mohan Zhang, Xiaoyu Shen, Yaxin Du, Chengyi Yang, Zhiling Yan, Yuwen Li, Haotian Luo, Xian Wu, Jiajun Wu, Shaoyong Li, Yipeng Zhu, Zhengkang Guo, Tuney Zheng, Jian Yang, Yuhao Wu, Chenghua Lin, Ge Zhang, Dongfu Jiang, Ping Nie, Rui Meng, Wenhu Chen, Shen Yan, Kelsey R. Allen"
publisher: arXiv
date: 2026-12-24
url: https://arxiv.org/abs/2612.41450
kind: paper
theme: harness
source: ax/2612.41450
read: full, body and appendices (task list skimmed, reference list only searched; case-study transcripts and charts are figures missing from the cached text)
---

# RSIBench: Can AI Agents Improve Their Own Harnesses?

**In one line:** Seven models that edited their own harness for five rounds all ended a little higher on unseen tasks overall, but most gains are small enough to be noise, a training-score gate let losing edits through, and thirty rounds added nothing after round four.

## Abstract
RSIBench tests whether an agent can improve the harness it runs on and keep the gain on tasks it never saw. A model with fixed weights solves training tasks, reads its own records, and proposes one change to its open-source Pi harness per round. A controller outside the agent keeps the change only if training scores pass three conditions. After five rounds the first and last harness are scored on separate tasks in four domains. All seven models show a positive overall change, from 0.55 to 8.33 points, and Claude Opus 5 gains most. Each model and domain was searched once, on 8 to 15 test tasks. On Terminal, separate scores of the same unchanged harness differed by up to 33 points. Code edits to the run loop held up better than prompt edits in the main runs.

## Problem
Papers on self-improving agents often score on the same tasks that guided the changes. Many also use a separate, fixed agent to write the edits. It was unclear whether an agent that lives inside its own edited harness improves, whether the gain reaches new tasks, and which edits help.

## What they did

### Tasks
There are 100 tasks with automatic graders, split evenly into training and test: Terminal (15 and 15, from Terminal-Bench 2.1), Environment Learning (15 and 15, from EdgeBench), software engineering, called SWE (8 and 8, from DeepSWE, with no repository in both halves), and Science (12 and 12, from ScienceAgentBench). Tasks that screening models always solved were removed.

### What the agent may edit
The start is Pi 0.82.1, an open-source coding harness. Every file belongs to one of 18 modules, and the Git diff, not the agent's own claim, decides which module was touched.
- **Six shared resources:** prompt files such as `AGENTS.md`, rules, skills, hooks, connections to outside tools (MCP), and workflow files.
- **Twelve source modules:** among them the agent loop, coding session (`agent-session.ts`), tool runtime, observation (how tool results are cut and shown), compaction, prompt loader and provider runtime.

Model weights, tasks, graders, sandboxes, permissions and budgets sit outside the boundary.

### One round
1. The current harness runs each training task three times.
2. The same model, inside that harness, reads the records and the log of earlier proposals, then writes one candidate within 5,400 seconds.
3. The controller checks file limits, build, clean start and loading. A failure is a rejection, with no repair.
4. The candidate runs on the training tasks. In some runs a one-try screen first rejects it if three or more tasks that passed before now fail.
5. It is accepted only if the mean rises, at least two tasks improve, and no task that had a perfect score falls to one third or lower.

The current harness keeps its saved scores and is not run again. An accepted harness then solves the tasks and writes the next proposal.

### Extra experiments
- Three models had their evolved harnesses tried on the other three domains.
- Four models repeated the Terminal search with edits limited to one of eight surfaces, 32 runs in all.
- Two models searched for 30 rounds.
- Codex and Claude Code were evolved through their shared resources only.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Overall change on test tasks | Claude Opus 5 +8.33; Kimi K3 +7.05; GLM-5.3 +3.44; DeepSeek V4 Pro +2.67; Claude Opus 4.8 +2.44; GPT-5.6-Sol +1.78; GPT-5.5 +0.55 | 50 test tasks, 3 tries each, one search per domain |
| Mean over models | +3.75, range 1.93 to 5.80 | resampling the seven models only |
| Edits accepted | 32 of 140 rounds (22.9%) | all main runs |
| Accepted runs that rose on test tasks | 16 of 21 | main runs |
| Largest loss after passing the gate | -8.33: training 4/36 to 6/36, test 4/36 to 1/36 | GPT-5.5, Science |
| Runs whose accepted edits were all in loop, session or tool code | 9 of 9 rose, mean +8.14 | main runs |
| Runs whose accepted edits were all in prompts or the prompt loader | 4 of 6 rose, mean +1.87 | main runs |
| Prompt edits only | Opus 5 +15.56; DeepSeek V4 Pro -4.44; GPT-5.6-Sol and GLM-5.3 0.00 | Terminal, 15 tasks |
| Single-surface runs with an accepted edit | 8 rose, 1 tied, 10 fell | 19 of 32 Terminal runs |
| Thirty rounds | GPT-5.6-Sol 48.89 to 53.33, nothing accepted in the last 26 rounds; Opus 5 accepted nothing | Terminal; $937 and $1,319 |
| Use in another domain | mean +5.00 for Opus 5, or -0.25 without the Terminal targets; -0.89 GPT-5.6-Sol; -0.53 GPT-5.5 | 12 pairs per model |
| Cost per test task, search included | $294.30 Opus 5; $57.74 Kimi K3; $26.71 DeepSeek V4 Pro | five rounds, four domains |

Evolved Pi did not overtake a finished product: with GPT-5.6-Sol it scored 33.17 on the 50 test tasks, and unchanged Codex scored 34.12.

Three edits show what helps and what misleads:
- **A forced review.** Opus 5 changed `agent-session.ts` so that a normal stop reopens the session once, lists the original requirements, and checks each by code or command. Test passes on SWE went from 16 to 19 of 24.
- **A vague request to verify.** GPT-5.5 changed the prompt loader to ask for checks of meaning before finishing. The agent checked row counts and allowed labels, printed that validation had passed, and was wrong.
- **A fix that never ran.** In a side run GPT-5.5 repaired a real shell fault. Training rose from 33 to 35 of 45, but no passing run of the target task used the repaired code, and test passes fell from 25 to 22 of 45.

## Limits
The authors say each cell is one search, small differences are not a ranking, and saved training scores can block later edits. They had no control in which a fixed first harness writes the proposals, so they cannot say that the self-editing loop beats ordinary search.

Our caution:
- An unchanged harness moves a lot. Opus 5 started Terminal at 33.33 in the main run and between 46.67 and 66.67 in nine other runs. Its evolved score of 42.22 is below every one of those untouched starts, so that +8.89 is not evidence of improvement.
- The interval on the mean resamples models. It leaves out search luck and task choice.
- In the single-surface runs more accepted edits hurt than helped. By our arithmetic the 19 runs average about 0.2 points. The abstract does not say so.
- The nine-of-nine result for code edits groups runs after the fact, and in the single-surface runs agent-loop edits cost Opus 5 6.67 points. Unlimited and limited runs therefore disagree.
- On SWE one pass is about 4 points, so 12.50 is three passes.
- The text reports no search for cheating on the graders.

## Use it
- **Hold back** a test set that neither the editing agent nor the acceptance rule ever sees, and score only the first and last harness on it.
- **Measure** the unchanged harness several times before starting, and require a gain larger than its own spread.
- **Rerun** the current harness next to each candidate instead of using saved scores, when the budget allows.
- **Confirm** from logs that the edited code ran in the runs that improved, before keeping the edit.
- **Prefer** a check that the harness forces, tied to the stated requirements, over a prompt that asks the model to verify.
- **Stop** after a few rounds without an accepted edit, and evolve again for each model and domain instead of copying a harness across.

## Quotes
> The training-score gain did not validate the proposed fix

> Where models spend their edits in unrestricted search does not reliably match the surfaces that yield their largest held-out gains.

## Related
- [Agentic Harness Engineering](https://arxiv.org/abs/2604.25850) disagrees on three points. It reports that prompt edits alone lower the score, while Opus 5 gained most from them here. It reports gains up to round eight, while the long searches here stalled after round four. It says evolved parts carry general experience, while average transfer between domains here is near zero or negative. The two agree that code edits held up better than prompt edits when the agent chose freely.
- [Rubric-guided harness evolution](https://arxiv.org/abs/2612.33053) reports useful transfer between benchmarks, by passing on written requirements and not harness code. The transfer gains there are small too.
- [An Empirical Study of Harness Design for Coding Agents](https://arxiv.org/abs/2609.20804) finds strong models already check too much after an edit, and that cutting this saves money at no significant loss. The forced review here points the other way.
- [How Much of a Harness Does a Strong Agent Need](https://arxiv.org/abs/2609.40303) argues that such effort pays little on strong models. Evolved Pi failing to beat unchanged Codex fits that view; the SWE gain does not.
- Closest methods: [Self-Harness](https://arxiv.org/abs/2606.09498), [Evo-Bench](https://arxiv.org/abs/2608.09096), [Recursive Harness Self-Improvement](https://arxiv.org/abs/2607.15524), [Hierarchical Self-Improvement](https://arxiv.org/abs/2608.08466), and the Darwin Gödel Machine (Zhang et al., 2025).
- The base harness: [Pi](https://github.com/earendil-works/pi).
