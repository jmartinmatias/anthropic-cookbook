---
title: "Adaptive Execution for Out-of-Core LLM Inference"
authors: "Jiawei Luo, Di Wu, Simon Dobson, Blesson Varghese (University of St Andrews; Zhejiang University of Technology)"
publisher: arXiv
date: 2026-10-03
url: https://arxiv.org/abs/2612.22987
kind: paper
theme: local-ai
source: loc/2612.22987
read: full; most results are charts, so only the values repeated in the text are given here
---

# Adaptive Execution for Out-of-Core LLM Inference

**In one line:** when an ordinary dense model is larger than memory, loading its layers from the drive with a plan measured for that machine makes it about twice as fast as llama.cpp's default.

## Abstract
"Out-of-core" means that part of a model stays on the drive because it does not fit in memory. The authors show that no single trick for this works best everywhere: the best choice changes with the model, the computer, the free memory and other programs using the drive. Their system, AdapLLM, measures the machine first and then combines three tricks, adjusting them while the model runs. On four small computers and ten dense models it was 1.48 to 2.58 times as fast as standard llama.cpp, 2.00 times on average. The paper gives only these ratios and never the number of tokens per second. It loads models at up to 16 bits per weight and does not compare against simply using a 4-bit file that fits.

## Problem
llama.cpp opens a model file as if it were memory and lets the operating system fetch pages when they are touched. The operating system does not know which layer comes next, so the calculation stops again and again for the drive. Published remedies each fix one part of this and use fixed settings. On another machine, or when another program starts reading the drive, they can bring little or even make things slower.

## What they did

### Why this saves memory, without jargon
A dense model works like a book that must be read from the first page to the last for each word it writes. If the desk is too small for the book, you keep some pages on the desk, throw away each page after reading it and have the next ones fetched meanwhile. AdapLLM decides how many pages to keep ready, how many helpers fetch them, and whether some pages may arrive as a smaller print when the helpers fall behind.

### The three tricks combined
1. **Read less.** Each layer exists on the drive in three versions: FP16, Q8 and Q4 (16, 8 and 4 bits per weight).
2. **Read while computing.** When a layer is finished, its memory is released and a later layer is requested at once.
3. **Read in parallel.** Several workers load different future layers at the same time.

### Before the first run
- **Loading window:** counts how many layers fit in the available memory at the highest precision.
- **Number of workers:** raised until one more would slow the calculation beyond a set tolerance.
- **Lowest allowed precision per layer:** layers are lowered one at a time, starting with the least sensitive, until perplexity (a measure of how surprised the model is by real text) has risen by 0.5% over FP16 on the C4 text collection.
- Making the plan takes 12.9 to 21.4 seconds on a Jetson Orin for models of 7B to 14B.

### While running
| Signal | Reaction |
|---|---|
| Free memory shrinks or grows | fewer or more layers loaded ahead |
| Layers keep arriving late | the next layers are read at lower precision, down to the limit |
| No delays for a while | precision goes up again, one layer at a time |
| Loading slows the calculation | one worker fewer; one more when it is calm |

One adjustment takes less than 11 ms.

### For an engineer
AdapLLM is about 10.2K lines of C/C++ on top of llama.cpp commit b7368. It reads with `io_uring`, holds arriving layers with `mlock` and releases used ones with `munlock` and `madvise(MADV_DONTNEED)`. A table of all versions of every tensor lets it switch precision by changing a reference, without rebuilding the computation graph or converting weights. The drive must store all three versions of the model, which costs more space than one file; the paper gives no total.

### Machines and models
Raspberry Pi 5 with 4 GB, Jetson Orin with 8 GB, a laptop with Intel Core Ultra 5 135U and 16 GB, and a desktop with Core Ultra 7 265K and 24 GB, each with a solid-state drive. Models from Llama, Qwen, Gemma, Mistral and InternLM with 3B to 27B parameters, or 6.43 to 54.45 GB at 16 bits. The smallest machine is the 4 GB Raspberry Pi. The hardware table lists processors only, and the text does not say whether the Jetson's graphics unit was used.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Speed against llama.cpp default | 1.48 to 2.58 times, average 2.00 | 16 pairs of model and machine, mean of 100 runs each |
| Best case | 2.58 times | Qwen 14B on Jetson Orin with 8 GB |
| Memory cut to 12 GB during a run | 1.32 times, against 1.06 without adapting and 1.38 for perfect foresight | InternLM2-20B on the desktop |
| Drive 90% busy with other work | 1.22 times, against 1.06 without adapting and 1.28 for perfect foresight | same |
| Effect of loading ahead | average rises from 1.39 to 2.07 times | four pairs |
| Effect of planning per machine | average rises from 1.66 to 2.07 times | same four pairs |
| Quality limit | perplexity at most 0.5% above FP16 | C4 texts, set as a rule, not reported as a score |

## Limits
The authors include no section on weaknesses. They mention that their quality rule is checked before the run and not during it.

Our caution:
- **No absolute speed.** Twice as fast as something very slow can still be slow. A dense 14B model at 16 bits holds 29.57 GB; if most of it has to be read from the drive for every token, a drive of a few GB per second allows well under one token a second (our estimate).
- **The obvious alternative is missing.** The same 14B model at 4 bits takes roughly 8 GB and fits completely in the laptop's 16 GB. Most people would choose that. The method pays off when quality above 4 bits is essential or when even the 4-bit file does not fit.
- Quality rests on perplexity alone. No task was tested.
- Memory limits were imposed artificially so that every model exceeded them.
- The makers measured their own system. The text gives no link to code.
- The page prints 3 October 2026 as its date although the identifier belongs to December.

**Mixture of experts or dense?** This is the one method in this collection that runs a **dense** model larger than the memory. The other notes on dense models shrink the file until it fits. It could load mixture-of-experts layers too, but it would fetch whole layers and so give away the advantage of idle experts; the authors did not test it.

## Use it
- **Choose** a smaller precision that fits in memory first; use drive loading for a dense model only when that is impossible.
- **Test** loading ahead, number of parallel reads and precision separately on your own machine, since the best mix differed on each of the four.
- **Pause** backups, downloads and indexing while a model streams from the drive; heavy drive use removed most of the gain.
- **Leave** memory free for other programs, or expect speed to fall when they start.
- **Ask** of any "times faster" claim: faster than what, and how many tokens per second is that.

## Quotes
> the OS is unaware of the execution order of the model's layers

> Neither a plan with a single strategy nor a fixed, naive combination of strategies consistently delivers the highest speedup.

## Related
- [llama.cpp](https://github.com/ggml-org/llama.cpp), the base and the standard of comparison.
- LLM in a Flash ([arXiv 2312.11514](https://arxiv.org/abs/2312.11514)) and PowerInfer-2 ([arXiv 2406.06282](https://arxiv.org/abs/2406.06282)), which skip inactive parts.
- H2O, ActiveFlow and DP-LLM, the other systems compared.
