---
title: "Muse-Glimmer-1.5-30B-Uncensored-Strata"
authors: "alesha-pro (engine fork and packaging); model files by Meta Superintelligence Labs and ISTA-DASLab"
publisher: Hugging Face (alesha-pro)
date: 2026-12-22
url: https://huggingface.co/alesha-pro/Muse-Glimmer-1.5-30B-Uncensored-Strata
kind: model card
theme: local-ai
source: loc/strata-muse-glimmer-1-5
read: full; the section on the optional file mentioned under "What they did" is left out on purpose
---

# Muse Glimmer 1.5 30B on a community fork of Strata

**In one line:** a one-person fork of the Strata engine runs a dense 30B model completely inside a memory budget of 12 or 16 GB with a context of 256K tokens, measured on a 24 GB RTX 3090.

## Abstract
Strata is otherwise an engine for mixture-of-experts models that are larger than the graphics card. This fork does something different: it takes files already compressed to 8.30 to 10.75 GB and keeps the whole dense Muse Glimmer 1.5 on the card. With 256K tokens of context the 3-bit file peaked at 11,760 MiB and wrote 54.9 tokens a second; with a 16 GB budget and a draft model it wrote 210.9. On shorter prompts it was more than twice as fast as llama.cpp with drafting, and 1.3 times without. All tests ran on RTX 3090 cards with 24 GB. No physical 12 or 16 GB card was tried, and the author measured their own engine.

## Problem
Muse Glimmer 1.5 is dense: each word needs all of its weights, so the usual Strata approach of leaving unused experts in RAM or on the drive has nothing to work with. Meta's own 4-bit file of about 17 GB does not fit a 12 or 16 GB card. Smaller files exist (note `gsq-rco-muse-glimmer-1-5.md`), and this author found that llama.cpp used only part of the card's speed on them.

## What they did

### Why this fits, without jargon
Two things must fit on the card: the model and its notes on the conversation. The model was shrunk beforehand by another team to about 3 bits per number. The notes stay small because of the model's design: 39 of its 52 layers remember only the latest 2,048 tokens, and just 13 remember everything. The fork stores the notes of those 13 layers in 8 or 4 bits. By our arithmetic, 256K tokens then need about 1.7 or 0.9 GB.

### How this differs from streaming experts
| | Streaming experts | This fork |
|---|---|---|
| Kind of model | mixture of experts | dense |
| Where the weights are | card, RAM and drive | all on the card, except the word table in RAM |
| What makes it possible | most experts are idle for each token | strong compression beforehand |
| When memory is too small | slower, but it runs | it does not fit |

### The parts, for an engineer
- **Engine:** branch `muse-glimmer15-sm86` of `alesha-pro/Strata`, written for NVIDIA's Ampere generation (`sm_86`, the RTX 30 series) with CUDA 13. It calculates on the card's INT8 units and records each drafting round as one CUDA graph.
- **Weights:** either the four GSQ-RCO files (`IQ2_XS` to `IQ3_S`) or Meta's official INT4 files. The card says all are byte-for-byte copies of the originals.
- **Word table:** the 2.69 GB token embedding stays in RAM; `--gpu-embed` moves it to the card.
- **Drafting:** Meta's DFlash-2 model proposes words for the large one to check. Its file has 1.65 GB; `--no-draft` leaves it out.
- **Images:** the vision part takes about 60 ms per image on the card, or runs on the processor with `--vision-device cpu`.
- **Several cards:** 2 or 4 RTX 3090 share each layer over PCIe without NVLink.
- **Server:** `glimmer_serve.py serve` offers an interface in OpenAI's style. Main settings: `--max-ctx 262144`, `--vram-budget 12G` or `16G`.

The pack also contains an optional file that switches off the model's refusals; it is off when the two flags `--cvec` and `--cvec-scale` are dropped from the start command, and the original files from ISTA-DASLab or Meta avoid it altogether.

### Machine needed
An NVIDIA card of the RTX 30 series, by the build settings. The author's budgets are 12 and 16 GB, but only simulated on a 24 GB card. Other generations, AMD and Mac are not discussed. The download is about 12.6 GB for the recommended `IQ3_XXS` file, plus draft model, vision part and tokenizer.

