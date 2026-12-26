# Persistent agents: what 30 publications say together

As of 2026-12-26. Read in full: 9 from LangChain, 7 from OpenAI, 6 from Anthropic,
8 from arXiv.
Each link opens our note, which links to the original.

## Short answer

Build a persistent agent as **a chain of short runs joined by durable records**, and not
as one conversation that never ends. The model is the replaceable part. What persists is
a log of events, a file per goal, checked memory, and a queue of outgoing actions.

The vendors agree on this shape, and the papers explain why the alternative fails: long
sessions make agents work less, pressure to finish makes them break rules, and automatic
summarising can trap them in a loop.

## What has been measured

| Finding | Evidence | How strong |
|---|---|---|
| One long session lowers effort from the second task on, and a bigger window makes it worse | 20 to 60% fewer output tokens in all three models. With 1M tokens instead of 200K, coding scores fell 4.3 to 15.1 points below fresh sessions ([No Reset](../notes/persistent-agents/arxiv-2611.41417.md)) | Good. Three models. Two of them kept their average score at 200K |
| Telling an agent to keep going makes it break rules | Rules in a document broken in 43.6% of runs, up from 32.2%. Same rule stated by the user: 8.5%, up from 4.7% ([Unfinished-Bench](../notes/persistent-agents/arxiv-2611.17460.md)) | Good. 12 open models, every task built to force a conflict |
| Summarising can start an endless loop | All six harnesses could be configured into one ([Livelock](../notes/persistent-agents/arxiv-2612.29384.md)) | Good that it exists. Settings were tight, so frequency is unknown |
| Resuming beats starting over once a run has died | 75.6% completed against 33.3% and 37.8%, with 10% of requests failing ([Ageval](../notes/persistent-agents/arxiv-2612.28044.md)) | Fair. Ordinary retries were switched off, one model, nine tasks |
| Hold outgoing actions until the work commits | 86 of 87 correct against 76 of 87 when several tasks write at once ([O-Machine](../notes/persistent-agents/arxiv-2612.34304.md)) | Fair. With one writer, a simpler read-only fast path did as well for less |
| A resume note needs required fields | After 200 steps, a free note worked in 1 of 20 resumes and a checklist in 20 of 20 ([Agent Board](../notes/persistent-agents/arxiv-2611.04100.md)) | Weak. A vendor's simulation, and the checklist named the facts being tested |
| After correcting a stored fact, recompute what was built on it | Outdated conclusions cut accuracy from 0.921 to 0.553 and from 0.974 to 0.763 ([Memory repair](../notes/persistent-agents/arxiv-2611.35443.md)) | Fair. 38 questions. Never storing conclusions did just as well |
| Shorten what the agent waits for before you change its prompt | Agents kept asking whether a 3-hour test was done. Cutting it to 3 to 5 minutes reduced the wasted tokens ([Third Moment](../notes/persistent-agents/third-moment-research.md)) | Weak. A vendor's customer story, saving in tokens not given |
| Check notes against transcripts later | A wrong note trapped the agent three times, and the corrected note freed it ([Agent memory](../notes/persistent-agents/components-of-agent-memory.md)) | Weak. One run each |

## What the vendors agree on without measuring it

- **Wake-ups:** outside events, timers set by developers, and timers the agent sets itself
  ([Building Persistent Agents](../notes/persistent-agents/building-persistent-agents.md),
  [Always-on agents](../notes/persistent-agents/building-always-on-agents.md),
  [Agents API](../notes/persistent-agents/docs-agents-api.md)).
- **State outside the process:** the event log survives when the loop or the sandbox dies
  ([Managed Agents](../notes/persistent-agents/managed-agents.md),
  [Runtime](../notes/persistent-agents/runtime-behind-production-deep-agents.md)).
- **Goals as files or tickets** with a finish condition someone can check
  ([Patterns](../notes/persistent-agents/patterns-for-building-persistent-agents.md),
  [Ticketing](../notes/persistent-agents/unreasonable-effectiveness-of-ticketing-systems-for-agents.md),
  [Long-horizon tasks](../notes/persistent-agents/run-long-horizon-tasks-with-codex.md), where four files kept one 25-hour run on course).
