---
title: "Testing Agent Skills Systematically with Evals"
authors: "Dominik Kundel, Gabriel Chua"
publisher: OpenAI
date: 2026-01-22
url: https://developers.openai.com/blog/eval-skills
kind: article
theme: harness
source: oa/eval-skills
read: full
---

# Testing Agent Skills Systematically with Evals

**In one line:** Test a skill like a small program: 10 to 20 prompts, some of which must not trigger it, a recorded run for each, plain code checks on what the agent did, and a model-graded rubric only for style.

## Abstract
The article shows how to find out whether a change to an agent skill improved it or only changed its behaviour. The method records each run of Codex, OpenAI's coding agent, as a stream of events, checks those events and the resulting files with ordinary code, and then lets a second Codex run grade style against a fixed schema. One small skill, `setup-demo-app`, which creates a React demo app, serves as the example throughout. The article gives commands, file names and runner code in six languages. It reports no results from using the method, and the printed runner covers a single prompt and never checks whether the skill was triggered.

## Problem
A person who edits a skill sees only impressions: one version feels faster, another more reliable. Meanwhile the skill may stop triggering, skip a required step or leave stray files behind. The authors want each edit to be judged by a score that can be compared with the last one.

## What they did

### Step 1: write down success before the skill
Choose a short list of checks that must pass, in four groups:
- **Outcome:** the task was completed and the app runs.
- **Process:** the skill was invoked, and the intended tools and steps were used.
- **Style:** the result follows your conventions.
- **Efficiency:** there were no needless commands and no excessive token use.

Several small signals beat one final verdict, because they show what broke.

### Step 2: write the skill
A skill is a folder with a `SKILL.md`. It has a YAML header with `name` and `description`, then instructions in Markdown, and optionally resources and scripts. Name and description are the main signals by which Codex decides to load the rest, so vague or overloaded ones trigger unreliably. The built-in `$skill-creator` asks what the skill does, when it should trigger, and whether it is only instructions or also uses scripts. Only instructions is the recommended default.

The article stores the example at `.codex/skills/setup-demo-app/SKILL.md` for one repository, or under `~/.codex/skills/` for one user. The body has five parts: when to use it, what to build (with a file tree and style rules), numbered steps, and a definition of done that a script can check. In the example that means `npm run dev` starts, and `package.json` and two named component files exist.

### Step 3: run it by hand first
Call the skill explicitly, through the `/skills` command or with `$` and its name, in a real or scratch folder. Look for three kinds of hidden assumption:
- **Triggering:** a request that should start the skill does not, or a general one such as adding Tailwind styling does.
- **Environment:** the skill expects an empty folder, or expects `npm`.
- **Execution:** the agent skips `npm install`, or configures Tailwind (a CSS toolkit) before the project exists.

Then move to `codex exec`, the form of Codex meant for scripts and CI. It writes progress to stderr and only the final result to stdout. Its default sandbox is restricted. `--full-auto` permits file writes, and the advice is to grant the least permission that works. Every correction you make by hand is a candidate for a test.

### Step 4: a small set of prompts
The set is a CSV file, `evals/setup-demo-app.prompts.csv`, with the columns `id`, `should_trigger` and `prompt`. Ten to twenty prompts are enough for one skill. Cover four types:

| Type | What the prompt looks like | What it protects |
|---|---|---|
| Explicit | Names the skill with `$` | Direct use survives edits to the name, description or body |
| Implicit | Describes the situation but not the skill | The description is strong enough by itself |
| Contextual | The same need inside other subject matter | The skill triggers in realistic, noisy requests |
| Negative control | A neighbouring request, such as adding Tailwind to an existing app (`should_trigger` is `false`) | The skill does not start too eagerly |

Add a row for every real miss.

### Step 5: checks in plain code
Run `codex exec --json --sandbox workspace-write "<prompt>"`. With `--json`, stdout is a JSONL stream, meaning one JSON event per line. The runner saves it, for example as `evals/artifacts/test-01.jsonl`, and then checks:
- **A command ran:** some event has type `item.completed`, its item has type `command_execution`, status `completed` and `exit_code` 0, and its `command` contains `npm install`.
- **A file exists:** `demo-app/package.json`.
- **Order:** commands appear in the trace in sequence. No code for checking this is printed.

