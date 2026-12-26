---
title: "Agent Factory recap: Agent harnesses, shifting left, and autonomous coding"
authors: "Mollie Pettit, Smitha Kolan"
publisher: Google
date: 2026-09-25
url: https://cloud.google.com/blog/topics/developers-practitioners/agent-factory-recap-agent-harnesses-shifting-left-and-autonomous-coding
kind: article
theme: harness
source: gg/agent-factory-recap-agent-harnesses-shifting-left-and-autonomous-coding
read: full (a written summary of a video; the video and its code are not in our copy)
---

# Agent Factory recap: Agent harnesses, shifting left, and autonomous coding

**In one line:** When an agent makes a mistake, don't just reword the prompt; move the lesson to the earliest place that catches it by itself: the repository's documents, a linter, a test, or an evaluation.

## Abstract
This is a summary of an episode of Google Cloud's video series The Agent Factory. Its main guest is Ryan Lopopolo, a Google Cloud engineer who wrote an essay on harness engineering in February 2026. He argues that a model succeeds when its surroundings are prepared, and that effort should go into tools and context, not into a harness of your own. The second half shows three small custom harnesses and a set of Google products. The advice is clear and practical, but it is opinion from experience: the article reports no measurement, no failure and no cost.

## Problem
Many developers answer a bad result by changing the prompt or trying again. That helps one person once and never reaches the rest of the team. The guest's term for working without a prepared environment is "prompt and pray".

## What they did

### The definition
An agent is a language model plus a harness, and the harness is everything around the model. In the article's example Gemini 3.8 Flash is the model and Google Antigravity is the harness. The model can explain why the sky is blue. To say whether you need a raincoat, it needs a harness that fetches the weather.

### Shifting left
The phrase means catching a mistake earlier, where it is cheaper and automatic. The steps go from the prompt to documents in the repository, linters, tests, and finally evaluations. An `AGENTS.md` file, a lint rule and a test keep the lesson for every later run and enforce it.

### Lopopolo's way of working
- He says he has not opened a code editor since May 2025. He writes specifications and judges finished work, such as pull requests.
- He keeps prompts short, because documents, interfaces and tools can be found in the repository.
- He prefers ordinary command-line tools, which models know from training and which give predictable results.
- In Markdown files he puts links under the paragraph they belong to and not inside it, to keep the text clean for the model.
- For long work he asks for small pull requests that can be reviewed, stacks them, and lets the agent do larger pieces as trust grows.
- Specialists add their knowledge to the shared environment, so every run can use it.

### Build your own harness, or not?
The guest advises against building one from scratch. Existing harnesses already read files, search and run commands, and a rigid structure of your own becomes a burden when better models arrive. Tools and context keep their value.

Billy Jacobson, also from the show, then builds three, mainly so that developers understand what breaks:
1. **A straight line.** One pass without a loop, for inspections or file conversions that must run the same way each time.
2. **A closed loop.** The agent edits code, the harness runs the tests, and failures go back to the agent. It ends when all tests pass, or after five rounds.
3. **A guarded loop** with Google's Agent Development Kit (ADK). It summarises old turns and checks shell commands before they run. It stops recursive deletion, dropping a database, and pushing to a remote without permission.

He names three decisions for any harness: when the loop ends, which tools exist and when they are called, and what is remembered or shortened.

### The products
Smitha Kolan recommends one product for each layer: Gemini 3.8 Flash as the model, Antigravity as the harness, and the Google Skills repository as the knowledge. The `/boost` command in Antigravity starts an orchestrator with parallel subagents and a separate check before files are changed.

## Results
No measurements reported. The article states that fast agent loops take between 20 and 60 steps for a task, and that the skills repository has more than 100 packages and 19,000 stars on GitHub. Stars measure attention, not quality.

## Limits
The article admits none.

**Our caution:** this is a vendor's summary of its own show, and the last part is promotion.
- That a coding agent "doesn't need a smarter model" is asserted without a comparison. The text gives cost and delay as the reasons for a small model, not equal quality.
- The article says Lopopolo coined the term "agent harness". Our library holds an [Anthropic article](effective-harnesses.md) with the word "harnesses" in its title from November 2025, before the essay.
- Judging only the finished work is risky. Google's own [Harbor article](evaluating-sandbox-agents-with-harbor-on-gemini-platform.md) says the result and the record of the run must both be checked.
- "Until all tests pass" is only as good as the tests, and an agent that may edit them can pass without solving anything. The article does not mention this.
- The advice not to build a harness and the demonstration of three harnesses stand side by side without being reconciled.

## Use it
- **Ask after every failure which layer should have caught it**, and put the correction there. Use a linter or a test when the rule can be checked by code, and a document when it cannot.
- **Start with an existing harness** and spend your time on tools, documents and checks.
- **Give every loop two ends**: a check that proves success and a maximum number of rounds.
- **Block destructive commands in a hook before they run**, not in the prompt.
- **Let the size of the task grow with proven results**, starting with changes small enough to read.
- **Use one straight pass without a loop** when the steps are known in advance.

## Quotes
> If you don't do that work, you end up doing what I call 'prompt and pray'.

> I aspire to be an incredibly lazy prompter.

> Your coding agent doesn't need a smarter model. It needs a better stack: model, harness, and knowledge.

## Related
- [Harness engineering](harness-engineering.md) is Lopopolo's essay of February 2026, published by OpenAI. It has the details and figures missing here.
- [The anatomy of an agent harness](the-anatomy-of-an-agent-harness.md) uses the same definition and works out each part.
- [How much of a harness does a strong agent need](arxiv-2609.40303.md) supports the advice against extra structure with an experiment.
- [An empirical study of harness design](arxiv-2609.20804.md) qualifies it: added plans and file tools helped weaker models.
- [Which ADK runtime control to choose](which-adk-runtime-control-to-choose-and-when.md) covers the guards used in the third demonstration.
