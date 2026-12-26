---
title: "Model Compression with Exact Budget Constraints via Riemannian Manifolds"
authors: "Michael Helcig (ETH Zürich), Dan Alistarh (ISTA)"
publisher: arXiv
date: 2026-05-01
url: https://arxiv.org/abs/2605.00649
kind: paper
theme: local-ai
source: loc/2605.00649
read: version 3 of 27 September 2026; body in full; from the appendices only settings, comparisons of set-ups and limits (parts of B to G); proofs and the full knapsack tables skipped
---

# Model Compression with Exact Budget Constraints via Riemannian Manifolds

**In one line:** a search that decides which parts of a model keep more bits and which fewer, always hitting the wanted file size, as well as older searches and several times faster.

## Abstract
Parts of a model differ in how much rounding they tolerate, so a file improves when sensitive parts keep more bits. Finding the best division is hard, because the parts influence each other and the total size is fixed. The method, RCO, trains the division directly on the error of the whole model and never leaves the size limit. On Qwen3-8B it equalled or beat an evolutionary search, give or take a little, in about 1 to 3.6 hours instead of 11 to 14. It also chooses which experts of a mixture can be deleted. The advantage is large at about 2 bits and almost disappears at 4. This is the "RCO" in the GSQ-RCO files that fit a 30B model on a 12 GB card.

## Problem
Simple recipes give all matrices the same number of bits. Others score each matrix alone and add up the scores, which goes wrong at strong compression because the damage of two matrices together is not the sum of both. Trying whole divisions one after another works but needs hundreds of full runs of the model. Training with a fine for exceeding the size needs careful tuning and still misses the target.

## What they did

### Why this saves memory, without jargon
Think of a family with a fixed monthly budget. Everybody can get more or less, but the sum may not change. RCO asks after each round who would benefit most from one more euro and who would hardly notice one less, and moves money between them. It never spends more in the hope of saving later. For a model, the money is the number of bits, and the benefit is how closely the compressed model repeats the original's next-word guesses.

The memory saving itself comes from rounding. RCO only makes sure that the bits left over are where they matter.

### The method, for an engineer
1. **Prepare options.** Compress each matrix at every allowed precision, for instance 2 to 8 bits, and store all versions.
2. **Keep a preference score** for every matrix and precision, and start from equal scores or from simple sensitivity measurements.
3. **Draw a trial division** at random from the scores. A planning routine (dynamic programming) guarantees that it fits the size.
4. **Measure the damage** on practice text as the difference (KL divergence) between the next-word predictions of the compressed and the original model.
5. **Adjust the scores** by gradients. The part of each step that would change the total size is removed, and a small correction afterwards puts the average exactly back on budget.
6. **Repeat** 50 to 200 times with less and less randomness, then take the best division.

The authors point out that the size limit has no setting to tune. Several limits can hold at once, for example the same number of experts in each layer, as the GGUF format requires.

### Recommended settings
16 to 32 random trials per step, 50 to 200 steps, learning rate 0.1, 256 practice texts of 2,048 tokens, every matrix decided on its own. More trials help more than more steps. A single trial per step is the one clearly bad choice.

### Deleting experts
In a mixture of experts the same search can choose between keeping and deleting each expert. The practice text decides what survives. When a coding model lost 25% of its experts after practice on general web text, its ability to write code almost vanished. With practice on code it kept its score on one coding test (HumanEval), lost about nine points on another (MBPP) and lost general knowledge.

### Machine needed
The search for the 8B model ran on one graphics card: an RTX 3090 with 24 GB for the setting tests, and an RTX A6000 for the timed comparison. With 256 practice texts it also needs about 159 GB of system memory. The files it produces need no special engine. No file sizes or writing speeds are given.

## Results
Perplexity measures how surprised a model is by real text; lower is better, and the uncompressed model has 10.96.

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Average of 2.25 bits | RCO 20.47, EvoPress 21.40, HIGGS 32.07 | Qwen3-8B, perplexity on FineWeb-Edu |
| Average of 2.5 bits | RCO 15.43 to 15.78, EvoPress 15.64, HIGGS 20.08 | same |
| Average of 4.0 bits | RCO 11.14 to 11.17, EvoPress 11.16, HIGGS 11.28 | same |
| Search time | 62 to 215 minutes, EvoPress 11 to 14 hours | RTX A6000 |
| 25% of experts deleted | 71.0, equal share per layer 70.6 | Qwen3-30B-A3B, average of eight tests |
| 50% deleted, practice on code | code 72.0 with uneven and 40.9 with equal shares per layer, 74.4 before; general 54.6 against 71.4 | Qwen3-Coder-Next, HumanEval and eight tests |
| 25% deleted, practice on general text | code 6.1 against 74.4 before, general 71.4 | same |

On the mixture Qwen1.5-MoE-A2.7B, an uneven average of 3.5 bits scored .683 over six tests, against .680 for 4 bits everywhere.

## Limits
The authors call RCO a heuristic: it guarantees the size, not the best division. What the model keeps follows the practice text. Costs that do not simply add up, such as speed on a certain chip, need a slower variant.

Our caution:
- The makers measured their own method and ran EvoPress themselves for this model.
- **Chance matters.** Five repeats at 2.5 bits differed by up to 0.41 in perplexity, more than the gap to EvoPress at that size. The clear gain there is time, not quality.
- Tests on compressed files used perplexity and simple questions with small or older models. Long tasks by an agent were not tested here; see the DASLab model cards.
- The good result after deleting half the experts needs a different number per layer, which GGUF cannot store. With equal numbers, code fell to 40.9.
- At 4 bits any sensible method gives nearly the same result, so the benefit is for files of about 2 to 3 bits.

**Mixture of experts or dense?** Both. Dense models gain from uneven bits; mixtures can also lose whole experts.

## Use it
- **Look** for files with uneven precision when you need 2 to 3 bits per weight; at 4 bits do not pay extra effort for them.
- **Check** what practice text was used before you trust a compressed or trimmed model with code.
- **Refuse** a trimmed coding model whose makers show only general test scores.
- **Start** with 16 trials per step and 200 steps if you make your own files, and use text from your own field.
- **Repeat** the search with several random seeds and keep the best result.

## Quotes
> RCO is a heuristic for the discrete problem

> Preserved capabilities follow the calibration domain

> several simultaneous budgets then need one coupled coefficient each

## Related
- GSQ, the rounding method used together with it: [arXiv 2604.18556](https://arxiv.org/abs/2604.18556), note `arxiv-2604.18556.md`.
- Files made with both: `gsq-rco-muse-glimmer-1-5.md` and `gsq-rco-qwen4-35b.md`.
- [EvoPress](https://github.com/IST-DASLab/EvoPress), the evolutionary search compared; Meta chose it for the first Muse Glimmer (note `arxiv-2610.24628.md`).
- [EvoESAP](https://github.com/ZongfangLiu/EvoESAP) and [MxMoE](https://github.com/cat538/MxMoE), compared for mixtures of experts.
