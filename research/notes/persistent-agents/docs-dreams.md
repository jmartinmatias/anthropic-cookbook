---
title: "Dreams"
authors: "Anthropic"
publisher: Anthropic
date: undated
url: https://platform.claude.com/docs/en/managed-agents/dreams
kind: docs
theme: persistent-agents
source: an/docs-dreams
read: full (code samples read once; the page repeats each in nine languages)
---

# Dreams

**In one line:** A dream is a background job that reads one memory store and up to 100 past sessions and writes a separate, cleaned-up store, so you can inspect the result and throw it away.

## Abstract
This page documents the hosted version of dreaming in Claude Managed Agents, Anthropic's service for running agents. Memory stores fill with duplicates, contradictions and outdated entries, because each session writes small local additions. A dream takes the store plus session transcripts, merges duplicates, replaces stale or contradicted entries with the latest value and adds new insights. The input is never changed. The page gives the request format, states, errors, billing and limits. It is a research preview that needs approved access, and the page reports no quality measurements.

## Problem
An agent that writes memory while it works sees only its own session. Over many sessions the store becomes repetitive and contradictory, and no single session is in a position to tidy it. Editing the live store automatically would be risky, since a bad edit would be read by every later session.

## What they did

### Inputs and output
- **One existing memory store.** If you have only transcripts, create an empty store and pass that.
- **1 to 100 sessions**, given by ID, whose transcripts are mined for patterns.
- **A model** that runs the pipeline. The page lists Claude Fable 5.2, Opus 5.6, Sonnet 5.6 and Haiku 5.5, and older ones back to Sonnet 4.6 and Opus 4.7.
- **Optional `instructions`**, free text applied through the whole pipeline: what to read closely, what to merge or drop, how to structure the result.

The output is a second memory store. Its ID appears in `outputs` shortly after the job starts, once the input has been cloned. For a short time a running dream can show an empty list.

### Creating one
Send `POST /v1/dreams` with two entries in `inputs`: one of type `memory_store` with `memory_store_id`, and one of type `sessions` with `session_ids`. The call needs the beta headers `managed-agents-2026-04-01` and `dreaming-2026-04-21`; the first alone does not give access. Memory store calls use a third header, `agent-memory-2026-07-22`. The SDKs set these headers, and the command-line tool uses `ant beta:dreams create`. The reply has an ID beginning `drm_`, a status and token counters.

### What instructions can and cannot do
Use them for focus (the sample asks for coding-style preferences and leaves out one-off debugging notes), for content to keep unchanged and for layout conventions. The pipeline rewrites the store as a whole. It does not edit lines on command, so an order to change one sentence or fix one count usually has no effect. For that, edit single memories in the output store through the Memory Stores API.

### Following the job
A dream usually takes from minutes to a few hours, depending on how many transcripts it reads. Poll by ID; the sample code waits 10 seconds between checks.

| Status | Meaning |
|---|---|
| `pending` | Created and queued |
| `running` | Working; `usage` counters rise |
| `completed` | Output store is ready |
| `failed` | Stopped with an error; partial output is kept |
| `canceled` | Stopped by you; partial output is kept |

While it runs, `session_id` points to the session doing the work, and you can stream its events to see what is read and written. That session is archived at the end, not deleted, so there is a record of how each memory was produced.

### Using the result
Review the output store through the API or the Claude Console. Then either attach it to future sessions as a `memory_store` resource, in place of the old one or beside it, or delete or archive it. The dream does not switch anything over for you.

### Stopping and tidying up
Cancelling works on pending or running dreams. Cancelling a finished or failed one returns an error 400, and cancelling twice does nothing. Archiving is allowed only after the job has ended, hides the dream from default lists, cannot be undone and leaves the output store alone. Lists return 20 per page by default and at most 100.

### Errors named
`timeout`, `internal_error`, `memory_store_org_limit_exceeded` (the organisation has too many stores while working storage is being created), `input_memory_store_too_large`, `input_memory_store_unavailable` and `input_session_unavailable`. The last two occur when an input is deleted during the run, or a store is archived.

### Cost and data rules
Billing uses normal token prices for the chosen model. Cost grows roughly in line with the number and length of sessions, and the advice is to begin with a small batch. Managed Agents keep transcripts until you delete them. The feature is not eligible for zero data retention, except for self-hosted Managed Agents under an older arrangement, and is not eligible for HIPAA, the United States health data rules.

## Results
No measurements reported. The page gives operating limits, not test results.

## Limits
- Research preview, with access on request, and default rate limits on creating dreams.
- The size limit for an input store and the runtime budget exist but are not stated.
- Failed and cancelled jobs leave partial stores that you must remove.
- Data retention and health data rules exclude some users.

Our caution: preferring the latest value is a reasonable default, but the newest entry can also be the wrong one, or one planted by outside text the agent read. The page does not say how a dream weighs a contradiction against the transcript, and offers no built-in test that compares the old store with the new one. Reviewing the output is therefore your own job. Anthropic's launch announcement of May 2026 described dreaming as a scheduled process that can also update memory automatically. This page describes neither a schedule nor an automatic replacement, so treat the page as the current behaviour.

## Use it
- Copy the main design even if you build your own: never edit the live memory; write a new version beside it and switch only after a check.
- Compare the old and new store on a fixed set of questions or past tasks before you attach the new one, whenever later sessions act without supervision.
- Keep the transcripts that feed a dream until it has ended, because deleting one makes the job fail.
- Start with a handful of sessions and read `usage` at the end to estimate the cost of a regular run.
- Write instructions about focus and structure, and make single corrections directly in the output store.
- Save the dream's session ID with the store it produced, so you can trace later where a questionable memory came from.

## Quotes
> The input store is never modified, so you can review the output and discard it if you don’t like the result.

> The pipeline is a synthesis pass over the inputs, not an editor applied to the text of the store

> Cost scales roughly linearly with the number and length of input sessions.

## Related
- Cookbook, dreaming with a dynamic workflow, for choosing your own prompts, models and timing: https://platform.claude.com/cookbook/managed-agents-cma-dreaming-with-a-dynamic-workflow
- Managed Agents overview: https://platform.claude.com/docs/en/managed-agents/overview
- The components of agent memory, with tests of dreaming (not linked from this page): https://www.anthropic.com/research/components-of-agent-memory (note: components-of-agent-memory)
- Launch announcement of dreaming (not linked from this page): https://claude.com/resources/articles/new-in-claude-managed-agents (note: new-in-claude-managed-agents)
