---
title: "GSQ: Highly-Accurate Low-Precision Scalar Quantization for LLMs via Gumbel-Softmax Sampling"
authors: "Alireza Dadgarnia, Soroush Tabesh, Mahdi Nikdan, Michael Helcig, Eldar Kurtić, Maximilian Kleinegger, Dan Alistarh (ISTA, ETH Zürich, Red Hat AI, TU Wien)"
publisher: arXiv
date: 2026-04-20
url: https://arxiv.org/abs/2604.18556
kind: paper
theme: local-ai
source: loc/2604.18556
read: version 3 of 10 November 2026; body in full, appendices A, C to G, J and K; skipped the proofs on vanishing gradients, the sparsity comparison and the detailed ablations (B, H, I, L)
---

# GSQ: Highly-Accurate Low-Precision Scalar Quantization for LLMs via Gumbel-Softmax Sampling

**In one line:** choosing the rounded value of every weight by training, instead of taking the nearest one, makes simple 2- and 3-bit files almost as good as complicated formats that are hard to run.

## Abstract
Files with 2 or 3 bits per weight come in two families: simple ones that every engine runs fast but that lose quality, and complex ones that keep quality but are hard to build and use. The authors ask whether the simple family is poor by nature or only poorly made. Their method, GSQ, learns the rounded value of each weight together with the scale of its group. On two Llama models it gained more than four points over the best simple method at 2 bits and came within two points of the best complex one. It also improved ready-made GGUF files without changing their format. Making a file takes eight data-centre cards for ten hours or more; using it takes nothing special.

## Problem
People who run models at home depend on formats that engines such as llama.cpp can read. Methods in these formats (GPTQ, AWQ, the K formats of GGUF) work well at 4 bits and fall apart below 3. Better methods (QTIP, AQLM) code several weights together, need special decoding and bring little speed. Someone with a small graphics card had to choose between quality and convenience.

## What they did

### Why this saves memory, without jargon
Every weight must move to one of a few allowed values, for example four values at 2 bits. Rounding each to the nearest value is like settling every price in a shop to the nearest euro one by one: single errors are small, yet the total can be far off. GSQ watches the total. It tries different choices for all weights at once, compares the output of that part of the model with the original output, and keeps the combination whose errors cancel best. The finished file is no larger and has the same shape as before.

### The method, for an engineer
1. **A soft choice.** Each weight gets one adjustable score per allowed value. During training the weight is a random mixture that favours high scores (the *Gumbel-Softmax* trick), so ordinary gradient training works. The mixture hardens step by step, and at the end the highest score wins.
2. **Scale learned together.** Weights are handled in groups of 128 that share one scale, which is trained at the same time.
3. **Few candidates at 3 bits and more.** Instead of all values, only shifts of up to two steps from the starting value are considered. This keeps the memory need small.
4. **A good start.** Training begins from a GPTQ result or an existing GGUF file. A random start fails.
5. **Block by block.** Query and key matrices first, then value and output, then the feed-forward part. Each finished block is frozen, and the next one learns with the errors already made.
6. **For mixtures of experts,** each expert is trained on its own; shared experts stay as they are.

Settings: 4,096 texts of 4,096 tokens, 20 rounds for Llama and Qwen and 10 for Kimi, the Lion optimiser.

### Using it on GGUF files
GSQ can take a published `Q2_K` or `Q3_K_M` file, improve the choices and write the same format back. Engines need no change. The files in `gsq-rco-muse-glimmer-1-5.md` and `gsq-rco-qwen4-35b.md` come from this line of work, where a second method (`arxiv-2605.00649.md`) decides how many bits each matrix gets.

### The choice of practice text matters
For Qwen3.6-35B-A3B at 2 bits, the authors compared practice text of only maths and code with a mixture that added science questions and web pages. The mixture raised the average of three tests by 2.55 points, mostly on science, and cost nothing in maths.

### Machine needed
To make a file: eight H200 data-centre cards, 10 hours for an 8B model, 68 hours for 70B and 24 hours for Kimi-K2.5, where only experts were compressed. To use one: whatever the format normally needs. File sizes are not printed. By our arithmetic a 70B model at 2.13 bits takes about 19 GB and at 3.13 bits about 27 GB, before conversation memory and the parts left uncompressed.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| 2 bits, small model | GSQ 68.55, best simple rival 63.79, QTIP 69.88, original 73.71 | Llama-3.1-8B, average of five tests |
| 2 bits, large model | GSQ 75.57, best simple rival 71.43, QTIP 77.25, original 78.99 | Llama-3.1-70B, same tests |
| 3 bits, large model | GSQ 77.99, best simple rival 77.51, QTIP 78.17 | same |
| Mixed 2 and 3 bits | 77.40 at 2.37 bits | Llama-3.1-70B, same tests |
| GGUF `Q2_K` improved | 50.03 to 56.28, original 65.16 | Qwen3-8B, AIME25, GPQA Diamond and MMLU-Pro |
| GGUF `Q3_K_M` improved | 60.52 to 61.61 | same |
| GGUF `Q2_K`, smaller model | 35.01 to 48.34, original 61.14 | Qwen3-4B, same tests |
| 2 bits on a model with 1T parameters | maths 93.00 against 95.33, science 76.57 against 89.29 | Kimi-K2.5, AIME25 and GPQA Diamond |
| Speed on a server | 374.0 tokens a second per card against 60.3 | Llama-3.1-70B at 2 bits against 16, L40S cards |

## Limits
The authors say that training needs extra memory of two to five times the weights being compressed, so a whole model cannot be trained at once; that a poor starting file limits the result; and that complex formats remain more accurate at the same size.

Our caution:
- The makers measured their own method, with one run per configuration. The Llama tests are simple multiple-choice questions.
- "Close to lossless" at 2 bits is too kind. The 8B model lost about five points, Kimi-K2.5 lost almost 13 on science questions, and a 2.37-bit version fell from 57 to 45 and from 50 to 43 on two sets of agent tasks.
- A small model suffers most: even the improved `Q2_K` of Qwen3-4B stayed far below the original.
- The speed figure is for a server with many requests, not for one person at home. No home hardware was tested.

**Mixture of experts or dense?** Both. The paper tests dense Llama and Qwen models and the mixtures Kimi-K2.5, Kimi-K2.6 and Qwen3.6-35B-A3B.

## Use it
- **Prefer** a GSQ file over an ordinary one of the same size when you go below 4 bits.
- **Stay** near 3 bits where memory allows; the loss at 2 bits is easy to measure.
- **Pick** a larger model at few bits only after testing it on your own subject, especially science and agent tasks.
- **Ask** which practice text was used; files tuned on maths and code can be weak elsewhere.
- **Avoid** making such files at home. Download them.

## Quotes
> scalar quantization has hit an “error wall” around 3–4 bits per parameter

> our results do not imply that scalar quantization universally matches vector- or trellis-based methods

## Related
- [Source code](https://github.com/IST-DASLab/GSQ).
- RCO, which divides the bits among matrices: [arXiv 2605.00649](https://arxiv.org/abs/2605.00649), note `arxiv-2605.00649.md`.
- QTIP, GPTQ and EfficientQAT, the main methods compared, and Unsloth's GGUF files, the starting point for the GGUF test.
