---
title: "Expert Tiering on Unified Memory: Running a 188 GB Mixture-of-Experts Model on a 128 GB GPU Workstation"
authors: "Hiromu Nishiuchi, Tazro Ohta (Chiba University)"
publisher: arXiv
date: 2026-12-09
url: https://arxiv.org/abs/2612.15161
kind: paper
theme: local-ai
source: loc/2612.15161
read: full; the separate supplement (sections S1 to S7) was not in the cache
---

# Expert Tiering on Unified Memory

**In one line:** on a computer whose processor and graphics unit share one memory, keep a single copy of each expert there, read the missing ones straight from the drive, and let the graphics unit do all the work.

## Abstract
The authors ran an 8-bit version of Qwen3.8-Flash-Next, 188 GB in size, on an NVIDIA DGX Spark with 128 GB of shared memory. They changed the open Strata engine so that it holds 60% of the model's experts in memory and fetches the others from the drive while the graphics unit is busy. The result was 30.0 tokens a second using 82 GiB, against 11.6 for the fastest exact setting of a later Strata release with similar memory. The generated text did not change with the amount of memory used. They also found a planning limit in Strata that made even a fitting model run at 57% of its possible speed. The evidence covers one model family, one machine and six prompts, one request at a time.

## Problem
Most methods for running oversized models assume a graphics card with its own memory, joined to the rest of the computer by a slower cable. They keep a second copy of popular parts on the card and let the processor compute the others. On a machine with shared memory (DGX Spark, AMD Ryzen AI Max, Apple M-series) both habits do harm: the second copy takes space from other parts, and the processor takes memory speed away from the graphics unit.

## What they did

### Why this saves memory, without jargon
Imagine a kitchen with one shared worktop. The old method laid out each popular ingredient twice, once for the cook and once for the helper, and both reached for it at the same time. The new method lays it out once, lets the faster cook do everything, and sends the helper to the cellar for whatever is missing. The helper leaves early, because the next step of the recipe can be guessed. The model does not get smaller; about 40% of its specialists simply stay in the cellar until called.

### What they measured first
- The graphics unit reads its own allocations at 233 GB/s and ordinary registered memory at 168 GB/s. It is the same physical memory; the route differs.
- Processor and graphics unit together reach 223–229 GB/s, no more than the graphics unit alone.
- The drive delivers 9 to 12 GB/s with direct (unbuffered) reads. Letting the operating system load a mapped file page by page gives 0.67 GB/s with one thread.

### Four rules
1. Compute every expert on the graphics unit.
2. Keep exactly one copy of each cached expert, where the graphics unit can read it in place.
3. Read missing experts with unbuffered input (`O_DIRECT`) directly into that place.
4. Hide the wait for the drive behind work on experts already present.

### The design in Strata 0.1.27
- **Three tiers.** 1,024 of the most used experts (5.0 GiB) in fast graphics allocations; the rest of the budget in registered memory slots; all experts in a file `experts.bin` on the drive.
- **Replacement:** the least recently used expert leaves first (LRU). More elaborate rules (ARC, LRU-2) missed as often.
- **Two flags per layer.** Flag A lets the graphics unit start on experts that are present. Flag B announces those that have arrived from the drive.
- **Prediction.** Each layer also asks the next layer's router which experts it would choose, and starts reading those. A wrong guess costs a read but never changes the answer.
- **Drafting.** MTP (multi-token prediction) guesses up to three tokens and prompt lookup up to two; the model checks them in one pass.
- **Long prompts** are read in pieces of up to 8,192 tokens, and their experts bypass the memory tier so that they do not push out the useful ones.
- Size of the change: 514 new lines and about 440 changed lines. The code is public.

### The bug in the original engine
With `--pcie-frac 1`, Strata should have sent every missing expert to the graphics unit. The plan was capped at 16 per layer, and checking several drafted tokens needs 21 to 36, so the rest went to the slow processor. About 30 changed lines fixed it. The repair also made the text repeatable: before it, the same prompt could give different answers, because processor and graphics unit add numbers in a different order.

### Machine needed
Tested only on a DGX Spark: 128 GB shared memory and a 4 TB PCIe 5.0 drive. The lowest setting in the main table used 64 GiB. The files are 188.2 GB (8-bit) and 66.4 GB (about 2 bits), plus a 128 GB expert file for the first.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Speed with 60% of experts in memory | 30.0 tokens a second with drafting, 17.6 without, 82 GiB | 188 GB Q8_0 model, six prompts of 256 tokens, run twice |
| Speed with 45% and 75% | 26.0 and 31.6 with drafting | 64 GiB and 100 GiB |
| Newest Strata release tested, best exact setting | 11.6 with drafting, 10.2 without, 86 GiB | same prompts |
| llama.cpp, experts on the processor | 8.8 with drafting, 5.2 without | same prompts |
| Reading a prompt of 5.4K tokens | 633 tokens a second, against 200 for an older Strata release and 2.8 for llama.cpp | one document |
| Contribution of each idea | 24.1 plain, 27.9 with overlap, 30.0 with prediction | 60% setting, drafting on |
| Repair of the planning limit | 35.8 raised to 62.3 tokens a second | 66 GB Q2_0 model that fits in memory |
| Quality lost by the 2-bit file | same top word 81.7%, perplexity 33% higher than 8-bit | wikitext-2, 8 pieces of 2,048 tokens |

## Limits
In the table the newest release tested is 0.2.6 and the older one 0.2.2. The authors name one model family, one machine, single requests and temperature 0. Twice, decoding became about ten times slower for reasons they could not find; memory being reclaimed by Linux was seen once during such an episode. Strata versions after 0.2.6 were not measured, so the ratios do not apply to them.

Our caution: a DGX Spark is a workstation, not an ordinary laptop, and carrying the rules over to Macs or AMD machines is plausible but untested. With 90 GiB and its default shortcut that skips weak experts, Strata 0.2.6 reached 19.5 tokens a second, so the gap depends on the settings chosen. The quality test compares 2 bits with 8 bits, not with the original. The authors disclose that an AI system wrote the code, ran the experiments and drafted the text, and that a second one checked it; logs are published, which makes verification possible.

**Mixture of experts or dense?** Mixture of experts only. A dense model needs all weights for each token, so 40% on the drive would have to be read every time.

## Use it
- **Check** on any shared-memory machine whether the engine computes experts on the processor; if so, look for a setting that sends them all to the graphics unit.
- **Prefer** direct reads from a fast drive over memory-mapped files when a model exceeds memory.
- **Choose** the higher-precision file partly on the drive over a 2-bit file that fits, when quality matters and about 30 tokens a second suffices.
- **Turn** drafting on, but verify that repeated runs at temperature 0 give the same text.
- **Watch** memory reclaim (`kswapd` on Linux) before trusting a speed measurement.

## Quotes
> Any expert the CPU computes takes bandwidth from the GPU instead of adding to it.

> The cause remains unknown.

## Related
- [Strata](https://github.com/Niko1221/Strata) (engine used), [llama.cpp](https://github.com/ggml-org/llama.cpp) (baseline).
- [SSD-LLaMA](https://arxiv.org/abs/2609.18110), the same idea for a PC with a separate graphics card; note `arxiv-2609.18110.md`.
- [Fast inference of mixture-of-experts language models with offloading](https://arxiv.org/abs/2312.17238), source of the next-layer guess.
- [Artifacts](https://github.com/dsc-chiba-u/uma-moe).