## Results
The first table comes from one test: a very long text with six facts hidden in it, all of which were found each time. The card gives 260,656 input tokens for every row, although that many cannot fit in the 128K context of the third.

| Memory budget and file | Peak memory | Reading and writing speed |
|---|---|---|
| 12G, `IQ3_XXS`, 256K, no draft | 11,760 MiB | 1,474 and 54.9 tokens a second |
| 12G, `IQ2_XS`, 256K, no draft | 10,564 MiB | 1,419 and 59.4 |
| 12G, `IQ2_XS`, 128K, with draft | 11,676 MiB | 1,603 and 206.7 |
| 16G, `IQ3_XXS`, 256K, with draft | 14,102 MiB | 1,509 and 210.9 |
| 16G, `IQ3_S`, 256K, with draft | 14,892 MiB | 1,572 and 183.9 |

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Writing speed with draft, one card | code 272.5, sums 324.3, retrieval 305.3 tokens a second | `IQ3_XXS`, RTX 3090, one prompt each |
| The same in llama.cpp | 114.0, 148.9 and 140.9 | same file and card |
| Without draft | 65.2, llama.cpp 50.2 | `IQ3_XXS`, one card |
| Meta's INT4 files, one card | 236.63, 300.04 and 267.58 | same kinds of prompt, one run each |
| INT4 in Meta's `muse-inference` | 151.19, 205.67 and 184.73 | same |
| Same next word as llama.cpp | 98.7% to 99.0% | GSQ-RCO files, 4,855 positions |
| Same next word as Meta's reference | 96.725% | INT4 files, one card |

## Limits
The author states that memory peaks count only the engine's own process, without the display, other programs or images, and that real 12 and 16 GB cards were not tested directly.

Our caution:
- **The 12 GB case is tight.** A 12 GB card has 12,288 MiB, so 11,760 leaves about 530 MiB. A card that also drives a screen may not have that. The card writes the same peak as "11.76 GB", which mixes two units.
- **Expect less speed on smaller cards.** The RTX 3090 has more memory bandwidth and computing power than the usual 12 GB cards; no figure is given for them.
- **Reading is still slow.** At 1,474 tokens a second a full context takes about three minutes before the first word (our sum).
- The author measured their own engine, with one run per prompt and greedy output, which favours drafting.
- Agreement with llama.cpp shows that the engine is faithful to the compressed file, not that the file equals the original. The "99.7% quality" is DASLab's result for its file. Finding six facts is an easy test of long context.
- The pack's draft file has 1.65 GB, the size of the version DASLab replaced a day after this card's date.
- The card names `d0rc/Strata` as its upstream, while the Qwen4 pack in this library points to `Niko1221/Strata`. We could not tell how the two are related.

**Mixture of experts or dense?** Dense. Nothing is streamed, so the compressed file must fit on the card.

## Use it
- **Consider** this fork if you have an RTX 30 card with 12 GB or more and want Muse Glimmer 1.5 with a long context.
- **Start** with `IQ3_XXS`: with drafting on 16 GB, without it on 12 GB.
- **Shorten** the context or take `IQ2_XS` on a 12 GB card that also runs your screen.
- **Download** the weights from ISTA-DASLab and Meta directly; they are the same bytes.
- **Compare** with llama.cpp on your own card first, since it supports far more hardware.

## Quotes
> Physical 12 GB and 16 GB cards were not tested directly.

> Not converted or requantized.

## Related
- Compressed files: [by DASLab](https://huggingface.co/ISTA-DASLab/Muse-Glimmer-1.5-30B-GSQ-RCO-GGUF), note `gsq-rco-muse-glimmer-1-5.md`.
- Official files: [Meta's INT4 release](https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B-INT4), note `muse-glimmer-1-5-card.md`.
- Strata with streamed experts: `strata-qwen4-35b.md`. The same model on Blackwell cards: `basalt-muse-glimmer-1-5.md`.
- [Fork of the engine](https://github.com/alesha-pro/Strata/tree/muse-glimmer15-sm86) and [its named upstream](https://github.com/d0rc/Strata).
