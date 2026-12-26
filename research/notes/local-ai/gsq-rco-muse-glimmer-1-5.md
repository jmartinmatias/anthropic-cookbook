---
title: "Muse-Glimmer-1.5-30B · GSQ-RCO GGUFs"
authors: "Deep Algorithms and Systems Lab (DASLab), Institute of Science and Technology Austria"
publisher: ISTA-DASLab
date: 2026-12
url: https://huggingface.co/ISTA-DASLab/Muse-Glimmer-1.5-30B-GSQ-RCO-GGUF
kind: model card
theme: local-ai
source: loc/gsq-rco-muse-glimmer-1-5
read: full
---

# Muse-Glimmer-1.5-30B · GSQ-RCO GGUFs

**In one line:** four compressed files put a dense 30B model into 8.30 to 10.75 GB of graphics memory, and the 9.94 GB one scored practically the same as the original on three tests.

## Abstract
A research lab in Austria compressed Meta's Muse Glimmer 1.5, a dense model in which every weight is used for every word. Instead of one precision throughout, a search gives each of 313 weight matrices its own precision within a fixed total size. The four files average 2.50 to 3.24 bits per weight, against 16 in the original. On a maths, a science and a coding test the file with 3.00 bits kept 99.7% of the original's average and the smallest kept 95.9%. A single run of a long coding test for agents, DeepSWE 1.1, was too noisy to rank the files. The card gives no tokens per second; a community engine later measured some (note `strata-muse-glimmer-1-5.md`).

## Problem
Dense models cannot leave idle experts on the drive, so a 30B model normally asks for a 24 GB card even at 4 bits per weight. Rounding everything equally to 2 or 3 bits damages the sensitive parts as much as the robust ones.

## What they did

### Why this saves memory, without jargon
Imagine packing a suitcase with a strict weight limit. Fragile things get thick padding, sturdy things thin padding. Here the padding is numerical precision: matrices whose rounding hurts the answers keep more digits, the others lose more, and the total has to hit a chosen size.

### The two methods
- **GSQ (Gumbel-Softmax Quantization)** does the rounding. For every single weight it learns which allowed value to take, together with the scale shared by a group of weights, instead of picking the nearest value. See `arxiv-2604.18556.md`.
- **RCO (Riemannian Constrained Optimization)** does the budgeting. It assigns one format to each matrix by gradient search on the model's own error, and the search can only move among assignments that respect the size limit. See `arxiv-2605.00649.md`.

**Procedure:** compress every matrix in each of 14 formats, from `IQ1_S` to `Q6_K`; let RCO pick one per matrix; assemble an ordinary GGUF file, the format of llama.cpp. The teacher was the BF16 model, and the practice text was written by the model itself, including agent sessions. Key and value projections stay at `Q8_0`. The matrices that lead out of each feed-forward block (`ffn_down`) received more bits than their neighbours at every size. A `.rco-allocation.txt` file lists the format of all 731 tensors of a build.

### The files
| File ending | Bits per weight | Graphics memory for the weights | Download |
|---|---|---|---|
| `IQ2_XS` | 2.50 | 8.30 GB | 10.99 GB |
| `IQ2_S` | 2.75 | 9.12 GB | 11.81 GB |
| `IQ3_XXS` | 3.00 | 9.94 GB | 12.63 GB |
| `IQ3_S` | 3.24 | 10.75 GB | 13.44 GB |

**The part that stays in system memory.** The token embedding, a table of 202,048 rows that turns each token into numbers, takes 2.69 GB and is kept exact at BF16. llama.cpp always leaves it in ordinary RAM, whatever `-ngl` says. Only one row is read per token, so this costs no speed, and compressing it would shorten the download without freeing graphics memory.

**Extras:** images need a projector of 2.06 GB (`Q8_0`) or 3.85 GB (`BF16`); drafting needs `dflash-Muse-Glimmer-1.5-30B-Q4_K.gguf`, 1.88 GB. One copy of each serves all four builds.

### Running it
- **llama.cpp** in a version that supports Muse Glimmer 1.5; for images it also needs that model's vision support. `-ngl 99` puts all layers on the card.
- **Images:** `--mmproj <projector> --image-max-tokens 4096`; with `llama-mtmd-cli` add `--jinja`.
- **Drafting:** `--model-draft <dflash file> -ngld 99 --spec-type draft-dflash --spec-draft-n-max 15`. A small model guesses words that the large one checks.
- **Thinking:** `--reasoning-effort` takes `low`, `medium`, `high` or `xhigh`, the default. Temperature 1.0, `top_p` 0.95 and `top_k` 64 are built into the file.
- The draft file was replaced on 23 December 2026. The new one needs 11% fewer passes of the large model with greedy output and 4% fewer at temperature 1.0, so download it again if yours is 1.65 GB.

