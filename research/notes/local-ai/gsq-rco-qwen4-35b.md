---
title: "Qwen4-35B-A3B · GSQ-RCO GGUFs"
authors: "Deep Algorithms and Systems Lab (DASLab), Institute of Science and Technology Austria"
publisher: ISTA-DASLab
date: 2026-12
url: https://huggingface.co/ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF
kind: model card
theme: local-ai
source: loc/gsq-rco-qwen4-35b
read: full
---

# Qwen4-35B-A3B · GSQ-RCO GGUFs

**In one line:** eight standard files bring Qwen4-35B-A3B down to 11.88 to 19.42 GB of graphics memory, and from 3.25 bits per weight upwards the authors find no loss larger than the noise of their tests.

## Abstract
The DASLab group compressed Qwen4-35B-A3B, a mixture-of-experts model, by giving each weight matrix its own precision within a total size. The files need between 11.88 and 19.42 GB on the graphics card, against 69.06 GB for the original, plus a large lookup table that is read from the drive. The authors tested up to five benchmarks, two of them long coding tasks carried out by an agent. The smallest file kept 95.3% of the original's average, and files of 3.25 bits or more kept 98.4% to 100.6%. They recommend `Q3_K` at 15.11 GB. No tokens per second are given for any machine.

## Problem
A 35B model in its released form does not fit on a consumer graphics card. Most published small versions apply one precision everywhere and report only how closely the next word matches, which says little about whether long coding tasks still succeed.

## What they did

### Why this saves memory, without jargon
Two separate savings add up. First, numbers are stored with an average of 2.75 to 4.5 binary digits instead of 16, and the parts of the model that suffer most from rounding are allowed more. Second, a big reference table that belongs to this model (20.5 billion values) never enters the graphics card. It works like a dictionary on a shelf: the engine opens it on the drive and reads only the lines it needs for the current token.

### The two methods
- **GSQ (Gumbel-Softmax Quantization)** rounds each matrix. It learns which allowed value every weight should take and the scale of each group at the same time.
- **RCO (Riemannian Constrained Optimization)** divides the size budget. It searches by gradients over all possible assignments that hit the target size exactly, guided by the full-precision model as teacher and by text that model generated.

Procedure: compress every matrix in every candidate format, let RCO choose one per matrix, then assemble a normal GGUF file.

### What an engineer should know
- The file format cannot give single experts their own precision, so the choice is made **per layer**, separately for two groups of expert matrices (gate and up together, down alone). Down projections received more bits at every size.
- The routed experts hold 32.2B of the 34.5B counted weights and therefore decide the size.
- **IQ builds** use formats down to about one bit for some experts. **K builds** use scalar formats only and keep the attention projections at `Q8_0`; the authors prefer them, together with the Strata engine, when many requests run at once.
- Each build comes with a `.rco-allocation.txt` file that lists the format of all 911 tensors.

### Files
| Build | Bits per weight | Graphics memory for the weights | Download |
|---|---|---|---|
| `IQ2_S` | 2.75 | 11.88 GB | 13.39 GB |
| `Q2_K_XL` and `Q3_K_XXS` | 3.00 | 12.96 GB | 14.46 GB |
| `IQ3_XXS` | 3.25 | 14.03 GB | 15.54 GB |
| `IQ3_S` and `Q3_K` | 3.50 | 15.11 GB | 16.61 GB |
| `Q3_K_XL` | 4.00 | 17.27 GB | 18.77 GB |
| `Q4_K_S` | 4.50 | 19.42 GB | 20.92 GB |

Every build also needs the **n-gram table** as its second file: 40.96 GB at BF16, which was used for all tests, or 21.76 GB at `Q8_0`, which was not tested. Images need a projector of 0.90 GB.

### Running it
- llama.cpp needs the Qwen4 support from pull request 33626. Rename or link the table to the build's name ending in `-00002-of-00002.gguf`, or pass it with `--ple`.
- LM Studio downloads only the model; the table has to be placed in the same folder by hand. Strata also reads these files.
- `--spec-type draft-mtp --spec-draft-n-max 3` turns on the model's built-in draft layer. Files downloaded before 7 December 2026 carry an older layer; a patch script in the repository updates them.
- `--reasoning-effort xhigh` is the setting behind all scores. The default is `high`.

### Machine needed
The card states no minimum. By its sizes, `IQ2_S` leaves almost nothing for the conversation on a 12 GB card, so 16 GB is the comfortable start for a full fit up to `IQ3_XXS`, and 24 GB for `Q4_K_S`. Plan 35 to 62 GB of drive space including the table (our sums).

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Average of five tests | original 75.91, `IQ3_XXS` 76.08, `IQ3_S` 74.67, `Q2_K_XL` 72.88, `IQ2_S` 72.31 | AIME25, GPQA-Diamond, LiveCodeBench v6, Terminal-Bench 2.1, DeepSWE 1.1 |
| Average of four tests | original 79.44, `Q4_K_S` 79.91, `Q3_K` 79.26, `Q3_K_XL` 79.16, `Q3_K_XXS` 76.97 | the same without Terminal-Bench 2.1 |
| Terminal work by an agent | original 61.8, `IQ3_XXS` 62.9, `IQ2_S` 57.3 | Terminal-Bench 2.1, 89 tasks, one run |
| Repairing real software | original 62.8, `Q3_K` 63.7, `IQ2_S` 57.5 | DeepSWE 1.1, 113 tasks, one run |
| Effect of the draft layer on speed | 0.9 to 1.5 times | `IQ3_XXS`, one H200 data-centre card, three prompts |

## Limits
The authors call the differences among the better files noise: one task is worth about one point on the two agent tests, which ran once, and standard errors on the maths and science tests are about 2 points. Terminal-Bench is not reported for K builds. The smaller lookup table was not benchmarked.

Our caution: the lab measured its own files, though on a wider set of tests than any other compressed file in this collection, including agent work. Scores above 100% of the original show the size of the noise, not an improvement. All tests ran at the highest thinking effort; quick answers may lose more. No speed is given for home hardware, and the only speed remark comes from a data-centre card and three prompts. Reading the table from a slow drive was not timed.

**Mixture of experts or dense?** The compression works on both; the same lab released a dense model made the same way (note `gsq-rco-muse-glimmer-1-5.md`). Splitting a file between graphics card and system memory without a large slowdown is easier here because only 3B parameters work per token.

## Use it
- **Take** `Q3_K` on a card with more than 16 GB, or `IQ3_XXS` on a 16 GB card, which saves 1.1 GB with the same measured quality.
- **Accept** `IQ2_S` only when memory forces it: it lost about five points on both agent coding tests.
- **Put** the lookup table on a fast solid-state drive and keep one copy, linked under several names.
- **Set** reasoning effort to `xhigh` when you want to reproduce these scores.
- **Benchmark** the draft layer before leaving it on; in the authors' short test it sometimes slowed generation.

## Quotes
> We mainly recommend Q3_K for a good balance between speed and quality.

> We have not benchmarked the Q8_0 table.

## Related
- [GSQ paper](https://arxiv.org/abs/2604.18556), note `arxiv-2604.18556.md`, and [RCO paper](https://arxiv.org/abs/2605.00649), note `arxiv-2605.00649.md`.
- Base model: [Qwen/Qwen4-35B-A3B](https://huggingface.co/Qwen/Qwen4-35B-A3B).
- [Strata](https://github.com/Niko1221/Strata), an engine that reads these files.
- [Evaluation guide](https://github.com/IST-DASLab/GSQ-RCO-eval) with commands and settings.
