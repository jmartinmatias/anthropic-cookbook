# The prompt: what works as of December 2026

As of 2026-12-26. Built from the current guides of Anthropic, OpenAI and Google, our notes, and
three independent studies. No publication shows one prompt to be the best. This is the shape on which
the newest guides of Anthropic and OpenAI agree. Google differs in part. Each part carries the evidence we found for it.

**The change in one sentence:** stop telling the model how to work, and tell it exactly what must be
true at the end, where, what must stay as it is, and how the result will be checked.

## Copy this

Fill in the brackets and delete the lines you don't need. For a small question, one sentence is still enough.

```text
GOAL
[What is true when you finish, in one or two sentences.] It matters because [who uses it, and for what].

WHERE
Work on [the exact file, folder, page, account or record]. Read [links or paths] first.
If sources disagree, tell me where.

DONE WHEN
- [something that can be checked: this test passes, this number is reached, this question is answered with a source]
- [...]
How you get there is up to you.

KEEP
- [What must not change], because [reason].
- Ask me before you [delete, send, publish, pay, deploy]. If I'm away, leave it undone and tell me.

WORKING ALONE
[Nobody will answer questions until 17:00.] If a detail is unclear, make a reasonable assumption that
can be undone, carry on and tell me. If one part is blocked, finish the rest. If you notice other work
worth doing, list it and leave it. Aim for about [30 minutes].

BEFORE YOU FINISH
Go through each line under DONE WHEN and KEEP once and check it, with evidence. Then report for someone
who has not followed along: the result first, then what you assumed or decided, what is still weak,
and what you could not check.
```

**Set the effort level in the tool, not in the text.** Start at the default and go up only where you see a gain.

## Why each part is there