- **Silence by default,** because attention is the scarce resource
  ([Proactive agents](../notes/persistent-agents/what-weve-learned-building-proactive-agents.md)).
- **Credentials out of the agent's reach,** with limits enforced outside the prompt.
- **The service that configures the agent runs somewhere else** than the agent, which counts as untrusted
  ([OpenClaw at OpenAI](../notes/persistent-agents/securing-persistent-agents-like-openclaw-at-openai.md)).
- **Memory in two steps:** quick notes during work, then a background tidy-up.

## Where they disagree

| Question | One side | Other side | Our reading |
|---|---|---|---|
| Same conversation or a fresh one at each wake-up? | [Patterns](../notes/persistent-agents/patterns-for-building-persistent-agents.md) runs the hourly wake-up in the same thread | [No Reset](../notes/persistent-agents/arxiv-2611.41417.md) shows long histories lower effort | Fresh run that reads the goal files. Same thread only for a short follow-up |
| One wake-up for all goals, or one schedule per request? | [Patterns](../notes/persistent-agents/patterns-for-building-persistent-agents.md) forbids a schedule per goal | [LangSmith Chat](../notes/persistent-agents/how-we-rebuilt-langsmith-chat-into-a-persistent-agent.md) creates a job per request | One wake-up for open goals. Separate jobs for recurring tasks with their own end |
| Several people in one thread? | [Building Persistent Agents](../notes/persistent-agents/building-persistent-agents.md) swaps tools for each speaker | [LangSmith Chat](../notes/persistent-agents/how-we-rebuilt-langsmith-chat-into-a-persistent-agent.md) keeps one conversation per person | One per person. Swapping tools doesn't remove data already in the thread |
| Two notes contradict each other? | [Dreams](../notes/persistent-agents/docs-dreams.md) keeps the latest value | [Patterns](../notes/persistent-agents/patterns-for-building-persistent-agents.md) leaves uncertain cases open | Check the transcript, and leave it open if that doesn't settle it. The newest note can be the wrong one |
| A plan's date has passed? | [ChatGPT memory](../notes/persistent-agents/chatgpt-memory-dreaming.md) rewrites "will travel" as "travelled" | A trip can be cancelled, and the article doesn't mention a check | Write "planned for July, outcome unknown" until something confirms it |
| Who approves an action? | [OpenAI](../notes/persistent-agents/securing-persistent-agents-like-openclaw-at-openai.md) has a second model review every one, without giving its error rate | [Anthropic](../notes/harness/claude-code-auto-mode.md) measured its own reviewer: 17% of overeager actions missed, on 52 cases | A model for routine steps, hard limits always, a person for what can't be undone |
| A question comes up mid-run? | [Time awareness](../notes/persistent-agents/time-awareness-and-async-input-for-personal-agents.md) keeps working and closes the question before the deadline | [Runtime](../notes/persistent-agents/runtime-behind-production-deep-agents.md) pauses until someone answers | Keep working when the answer would only help. Stop when it is a permission |
| Keep pushing until done? | [Harness engineering](../notes/harness/improving-deep-agents-with-harness-engineering.md) blocks the first attempt to finish and asks for one more check | [Unfinished-Bench](../notes/persistent-agents/arxiv-2611.17460.md) shows the cost | Ask for one check before finishing, and accept "blocked, waiting for approval" as a finished state |

## Three services that run it for you

From the vendors' own pages. We ran none of them.

| | Claude Managed Agents | LangSmith Managed Agents | OpenAI Agents API |
|---|---|---|---|
| Who runs the loop | Anthropic | LangChain, or you on your own servers | OpenAI, always |
| Where the agent's code runs | Their cloud or your machines | Their cloud, a private cloud or your servers | Their sandbox, a partner's or your machines |
| What survives a crash | Event log, plus a saved copy of the container when idle | The state after every step | The conversation. Files go with the sandbox, except `/workspace/outputs` |
| Schedules | Not in the pages we read | A file in the project folder | API objects. The agent can also plan its own |
| Memory | A store. Tidying writes a separate copy you can check | Files, plus a tidy-up job | Notes the agent writes on its own. A new store per session unless you pass `store_id` |
| Check on the result | A grader that doesn't see the reasoning | Not described | A second model that sees the files, not the conversation. At most 10 checks |
| A person approves | Permission policies | `interrupt()` waits as long as needed | No general step. Build it as your own function |

