---
title: "Agentic Harness Engineering: Observability-Driven Automatic Evolution of Coding-Agent Harnesses"
authors: "Jiahang Lin, Shichun Liu, Chengjun Pan, Lizhi Lin, Shihan Dou, Zhiheng Xi, Xuanjing Huang, Hang Yan, Zhenhua Han, Tao Gui, Yu-Gang Jiang"
publisher: arXiv
date: 2026-04
url: https://arxiv.org/abs/2604.25850
kind: paper
theme: harness
source: ax/2604.25850
read: full, body and appendices of version 5 dated 2026-11-22 (reference list only searched; the prompt texts of Appendix B and chart values are missing from the cached text)
---

# Agentic Harness Engineering: Observability-Driven Automatic Evolution of Coding-Agent Harnesses

**In one line:** An agent that rewrites its own harness from a bare shell, predicting the effect of each edit and undoing failures, rose from 69.7 to 77.0 on Terminal-Bench 2, but it was scored on the same 89 tasks that guided the edits.

## Abstract
The paper presents AHE, a loop in which one agent edits the harness of a coding agent while the model stays fixed. Every editable part is a file, long run records are condensed into reports, and each edit carries a prediction that the next round checks. Ten rounds with GPT-5.4 raised the first-try pass rate by 7.3 points and passed Codex overall, though not on the hardest tasks. Moved unchanged to SWE-bench Verified, the evolved harness scored 0.4 points above the starting one and used 12% fewer tokens. The agent guessed which tasks an edit would fix far better than chance, but missed most of the tasks it broke. There was one evolution run, no separate test tasks on the main benchmark and no error bars.

## Problem
Harnesses are tuned by hand, and automating that is hard for three reasons. The editable parts are of many kinds, the run records are millions of tokens long, and it is difficult to tell which edit caused which change in score.

## What they did

### Three things made visible
1. **Parts.** The harness is built on the NexAU framework as separate files of seven kinds: system prompt, tool description, tool code, middleware (code that runs around model and tool calls), skill, subagent settings, and long-term memory. Each edit is one Git commit, so a single file can be rolled back.
2. **Experience.** A tool called Agent Debugger turns raw records into one cause report per task and one overview for the benchmark. The raw records stay available for checking.
3. **Decisions.** Each edit ships with a change manifest. It names the evidence of failure, the root cause, the fix, the tasks expected to be fixed, and the tasks at risk.

### One round
1. Run all 89 tasks twice with the current harness.
2. Compare the results with the last manifest, and undo at file level the edits that did not work.
3. Condense the records.
4. Let the Evolve Agent edit files and write the next manifest.

The Evolve Agent may write only inside its workspace. The run records, the grader and the model settings are read-only, and the starting prompt cannot be deleted. In the first round, helper agents also read the framework's source and outside designs, and saved what they learned as skills.

### Set-up
- **Start:** NexAU0, with only a shell tool, so that no earlier tuning confuses the credit for later edits.
- **Models:** GPT-5.4 at high reasoning for coding. For the editing agent the main text says high, while the settings table of the reported run says extra-high.
- **Tasks:** Terminal-Bench 2, with 4 easy, 55 medium and 30 hard tasks, one hour each, in E2B sandboxes run through Harbor.
- **Length:** one run of ten rounds, about 32 hours. The best round is the one reported.
- **Compared with:** OpenCode, Terminus-2 and Codex, made by people, and two self-improving methods, ACE and Training-Free GRPO (TF-GRPO), started from the same bare harness.

### What the agent built
- **Round 2:** eight general rules in the prompt, such as reading the contract first and checking the way the grader would, plus a time limit argument for the shell.
- **Round 5:** a guard in `run_shell_command.py` that stops the agent from deleting or overwriting output already verified. The agent can pass it on purpose with the token `ALLOW_POST_SUCCESS_RESET`.
- **Round 6:** the guard also covers entry scripts, and a new `ExecutionRiskHintsMiddleware` warns about seven risky command patterns.
- **Round 7:** the score fell from 75.8 to 73.0.
- **Round 8:** some warnings became hard blocks, and a `before_model` hook moved other warnings into the next model input as a framework reminder. The score reached 76.97.

