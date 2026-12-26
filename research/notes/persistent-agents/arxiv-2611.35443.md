---
title: "When Does a Memory Descendant Need Repair? Structural Lineage vs. Stale State in Persistent Agent Memory"
authors: "Joongwon Chae, Lihui Luo, Wenjie Li, Yang Liu, Zichen Liang, Peter E. Lobie, Peiwu Qin (Tsinghua University, Shanghai Innovation Institute, ByteDance, Chinese Medicine Guangdong Laboratory)"
publisher: arXiv
date: 2026-12-23
url: https://arxiv.org/abs/2611.35443
kind: paper
theme: persistent-agents
source: ax/2611.35443
read: full (version 2, appendices and proofs included; values shown only in Figures 8 to 13 are not all in the text)
---

# When Does a Memory Descendant Need Repair?

Subtitle: Structural Lineage vs. Stale State in Persistent Agent Memory. First submitted 2026-11-26; this note covers version 2.

**In one line:** When a stored fact is corrected, the conclusions built on it must be found and recomputed, and the links that matter are those that were enough to force each conclusion, not the full history of what was read.

## Abstract
Agents that keep memories also keep conclusions drawn from them, and these stay wrong after the source fact is corrected. The paper asks how much of the dependency record is needed to repair them. It separates three things: what a conclusion depended on, whether the correct answer changes, and whether the stored answer is now wrong. In a synthetic test, following links chosen by a model reached only about half of all dependent conclusions in deep chains, yet 95 to 100% of the wrong ones. Random links of the same number reached about two thirds of the wrong ones. A proof explains why. The main limits are that recomputing still needs every input, that asking a model for the links cost far more tokens than it saved, and that on public lookup questions the advantage almost disappears.

## Problem
Correcting a fact does not correct the conclusions already written from it. In the authors' test, leaving an outdated conclusion in memory cut accuracy on later questions from 0.996 to 0.907 (462 questions; paired difference 0.089, 95% interval 0.057 to 0.123). Existing repair methods follow all recorded dependencies and are scored on how completely they do so. That can recompute much that is still right.

## What they did

### Three sets that are usually confused
For a corrected fact, among the conclusions stored at that moment:
- **Structural descendants:** all that depended on it when written.
- **Update-sensitive descendants:** those whose correct answer changes.
- **Stale descendants:** those whose stored answer is now wrong. Only these need repair, and they were about a quarter of the first set.

The last two differ because the model may have erred when it wrote the conclusion.

### Data structure and repair
Memory holds source facts and derived conclusions. Each conclusion stores the identifiers of the memories that support it. On a correction, the system:
1. marks every active conclusion reachable from the corrected fact through these links;
2. recomputes them in dependency order, using the current values of **all** inputs the rule needs, including inputs that were never linked;
3. records fresh links for each new conclusion.

### Why partial links can be enough
A **certificate** is a subset of inputs whose values alone force the conclusion. If "A or B" was stored as yes because both were true, A alone is a certificate, and correcting B changes nothing. The authors prove that memory stays consistent through any order of corrections, including several at once, if three things hold: each conclusion was computed correctly from its inputs, its links contain a certificate, and recomputation sees all inputs. The set of dependencies must also stay fixed.

### Five ways to record links
- **Oracle:** every input the rule requires.
- **Model attribution:** a second model call sees the stored conclusion, the question, the decision rule and all memories active at that time, and returns JSON with the identifiers that materially support it.
- **Value agreement:** a symbolic rule that keeps inputs pointing the same way as the conclusion. It gives a certificate only when each input always pushes the answer in one direction, which the paper calls a unate rule.
- **Single-flip test ("but-for"):** keeps an input only if changing it alone would change the answer.
- **Matched random:** the model's links with the correct ones swapped for randomly drawn correct ones, so number, precision and recall stay the same.

A minimal certificate was also tested.

