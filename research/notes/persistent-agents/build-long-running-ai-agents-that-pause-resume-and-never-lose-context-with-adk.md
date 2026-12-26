---
title: "Build Long-running AI agents that pause, resume, and never lose context with ADK"
authors: "Shubham Saboo, Eric Dong"
publisher: Google
date: 2026-05-12
url: https://developers.googleblog.com/build-long-running-ai-agents-that-pause-resume-and-never-lose-context-with-adk/
kind: article
theme: persistent-agents
source: gg/build-long-running-ai-agents-that-pause-resume-and-never-lose-context-with-adk
read: full text including all code samples; the linked GitHub repository and demo were not opened
---

# Build Long-running AI agents that pause, resume, and never lose context with ADK

**In one line:** Keep the agent's position in a small saved record, let it sleep for days, and wake it with a message that also moves that record forward.

## Abstract
This tutorial builds an onboarding coordinator for new employees with Google's Agent Development Kit (ADK). The job takes two weeks, most of it waiting for a signature or a laptop. Instead of replaying the whole conversation, the agent reads its current step from saved state. Webhooks, meaning web addresses that other systems call when something happens, wake it up. A helper agent takes over account creation, and prepared tests simulate the waiting. The pattern is easy to copy, but nothing is measured, and the code lacks protection against repeated or false wake-up calls.

## Problem
An agent that adds every message to a growing history works for a short chat. Over weeks the authors see three failures: old material confuses the model about its step, every call pays for the full history again, and after a long pause the model "remembers" approvals that never happened.

## What they did

### A fixed list of steps
A class `OnboardingStep` names six positions: `START`, `WELCOME_SENT`, `DOCUMENTS_SIGNED`, `IT_PROVISIONED`, `HARDWARE_DELIVERED` and `COMPLETED`. Three keys sit in the session state: `current_step`, `new_hire_details` and `pending_signals`.

A `before_agent_callback` fills them with starting values if they are missing. The instruction contains `{current_step}` and the other two in braces, so ADK inserts the live values each time the agent runs. The text then says what to do at each step, including to call no tool while waiting for the signature.

### Tools move the step forward
`send_welcome_packet` writes the new employee's details, sets the step to `WELCOME_SENT` and records `document_signed` as the awaited signal, all through `ToolContext.state`. In the sample the tool only changes state and returns a message; the real sending is left out.

### Storage that survives a restart
The in-memory session service is replaced by `DatabaseSessionService`. The address is `sqlite+aiosqlite:///sessions.db` for local work and a Cloud SQL address in production.

### Sleeping and waking
While it waits, the agent uses no computing time and its container may shut down completely.

1. An outside system calls `/webhooks/document_signed` with a `user_id` and a `session_id`.
2. `OnboardingResumeHandler` calls `runner.run_async` for that session with a short message saying the contract is signed.
3. The same call carries a `state_delta` that sets `current_step` to `DOCUMENTS_SIGNED` and empties the awaited signals. This is applied before the model is called, so the model wakes up already seeing the new step.

A second webhook handles the laptop delivery. Note that this does not use ADK's own Resume feature. It is a new request in the old session, not the continuation of an interrupted one.

### A helper agent
`it_agent` has its own short instruction and one tool, `provision_software_accounts`. The coordinator hands over to it after the documents are signed, and it returns control afterwards. Both use `gemini-3.1-flash-lite` and share the same state.

### Testing days in seconds
Prepared conversations are run with `adk eval`. In one, the user asks to skip the signature, and the test expects no tool call and an answer about waiting. In another, the state starts at `IT_PROVISIONED`, as if 48 hours had passed, and the agent must finish with the original details intact.

### Deployment
`agents-cli deploy` puts the agent on Agent Runtime, Google's hosted service. An `AgentEngineApp` class wraps it, and Cloud Trace records the runs.

## Results
No measurements reported. The 48 hour wait is simulated by setting the state in advance.

## Limits
The authors state no limits.

Our caution: this is a vendor tutorial for its own product, and "never lose context" is a slogan, not a tested result. Several claims are stronger than the code:

- **The order is not enforced.** The post says the state machine enforces the sequence. In the code, the order is a request in the prompt. No tool checks `current_step` before it acts.
- **A crash can still repeat a step.** The post says a tool's state is already written if the container dies right after it. ADK's manual says such changes are saved only with the next event, and that resumed tools may run again. A second welcome packet is therefore possible.
- **Webhooks are open and repeatable.** The sample shows no check of who is calling and no check that the agent was waiting for this signal. A repeated call would set the step back and run the agent again.
- **The local database file needs a lasting disk.** The post describes a container that shuts down and later reads SQLite. If the file lives inside that container, it disappears too.
- **The hosted version is incomplete.** The post does not show where the webhook addresses run after the move.

Not stated: how long to wait, reminders, what happens if the signature never comes, and how an old conversation is shortened. The history still grows in the same session, and the code shown sets no compaction.

## Use it
- Store the current step and the awaited signal in state, and put them into the instruction, for any job with long pauses.
- Check `current_step` in code at the top of each tool and refuse when it is wrong.
- Send the state change together with the wake-up message, so the model never has to work out what happened.
- Verify the sender of each webhook, compare it with `pending_signals`, and ignore repeats.
- Add a timer that wakes the agent when no answer comes, since a webhook cannot report silence.
- Test long waits from a prepared state, and include a user who asks to skip a step.

## Quotes
> The fix isn't a bigger context window.

> You can't wait two weeks to find out your agent skips a step.

## Related
- [ADK documentation](https://adk.dev/), read in this library as [16 pages on persistence](docs-adk-persistence.md)
- For comparison: [patterns for building persistent agents](patterns-for-building-persistent-agents.md) and [the runtime behind production deep agents](runtime-behind-production-deep-agents.md)
