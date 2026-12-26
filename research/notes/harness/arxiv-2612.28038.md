---
title: "Mark Now, Sweep Later: Scheduling Context Edits under Prefix Caching in LLM Agents"
authors: "Haoxuan Jia, Yingguang Yang, Yang Liu, Shang Luo, Chenhao Wu, Yangming Li, Yancheng Chen, Kefu Xu, Congjing Ran, Hao Peng, Philip S. Yu, Bin Chong"
publisher: arXiv
date: 2026-12-17
url: https://arxiv.org/abs/2612.28038
kind: paper
theme: harness
source: ax/2612.28038
read: full, including appendices (the proofs in Appendix A were read for their statements and assumptions, not checked)
---

# Mark Now, Sweep Later: Scheduling Context Edits under Prefix Caching in LLM Agents

**In one line:** When cached input is about ten times cheaper than fresh input, replacing old tool results at every step raises the bill, so note what is dead as you go and remove it in rare batches, once the cost of carrying it has reached the cost of recomputing what follows it.

## Abstract
Many harnesses shrink the context by replacing old tool results with a short placeholder. Every such edit changes the prompt, so the provider's prefix cache is lost from that point on and the rest is billed at the full rate. The authors ask when an edit is worth it. They treat it as a rent-or-buy decision, compute the best possible schedule in hindsight for 7,215 recorded sessions, and propose a rule called LazySweep. Under their default marking, LazySweep's input cost is at most 6.8% above that optimum at seven price ratios. Editing at every step costs 1.74 to 3.05 times the optimum at a common ratio (12.5). In five live runs with two open models, solve rates were about equal between timing rules, while editing at every step paid 1.6 to 2.3 times as much for input. The main limits are that most evidence is replayed rather than live, and that the result reverses when the cache is evicting entries.

## Problem
The timing of context edits is usually a hand-set constant: every step, every three steps, once 5,000 tokens can be cleared, or past 100,000 tokens. The published evidence conflicts. One well-known study found that masking old observations halves a coding agent's cost, and later work found it dearer than doing nothing. Nobody had compared a timing rule with the best achievable schedule on real sessions.

## What they did

### Re-priced an existing study
They took the released SWE-agent runs of the original masking study (500 SWE-bench Verified tasks, Gemini 2.5 Flash and Qwen3-Coder 480B) and billed them at different ratios between an uncached and a cached token. Masking wins with no cache discount and stops winning at a ratio of about 10.

### The cost model
- A tool result is **dead** when a marking rule says it may go, for example ten calls after it arrived. **Marking** decides what is dead. **Sweeping** replaces dead results with placeholders.
- A dead result left in place is read from the cache at every call. The authors call this the **rent**.
- A sweep starting at some position (the **cut**) forces everything kept after that position to be recomputed. The extra cost is the **price**: the uncached rate minus the cached rate, times the tokens retained after the cut. It does not depend on how few tokens are removed.
- The base cost of a session is the same for every schedule, so only rent plus price matters.

### LazySweep, as you would code it
Before building each prompt:
1. Keep a list of dead results that are still stored in full. For each one, keep the reclaimable tokens (its size minus the placeholder) and the rent paid so far.
2. Try each dead result as the cut, oldest first. Add up the rent already paid, plus the rent due at this call, for every dead result from the cut onwards.
3. Compute the price from all old context retained after the cut, not only the tail behind the newest dead result.
4. If the rent is at least the price, replace everything dead from that cut onwards and stop. Otherwise try the next.
5. Send the prompt and add one call of rent to every dead result that remains.

The only parameter is the price sheet. With no cache discount the rule sweeps at every death, and at high ratios it may never sweep.

### Two extensions
- **LazySweep+** uses past sessions to estimate how many calls remain. It skips a sweep that cannot repay itself in that time, and sweeps a large, freshly dead result at once if waiting one call would cost more.
- **LazySweep with observed misses** handles a cache that evicts. The harness measures the share of tokens it expected to hit that the provider reports as uncached, raises the rent and lowers the price accordingly, and so drifts towards editing at every step.

### Theory worth knowing
- For sweeps that always start at the oldest dead result, the cost is at most twice the optimum, multiplied by how much the price rose within a cycle. No rule without foresight can guarantee better than twice.
- For a regular session with a ten-call window, 40% permanent tokens and a ratio of 12.5, one sweep pays only if the session lasts more than about 43 calls, the best batch interval is about 18 calls, and editing at every step beats never editing only after 355 calls.

