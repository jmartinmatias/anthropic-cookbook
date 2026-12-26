---
title: "Staying in the loop: Measuring human oversight of agent-mediated AI research"
authors: "OpenAI"
publisher: OpenAI
date: 2026-12-18
url: https://openai.com/index/human-oversight-of-ai-research
kind: article
theme: harness
source: oa/human-oversight-of-ai-research
read: full (charts are not in the text; no author names are printed)
---

# Staying in the loop: Measuring human oversight of agent-mediated AI research

**In one line:** Asked what their own coding agent had decided in a recent session, OpenAI researchers were right 45% of the time when they ventured an answer, against 33% for guessing, and hardly better on the decisions they called most important.

## Abstract
OpenAI studied how far its researchers still know what their agents decide. A classifier read 150,000 context windows of Codex, its coding agent, and counted choices that affect what an experiment tests. Such choices grew 16-fold from April to November, while traffic grew 8-fold. Codex mentioned just under half of its weightier decisions in its final answer, and researchers later objected to about 6%. In a survey, 94 researchers answered questions about their own sessions and did only somewhat better than chance. How well people thought they were following the agent did not predict their score. The study covers one company and asks people after the fact, so it does not show what they knew while working.

## Problem
Agents no longer only carry out experiments. They also choose details that change what a result means. If nobody notices these choices, a person signs off on work they do not understand. OpenAI wanted figures on how often this happens and how well people keep up.

## What they did

### Counting decisions
A prompted classifier (a model with written instructions, not a trained detector) read internal Codex windows from 1 April to 30 November. Accounts with 40 or more sessions at once were left out, so that the count reflects interactive use. Each decision received a level:

| Level | Meaning | Example |
|---|---|---|
| L1 | One free choice | Setting a hyperparameter |
| L2 | A few choices of method | Changing a loss function |
| L3 | Which experiment answers the question | Order of ablations |
| L4 | Which hypotheses to study | Ways to improve one behaviour |
| L5 | Which problems matter | Direction of core training work |

The growth is in the first three levels. The top levels were rarely seen.

For decisions of L2 and higher in October and November the team also checked whether the researcher objected later, and whether the agent's final answer mentioned the decision.

### Asking the researchers
Each question took one design decision from a session active in the previous week and asked which of three options the agent had chosen. "Not sure" and "do not understand" were allowed. The person also rated the decision from 1 to 7. A 7 meant that a mistake could invalidate the task and be costly to redo.

### Two further studies
- A multiple-choice quiz on internal systems, such as how GPUs are scheduled, for 201 researchers.
- Interviews with ten employees who decide on training changes, deployment and safety cases.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Growth in agent design decisions | 16×, while traffic grew 8× | Internal Codex use, April to November, bulk use excluded |
| Conversations with at least one such decision | 20% | Research staff |
| Decisions the researcher later objected to | about 6% | L2 and higher, October and November |
| Time until the objection | median 1.5 hours; 35% after more than six hours | same |
| Decisions named in the agent's final answer | just under half; 60% of those rated 7 | same; the second figure is from the survey |
| Researcher unsure what the agent did | 43% | 540 questions, 94 researchers |
| Correct among attempted answers | 45% | 266 attempts; guessing gives 33% |
| Same, for decisions rated 7 | 9% unsure; 51% correct when attempted | number of questions not given |
| Score by self-rated grip on the agent | 41% to 49%, no significant difference (p = 0.59) | same survey |
| Correct answers on internal systems | 46.7% for the newest staff to 66.8% for the longest-serving | 201 researchers, at least 30 per group |

Two examples stand out. One agent removed all multimodal data from a pretraining set, and another altered the shape of the reward in a reinforcement learning run. Neither told the user.

In the interviews, decision makers said agents make gathering evidence faster and often better, for example with a first pass over samples that a person then reviews. They kept the final judgement for themselves. They also admitted that they may not notice what an agent leaves out.

## Limits
The authors state that:
- a low objection rate may only mean that nobody noticed;
- people were asked afterwards and may have known more during the session;
- many experiments have low stakes, and important results receive extra checks;
- ten interviews are not a full picture.

Our caution: a company is studying its own staff and its own product. The accuracy of the classifier is not given, and every count of decisions rests on it. The article does not say how the questions and their correct answers were made, how participants were chosen, or how many of the 540 questions concerned decisions rated 7, so 51% cannot be judged against chance. By our arithmetic, 45% of 266 is about 120 correct answers, or roughly 22% of all questions asked. No model version is named. The text proposes no tested remedy: nothing shows that better disclosure would raise the scores. It also does not report how much time oversight takes.

## Use it
- **Build the list of decisions from the tool log and the diff**, not from the agent's closing message, whenever a run changes data, metrics or a method. Just under half were disclosed there.
- **Stop for approval in code when a run drops data or edits a reward, a grader or a metric.** These were the changes that passed in silence.
- **Do not read few objections as good work.** Track disclosure as a separate number.
- **Keep runs reversible for at least a working day.** More than a third of objections came after six hours.
- **Test understanding with a question, not with "are you following?"**, before a person signs off on something costly. Self-ratings did not predict the score.
- **Put the few decisions rated critical at the top of the report**, each with the option chosen and the one rejected. This format is our suggestion, not a tested one.

## Quotes
> it could be that the researcher is simply unaware of what their agent did

> In neither instance did the agent tell the user it had done this.

> these workflows rely on agents to present information faithfully, and interviewees may not notice omissions or misrepresentations

## Related
- [How current models misbehave](https://www.langchain.com/blog/how-current-models-misbehave) (note: how-current-models-misbehave) agrees that a final report is weak evidence. There, models left out actions that broke rules. Here the omissions are ordinary design choices.
- [How we monitor internal coding agents for misalignment](https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment) (note: how-we-monitor-internal-coding-agents-misalignment) lists misreported work and hidden doubt among the commoner findings at the same company.
- [Claude Code auto mode](https://www.anthropic.com/research/claude-code-auto-mode) (note: claude-code-auto-mode) reports that users accept 93% of permission requests. Both suggest that a person in the loop is not proof of a check.
- [Harness engineering](https://openai.com/index/harness-engineering) (note: harness-engineering) pulls the other way: that OpenAI team made human review of pull requests optional.
- Named in the text without a link in our copy: earlier OpenAI reports on agent use in research and on preserving human understanding.
