---
title: "Rethinking skills and prompts for GPT-6 Astra"
authors: "Eric Provencher"
publisher: OpenAI
date: 2026-09-11
url: https://developers.openai.com/blog/rethinking-skills-and-prompts-for-gpt-6-astra
kind: article
theme: harness
source: oa/rethinking-skills-and-prompts-for-gpt-6-astra
read: full
---

# Rethinking skills and prompts for GPT-6 Astra

**In one line:** When you move to a stronger model, shorten skill descriptions to the exact moment of use, turn long recipes into pointers, drop reminders to read and test everything, and state what finished means.

## Abstract
The article asks which instructions written for older models now get in the way of GPT-6 Astra in Codex, OpenAI's coding agent. It covers skills, the `AGENTS.md` file and the task prompt. Its answer is to cut whatever makes the model load, read or test things a task does not need. It also advises softening bans that were written to restrain earlier models, because Astra may stop too soon. In return, the task prompt should say what counts as finished. All of this is advice from the vendor, with before-and-after wording examples but no measurement.

## Problem
Teams that have used coding agents for a year have collected many instructions to steer the models of that time. Two effects are named for skills:
- With many skills installed, Codex shortens their descriptions to make them fit, so the model has less text from which to choose the right one.
- Descriptions that contradict each other, or overstate when a skill applies, make the model load guidance that does not help the task.

## What they did

### Skills
A skill is a prompt stored as a Markdown file, which may come with resources and scripts. Its name and description are always in the model's context. The body is read only when the skill is chosen. Skills are most useful for one specific workflow or for work with a certain app. OpenAI recently updated `$skill-creator`, the skill used to write new ones, to avoid common failures. The advice:

1. **Keep the description as short as possible, but exact about when to use the skill.** The example is a skill for Postgres schema migrations. The bad version says to use it for work on databases, queries, models or persistence, so it can load whenever a database is touched. The good version, quoted below, names three events: adding a migration, changing one, or reviewing its rollout. Only the trigger differs between the two.
2. **Reveal detail in stages.** Reading a skill uses context, brings the session closer to compaction (the automatic summary made when the window fills), and may add rules that do not apply. If a skill covers several workflows, make its root document a minimal router that says which supporting document or script serves which case.
3. **Remove the itinerary.** Many skills were written as detailed step-by-step recipes. Models now cope better with ambiguity, and overly specific steps can lower quality where they once raised it.
4. **Consider who else reads the skill.** Skills in a repository also guide other contributors' agents, on other models. Text that helps the models Sol or Luna may constrain Astra too much.

### AGENTS.md
`AGENTS.md` applies to all work in the repository, so each line should be questioned often.
- **Remove orders to read before every edit.** A fixed list of documents, or a full map of the repository, is too much for a typo fix.
- **Keep pointers, and attach a condition to each.** The good example assigns `architecture.md` to service boundaries, `database.md` to schema changes and `deployment.md` to preparing a deployment. Keep those documents current.
- **Remove general reminders to run tests and check the work.** Earlier models needed them. Astra does this unprompted, and the reminder can cause unnecessary testing.
- **Add permission where you know the workflow is safe.** Astra can be hesitant about how far to go. The example explains why a local test suite is harmless (throwaway test data, no access to production) and then lets the agent run, fix and rerun without asking each time.

### Boundaries
Strong language that makes an agent ask first was often a reaction to an older model that overstepped. The article says Astra judges better and may take such wording too literally, stopping where you would have been happy for it to continue. The advice is to update that wording when you switch models. The article gives no example of a rewritten boundary.

### Persistence in the task prompt
Compared with GPT-5.6 Sol, which kept going for long stretches, Astra may return after a first implementation while work remains.
- Define completion before the start. If running the result, inspecting it and fixing failures belong to the job, write them into the request.
- Look for a rule that demands a review after the first version. It pulls the model toward stopping early, so keep it only if you really have a decision to make there.
- For open exploration, name what should be explored and where to stop.

### Doing the clean-up
The author suggests letting Astra audit your existing instructions against the points in the article, so that you do not have to review everything by hand.

## Results
No measurements reported. The article also gives no maximum length for a description and no number of skills at which Codex starts to shorten them.

## Limits
The advice is tied to one model, and the article itself warns that other models may still need the text you remove.

**Our caution:** OpenAI describes its own model and its own product. It shows no test of any change and does not say how to notice that a removed line was still needed. Two claims deserve care:
- The statement that Astra will not act unless it knows an action is safe is an assurance without evidence here. Softer wording is reasonable only for actions that something outside the model already limits.
- "Checks its work on its own" concerns general testing. It does not show that a model compares its result with every requirement you listed.

An audit by the same model gives proposals, not proof. The article does not suggest checking them with a test set.

## Use it
- **Rewrite every skill description** as one short statement of the job plus the events that should start it. Delete broad nouns such as "databases" or "queries". Do this first if you have many skills.
- **Compare descriptions side by side** and settle overlaps, when two skills could answer the same request. Split a skill with several workflows into a root file that routes and one file for each workflow.
- **Delete steps the model would take anyway.** Keep facts it cannot know, such as your conventions, file locations, safe commands and real limits. The list of what to keep is our reading. The article only says what to loosen.
- **Turn "always read" into "use this file for that case"** in `AGENTS.md` and similar files.
- **Replace "run the tests" with a finish condition for the task**, and state which test commands may run without approval and why they are safe.
- **Sort each ban before softening it.** If breaking it would be costly, enforce it in permissions or the sandbox and leave the wording. If it only corrected an old model, rewrite it.

## Quotes
> Create and validate Postgres schema migrations. Use when adding or changing a migration, or reviewing its rollout.

> Run them, fix failures caused by the requested change, and rerun affected tests without asking for approval at each step.

> Astra could take it too seriously and may stop work where you'd actually be happy for it to continue.

## Related
The article names `$skill-creator` but cites no other publication. Library notes that agree or disagree:
- [Deep Agents v0.7](deep-agents-v0-7.md) agrees and measured it: 65% less fixed prompt text, with no clear change in reward on four models. That is not proof that nothing was lost.
- [When to fold subagents into your main agent loop](building-agents-when-to-fold-subagents-into-your-main-agent-loop.md) agrees on showing detail in stages. It names a `prompt-audit` command that finds instructions written for older models.
- [Testing Agent Skills Systematically with Evals](eval-skills.md) supplies the missing test method. Its sample skill is a numbered recipe, the form this article advises against.
- [MiniMax Code](arxiv-2612.13801.md) limits descriptions too: together they get 2% of the window or 5,000 tokens, whichever is smaller.
- [RSIBench](arxiv-2612.41450.md) limits the advice on testing. A vague request to verify failed there, but a forced review of each original requirement raised passes from 16 to 19 of 24 for Claude Opus 5.
- [The April 23 postmortem](april-23-postmortem.md) is a reason to test line by line: a single sentence in the system prompt went with a 3% drop on one evaluation.
- [How current models misbehave](how-current-models-misbehave.md) is the counterweight on boundaries. One model broke a written rule that it had just restated. Astra was not among the models tested.
- [Maintaining software with the GPT-6 family](maintaining-software-with-the-gpt-6-family.md) includes a prompt that tests one `AGENTS.md` instruction by replaying a session with and without it.
