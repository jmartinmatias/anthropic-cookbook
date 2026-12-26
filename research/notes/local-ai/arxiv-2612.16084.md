---
title: "APRO-MoE: Adaptive Precision Offloading for Efficient SSD-backed MoE Serving"
authors: "Not printed in the cached text"
publisher: arXiv
date: 2026-12-10
url: https://arxiv.org/abs/2612.16084
kind: paper
theme: local-ai
source: loc/2612.16084
read: full; charts for single-request writing speed have no values in the text
---

# APRO-MoE: Adaptive Precision Offloading for Efficient SSD-backed MoE Serving

**In one line:** keep a rough copy of every expert in memory so that nothing ever waits for the drive, and read from the drive only the extra digits for the experts that matter most.

## Abstract
Models larger than a computer's memory usually keep whole experts on the drive and stop whenever a missing one is needed. That is bearable for one user writing one word at a time, but slow when reading a prompt or serving several requests. APRO-MoE keeps every expert in memory at low precision and upgrades the important ones by loading only the missing digits. With 122B and 397B models it read prompts 10 to 21 times faster than the best competitor and wrote 2.1 to 2.6 times faster for one request. Quality stayed within 0.3 points of the uniform higher precision on two question tests. The hardware was a server processor with an 84 GB graphics card held to fixed limits, not a home computer.

## Problem
When a program reads a prompt, many tokens pass through a layer at the same time and together call far more experts than fit in memory. Each missing one means a long read from the drive, and loading it may push out another that is needed a moment later. The same happens when several requests run together. In the authors' tests every competing engine became slower in total with 16 requests than with one.

## What they did

### Why this helps, without jargon
Think of a library that keeps a small, slightly blurred copy of every book in the reading room. Any book can be read at once. For the books that readers use most, a messenger brings an overlay from the cellar which, laid on the blurred page, makes it sharp. The overlay is smaller than the full book, and nobody has to wait for it.

The memory saving comes from this split: rough copies of all experts in memory, sharp details mostly on the drive. The price is that the rough copy of the **whole** model must fit in memory.

### The parts, for an engineer
1. **Nested numbers.** An expert's 4-bit code is the first half of its 8-bit code. An upgrade from Q4 to Q8 (4 to 8 bits) appends four bits and loads a new table of values. That reads 7 MiB per expert instead of 11.5 MiB. The idea of shared prefixes comes from Any-Precision LLM.
2. **Importance.** The router gives each chosen expert a weight in the answer. The engine sums these weights over recent tokens, with older ones fading by half every 8,192 tokens. Experts with the largest share get high precision.
3. **Placement in three groups.** *Hot* experts are sharp and run on the graphics card, *warm* ones are sharp and run on the processor, *cold* ones run on the processor from the rough copy. How often an expert is called decides between hot and warm.
4. **When to change.** The set is checked between pieces of a prompt, every so many output tokens, and at the end of a request. It changes only if the expected gain passes a threshold, 0.015 in the main tests.
5. **Fast processor code.** Values are looked up inside the multiplication loop (AVX-512) instead of unpacking the whole matrix first. This was 1.59 to 2.55 times faster than unpacking.

### Test set-up
- 64-core AMD EPYC 9555, NVIDIA RTX 6000D with 84 GB, 256 GB of system memory, 4 TB Samsung 9100 PRO drive rated at 14.8 GB/s.
- Qwen3.5-122B was limited to 32 GiB on the card and 70 to 76 GiB of system memory. Qwen3.5-397B had about 84 GiB and 224 to 252 GiB.
- Competitors: llama.cpp; Strata and Colibri, both adapted by the authors to these models; and FlashMoE, rebuilt by the authors because its code was not available.

### Machine needed
Nothing smaller than the limits above was tested. The expert files for the 122B model take 139.875 GiB on the drive. From the sizes given, the rough 4-bit copies alone need about 54 GiB of memory (our calculation), so a PC with 32 GB of RAM cannot use this method for that model.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Reading a prompt of 512 tokens | 537.465 tokens a second, against 42.446 for Strata | Qwen3.5-122B, one request |
| The same on the larger model | 246.277 against 15.771 | Qwen3.5-397B |
| Writing speed, one request | 2.1 to 2.6 times the fastest competitor (llama.cpp) | both models, prompts of 128 to 1024 tokens |
| Total output including prompt reading | 14.905 tokens a second with 1 request, 56.613 with 16 | Qwen3.5-122B |
| The same on the larger model | 9.714 and 27.127 | Qwen3.5-397B |
| Data read per request at 16 requests | 0.320 GiB, against 207.983 for llama.cpp | Qwen3.5-122B |
| Knowledge questions | 87.43%, uniform Q4 87.72%, uniform Q2 84.24% | MMLU, 14,042 questions, one run |
| Everyday reasoning | 86.33%, uniform Q4 86.47%, uniform Q2 81.27% | HellaSwag, 1,500 questions, one run |

## Limits
The authors have no separate section on limits. They state that FlashMoE is their own reconstruction, that each quality set-up ran once, and that the two groups of speed tests used different memory budgets and cannot be mixed.

Our caution:
- **Speed and quality were measured on different settings.** Speed used 8-bit sharp and 4-bit rough copies; quality used 4-bit and 2-bit copies. The authors chose the harder case on purpose, but nobody measured the quality of the fast set-up directly.
- The reference is uniform 4-bit, not the original model, so the loss against the original is unknown.
- Two multiple-choice tests say little about code, tools or long tasks.
- The answer depends on what was asked before, because importance is learned from history. The same prompt may therefore produce different text on another day.
- The makers measured their own system against engines they had adapted. The text gives no link to code.
- A 64-core server processor does much of the work; a home processor would give lower numbers.

**Mixture of experts or dense?** Mixture of experts only. Without a router there is no cheap sign of which parts deserve more digits.

## Use it
- **Look** for engines that offer a low-precision stand-in for a missing expert if your agent reads long prompts; waiting for the drive hurts most there.
- **Check** first that a 4-bit or 2-bit copy of the complete model fits in your system memory.
- **Judge** an offloading engine on prompt reading and on several requests at once, not only on writing speed for one chat.
- **Avoid** running parallel agents on engines that load whole experts from the drive; in these tests more requests meant less total output.
- **Prefer** an exact engine, such as the one in `arxiv-2612.15161.md`, when repeated runs must give the same text.

## Quotes
> only precision upgrades require SSD reads

> Each configuration is evaluated once on the same questions

## Related
- [Strata](https://github.com/Niko1221/Strata) and [llama.cpp](https://github.com/ggml-org/llama.cpp), compared here.
- FlashMoE ([arXiv 2601.17063](https://arxiv.org/abs/2601.17063)), which learns which experts to keep.
- PagedMoE ([arXiv 2611.03173](https://arxiv.org/abs/2611.03173)), a close relative that can still wait for the drive.
- [SSD-LLaMA](https://arxiv.org/abs/2609.18110), note `arxiv-2609.18110.md`.
