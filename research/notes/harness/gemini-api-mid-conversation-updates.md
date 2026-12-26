---
title: "Introducing mid-conversation instructions in the Gemini API"
authors: "Trey Nguyen, Daniel Kyme"
publisher: Google
date: 2026-12-03
url: https://blog.google/innovation-and-ai/technology/developers-tools/gemini-api-mid-conversation-updates/
kind: article
theme: harness
source: gg/gemini-api-mid-conversation-updates
read: full, with both Python samples
---

# Introducing mid-conversation instructions in the Gemini API

**In one line:** A new kind of step lets your program add a rule or swap a tool in the middle of a long session without paying to process the whole history again, but it steers the model and does not enforce anything.

## Abstract
Agents that run for many turns meet new rules, permissions and tools on the way. Until now, changing the system instruction or the tool list meant that the saved prompt start (the cache) was lost and the full history was billed again. Google adds a `system_input` step that is appended to the conversation instead, carries the rank of a system instruction, and can add or remove functions. It is a public preview for Gemini 4 models. The post reports no measurements and leaves out limits that the manual page states, above all that the step cannot be sent during a tool loop.

## Problem
Developers had two poor workarounds:
- **Put the new rule in a user message.** The cache survives, but the rule has less weight than a system instruction, and a user can imitate it.
- **Rewrite the system instruction or tool list.** Both sit near the start of the prompt, so the model reprocesses everything after them, which adds cost and delay.

## What they did

### The new step
- Call the Interactions API with the earlier turn's ID in `previous_interaction_id`.
- In `input`, place one `system_input` step directly before the `user_input` step.
- Keep the top-level `system_instruction` identical on every turn, so the start of the prompt still matches.
- The step may hold text, tool changes, or both. One is allowed per turn.

The step stays in the history and applies for the rest of the session. If two rules conflict, the model favours the newer one. The step is also said to outrank user messages.

### Changing tools
The top-level `tools` list stays the same on every turn. Two fields on the step change what the model may call:
- **`added_tools`** takes complete function definitions.
- **`removed_tools`** takes the type and name of each function to drop.

If both are present, removal happens first, so a function can be replaced under the same name. A change lasts until a later step reverses it. Only functions are supported, not MCP servers (outside tool servers). The authors advise adding a short sentence that says why a tool went away, so the model can explain it to the user.

In their example, an account comes under billing review. The program removes `issue_refund`, adds `create_escalation_ticket` and tells the model that refunds are paused.

### Reading it back
`client.interactions.get` returns each `system_input` in order beside the other steps, which shows afterwards which rule applied at which moment.

### Who enforces
The post is clear that these fields influence the model and organise the work. Your backend must still authorise every function call before running it. Text from users or outside sources must stay out of `system_input`, so build it only from your own templates.

### Uses they name
- limits found out midway, such as a spending cap, and key rules repeated deep into a long session;
- write tools switched on after login or plan approval, and off again for read-only review;
- a tool disabled while a service it depends on is down;
- a small first set of tools that grows when needed.

### Price and availability
There is no separate fee. The step is billed as normal input, and earlier turns can still get the cached price. It works on all Gemini 4 models through the `v1beta` endpoint.

## Results
No measurements reported. Savings, obedience to late rules and attempts to use a removed tool are all left without a figure.

## Limits
The authors name the preview status, the restriction to functions and the need for your own authorisation.

Our caution:
- **"At any turn" is narrower than it sounds.** The [manual pages](docs-gemini-long-runs.md) reject a `system_input` beside a tool result and tell you to finish the loop first. An agent that works for an hour in one tool loop cannot receive a new rule this way until it stops. Hosted agents are excluded too.
- **The post omits two traps from the manual.** Dropping a removed tool from the top-level list returns an error on later turns, and so does listing an added tool there. `tool_choice`, the setting that restricts calls, does not cover added tools.
- **A step can never be taken back.** An expired rule needs another that contradicts it, and both stay in the context.
- The claim that the step outranks user messages comes without a test.

## Use it
- **Append rules instead of editing the system instruction** whenever a session has a long history and the change arrives between two user turns.
- **Tie write tools to an approval.** Start without them, add them with `added_tools` once a person has agreed to the plan, and remove them afterwards.
- **Check permissions in the function itself,** since a removed tool is a hint to the model and not a lock.
- **Store the original tool list with the session.** After a restart you need exactly that list, not the current one.
- **Put urgent news into a tool result** if the agent is in the middle of a loop. It has less authority, but it arrives (our suggestion).

## Quotes
> Your application should still authorize every function call on the backend before executing it

> When a newer system_input conflicts with an earlier instruction, the model favors the most recent instruction.

## Related
- [Gemini API for long runs](docs-gemini-long-runs.md) covers the manual page, with error cases and cache rules.
- [Tool Retrieval in the Gemini API](gemini-api-tool-retrieval.md) is the other way to bring in tools late. Its client mode returns new tools as a function result, so it should also work inside a tool loop (our reading).
- [Responses API for long runs](docs-responses-long-runs.md) describes OpenAI's equivalents: appended tools, a `configuration_update` item, and steering of a response that is already running.
- [MiniMax Code](arxiv-2612.13801.md) measured the idea behind this: with a frozen prompt start, tool changes midway cut uncached input by 95.9% over 54 session pairs.
