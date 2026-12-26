---
title: "Qwen4-35B-A3B for Basalt, on Blackwell"
authors: "jesdga (engine and official files); florian862-art (community STQ files)"
publisher: Basalt
date: 2026-12
url: https://huggingface.co/jesdga/Qwen4-35B-A3B-Basalt
kind: model card
theme: local-ai
source: loc/basalt-qwen4-35b
read: official card in full; the community card is cut off in the cache after its table of files, so its speed and set-up sections are missing
---

# Qwen4-35B-A3B for Basalt, on Blackwell

**In one line:** Basalt is an engine for recent NVIDIA cards only, very fast on an RTX 5090, and a community conversion brings the same model down to cards with 6 to 8 GB.

## Abstract
Basalt runs Qwen4-35B-A3B on one NVIDIA Blackwell card and offers interfaces compatible with OpenAI and Anthropic. The official file is 34.4 GB; on a 32 GB card every expert fits, and on a 16 GB card the rest stays in system RAM. Its author measured 312 tokens a second without drafting on an RTX 5090 and up to 1,060 with it. The file picks the same next word as the original 93.67% of the time over 205,459 tokens. A second author, florian862-art, published five smaller files with experts of 7.65 to 15.15 GiB for cards from 6 GB. No speed is given for any card below the RTX 5090 in the text we have.

## Problem
General engines support every kind of hardware, so, as we understand the makers' reasoning, they get less out of the 4-bit arithmetic units in the newest NVIDIA chips. The official file is also too large for the mid-range cards most people own, and storing all experts at one precision wastes space on the rarely used ones.

## What they did

### Why this saves memory, without jargon
The model is a team of 256 specialists per layer, of which 8 work on each token. Basalt stores each specialist's numbers in about a quarter of the original space and places as many specialists as possible on the graphics card. The others wait in system memory. A large reference table is left on the drive, where only a few rows per token are read. The community files squeeze the specialists harder with a cleverer code, in the way a modern video format gives the same picture in a smaller file.

### Official files
| File | Size | Experts stored as | Meant for |
|---|---|---|---|
| `Qwen4-35B-A3B-NVFP4.basalt` | 34.4 GB | NVFP4, 4.5 bits per weight | 32 GB card, or 16 GB plus RAM |
| `Qwen4-35B-A3B-MXFP8.basalt` | 61.9 GB | MXFP8, 8-bit | a 96 GB card, or less plus RAM |

- Each file contains everything: weights, tokenizer, vision part, and two draft models. The first needs Basalt 0.7.0, the second 0.7.2.
- **Calibration:** experts are rounded with GPTQ error feedback. Columns are rounded in order, and the error of one is passed on to the next, weighted by how strongly real conversations use each input.
- **Attention and output head** keep 8 bits.
- **Reference table (n-gram table):** `IQ4_NL`, 4.5 bits, read from the drive by default. `--ple-io ram` loads it into RAM (about 11 GiB) for faster lookups.
- **Drafting:** `DFlash 2` proposes 7 tokens per pass and is the default on one card; `--drafter mtp` selects the model's own draft layer; `--spec 0` turns drafting off. The author states that greedy output is bit for bit the same in each case.
- **Context:** `--max-context` goes up to 1,048,576 tokens, but the default is only 8,192. `--kv int8` halves the precision of the conversation memory.
- Up to 64 requests run at once.

### Community files (STQ, version 3, December 2026)
| Bits per weight | Target card | Experts | Whole file |
|---|---|---|---|
| 4.000 | 24 GB, or 16 GB plus 32 GB RAM | 15.15 GiB | 30.30 GiB |
| 3.000 | 16 GB | 11.40 GiB | 26.55 GiB |
| 2.750 | 12 GB | 10.46 GiB | 25.62 GiB |
| 2.500 | 8 GB | 9.52 GiB | 24.68 GiB |
| 2.000 | 6 to 8 GB | 7.65 GiB | 22.80 GiB |

