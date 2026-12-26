# Persistent agents: what 46 publications say together

As of 2026-12-26. Read in full: 9 from LangChain, 9 from xAI, 7 from OpenAI, 7 from Google,
6 from Anthropic and 8 from arXiv.
Each link opens our note, which links to the original.

## Short answer

Build a persistent agent as **a chain of short runs joined by durable records**, and not
as one conversation that never ends. The model is the replaceable part. What persists is
a log of events, a file per goal, checked memory, and a queue of outgoing actions.

The vendors agree on this shape, and the papers explain why the alternative fails: long
sessions make agents work less, pressure to finish makes them break rules, and automatic
summarising can trap them in a loop.

If you rent one instead of building it, expect the open version: of the six services below, four
start with the network open, and most let actions through without a person.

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
| A person can approve many actions at once if the list is frozen | 204 support tickets closed in about 10 minutes after one approval. The agent couldn't add to the list and had to stop at a failure ([Incident sweep](../notes/persistent-agents/incident-sweep.md)) | Weak. One incident, no count of wrong messages |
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
- **Memory in two steps:** quick notes during work, then a background tidy-up. Grok Build does the same
  ([Memory](../notes/persistent-agents/grok-build-memory.md)), and never saves secrets, guesses or unfinished work.
- **A resumed run can repeat its last action.** Google says so plainly: tools run at least once, not
  exactly once ([ADK](../notes/persistent-agents/docs-adk-persistence.md)), and its AX runtime starts the whole command again
  ([AX](../notes/persistent-agents/run-ai-agents-on-kubernetes-with-ax.md)). So every payment or message needs its own unique ID.
- **What one person teaches a shared agent waits for its owner** before it applies to everyone
  ([Grok Bot](../notes/persistent-agents/docs-grok-bot.md)).

## Where they disagree