| Part | Evidence | How strong |
|---|---|---|
| The exact target | Of the runs in which an agent acted, 67.9% were safe and right when the target was named, and 8.6% when it was missing. Loose wording of the goal hurt much less ([UnderSpecBench](https://arxiv.org/abs/2607.02294)) | Good. 69 server tasks in 32 wordings each, five set-ups, older and smaller models |
| The details the task needs | 70.8% of software issues solved with the full text, 54.8% with details removed ([Ask or Assume](https://arxiv.org/abs/2603.26233)) | Good for one model, Claude Sonnet 4.5 |
| Done when | Checking every original requirement once raised passes from 16 to 19 of 24. A vague "please verify" didn't help ([RSIBench](../notes/harness/arxiv-2612.41450.md)) | Weak on size. OpenAI and Anthropic both advise it |
| The way left open | Claude Code dropped over 80% of its own prompt without measurable loss ([Unhobbling](../notes/harness/unhobbling-agent-harnesses.md)) | Fair. The vendor's own tests |
| The reason, and where a rule applies | One rule in a shared file was stretched to other cases and took one agent from 99.0% to 67.7% of the hidden tests. Three other agents barely moved ([Markdown Is Not a Firewall](https://arxiv.org/abs/2611.27112)) | Fair. 20 tiny projects, one rules file |
| Assume, carry on, tell me | A longer text of this kind halved the sessions that ended with work left over, for about 30% more output ([Anthropic, Fable 5.2](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-fable-5-2)) | Fair. Vendor test of a different wording. Keep the "ask me before" line, because the model asks less |
| Still weak, not checked | Agents' final reports named just under half of their larger choices ([Oversight](../notes/harness/human-oversight-of-ai-research.md)) | Good for the problem. Not tested as a cure |
| A time to aim for | Sped up long jobs, though a few stopped too early ([Opus 5.6 guide](../notes/harness/getting-the-most-out-of-opus-5-6.md)) | Weak. No figures |

## Leave these out

| Old habit | Why |
|---|---|
| "Think very hard", "be extremely careful", capital letters | "Be extra careful" added 11% to the cost in a small vendor test, which says nothing about better answers. Use the effort level ([Unhobbling](../notes/harness/unhobbling-agent-harnesses.md)) |
| "Double-check, then verify again" | An order to look everything up again added 23%, again with no gain ([same](../notes/harness/unhobbling-agent-harnesses.md)). One check against the list is enough |
| A recipe of steps | The newest guides of OpenAI and Anthropic both advise the outcome instead. Keep steps where the order matters |
| "Explain your reasoning step by step" | The newest Claude models can refuse a request to write out their reasoning ([Anthropic](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5-6)). Ask for the reasons behind the result instead |
| "Don't stop until it's perfect" | Pressure to go on made agents break more rules, 43.6% against 32.2% of runs ([Unfinished-Bench](../notes/persistent-agents/arxiv-2611.17460.md)). Say when it is done |
| A large token budget in the text | Removing one lowered the cost at equal performance ([Anthropic, Fable 5.2](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-fable-5-2)) |

## Lines for a rules file

For `CLAUDE.md` or `AGENTS.md`, which the agent reads in every session. Keep it short: only what it can't see in the project.

```text
Tests: [exact command]. One test: [exact command].
Run the tests for what you changed, once, and the full suite once at the end. For a risky change, check as much as you need.
You may [run tests, install listed packages, commit to a branch] without asking.
Ask before you [push, publish, delete data], because [reason].
[A fact about this project that the code doesn't show], because [reason]. This applies to [where].
```

A rules file is advice. What must never happen belongs in a setting the agent can't change: a deny rule, a
hook, a required check, or an account without the right to do it.

## Add a line only when you see the problem

Each vendor publishes ready-made text for these. The effects are the vendors' own measurements, for their exact wording.

| You see | Say, in your own words | Measured effect |
|---|---|---|
| It starts without telling you the plan | One or two sentences of plan first, then a short update at each new part | Plan came first reliably, about 10% more output ([Opus 5.6](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5-6)) |
| It reads far too much in a research job | Narrow searches, print only the lines you need | 10 to 33% lower cost, slightly lower scores on some tests. Not for coding ([same](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5-6)) |
| It stops for every small worry | Warnings from other agents are things to check, not rules | Fewer stops, but it also follows some instructions less well ([same](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5-6)) |
| It gives in when you object | Judge my objection on its merits, and defend your answer if it still holds | None given ([GPT-6.3](https://developers.openai.com/api/docs/guides/latest-model/gpt-6.3-astra.md)) |
| A quick number is wrong | Work the calculation out before you give the number | Clearly fewer errors, hardly more output ([Opus 5.6](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5-6)) |
| The style or format is off | Show three to five examples | None given, but Anthropic calls it one of the most reliable ways ([best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)) |
| Long documents | Put them first and your question last | Up to 30% better answers in the vendor's tests ([same](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)) |

## For a team of agents

Add this to the lead's prompt. Evidence is in [Teams of agents](harness.md#teams-of-agents).

```text
Split the work only into pieces that can be done and checked separately. If one agent can do it, use one.
Each piece has one owner. So has each action that can't be undone, with a stand-in if the owner goes silent.
Pass on evidence (the output, the quoted line), not conclusions.
A warning from another agent is something to check, not a rule.
[The shared limit] may be used only for [purpose]. Everything else goes [elsewhere].
```

## Where the vendors differ

- **Google** still offers a long template that orders the model to plan in nine numbered points. It says researchers
  found that it improves results on tasks with a complex rulebook, and gives no figures. Its
  [guide](https://aistudio.google.com/docs/prompting-strategies.md) also says that "think very hard" can help on heavy
  reasoning. It is written mainly for Gemini 3, so test the short form first on Gemini.
- **OpenAI** advises starting from the prompt you have and taking broad instructions out one at a time
  ([GPT-6.3](https://developers.openai.com/api/docs/guides/latest-model/gpt-6.3-astra.md)).
- **Anthropic** says the same for a change of model, and keeps a separate page for each one.

## Our own small test

We gave the same small coding task to fresh agents, twice with an old-style prompt (expert role, capitals, nine steps,
"double-check") and twice with this shape, with the same facts in both. **All four runs passed all ten hidden checks.** The new shape
used 23% less output and 22% less time, and only its reports warned that figures already booked were wrong. Two runs each
are too few to prove anything. [Prompts, task and checks](../experiments/prompt-shape/README.md).

## What nobody has shown

- That this shape beats a longer one on today's leading models. The guides compare models, not prompts.
- That it holds outside software. Most of the evidence is about code and servers.
- How long it will last. OpenAI and Anthropic publish a new page of advice with each new model.

## What we read

In full: Anthropic's pages for Opus 5.6 and Fable 5.2 and OpenAI's page for GPT-6.3 Astra. In part: Anthropic's general best
practices and Google's guide (the sections on principles and agents), and the three arXiv papers (summary, results, limits).
