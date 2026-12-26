---
title: "Frames: The Prompt Cache as a Third Category of Agent Context, Beside Memory and Skills"
authors: "Bing Dai, Junlin Liu (Google)"
publisher: arXiv
date: 2026-12-17
url: https://arxiv.org/abs/2612.25352
kind: paper
theme: harness
source: ax/2612.25352
read: full (version 2; it has no appendix)
---

# Frames: The Prompt Cache as a Third Category of Agent Context, Beside Memory and Skills

**In one line:** An agent with a 90% cache hit rate can still spend more than half its input budget on cache writes, and much of that is the harness breaking or missing prefixes that were still warm, so treat the shared prefix as a named, versioned file and measure avoidable rewrites instead of hit rate.

## Abstract
The paper asks what the prompt cache really costs a long-running agent and how a harness should manage it. The authors analyse 206,753 model calls from one developer's workspace and attribute every cache write to a cause. Writes were 9.3% of prompt tokens but 54 to 68% of input spend, and 59% of write spend came from prefixes that were still alive but were not read. They propose a Frame: a declared, byte-stable prefix with a sharing scope, a cache lifetime, a cost ledger and a replay test. Five harness fixes save about 23% of weekly write spend, but in replay only. Three small live experiments (34 threads) show cheaper first calls when new threads share a Frame. The main limits are one user, one project, very small live samples and no measurement of answer quality.

## Problem
Memory systems and skill loaders decide what enters the prompt without regard to where it lands. Provider caches match strictly from the first byte, so a small change near the top turns everything after it from a cheap read into a write. In the harness studied, long threads carry about 250k tokens built from 17 system blocks, 85 tools and the history. A good hit rate hides which rewrites were avoidable.

## What they did

### Measured where write spend goes
The log covers 14,022 sessions from July to November 2026: interactive threads, sub-agents and scheduled jobs. A simulator rebuilt each session under different cache lifetimes and matched the real hit rate within 0.1 points. Automatic cause labels exist only from 9 November (27,533 calls). Prices are ratios to the base input rate: 1.25 to write a 5-minute entry, 2.0 for a 1-hour entry, 0.05 to 0.10 to read.

Main causes of rewriting a live prefix:
- **Lookback.** The provider searches back only 20 content blocks for an earlier breakpoint. A turn that emits more loses it.
- **Invalidation.** A block changed mid-thread, mostly the tools list, stored preferences, rules or the memory digest. One 1,513-byte edit to the block listing MCP servers (external tool servers) forced 262k tokens to be rewritten.
- **Availability.** The bytes were identical, but the request reached a server without the entry, or the entry had been evicted.
- **Request parameters.** The turn loop lowered the reasoning `effort` setting from `xhigh` to `medium` on a sub-agent's second call. All 720 sub-agents that did this missed the message cache, and all 14 that kept it constant hit.

The harness already used all four breakpoints: one after the static part of the system prompt and three on user messages (the newest, a bridge for long turns, and fallbacks fixed to every fourth message).

### Five fixes, priced by replay
1. Freeze the tools list for the thread and declare 40 rarely used tools with `defer_loading` (93 tokens instead of 18,039). About 11% of weekly writes.
2. Hold stored preferences for 24 hours and deliver edits as notes at the end of the prompt. About 2.4%.
3. Hold the memory digest for 24 hours. About 1.3%.
4. Give scheduled jobs a shared routing hint and the 1-hour lifetime when they recur within the hour. Warm starts rose from 8 to 1,043 of 1,419 runs. About 9%.
5. Turn off keep-alive pings.

### Two ideas that lost money
- **Keep-alive pings** cost 6.5 times the rewrites they prevented. Of 1,107 long tool waits, 970 ended between 240 and 300 seconds anyway, before the entry would have expired.
- **A 1-hour lifetime on interactive threads** raised write spend by 31%, because every turn in a fast tool loop then pays the higher write rate. A token must be re-read after a 5 to 60 minute pause at least 0.65 times to break even, and these threads averaged 0.20.

### The Frame
A Frame is a file, `frames/<scope-id>/FRAME.md`. Its header holds a name, a version, a `lifetime` (`5m`, `1h` or `auto`), an ordered list of `layers` (shared system blocks such as base instructions, rules and the skills catalogue) and `pinned` project files with a `max_bytes` cap each. The text below the header is for human readers and never enters the prompt. The parser rejects any per-thread block, such as `memory_digest`, in `layers`.

Compiling it does three things:
- puts the declared layers and pinned files first;
- moves the single system breakpoint to the end of the Frame;
- derives a routing key from the tools, the Frame bytes and the model, so matching threads reach the same server.

