---
title: "Muse-Glimmer-1.5-30B · GSQ-RCO GGUFs"
authors: "Deep Algorithms and Systems Lab (DASLab), Institute of Science and Technology Austria"
publisher: ISTA-DASLab
date: 2026-12
url: https://huggingface.co/ISTA-DASLab/Muse-Glimmer-1.5-30B-GSQ-RCO-GGUF
kind: model card
theme: local-ai
source: loc/gsq-rco-muse-glimmer-1-5
read: the cached text in full, but it stops mid-sentence in the "Token embedding" section; usage, detailed results and procedure are missing
---

# Muse-Glimmer-1.5-30B · GSQ-RCO GGUFs

**In one line:** four compressed files put a dense 30B model into 8.30 to 10.75 GB of graphics memory, and the 9.94 GB one scored practically the same as the original on three tests.

## Abstract
A research lab in Austria compressed Meta's Muse Glimmer 1.5, a dense model in which every weight is used for every word. Instead of one precision throughout, a search gives each of 313 weight matrices its own precision within a fixed total size. The four files average 2.50 to 3.24 bits per weight, against 16 in the original. On a science, a maths and a coding test the file with 3.00 bits kept 99.7% of the original's average and the smallest kept 95.9%. The part of the card we could read gives no speed and no test of agent work, which is what this model is made for.

## Problem
Dense models cannot leave idle experts on the drive, so a 30B model normally asks for a 24 GB card even at 4 bits per weight. Rounding everything equally to 2 or 3 bits damages the sensitive parts as much as the robust ones.

## What they did

### Why this saves memory, without jargon
Imagine packing a suitcase with a strict weight limit. Fragile things get thick padding, sturdy things thin padding. Here the padding is numerical precision: matrices whose rounding hurts the answers keep more digits, the others lose more, and the total has to hit a chosen size.

### The two methods
- **GSQ (Gumbel-Softmax Quantization)** does the rounding. For every single weight it learns which allowed value to take, together with the scale shared by a group of weights, instead of picking the nearest value. The result is an ordinary format that existing engines read.
- **RCO (Riemannian Constrained Optimization)** does the budgeting. It assigns one format to each matrix by gradient search on the model's own error, and the search can only move among assignments that respect the size limit exactly.

The output is a standard GGUF file, the format of llama.cpp and of programs built on it.

### The files
| File ending | Bits per weight | Graphics memory for the weights | Download |
|---|---|---|---|
| `IQ2_XS` | 2.50 | 8.30 GB | 10.99 GB |
| `IQ2_S` | 2.75 | 9.12 GB | 11.81 GB |
| `IQ3_XXS` | 3.00 | 9.94 GB | 12.63 GB |
| `IQ3_S` | 3.24 | 10.75 GB | 13.44 GB |

Useful details:
- The download is larger than the graphics memory because the **token embedding** (2.69 GB, the table that turns each token into numbers) stays exact at BF16 and sits in ordinary system memory. One row is read per token, so it does not slow anything down.
- **Images** need a vision projector of 2.06 GB (`Q8_0`) or 3.85 GB (`BF16`) on top.
- **Speculative decoding** needs `dflash-Muse-Glimmer-1.5-30B-Q4_K.gguf`, 1.88 GB: a small draft model guesses words that the large one then checks.
- The setting `-ngl 99` in llama.cpp puts all layers on the graphics card; the figures above assume it.

### The model underneath
52 layers in a repeating pattern: three layers that look back only 2,048 tokens, then one that sees the whole conversation. Every layer has 32 query heads but only 2 key-value heads, so conversation memory stays small. The context exceeds 1M tokens.

### Machine needed
The card names no minimum. From its sizes, a 12 GB card holds any of the four files with a few GB or less for the conversation, and a 10 GB card holds the smaller ones. Adding images and the draft model to the 9.94 GB file brings the total to about 13.9 GB, which means a 16 GB card. These are our sums, not a test.

## Results
The task average combines AIME25 (competition maths), GPQA-Diamond (graduate science questions) and LiveCodeBench v6 (programming). Scores per test were in a chart or in the missing part.

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Task average, `IQ3_XXS` | 93.66 against 93.93 for the original, 99.7% kept | AIME25 with 16 samples per question, GPQA-Diamond, LiveCodeBench v6 |
| Share kept, `IQ3_S` | 98.8% | same tests |
| Share kept, `IQ2_S` | 98.1% | same tests |
| Share kept, `IQ2_XS` | 95.9% | same tests |
| Spread between repeated runs | 1.3 to 2.9 points on AIME25, 0.5 to 1.5 on GPQA-Diamond | standard deviation per sample |

Speed: not reported in the text we have.

## Limits
The authors say that the gap between the two largest files is noise, which is why the smaller of the two scored higher.

Our caution: the lab measured its own files. The tests are question-and-answer problems; the readable part reports nothing on tool use, long agent sessions, images or long documents. A loss of 4% on the average for `IQ2_XS` may be larger on harder work. Our cached copy is cut off, so commands, known problems and possibly further results are missing; open the original before relying on it.

**Mixture of experts or dense?** Dense, and that is the interesting part. The same lab applied the same two methods to the mixture-of-experts model Qwen4-35B-A3B (note `gsq-rco-qwen4-35b.md`), so the technique works on both. What it cannot do is run a dense model at good speed when the weights exceed the graphics card.

## Use it
- **Pick** `IQ3_XXS` on a 12 or 16 GB card; the larger `IQ3_S` showed no benefit.
- **Fall back** to `IQ2_S` when you need another 0.82 GB for a longer conversation, before going to `IQ2_XS`.
- **Count** the projector and the draft model separately when you plan graphics memory.
- **Prefer** this route over an engine that streams experts when you want a dense model on one mid-range card.
- **Compare** it with Meta's own 4-bit file (note `muse-glimmer-1-5-card.md`) on your agent tasks if you own a 24 GB card, since only simple benchmarks were published here.

## Quotes
> each model here assigns a separate quantization type to every tensor

> The resulting files are standard GGUF.

> the difference between the two is noise

## Related
- GSQ paper: [arXiv 2604.18556](https://arxiv.org/abs/2604.18556), [code](https://github.com/IST-DASLab/GSQ).
- RCO paper: [arXiv 2605.00649](https://arxiv.org/abs/2605.00649), [code](https://github.com/IST-DASLab/RCO).
- Base model: [Muse-Glimmer-1.5-30B](https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B).