### Test beds
- **Controlled:** 50 generated episodes about invented companies. Each has 24 yes-or-no facts, 6 of them wrong, each checked and corrected 20 steps after arrival. Conclusions form chains one to five levels deep. The readers were gpt-5.6-luna and deepseek-flash. Runs were either replayed on logged answers or run live ("closed loop"), with answers and links regenerated at each repair.
- **Public:** MemoryAgentBench FactConsolidation, multi-hop lookups where a later fact replaces an earlier one, 52 to 67 questions per cell and eight cells.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Share of all dependents reached by model-chosen links, depth 5 | 0.50 [0.44, 0.56] Luna; 0.51 [0.45, 0.57] DeepSeek | Controlled, 50 episodes per reader, 95% intervals |
| Share of wrong conclusions reached, depth 5 | 0.95 [0.90, 0.99] Luna; 1.00 DeepSeek | Same |
| Wrong conclusions reached, by link type | Model 0.98 and 1.00; random 0.66 and 0.68; single-flip 0.83 and 0.85 | Replay, depths 1 to 5, Luna and DeepSeek |
| Errors per episode, live runs | No repair 0.53 and 0.47; model links 0.05 and 0.00; oracle 0.02 and 0.00 | Luna and DeepSeek, depths 1, 3 and 5 |
| Recomputations per episode, live runs | Oracle 10.8; model links 6.0; minimal certificate 4.6 and 4.7 | Same |
| Full links, stopping where a recomputed answer is unchanged | 6.8 recomputations; errors 0.04 and 0.00 | Same |
| Withdrawing all reachable conclusions without recomputing | 0.71 and 0.65 errors per episode, no better than no repair | Same |
| Randomly losing true links | 10% lost: 0.85 of wrong conclusions reached; 25% lost: 0.60 and 0.61 | Controlled, live |
| Adding 50% false links | Still 1.00 reached; recomputations rise from 10.0 to 18.1 | Controlled, live |
| Rules where inputs can push either way | Value agreement reaches 0.42 and 0.41; model links 0.99 and 1.00; random 0.95 and 0.96 | Controlled, live |
| Required inputs missed at retrieval, 25% of the time | Even oracle repair leaves 1.76 and 1.48 errors per episode | 25 episodes per reader |
| Accuracy when an outdated intermediate is kept, against removing it or never storing it | 0.553 against 0.921 Luna; 0.763 against 0.974 DeepSeek | MemoryAgentBench, 38 questions |
| Model links minus oracle links, accuracy | 0.000 in seven cells, +0.015 [0.000, 0.040] in one | MemoryAgentBench, eight cells |
| Tokens per episode, Luna reader | Attribution 12,726 in and 89,457 out; repair falls from 3,965 in and 745 out to 2,171 in and 435 out | deepseek-flash attributor with thinking |

## Limits
The authors state that corrections arrive from outside at known times, so finding errors is out of scope. The proof needs fixed dependencies, correctly computed conclusions and full inputs. Model attribution missed a certificate in 5 of more than 4,100 correct conclusions, without harm in these runs. Free-form summaries and memory shared between agents are future work.

Our caution:
- "Half the lineage suffices" applies to finding what to recompute. Recomputing still needs every input, so the full input list, or the rule that yields it, must be kept anyway.
- A cheaper baseline does nearly as well. Full links with early stopping needed 6.8 recomputations against 6.0, with similar errors and no attribution calls. The paper reports this in an appendix, not as a headline.
- The attributor was handed the exact decision rule and the full list of candidates. Real memories rarely come with either.
- On the public benchmark, never storing intermediates matched oracle repair in seven of eight cells and beat it in the eighth. The paper shows stale conclusions hurt, not that storing conclusions helps.
- In one public cell, links reached only 0.75 [0.61, 0.88] of wrong intermediates and accuracy still equalled the oracle. Matching the oracle there is weak evidence of good repair.
- Careful link choice matters mainly where support is redundant. With rules that need most inputs, random links reached 0.95 and 0.96 of wrong conclusions.
- Deletion gives mixed results. It restored accuracy on the public lookups but not in the live chains, probably because later questions there need the withdrawn conclusions (our reading; the paper does not explain it).
- Rival methods were rebuilt by the authors, one of them outside its original setting.

## Use it
- **Log the identifiers of every memory shown when a conclusion is written.** The harness already knows them, and the paper puts the storage at 384 bytes per episode. Do this before considering a model call for attribution.
- **On a correction, recompute affected conclusions in order and stop where the answer does not change.** Do not only delete them when later conclusions depend on them.
- **Link too much when unsure.** False links cost extra work, but lost links leave wrong memories in place.
- **Store a conclusion only if recomputing it is expensive,** and mark it as derived, so that a source fact always wins over it.
- **Consider selective links when one fact feeds many conclusions.** In the wide test they halved recomputation from about 26 to about 12.5 per episode, which matters only if a recomputation costs more than an attribution.
- **Score a memory system on wrong entries left and wrong answers,** not on the share of lineage traced.

## Quotes
> Separate LLM attribution costs more tokens than it saves on these short Boolean tasks

> persistent intermediates harm accuracy specifically when invalidated by updates

> Structural fidelity and repair adequacy therefore differ, with the available repair savings depending on the support needed to preserve each conclusion.

## Related
- [MemoRepair](https://arxiv.org/abs/2605.07242): withdraws every reachable descendant; the "Leak%" score is criticised here.
- [From Faulty Memories to Corrected Actions](https://arxiv.org/abs/2608.10502): keeps a conclusion if any one input is untouched, which repaired nothing in this test bed.
- [Revise](https://arxiv.org/abs/2609.00643): recomputes from recorded reads.
- [Revoked but Still Authoritative](https://arxiv.org/abs/2609.08258): withdrawn facts that keep influencing agent memory.
- [MemoryAgentBench](https://arxiv.org/abs/2507.05257): the public benchmark.
- [Code for this paper](https://github.com/jw-chae/memory-repair).
