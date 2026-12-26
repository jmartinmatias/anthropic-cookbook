---
title: "MiniMax Code: Harness Engineering for Agent Efficiency"
authors: "MiniMax (42 contributors, listed alphabetically from Bowen Mao to Zijie Han)"
publisher: arXiv
date: 2026-12-08
url: https://arxiv.org/abs/2612.13801
kind: paper
theme: harness
source: ax/2612.13801
read: full, including appendices
---

# MiniMax Code: Harness Engineering for Agent Efficiency

**In one line:** With one model in eight coding harnesses, scores were too close to separate but token use varied almost threefold, and the savings that lasted across models came from bounding what every request re-reads: tool definitions, history and page dumps.

## Abstract
MiniMax describes its open-source coding agent and asks what a harness contributes once the model is fixed. It targets three costs: machine tokens, human attention and reusable know-how. The token part has controlled tests: hiding tool definitions until needed, calling tools from programs, freezing the prompt prefix, earlier compaction with retrieval, and compact browser and desktop observations. Most of them cut tokens or cost by a quarter to a half without a detectable score change. On 230 tasks MiniMax Code scored 57.59% against 58.18% for Claude Code with 57% fewer tokens. The attention results are converted from text length, not timed on people, and the reuse part has no measured savings. The main limit is that a vendor tested its own harness with its own model, and only one mechanism had a quality margin fixed in advance.

## Problem
An agent pays for its whole context on every request. Fixed parts are billed on every request, and the cost of re-reading history grows with the square of the number of requests. In the authors' setup, 162 tools from 32 MCP servers (external tool servers) take 46,168 tokens per request before any work starts. Users of several agent sessions also pay in reading, switching and repeating instructions.

## What they did

### Base and measurement rules
The terminal client builds on the open-source `pi` agent and Anthropic's sandbox-runtime. It is released under the MIT licence.
- **Weighted cost** counts uncached input as 1, cached input as 0.2 and output as 4.
- Failed runs stay in the cost total, so giving up cheaply does not look efficient.
- A saving counts as an optimisation only if the lower end of the 95% interval on score stays above a margin fixed beforehand, normally 5 points. Otherwise it is reported as a trade-off or as inconclusive.
- Changes are first tuned on a small reviewed set of cases, then run on full suites.

### Tool Search
- Core file, search and shell tools stay inline. MCP and plugin tools stay inline until they exceed 64 tools or 27,500 tokens (15% of the window if that is smaller). Past either limit, all of them are deferred together.
- `tool_search` ranks the hidden definitions with BM25, a keyword-ranking method. `mcp_invoke` runs one under the same validation, hooks and permissions as a normal call.
- A catalogue of at most 2,000 tokens, grouped by server, stays in every request, because Chinese queries over English definitions put the right tool in the top five only 0.111 of the time.
- `mcp_invoke` repairs argument types, such as numbers sent as text.

### Programmatic tool calling
The model writes JavaScript for `run_code`, which calls `tools.*` in a sandboxed worker with no direct file or network access. Each inner call still passes validation, hooks and permission checks. Errors come back as values, so one failure does not discard the rest. Skill loading, `tool_search` and sub-agent dispatch stay outside the program.

### Frozen prefix
The tool list and the skills catalogue keep identical bytes from one compaction to the next. Changes arrive as a short user message at the end. Every enabled skill is listed by name, and descriptions fill a budget of 2% of the window or 5,000 tokens, whichever is smaller, ranked by recent use.

### Compaction and memory
The coordinator (below) summarises older turns in the background once input passes 60% of the maximum, and swaps the summary in before the next turn. A list of user constraints is kept outside the summary, and the original transcript stays searchable.

### Browser and desktop
- The browser tool's `run_script` runs a Playwright-style program, so one request can look, act and read back.
- Observations use one line per actionable element, with link targets kept.
- On the desktop, `computer_batch` runs several actions and stops at the first failure. Each action returns only what changed in the window, and `computer_zoom` enlarges a region.

### Coordinator and workers
"Bunny" is one persistent conversation that dispatches isolated task sessions (one level deep, up to twenty at once).
- Workers never see its history. It never sees raw tool output, and reports over 4,000 tokens are cut to the first and last 800 plus a pointer.
- Only the coordinator can create or close tasks. It lacks browser, phone and desktop tools.
- It interrupts the user only for blocking decisions. Browser and desktop work also stops for login, payment and irreversible submission.
- Active constraints, at most 500 tokens, are injected into every task.

### Reusable capabilities
A formula gives the reuse rate at which an installed tool repays the context it occupies. The authors say that they did not measure real savings.