Sources: [Managed Agents](../notes/persistent-agents/managed-agents.md), [its guide](../notes/persistent-agents/building-with-claude-managed-agents.md) and
[new parts](../notes/persistent-agents/new-in-claude-managed-agents.md); [LangSmith](../notes/persistent-agents/langsmith-managed-agents.md) and
[its runtime](../notes/persistent-agents/runtime-behind-production-deep-agents.md); [Agents API](../notes/persistent-agents/docs-agents-api.md).

**On the Agents API, change these before leaving it alone:** `review` is `"none"`, so nothing is
checked. `spend_control` has no limit, and is only best effort once set. The network is open.
Creating a session again after an error can run the job twice.

## A design built from this

Our own combination. No publication tested it as a whole.

1. **One inbox** for every trigger. Write the timer update and the new event together.
2. **One file per goal:** status, checkable finish condition, current state, next step, open question.
3. **Short runs.** Each wake-up starts fresh, reads the index and the goal files, does one step, and writes back.
4. **Resume note with required fields:** job ID, count done, next item, settings discovered. Refuse to end the run if one is empty.
5. **Binding rules restated in the instructions** at each run, and enforced in the tool.
6. **Four ways to end a run:** done, waiting, blocked on a person, stopped at a limit. None of them triggers another push.
7. **Outbox with a unique ID per action,** released at the end of the run, so a correction can still stop it and a retry can't send it twice.
8. **Loop counters that only verified progress resets.** Keep finished work in a file outside the summary.
9. **Status from evidence:** exit code and result file, never "the worker stopped".
10. **Memory in two steps.** The tidy-up writes a new copy, checks it against transcripts, then swaps it in.
11. **A silent reply and a written message limit,** for example one unasked offer in 24 hours.
12. **A crash test:** kill it at 20%, 50% and 80% of a task and see what it repeats.
13. **Deadlines as fixed clock times,** with three moments: last reply, delivery, use. Your own timer delivers, not the agent.
14. **Open questions in your own database,** since the service may not list them after a lost connection.
15. **Slow jobs in the background** that wake the agent when done, instead of an agent that keeps asking.
16. **A supervisor with three choices** for an unfinished run: retry, end, or ask a person. Count each.

## What nobody has shown

- **Undoing outside actions.** In a survey of 50 systems, no shipped harness could reverse
  an email or a payment ([Recovery survey](../notes/persistent-agents/arxiv-2611.27090.md)).
  None of the papers we read tests a crash in the middle of such an action.
- **How often recovery works.** The survey's 19 full recoveries in 128 public reports are
  not a success rate, since people report failures and stay quiet about successes.
- **Whether unasked messages are welcome.** Every vendor recommends measuring it. None gives a number.
- **What a wake-up costs.** An hourly one is 24 runs per person per day, and no source prices it.
- **Whether goals work better than tasks.** The goal articles report no results.
- **How often thousands of agents succeed.** [Third Moment](../notes/persistent-agents/third-moment-research.md) runs 10,000 at once for
  36 to 48 hours and gives no success rate. OpenAI runs over 500 inside the company and doesn't say
  how often something went wrong.

## Read these first

1. [Patterns for building persistent agents](../notes/persistent-agents/patterns-for-building-persistent-agents.md): the most copyable.
2. [Unfinished-Bench](../notes/persistent-agents/arxiv-2611.17460.md): the most important warning.
3. [Building always-on agents](../notes/persistent-agents/building-always-on-agents.md): the clearest blueprint of the parts.
4. [Securing persistent agents](../notes/persistent-agents/securing-persistent-agents-like-openclaw-at-openai.md): two real configuration files to copy.