| Question | One side | Other side | Our reading |
|---|---|---|---|
| Same conversation or a fresh one at each wake-up? | [Patterns](../notes/persistent-agents/patterns-for-building-persistent-agents.md) runs the hourly wake-up in the same thread | [No Reset](../notes/persistent-agents/arxiv-2611.41417.md) shows long histories lower effort | Fresh run that reads the goal files. Same thread only for a short follow-up |
| One wake-up for all goals, or one schedule per request? | [Patterns](../notes/persistent-agents/patterns-for-building-persistent-agents.md) forbids a schedule per goal | [LangSmith Chat](../notes/persistent-agents/how-we-rebuilt-langsmith-chat-into-a-persistent-agent.md) creates a job per request | One wake-up for open goals. Separate jobs for recurring tasks with their own end |
| Several people in one thread? | [Building Persistent Agents](../notes/persistent-agents/building-persistent-agents.md) swaps tools for each speaker | [LangSmith Chat](../notes/persistent-agents/how-we-rebuilt-langsmith-chat-into-a-persistent-agent.md) keeps one conversation per person | One per person. Swapping tools doesn't remove data already in the thread |
| Two notes contradict each other? | [Dreams](../notes/persistent-agents/docs-dreams.md) keeps the latest value | [Patterns](../notes/persistent-agents/patterns-for-building-persistent-agents.md) leaves uncertain cases open | Check the transcript, and leave it open if that doesn't settle it. The newest note can be the wrong one |
| A plan's date has passed? | [ChatGPT memory](../notes/persistent-agents/chatgpt-memory-dreaming.md) rewrites "will travel" as "travelled" | A trip can be cancelled, and the article doesn't mention a check | Write "planned for July, outcome unknown" until something confirms it |
| Who approves an action? | [OpenAI](../notes/persistent-agents/securing-persistent-agents-like-openclaw-at-openai.md) has a second model review every one, without giving its error rate | [Anthropic](../notes/harness/claude-code-auto-mode.md) measured its own reviewer: 17% of overeager actions missed, on 52 cases. xAI also uses a model and says your "Ask first" rules only guide it ([Grok Bot](../notes/persistent-agents/docs-grok-bot.md)) | A model for routine steps, hard limits always, a person for what can't be undone |
| Show the agent's steps? | [Grok Bot's designers](../notes/persistent-agents/designing-grok-bot.md) hide them, because a visible computer invites people to supervise | [OpenAI's study](../notes/harness/human-oversight-of-ai-research.md) found people can't say what their agent decided | Show the state first and the steps on request. Always list the choices the agent made |
| Several agents for one person? | [Grok Bot](../notes/persistent-agents/designing-grok-bot.md) gives each its own memory and shares the tools | Its [manual](../notes/persistent-agents/docs-grok-bot.md) adds that they also share one computer, its sign-ins and the vault | Separate memories, and separate accounts when two jobs must not see each other's data |
| A question comes up mid-run? | [Time awareness](../notes/persistent-agents/time-awareness-and-async-input-for-personal-agents.md) keeps working and closes the question before the deadline | [Runtime](../notes/persistent-agents/runtime-behind-production-deep-agents.md) pauses until someone answers | Keep working when the answer would only help. Stop when it is a permission |
| Who says the goal is reached? | Grok Build's [`/goal`](../notes/harness/docs-grok-build-harness.md) lets the same agent audit its own work | [Claude Managed Agents](../notes/persistent-agents/new-in-claude-managed-agents.md) uses a grader that doesn't see the reasoning | A test or a separate judge. With `/goal`, write a command that must pass into the goal |
| Keep pushing until done? | [Harness engineering](../notes/harness/improving-deep-agents-with-harness-engineering.md) blocks the first attempt to finish and asks for one more check | [Unfinished-Bench](../notes/persistent-agents/arxiv-2611.17460.md) shows the cost | Ask for one check before finishing, and accept "blocked, waiting for approval" as a finished state |

## Six services that run it for you

From the vendors' own pages. We ran none of them.

**Where it runs and what lasts**

| | Runs the loop | Runs the agent's code | What survives | What wakes it |
|---|---|---|---|---|
| **Claude Managed Agents** | Anthropic | Their cloud or your machines | Event log, plus a saved copy of the container when idle | Schedules exist in Anthropic's API guide, which has no note here yet |
| **LangSmith Managed Agents** | LangChain, or you on your own servers | Their cloud, a private cloud or your servers | The state after every step | A schedule file in the project folder, or messages |
| **OpenAI Agents API** | OpenAI, always | Their sandbox, a partner's or your machines | The conversation. Files go with the sandbox, except `/workspace/outputs` | API objects. The agent can also plan its own |
| **Gemini Managed Agents** | Google, always | Their sandbox or your machines | The conversation and the files, under two IDs you must keep. Files go after 7 unused days | A cron schedule |
| **Grok Cloud Agents** (coding) | xAI. Your own process with the SDK | One machine per agent, or yours | The conversation, plus a disk copy until 30 unused days | A schedule, GitHub, Slack and others. A waiting agent can be woken for up to 180 days |
| **Grok Bot** (assistant) | xAI, always | One computer per person, shared by all their Bots | Chats, synced files and sign-ins. Not installed packages | A schedule of 5 minutes or more, events, and its own check-ins |

**What holds it back**

| | Memory | Check on the result | A person approves | Network at the start |
|---|---|---|---|---|
| **Claude Managed Agents** | A store. Tidying writes a separate copy you can check | A grader that doesn't see the reasoning | Permission policies | Not in the pages we read |
| **LangSmith Managed Agents** | Files, plus a tidy-up job | Not described | `interrupt()` waits as long as needed | Not in the pages we read |
| **OpenAI Agents API** | Notes the agent writes on its own. A new store per session unless you pass `store_id` | A second model that sees the files, not the conversation. At most 10 checks | No general step. Build it as your own function | Open |
| **Gemini Managed Agents** | None described, only files | None | No general step. Build it as your own function | Open |
| **Grok Cloud Agents** | Notes the agent writes and you can edit | A person reads the pull request | None described for commands | Open |
| **Grok Bot** | Per Bot, written without review. Ask the Bot to see it | None described | A model decides when to ask. Unanswered requests lapse after 30 minutes | Open, and only Enterprise can close it |

Sources: [Managed Agents](../notes/persistent-agents/managed-agents.md), [its guide](../notes/persistent-agents/building-with-claude-managed-agents.md) and
[new parts](../notes/persistent-agents/new-in-claude-managed-agents.md); [LangSmith](../notes/persistent-agents/langsmith-managed-agents.md) and
[its runtime](../notes/persistent-agents/runtime-behind-production-deep-agents.md); [Agents API](../notes/persistent-agents/docs-agents-api.md);
[Gemini](../notes/persistent-agents/docs-gemini-managed-agents.md); [Grok Cloud Agents](../notes/persistent-agents/docs-grok-cloud-agents.md);
[Grok Bot](../notes/persistent-agents/docs-grok-bot.md).

**Change these before leaving one alone**

| Service | Default | What to do |
|---|---|---|
| OpenAI | `review` is `"none"`, so nothing is checked | Turn it on, and set `spend_control`, which is only best effort |
| OpenAI | Creating a session again after an error can run the job twice | Look for the first one before you retry |
| Gemini | No token cap. Once set, it ignores cached tokens | Set `max_total_tokens`, and expect to use more than it says |
| Gemini | A safety hook that crashes or times out lets the action run | Put real approvals in your own function |
| Gemini | A scheduled run ends after 10 minutes, and five failures in a row pause the schedule without a described alert | Raise `execution_timeout_seconds`, and watch the schedule from outside |
| Grok Cloud Agents | Below Enterprise, teammates can instruct your agent, and so read your secrets | **Team Followups: On Service Account Agents** |
| Grok Cloud Agents | Memories are on, even for agents that read public posts | Switch **Memories** off there |
| Grok Cloud Agents | The approval agent's check passes even when it declines | **Fail Check When Not Approved** |
| Grok Bot | A saved card is used without asking each time | Keep cards out of the vault |
| Grok Bot | In shared channels, team Bots act without review | **Enforce Auto-review**, on Enterprise only. Otherwise give them read-only access |

**Building it yourself with Google's ADK:** the default stores forget everything on a restart, resuming
is off and never happens by itself, and a run started by an event must end within 10 minutes. Approval
by a person doesn't work with the two session stores that survive ([ADK](../notes/persistent-agents/docs-adk-persistence.md)).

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
17. **Approve in batches, with the list frozen.** The sending tool accepts only the approved items, logs each one and stops at the first failure.
18. **An approval that nobody answers must leave nothing half done.** Give it a deadline, a reminder and a default of "no".
19. **No memory for agents that read public text,** or a person checks new notes. A planted note works on every later run.

## What nobody has shown

- **Undoing outside actions.** In a survey of 50 systems, no shipped harness could reverse
  an email or a payment ([Recovery survey](../notes/persistent-agents/arxiv-2611.27090.md)).
  None of the papers we read tests a crash in the middle of such an action.
- **How often recovery works.** The survey's 19 full recoveries in 128 public reports are
  not a success rate, since people report failures and stay quiet about successes.
- **Whether unasked messages are welcome.** Every vendor recommends measuring it. None gives a number.
- **How often a waiting approval is simply missed.** Only one service states a time limit, and none reports a number.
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
5. [Incident sweep](../notes/persistent-agents/incident-sweep.md): the best example of a person approving many actions at once.
6. [Grok Bot's manual](../notes/persistent-agents/docs-grok-bot.md): what an always-on assistant does without asking, line by line.
