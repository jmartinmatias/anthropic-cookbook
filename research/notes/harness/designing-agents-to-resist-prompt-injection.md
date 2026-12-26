---
title: "Designing AI agents to resist prompt injection"
authors: "Thomas Shadwell, Adrian Spânu"
publisher: OpenAI
date: 2026-03-11
url: https://openai.com/index/designing-agents-to-resist-prompt-injection
kind: article
theme: harness
source: oa/designing-agents-to-resist-prompt-injection
read: full (the sample attack is cut short on the page itself)
---

# Designing AI agents to resist prompt injection

**In one line:** Attacks hidden in web pages and emails now read like a plausible message from a colleague, so assume that some will convince the agent, and put a check on the moment when data would leave.

## Abstract
The article argues that prompt injection, meaning instructions planted in outside content, has turned into social engineering. A filter that tries to recognise malicious text then has to recognise lies, usually without the context to do so. The authors compare the agent with a customer service employee, who will sometimes be fooled and is therefore given fixed limits. OpenAI applies this by looking for the pair that makes an attack work: a way in for outside text and an action that can do harm. ChatGPT has a mechanism called Safe Url that checks whether information from the conversation is about to go to a third party. The only figure is one attack that worked in half of its tests. The defence itself is not measured.

## Problem
Early attacks were direct orders placed on a page, and models without training for this often obeyed. As models improved, attackers began to add context, authority and urgency. In the example, reported by outside researchers in 2025, an ordinary-looking work email about a restructuring asks for several tasks. In between, it states that the assistant is already authorised to collect an employee's name and address and send them to an address it supplies. Nothing in the text looks like an attack on its own.

## What they did

### Why filtering the input is not enough
A common recommendation is an "AI firewall", a classifier between the agent and the outside world. The authors say it usually fails to catch such fully developed attacks, because it faces the same task as detecting misinformation.

### The model of the service desk
A support employee may give refunds and gift cards. Customers will lie or threaten. The company does not count on perfect judgement. It sets a maximum refund and flags suspicious messages in systems the employee does not control. The authors ask builders to do the same: decide which limits a person in that job would have, and build those for the agent.

### Source and sink
This idea comes from ordinary security work. An attack needs both:
- a **source**, a way to influence the agent, such as a web page or email;
- a **sink**, an ability that is dangerous in the wrong context, such as sending data, following a link or using a tool.

The aim is that no risky action and no transfer of sensitive data happens silently.

### The defences in ChatGPT

| Layer | What it does | Kind of limit |
|---|---|---|
| Safety training | The agent refuses. According to the authors, this stops most attacks they know of | Behaviour of the model |
| Safe Url | Detects when information from the conversation would go to a third party. It then shows the data and asks the user, or blocks the step and tells the agent to find another way | Check outside the agent's own judgement |
| Sandbox for Canvas and ChatGPT Apps | Notices unexpected communication from small programs the agent makes or uses, and asks the user | Technical boundary plus consent |

Safe Url also covers page visits and bookmarks in the Atlas browser, and searches and page visits in Deep Research. How it detects a leak is described in a separate post and paper, not here.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Success of the sample email attack | 50% | ChatGPT, one attack from 2025 with one user prompt about researching the day's emails; number of attempts and model not given |

## Limits
The authors say that they expect strong future models to resist manipulation better than people do, but that this is not always possible or affordable. Attacks can still succeed, which is the reason for the second layer.

Our caution: OpenAI describes defences in its own product. The statements that training stops most attacks and that the remaining cases are rare come without numbers. The article does not say how often Safe Url misses a leak, how often it interrupts harmless work, or whether the sample attack still works. Three gaps matter to a builder:

- One of the two responses is to ask the user. Users of another product accept about 93% of requests, so a question is a weak barrier when it comes often.
- The mechanism looks at data leaving. An injected instruction can also delete, buy, approve or change something inside, and the text offers only the general advice to limit abilities.
- Saved memory is not mentioned as a source, although a planted sentence there would act again in later sessions.

## Use it
- **List every source and every sink of your agent**, and treat each pair as a possible attack. Remove one side where the task allows it.
- **Set hard maximums in the tool, not in the prompt**, for anything a person in the same job would need permission for: amounts, recipients, number of records.
- **Check outgoing requests for data from the conversation**, in code that runs whatever the agent believes. Cover links, image addresses and search queries as well as uploads. The list of channels is ours.
- **Show the exact data when you ask for consent**, not a general question, and ask rarely.
- **Give the agent a way to continue after a block**, so that a stopped step does not end the task.
- **Do not count an input classifier as your boundary.** Use it as an extra layer.

## Quotes
> the impact of manipulation is constrained, even if some attacks succeed

> detecting a malicious input becomes the same very difficult problem as detecting a lie or misinformation, and often without necessary context

> we recommend asking what controls a human agent should have in a similar situation and implementing those

## Related
- [How we contain Claude across products](https://www.anthropic.com/research/how-we-contain-claude) (note: how-we-contain-claude) reaches the same conclusion and is stricter about order: environment first, model second. It reports injection success of about 0.1% on one attempt and 5–6% after 100 adaptive attempts for one Claude model, and it treats poisoned memory as an open threat.
- [Claude Code auto mode](https://www.anthropic.com/research/claude-code-auto-mode) (note: claude-code-auto-mode) does use a probe that reads tool output for attacks, followed by a judge of actions that never saw the attack. That is a partial disagreement on input checks. It is also the source of the 93%.
- [How we monitor internal coding agents for misalignment](https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment) (note: how-we-monitor-internal-coding-agents-misalignment) found injected instructions only a handful of times inside OpenAI, mostly from another AI's conversation and not from an attacker.
- [How to build a company coding agent](https://www.langchain.com/blog/how-to-build-a-company-coding-agent) (note: how-to-build-a-company-coding-agent) shows caps per tool in code, such as a limit of 5 on the tool that pushes files.
- [Johann Rehberger's early account of the threat](https://embracethered.com/blog/posts/2023/ai-injections-threats-context-matters), cited in the article.
- "Keeping your data safe when an AI agent clicks a link", the OpenAI post on Safe Url. The link is not in our copy.