### Machine needed
The card names no minimum. From its sizes, a 12 GB card holds any of the four files with a few GB or less for the conversation, and a 10 GB card holds the smaller ones. Adding images and the draft model to the 9.94 GB file brings the total to about 13.9 GB, which means a 16 GB card. These are our sums, not a test.

## Results
All scores were taken at `xhigh` thinking effort.

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Average of three tests | original 93.93, `IQ3_S` 92.80, `IQ3_XXS` 93.66, `IQ2_S` 92.15, `IQ2_XS` 90.09 | mean of the next three rows |
| Competition maths | original 100.00, `IQ3_S` 99.38, `IQ3_XXS` 98.96, `IQ2_S` 98.96, `IQ2_XS` 97.50 | AIME25, 16 runs |
| Graduate science questions | original 90.74, `IQ3_S` 88.72, `IQ3_XXS` 90.40, `IQ2_S` 87.21, `IQ2_XS` 86.87 | GPQA-Diamond, 3 runs |
| Programming | original 91.05, `IQ3_S` 90.29, `IQ3_XXS` 91.62, `IQ2_S` 90.29, `IQ2_XS` 85.90 | LiveCodeBench v6, 3 runs |
| Share of the average kept | `IQ3_S` 98.8%, `IQ3_XXS` 99.7%, `IQ2_S` 98.1%, `IQ2_XS` 95.9% | same tests |
| Long coding tasks by an agent | original 67.26, `IQ3_S` 72.57, `IQ3_XXS` 69.03, `IQ2_S` 61.95, `IQ2_XS` 65.48 | DeepSWE 1.1, 113 tasks, one run |
| Drafted words accepted, greedy | maths 44%, code 17%, prose 14% | `IQ3_XXS`, two prompts of 160 tokens per row |
| Drafted words accepted, temperature 1.0 | maths 38%, code 17%, prose 12% | same |

No speed in tokens per second is reported. The drafting test ran on a processor and counted accepted words only.

## Limits
The authors call the gap between the two largest files noise: runs of the same file vary by 1.3 to 2.9 points on AIME25 and 0.5 to 1.5 on GPQA-Diamond. They warn more strongly about DeepSWE 1.1. One task is worth 0.88 points, two compressed files beat the original, and the order does not follow size, so several runs would be needed. They also say that drafting may gain little on prose.

Our caution: the lab measured its own files. Image quality was not scored, only checked with one prompt per projector, and tool use, long documents and conversations of many turns were not tested apart from DeepSWE. The smallest file lost about five points on programming, more than its average suggests. AIME25 is close to its ceiling and can hide losses.

**Mixture of experts or dense?** Dense, and that is the interesting part. The same lab applied the same two methods to the mixture-of-experts model Qwen4-35B-A3B (note `gsq-rco-qwen4-35b.md`), so the technique works on both. What it cannot do is run a dense model at good speed when the weights exceed the graphics card.

## Use it
- **Pick** `IQ3_XXS` on a 12 or 16 GB card; the larger `IQ3_S` showed no benefit.
- **Fall back** to `IQ2_S` when you need another 0.82 GB for a longer conversation, before going to `IQ2_XS`.
- **Count** the projector and the draft model separately when you plan graphics memory.
- **Turn** drafting on for maths and measure it before keeping it for prose.
- **Reserve** about 2.7 GB of ordinary RAM for the embedding table.
- **Run** your own agent tasks several times before you prefer one file over another; one run of DeepSWE could not separate them.

## Quotes
> each model here assigns a separate quantization type to every tensor

> A quantized embedding would make the download smaller and free no VRAM, so we keep it exact

> These single runs vary by several points

## Related
- GSQ paper: [arXiv 2604.18556](https://arxiv.org/abs/2604.18556), [code](https://github.com/IST-DASLab/GSQ).
- RCO paper: [arXiv 2605.00649](https://arxiv.org/abs/2605.00649), [code](https://github.com/IST-DASLab/RCO).
- Base model: [Muse-Glimmer-1.5-30B](https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B), note `muse-glimmer-1-5-card.md`.
- [Evaluation guide](https://github.com/IST-DASLab/GSQ-RCO-eval) with commands and settings.
- An engine that runs these files with measured speeds: `strata-muse-glimmer-1-5.md` (our link, not the card's).