### Tests
- **Replay:** nine sets of recorded sessions (Codex CLI, SWE-agent, OpenHands, deep research on BrowseComp-Plus, a GAIA assistant), 311,690 calls, ratios of 1, 2, 4, 10, 12.5, 25 and 50. Default marking is ten calls with a 10-token placeholder. Rivals were eager masking, never sweeping, fixed intervals, clear-at-a-size and budget rules, and CADOC, an earlier cache-aware rule that prices only the tail after the newest dead result.
- **Engine time:** vLLM 0.11 with Qwen3-8B on one NVIDIA H20, then 12 Codex sessions replayed on it, and 16 at once on an A100 to create memory pressure.
- **Live:** Qwen3-Coder-30B-A3B and gpt-oss-20b fixing about 300 Django and SymPy issues, at most 40 calls per issue. In four runs a session held five issues; in the fifth each issue had its own. Rules shared one trajectory until their decisions first differed. Plans, a 5-point margin and code were fixed before grading.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Eager masking against no editing, input cost | 0.50 times at ratio 1; 2.00 at 10; 2.32 at 12.5; 4.89 at 50 | Released Qwen3-Coder 480B runs, 500 SWE-bench Verified tasks |
| Same, second model | 0.24 times at ratio 1; 1.00 at 10; 1.17 at 12.5; 2.88 at 50 | Released Gemini 2.5 Flash runs, 500 tasks |
| Worst gap to the optimum, ten-call marking | LazySweep 6.8%, CADOC 11.0%, fixed rule tuned per ratio on other sets 13.5% | 9 trace sets, 7 ratios |
| Worst gap under size-aware marking | LazySweep 13.6%, LazySweep+ 6.0% | Six marking rules, 378 settings |
| Plain "sweep every 20 calls" at 12.5 | 1.02 to 1.10 times the optimum; LazySweep 1.00 to 1.05 | 9 trace sets |
| CADOC against LazySweep when a rerun command kills the older result | 7.4% dearer at 12.5, 19.4% at 50 | 5 trace sets that record commands, 2,609 sessions |
| Session time, eager masking against LazySweep | 32% slower | 12 Codex sessions, one at a time, vLLM |
| Total time under memory pressure, eager against LazySweep | 0.84 to 0.86 times, so eager wins | 16 Codex sessions sharing one A100, one run per rule |
| Live input cost of eager masking at 12.5 | 1.63, 1.67, 2.28, 1.78 and 2.15 times LazySweep | Five live runs |
| Solve rate, LazySweep minus eager masking | +0.2 points (95% interval -0.9 to +1.2) | Five runs pooled, 5,100 paired attempts |
| Solve rate, LazySweep minus sweeping only on overflow | -0.8 points (-1.8 to +0.2); first run alone -2.8 (-5.5 to -0.2) | Pooled, 4,500 paired attempts |
| Solve rate, eager minus sweeping only on overflow | -4.3 points (-6.7 to -1.9) | One issue per session, Qwen3-Coder-30B, 3 rounds |
| Issues that hit the 40-call limit | 43.2% on overflow only, 45.9% LazySweep, 53.6% eager | Same run |

## Limits
The authors say that most results replay fixed trajectories; that live evidence covers two open models and two Python repositories; that four of the nine trace sets share one study's tasks; that idle gaps, during which the cache expires and a sweep is free, are not in the traces; and that the engine model fits one GPU and one stream. The observed-miss variant was only replayed. What to mark is taken as given.

Our caution:
- The abstract's "within 2 points" comes from pooling the five runs, which the body says was not planned. The runs reuse the same issues in 60 session clusters, so they are not five independent samples.
- The headline 6.8% belongs to the ten-call window. With rules that kill large results early, plain LazySweep reaches 13.6%.
- CADOC is close to a tie when results die in order. In the live runs that print its cost it paid 1.00 to 1.04 times LazySweep's input, and its pooled solve rate was 0.8 points higher (interval includes zero). The 19.4% gap needs out-of-order marking and a ratio of 50.
- LazySweep never solved more than leaving the context alone by a margin that excludes chance. Its case is cost, and in the one-issue-per-session run at ratio 50, never sweeping was cheaper (0.93 times).
- The advice to leave sessions of a few dozen calls unedited does not hold everywhere in the paper's own tables. At ratio 12.5, never sweeping was within 1% of the optimum on research runs (median 31 calls) but 21% above it on Codex runs (median 30 calls), whose tool results are larger.
- The 2.15 figure counts hits as if nothing had been evicted. By the hits the shared engine really reported, eager masking paid 0.79 times as much.
- The text gives no public link to the code or the plans.

## Use it
- **Stop editing the context at every step** when your provider bills cached input at a tenth or less of fresh input.
- **Leave short sessions alone when their tool results are small.** At ratios near 12.5 the paper's formula puts the first worthwhile sweep at about 43 calls. Large results bring that forward, so check result size as well as call count.
- **Split marking from sweeping in the code.** Record that a result is dead when it is superseded or old, and let a separate function decide when to rewrite the prompt.
- **Start with a batch of about 20 calls** if you want a constant at ratios near 10 to 12.5. Move to the running rent-and-price test if you serve several models, since the right interval changes with the ratio.
- **Price everything after the cut** if you drop superseded file reads or test runs. Counting only the tail behind the newest dead result triggers expensive rewrites.
- **Log expected against reported cached tokens** on self-hosted or shared engines. If most expected hits are missing, switch to editing early, because the shorter prompt then wins.

## Quotes
> What an edit costs depends on when it is made

> do not edit at every step, and leave sessions of a few dozen calls unedited.

> when most prefixes are evicted before they are reused, a shorter prompt is cheaper

## Related
- CADOC, the closest earlier rule: https://arxiv.org/abs/2609.37012
- The Complexity Trap, the masking study that is re-priced: https://arxiv.org/abs/2508.21433
- Self-GC, a forecast-based commit test that sweeps too often here: https://arxiv.org/abs/2607.00692
- TokenPilot, edits every three turns: https://arxiv.org/abs/2606.17016
- CliffCompaction, edits when a budget is exhausted: https://arxiv.org/abs/2609.26779
- Don't Break the Cache, API caching for agents without editing: https://arxiv.org/abs/2601.06007
- Agentic Coding in the Wild, GitHub Copilot traces: https://arxiv.org/abs/2608.00101