The runners differ in useful details. The Python one works in a new temporary Git folder with a limit of 300 seconds. The Go and C# ones refuse to start if `demo-app` already exists. The C# one is the strictest: it also rejects `turn.failed` and `error` events, requires exactly one `turn.completed` event with token counts above zero, never overwrites an earlier trace, and fails when a check is false. The others print the check results and do not fail on them.

### Step 6: a rubric for style
A second `codex exec` only inspects the finished project and answers in a fixed format. `--output-schema ./evals/style-rubric.schema.json` enforces the format, and `-o` writes the answer to a file such as `evals/artifacts/test-01.style.json`. The schema has `overall_pass` (true or false), `score` (0 to 100) and `checks`, a list in which each entry has `id`, `pass` and `notes`. All fields are required and extra ones are forbidden. The prompt lists the requirements and fixes the check names: `vite`, `tailwind`, `structure` and `style`. In CI, the Codex GitHub Action accepts the same option through `codex-args`.

### Step 7: add heavier checks only when they pay
- Count `command_execution` events to catch loops.
- Follow `usage.input_tokens` and `usage.output_tokens` from `turn.completed` to catch growth in the prompt.
- Run `npm run build` after the skill.
- Start the app and request a page with `curl`, or use Playwright (browser automation). This is slow, so be selective.
- Require `git status --porcelain` to be empty or to match an allowed list.
- Confirm that the skill still works without wider permissions.

## Results
No measurements reported. The 10 to 20 prompts are a recommendation without a test behind it.

## Limits
The authors say only that plain checks cannot judge style and that runtime checks cost time.

**Our caution:** OpenAI explains its own tool and shows no skill that became better through this method. What the article leaves out matters for anyone who copies it:
- **Triggering is never tested in code.** It is the first question the article asks and has its own CSV column, yet no runner reads the CSV or compares the outcome with `should_trigger`. The text does not say which event shows that a skill was loaded.
- **One run per prompt.** Agents vary between runs, and repeating a prompt is not mentioned.
- **The install check is loose.** The sample skill also runs `npm install tailwindcss @tailwindcss/vite`, which contains the same words, so the check can pass without the plain install.
- **The grader is not calibrated.** Codex grades Codex, and no comparison with a person's judgement is suggested.
- **The sample skill does not follow its own lesson.** Its "when to use" text is in the body, which is read only after the skill is chosen. The description contains no trigger condition.

The page also has small inconsistencies. The Python runner puts the skill in `.agents/skills/`, not `.codex/skills/`, and writes a simpler skill than the one in the text. The TypeScript runner is labelled `.mjs` although it contains type annotations.

## Use it
- **Write the definition of done first**, as files and commands a script can check, whenever you create or rewrite a skill.
- **Keep a prompt file for each skill** with all four types, and include several negative controls when you have many skills with neighbouring subjects. The article asks for at least one.
- **Test triggering against your full set of installed skills**, since other descriptions compete for the same request. This is our addition.
- **Check the trace, not the agent's summary**, and require exit code 0. Match the exact command when a similar one could pass.
- **Run each prompt several times** and compare pass rates before and after an edit. This too is our addition.
- **Add the rubric only after the plain checks pass**, with fixed check names, and read a sample of its verdicts yourself.
- **Turn every manual correction into a new row**, and track tokens and command counts for each version of the skill.

## Quotes
> If these are vague or overloaded, the skill won't trigger reliably.

> Ground evals in behavior.

> Every manual fix is a signal. Turn it into a test so the skill keeps getting it right.

## Related
The article refers to the Codex documentation on skills and to the Codex GitHub Action. The links are not in the text we read. Library notes that agree or disagree:
- [Rethinking skills and prompts for GPT-6 Astra](rethinking-skills-and-prompts-for-gpt-6-astra.md) (September 2026) shows what a good trigger sentence looks like. It pulls against the numbered recipe used here, because it says overly specific steps can now hinder results.
- [When to fold subagents into your main agent loop](building-agents-when-to-fold-subagents-into-your-main-agent-loop.md) agrees that every skill needs its own small evaluation set, and starts from ten examples. It adds that each task has to run more than once, since one fault appeared in only one of two runs.
- [Harness design for long-running apps](harness-design-long-running-apps.md) supports a separate grading step, and warns that its judge first excused the faults it found and had to be tuned from its logs.
- [RSIBench](arxiv-2612.41450.md) shows why part of the prompts should stay out of tuning: 5 of 21 runs with accepted harness edits did not rise on new tasks.
- [How current models misbehave](how-current-models-misbehave.md) supports checking events and files, because final reports were often incomplete or false.