- **STQ** is trellis coding: groups of weights are first mixed by a Hadamard rotation and then coded as a sequence in which each step limits the next, so the code spends its bits better than rounding each number alone. Important experts get more bits.
- These need Basalt 0.7.3 or later. All are said to run in 32 GB of system RAM with the 10.73 GiB table on the drive (`--ple-io direct`).
- On the 6, 8 and probably the 12 GB cards the experts exceed what is free on the card, so part of them must come from RAM over the PCIe connection.

### Machine needed
Officially, a Blackwell card with 16 GB plus enough RAM; the official half does not say how much. With the community files, a Blackwell card with 6 to 8 GB plus 32 GB of RAM. Older NVIDIA cards, AMD cards and Macs are outside the scope of the official card.

## Results
"KLD" measures how far the full list of likely next words drifts from the original; lower is better. The reference is the BF16 model in vLLM.

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Same next word, NVFP4 file | 93.67%, KLD 0.0711 | 417 conversations, 205,459 tokens |
| Weak and strong areas, NVFP4 | chat 91.36%, multilingual 91.19%, code 97.62%, reasoning 97.79% | same suite |
| Same next word, MXFP8 file | 95.37%, KLD 0.0390 | same suite |
| Community files, same next word | 94.03% at 4.000 bits, 91.95% at 3.000, 91.14% at 2.750, 90.15% at 2.500, 87.32% at 2.000 | same 417 conversations, measured by their author |
| Maths contests | 29/30 and 28/30 | AIME 2025 and AIME 2026, one run, with an earlier rounding of the experts |
| Speed, conversation | 312 tokens a second without drafting, 433 with MTP, 469 with DFlash 2 | RTX 5090 at 400 W, one request |
| Speed, structured output | 313, 593 and 1,060 | same |
| Speed, prose | 312, 385 and 346 | same |
| Reading a prompt of 32K tokens | 31,173 tokens a second | same |
| 32 requests at once | 5,585 tokens a second in total | same, structured output |

## Limits
The author names chat and multilingual text as the weak spot, and says the contest scores come from a build with a different rounding rule, not from the published file.

Our caution: both authors measured their own files on the same suite; nobody outside confirmed them. All speeds come from one RTX 5090, among the most expensive consumer cards; for 6 to 16 GB cards there is no speed at all in our text. Conversations were scored by next-word agreement, not by finished tasks. The community card uses strong sales language, and its comparison figure for the official file (93.71%) differs slightly from the official one, probably because of settings. The official card calls the reference table "about 20 GiB as BF16", but 20.5 billion values at 16 bits are about 41 GB; the 20 GiB fits the 8-bit version.

**Mixture of experts or dense?** Splitting between card and RAM depends on experts. The same author has since published a dense model for Basalt, Muse Glimmer 1.5, as a file of 19.3 GB for which no such splitting is mentioned (note `basalt-muse-glimmer-1-5.md`).

## Use it
- **Consider** Basalt only with an NVIDIA Blackwell card; otherwise look at Strata or llama.cpp.
- **Raise** `--max-context` above the default of 8,192 before connecting an agent, and add `--kv int8`.
- **Choose** the 3.000-bit community file on a 16 GB card if you want every expert on the card, or the 4.000-bit file with 32 GB of RAM if quality matters more.
- **Turn** on DFlash 2 for code and structured output, where it more than triples speed, and compare MTP for prose, where it was faster.
- **Test** in your own language if it is not English, since multilingual agreement was lowest.

## Quotes
> Drafted tokens are verified, so the output is the model's own

> Chat and multilingual conversations are the weak spot

## Related
- Engine: [Basalt](https://github.com/jesdga95/basalt).
- Community files: [florian862-art/Qwen4-35B-A3B-STQ-Basalt](https://huggingface.co/florian862-art/Qwen4-35B-A3B-STQ-Basalt).
- Draft model: [RadixArk/Qwen4-35B-A3B-Dflash2](https://huggingface.co/RadixArk/Qwen4-35B-A3B-Dflash2).
- A dense model for the same engine: `basalt-muse-glimmer-1-5.md`.
- Base model: [Qwen/Qwen4-35B-A3B](https://huggingface.co/Qwen/Qwen4-35B-A3B).