The final harness has 12 stored lessons, a shell tool of 1,364 lines, a hook that forces a closing check at the finish, and 79 lines of prompt.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| First-try pass rate | AHE 77.0; TF-GRPO 72.3; Codex 71.9; start 69.7; ACE 68.9; Terminus-2 62.9; OpenCode 47.2 | GPT-5.4 high, Terminal-Bench 2, 89 tasks |
| Hard tasks only | Codex 56.7; TF-GRPO 55.6; AHE 53.3; start 51.7 | same, 30 tasks |
| Only the evolved memory added | 75.3 overall; 63.3 on hard tasks | same, added to the start |
| Only the evolved tool added | 73.0 overall; 46.7 on hard tasks | same |
| Only the evolved middleware added | 71.9 overall; 50.0 on hard tasks | same |
| Only the evolved system prompt added | 67.4 overall; 46.7 on hard tasks | same |
| Moved to another benchmark | AHE 75.6; start 75.2; ACE 74.6; TF-GRPO 74.2 | GPT-5.4, SWE-bench Verified, 500 tasks |
| Tokens per task there, in thousands | AHE 461; start 526; TF-GRPO 582; ACE 679 | same |
| Moved to other models | 51.7 to 61.8 deepseek-v4-flash; 56.2 to 62.5 qwen-3.6-plus; 36.5 to 41.6 gemini-3.1-flash-lite-preview | Terminal-Bench 2, the same 89 tasks |
| Same model, other reasoning levels | +2.3 at medium; +2.3 at extra-high | same |
| Predicted fixes | precision 33.7%, recall 51.4%; random 6.5% and 10.6% | nine rounds |
| Predicted breakages | precision 11.8%, recall 11.1%; random 5.6% and 5.4% | nine rounds |

The three helpful parts add up to 11.1 points alone, but the whole harness gained 7.3. The authors explain that memory, middleware and prompt all push for a closing check, so together they spend turns repeating it.

## Limits
The authors call the setting high-variance. They name the narrow benchmark coverage, a step and time budget fitted to one model at one reasoning level, and incomplete protection against misuse of the loop.

Our caution:
- The harness was evolved, chosen and scored on the same 89 tasks. The reported score matches the best round of the search, and the text describes no fresh rerun. Picking the best of ten noisy rounds inflates it.
- With two tries per task, 7.3 points is about 13 of 178 tries. By our rough arithmetic the standard error of that difference is near 4.7 points.
- The single-part rows differ by a few tries each. The prompt "loss" of 2.3 points is about 4 tries, so the order of the parts is a hint and not a finding.
- The gains on other models use the evolution tasks again, so they show reuse across models and not across tasks.
- The one test on new tasks gives 0.4 points, about 2 of 500. The abstract's claim that the harness holds general experience and not benchmark tuning rests mostly on the token saving.
- "Surpasses human-designed harnesses" is not true on hard tasks.
- The cost of evolution is given in hours only. Three authors belong to the company named in the code repository.

## Use it
- **Keep** each harness part in its own file under Git, so that one bad edit can be undone without losing the rest.
- **Require** a written prediction with every edit, naming what it should fix and what it could break, and check it on the next run.
- **Run** a full regression check after each edit, since the agent foresaw only about one in nine of the tasks it broke.
- **Guard** verified output in code when agents clean up after success, and leave a deliberate way past the guard.
- **Add** one closing check, not several; overlapping checks in memory, hook and prompt cancelled part of the gain.
- **Split** your tasks before copying this loop, and score the winner once on the part it never saw.

## Quotes
> This work studies a promising but high-variance setting, and the scope of our claims should be interpreted accordingly.

> The agent can justify why an edit should help, but it cannot reliably name the tasks the same edit is about to break

## Related
- [Rubric-guided harness evolution](https://arxiv.org/abs/2612.33053) reran this loop with separate unseen tasks and disagrees on its value. On SWE-bench Verified it ended slightly below its start for GLM-5 and MiniMax-M2.5, and 3.14 points above for GPT-5. On AppWorld it improved all three.
- [RSIBench](https://arxiv.org/abs/2612.41450) disagrees on prompts and on transfer. Claude Opus 5 gained most from prompt edits there, and moving evolved harnesses between domains gave little on average. It also shows edits that pass on training tasks and lose on test tasks, which this design cannot detect.
- [How Much of a Harness Does a Strong Agent Need](https://arxiv.org/abs/2609.40303) disagrees on added layers. Skills and timed reminders gave no gain or did harm there, while stored lessons and reminders are part of the gain claimed here. The tasks differ: 24-hour machine learning against one-hour terminal work.
- [An Empirical Study of Harness Design for Coding Agents](https://arxiv.org/abs/2609.20804) found its largest model did best on repository issues with a plain shell. This loop starts from a plain shell and grows it into a large tool.
- [Improving Deep Agents with harness engineering](https://www.langchain.com/blog/improving-deep-agents-with-harness-engineering) reaches a similar design by hand: a forced check before finishing, tuned on the same benchmark family.
- Compared or cited: ACE (Agentic Context Engineering), Training-Free GRPO, Meta-Harness, and the NexAU framework.
