---
title: "Time awareness and async input for personal agents"
authors: "Kevin Whinnery"
publisher: OpenAI
date: 2026-11-20
url: https://developers.openai.com/blog/time-awareness-and-async-input-for-personal-agents
kind: article
theme: persistent-agents
source: oa/time-awareness-and-async-input-for-personal-agents
read: full (prose and code in six languages; two interactive illustrations are only partly in the text)
---

# Time awareness and async input for personal agents

**In one line:** Tell the model what time it is before every decision, let it ask questions without stopping work, close those questions before the deadline, and let your own timer deliver the result.

## Abstract
The article shows how to build an assistant that must finish by a fixed time and may need an answer from a user who never replies. The example is a briefing for a meeting in 15 minutes. Two features do the work: time awareness, which reminds the model of the current time, and asynchronous function tools, which let it continue while a question is open. Around them, the application sets two cut-off times and enforces them itself. The author shows it first with the Agents API, where OpenAI runs the loop, and then with a loop you write yourself on the Responses API. The pattern is clear and can be copied, but nothing is measured, and the sample programs keep their timers and open questions only in memory.

## Problem
A model does not notice time passing, so it can start a new line of research two minutes before a deadline. A normal question tool makes it worse: the agent stops until the user answers. The article wants an agent that uses the waiting time, includes a reply if one comes, and still delivers if none does.

## What they did

### The timing rules
Phrases such as "in 15 minutes" are turned into absolute UTC times once, at the start. They go into the user's request, and the application uses the same moments. They never move afterwards.

| Time after start | Example | What happens |
|---|---|---|
| 0 minutes | 4:00 | Work begins |
| 10 minutes | 4:10 | Every open question is closed with "no answer" |
| 12 minutes | 4:12 | The briefing is delivered, finished or not |
| 15 minutes | 4:15 | The meeting starts |

The two minutes between the first and second limit are for writing. The last three belong to the reader. If the briefing is ready early, it is sent at once and open questions are closed.

### Setting up with the Agents API
- `experimental.time_awareness` set to `true`. The service then reminds the model of the time at intervals. How often is not stated.
- `web_search` with `mode: "live"`.
- A function tool named `request_user_input_async` with `async: true`. It takes a `question` and optional `choices`, which are suggested replies.
- Model `gpt-6.3-astra`. The session uses `environment: {"type": "none"}`, so there is no sandbox. Raw requests carry the header `OpenAI-Beta: agents=v1`.
- Instructions that ask for clarification only when it would clearly improve the result, for progress while a reply is pending, and for uncertainties to be stated.

### Handling a question
1. Listen to the event stream for `agent.session.turn.item.done` carrying a call to the question tool. Do not wait for it in the session's `required_actions` list, which covers blocking actions and can miss this one.
2. Save the session ID, `turn_id` and `call_id`. Show each question once, and keep reading the stream while the user thinks.
3. Send back exactly one `agent.session.input.tool_result` per question. Its content is `{"status":"answered","answer":...}` or, at the cut-off, `{"status":"no_answer"}`. Both are sent with `success: true`, so silence counts as a normal result and not as a tool error.
4. If the turn ends while a reply is on its way, the service can reject the reply. The Python and Ruby programs ignore that conflict error on purpose.

### Delivering
On `agent.session.turn.completed`, fetch the saved items of that turn and take the completed message whose `phase` is `final_answer`. If the stream breaks, the text says to list the session's turns and check their saved status.

At minute 12 the application prints the last completed answer it has seen, or says that no verified findings are ready. It then sends `agent.session.input.cancel` and deletes the session, with a few retries because cancelling takes a moment.

### The same with your own loop on the Responses API
- **Clock:** directly before every request, add a `developer` message with the current UTC time, after the user input or tool results. One helper function makes all requests, so it cannot be forgotten.
- **State:** `store: true`, and `previous_response_id` set to the latest completed response, even when an answer belongs to an older question. Instructions and tools are sent again each time. Requests run one after another, never in parallel.
- **After each response:** if replies are ready, send them and continue. If not and the briefing is complete, deliver it. Otherwise ask the model to continue without waiting.
- **Timer:** one application timer covers the whole loop, including a request in progress. Most versions use a monotonic clock, which is unaffected by changes to the system time.
- **Clean-up:** delete the stored responses after delivery.

Only the TypeScript version adds one useful instruction: replies arrive in a later response, so the model should end its current response once independent work is done.

## Results
No measurements reported. There is no comparison with and without time awareness, and no figure for missed deadlines, questions asked or cost.

## Limits
The author states no limits. The setting is named `experimental`, and the author calls time awareness a recent addition to the Agents API.

Our caution: this is a vendor's tutorial for its own API, for one task of 12 minutes.
- **It does not survive a crash.** Deadlines, open questions and typed replies live in the process. The five complete programs also treat a broken stream as an error, then cancel and delete the session, although the text recommends recovering it.
- **Open questions are hard to find again.** OpenAI's [Agents API guide](https://developers.openai.com/api/docs/guides/agents-api/sessions/events.md#how-to-recover-a-disconnected-stream) says to restore pending input forms from `required_actions` after a disconnect, and that past items do not show which requests are still open. This article says asynchronous questions can be missing from that list. Your own record is therefore the safe source.
- **Unfinished research is lost at the deadline.** Only a completed answer is delivered. An agent stopped in the middle of its first attempt returns nothing useful.
- **In your own loop the clock is only as fresh as the last request.** By our reading, a long response with many searches sees no new time until it ends.
- The loop has no limit on requests or spending other than the deadline.

## Use it
- Add the current time to every model request and state deadlines as absolute times, for any agent that works to a schedule.
- Set three separate moments when a person must read the result: last reply, delivery, and use.
- Use an asynchronous question for information that would help, and a stop that saves state for permission the agent must have.
- Store question, session ID, `turn_id`, `call_id` and deadline in a database, and let a scheduler that outlives the process close them.
- Ask for a short complete draft early, so that the timer always has something to deliver.
- Treat "no answer" as a normal result, and have the agent say what it assumed.

## Quotes
> The session’s required_actions list describes blocking actions, so waiting for an entry there can miss an asynchronous question.

> If the user never answers, the agent still needs time to finish writing

> Use one request helper for both the initial request and every continuation, so the clock update happens in one place.

## Related
- [Building always-on agents](building-always-on-agents.md) ends the run when it needs an answer and resumes from a saved session. That suits approvals and long waits. This article keeps the run going, which suits optional facts and short deadlines.
- [The Agent Board](arxiv-2611.04100.md) advises ending the turn while waiting, so that nothing runs and nothing is paid for. It has no deadlines on waits, which is exactly what this article adds.
- [From tasks to goals](from-tasks-to-goals.md) suggests a dated list of open questions, so that a later wake-up does not ask again.
- [O-Machine](arxiv-2612.34304.md) handles the opposite direction: messages the user sends unasked while the agent is working.
- [Managed Agents](managed-agents.md) keeps the event log outside the process, the part these samples leave to you.
- [Agents API documentation](docs-agents-api.md) is our note on the service used here.