Every call logs an identifier made of name, version and hash. `auto` starts at 5 minutes and moves to 1 hour once the Frame has been used within the past hour. Later changes to volatile state go to the uncached end of the prompt.

### Views, gate and scopes
A `/frames` page called the Bill leads with the avoidable rewrite share. An X-Ray view shows a thread's last 40 calls and ranks its costliest resets. A gate requiring a cost replay and a quality replay before a Frame edit ships is only a design. Only the project scope exists. Scopes per job, fleet of jobs, sub-agent role, fork, briefing and workflow are proposals.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Split of prompt tokens | 89.9% read from cache, 9.3% written, 0.9% uncached | 206,753 calls, one developer's workspace |
| Cache writes as share of input spend | 54.0% with reads at 0.10, 68.4% with reads at 0.05 | Same |
| Share of write spend: live prefix not read, against idle expiry | 59% against 15% (11% user pauses, 4% tool waits) | Same, by simulator |
| Labelled causes as share of all writes | Lookback 27%, invalidation 11%, availability 8%, other 4% | 27,533 labelled calls |
| Sub-agents missing the cache on call 2 | 96% in the worst week, then 16%, then 1% after holding effort constant | Production log |
| Five fixes together | About 23% less weekly write spend | Replay, not live |
| First-call prompt read from cache | 16.3% without a Frame, 72.9% with | 6 new threads per arm, about 1 minute apart |
| First-call input cost | 61% lower (58% with reads at 0.10) | Same |
| First-call cost, `auto` against 5m lifetime | 27% lower, ahead from the third thread | 4 against 3 threads, 7.1 to 15.0 minutes apart |
| 5m Frame against no Frame at that spacing | 8.8% dearer | 3 threads per arm |
| Three pinned files, whole-turn cost and time | 40% and 29% lower; 1.0 instead of 2.0 calls | 5 warm threads per arm |

## Limits
The authors name one power user with heavy scheduled and sub-agent traffic, 34 live threads on one project and one model, replayed rather than live savings, a single assumed rate card (the older log rows do not record the model), and a timing side channel if a Frame were shared between users.

Our caution:
- The authors measured their own harness, and the live tests ran in the first author's workspace. Neither the harness nor the provider is named.
- The 61% covers only the input cost of a new thread's first call, for a question needing no tools and a system prompt of about 59k tokens that includes a 220-skill catalogue. Nothing shows the saving over a whole working session.
- The 23% is a share of write spend. At the reported 54 to 68% share, that is roughly 12 to 16% of input spend (our arithmetic).
- Quality was never scored, although Frames reorder the prompt and freeze memory for up to a day. Stale context is a real cost that is left unpriced.
- The pinning test asked only questions that the pinned files answer, so 40% is a best case.
- Against no Frame at all, `auto` saved about 21% on first calls over four threads, and by the third thread it was only just level (our arithmetic).
- Lookback is the largest labelled cause, yet none of the five fixes addresses it, and the paper does not say how much remains with the bridge breakpoint in place.
- The warm-start baseline is given as 8 of 1,419 in one section and 8 in 136 in another that refers back to it.

## Use it
- **Report avoidable rewrites, not hit rate.** Log read, written and uncached tokens per call, and label each reset with its cause.
- **Order the prompt from most to least stable** and send mid-session changes to tools, preferences or memory as notes at the end.
- **Hold reasoning effort and thinking budget constant** within a thread or sub-agent. Test it with your provider, since the bytes look identical when it breaks.
- **Count content blocks per turn** if your provider has a lookback limit, and add a bridging breakpoint before a long tool batch exceeds it.
- **Use a longer cache lifetime only for prefixes that return after the short one expires,** such as jobs every 10 to 30 minutes. Keep interactive loops on the short lifetime and skip pings.
- **Pin a file into the shared prefix** when threads need it at least once in about 23 warm calls, the paper's break-even point. Count calls, not threads.

## Quotes
> Skills are how the agent works. Memory is what it knows. Frames are what it keeps resident, and what keeping it there costs.

> do not expose raw TTL sliders or keep-alive toggles without replay evaluation.

> Where a mutation lands matters more than its size.

## Related
- Anthropic, Agent Skills, the model for the file format: https://www.anthropic.com/engineering/equipping-agents-for-the-real-world-with-agent-skills
- MemGPT, the memory-paging analogy it extends: https://arxiv.org/abs/2310.08560
- CoALA, the memory taxonomy it argues with: https://arxiv.org/abs/2309.02427
- vLLM and PagedAttention, caching inside the engine: https://arxiv.org/abs/2309.06180