## Results
Unless noted, the model is a checkpoint of MiniMax's M4.

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Eight harnesses at their defaults, score | 53.89% to 58.18%; the top six within 1.31 points | 230 tasks chosen by the authors, one run |
| Tokens per task, weighted cost in brackets | MiniMax Code 20.68M (5.01M), Codex 21.31M (5.03M), oh-my-pi 23.82M (6.14M), Claude Code 48.23M (11.16M), pi 17.35M (4.21M) | Same |
| Score, MiniMax Code minus Claude Code | -0.59 points (95% interval -3.65 to +2.46) | Same |
| Tool Search, 162 tools | Input 1,016k to 545k tokens; weighted cost -43.8%; pass rate +4.5 (-0.5 to +10.5); requests 13.3 to 16.8 | 40 tasks, 5 repeats |
| Tool changes mid-session with a frozen prefix | Identical prefixes 0% to 100%; uncached input -95.9% | 54 session pairs |
| Argument repair, call errors | 3.15% to 0.46% on M3.1-Flash; 0.41% to 0.31% on M4 (not significant) | Tool-use suites |
| Programmatic calling, coding | Tokens -23%, requests -28%, score 49.1 to 51.1 (interval -0.2 to +4.7) | 150 internal tasks, 3 runs |
| Programmatic calling, office work | Tokens -44%, score 81.9 to 80.2 (interval -4.6 to +0.7) | 63 GDPval tasks, 3 runs |
| Compaction at 60% with retrieval, against 95% without | Cost 0.74 times (0.77 with compaction calls); score 0.47 to 0.65; retrieval off returns it to 0.47 | M3.1-Flash, 8 conversations, 144 questions; cost on 3 |
| Browser programs | Tokens -40%, requests -45%, pass rate 81.0 to 82.9 (interval includes zero) | 210 WebArena Verified tasks, one run |
| Desktop interface | Tokens -51%, score 62.8 to 69.2 | 108 OSWorld 2.1 tasks, 2 runs |
| Removing desktop batching; removing change feedback | Tokens +54.6%; +15.8% | 24 tasks, 2 runs |
| Coordinator against separate sessions, converted attention | 0.316 to 0.803 times | 24 tasks per condition, one run, simulated user |
| M4 coordinator with cheap workers, against M4 workers | Cost 0.23 to 0.45 times; quality 0.676 to 0.689 against 0.700 | 111 tasks, 4 rounds |

## Limits
The authors admit that attention is computed from text length and assumed reading speeds; that only the Tool Search tests and a release gate had a margin fixed beforehand; that part of the browser and desktop suites overlaps with the cases used for tuning; and that the eight-harness result is a single run at each harness's defaults. By their own rule, programmatic calling on GDPval is not a valid optimisation.

Our caution:
- **The headline comparison is a vendor test.** MiniMax picked the 230 tasks, supplied the model and built the winning harness. "Matching Claude Code" means that a 3.65-point deficit cannot be excluded. With no margin set in advance, it is inconclusive under the paper's own rule.
- **Claude Code is the outlier.** Codex, on the same model, sits within 0.4% of MiniMax Code on weighted cost. The simpler `pi`, on which MiniMax Code is built, uses 16.1% fewer tokens, and its 3.40-point lower score is also within the noise.
- **The cached-input weight is high.** The weight is 0.2, but the paper's own M4 price list implies 0.06 (0.30 against 5). At that price Tool Search saves a smaller share, since it mostly removes cached re-reads. The gap to Claude Code stays near half (our arithmetic).
- **A quality warning sits in an appendix.** With M3.1-Flash on held-out browser tasks, the optimised browser tools passed 90 of 118 against 96 before, a drop of 5.1 points (interval from 11.0 down to 0.8 up). The text calls this no significant drop.
- **The attention figures are fragile.** The same single-session M4 setup at medium effort went from 127.79 to 305.67 converted minutes between two runs that differed only in how many tasks ran at once. With three tasks, that plain setup beat the all-M4 coordinator on attention, passes and tokens. No coordinator arm passed more tasks than its paired control, and all six used more tokens, up to 2.27 times as many.
- **The cheap-worker saving lacks a key baseline.** It is measured against M4 workers under a coordinator. M4 alone, without a coordinator, is not shown on those 111 tasks, and no intervals are given.
- M4 also graded the Tool Search suite, so the model judged its own output.

## Use it
- **Defer extension tools past a budget.** Start from 64 tools or 27,500 tokens and keep a short catalogue of server names in the prompt. Expect about one extra request before the first useful call.
- **Freeze tool and skill lists between compactions** and announce changes in a trailing message. It needs no model support, and the effect was nearly the same on all three models tested.
- **Let the model write programs for read-many, filter and loop work** when histories get long, and check quality per task type, because office tasks and a smaller model on browser tasks dipped.
- **Give the agent transcript search before tuning the compaction point.** Retrieval brought the score gain. Compacting earlier brought only the cost saving.
- **Return changes, not full state,** after browser and desktop actions, and offer a batch action.
- **Try your strongest model as coordinator with cheaper workers** for delegable work, and compare it with that model working alone before adopting it.

## Quotes
> shims that patch local model mistakes (such as lossless argument repair) are absorbed as models improve

> the coordinator is pure token and turn overhead

> Comparisons run without a pre-specified margin report intervals without claiming a formal optimization verdict

## Related
- MiniMax Code source: https://github.com/MiniMax-AI/minimax-code
- MiniMax Code Stack, the team's skills and checklists: https://github.com/MiniMax-AI/mcode-stack
- MCP-Atlas, source of the tool-use sandboxes: https://arxiv.org/abs/2602.00933
- CodeAct, actions as executable code: https://arxiv.org/abs/2402.01030
- Anthropic, Code execution with MCP: https://www.anthropic.com/engineering/code-execution-with-mcp
- BEAM, the long-memory benchmark it adapts: https://arxiv.org/abs/2510.27246
- AgentOccam, compact web observations: https://arxiv.org/abs/2410.13825
- ACON, learned context compression: https://arxiv.org/abs/2510.00615
