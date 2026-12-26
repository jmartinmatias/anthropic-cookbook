---
title: "Run Gemma 4 faster on desktop with new LiteRT accelerators"
authors: "Marissa Ikonomidis, Jingjiang Li, Matt Kreileder"
publisher: Google
date: 2026-12-17
url: https://developers.googleblog.com/run-gemma-4-faster-on-desktop-with-new-litert-accelerators/
kind: article
theme: local-ai
source: gg/run-gemma-4-faster-on-desktop-with-new-litert-accelerators
read: full (the four charts and three videos are not in the text; only the values repeated in the text are used)
---

# Run Gemma 4 faster on desktop with new LiteRT accelerators

**In one line:** Google's engine LiteRT now reaches the fast parts of NVIDIA, Apple and Intel computers, so a 16 GB graphics card can run a 26B Gemma 4 with a long document, and laptops can run smaller ones with far less energy.

## Abstract
LiteRT is Google's engine for running models on your own device. This article adds three backends, meaning parts that talk to a certain chip: NVIDIA graphics cards, Apple's Neural Engine and Intel's NPU. An NPU is a small, economical chip for AI inside a laptop. On an RTX 5080 the 26B model read a 64,000-token prompt in 9.0 seconds, against 15.1 for llama.cpp, a widely used free engine. On the MacBook and the Intel laptop the comparison is only with Google's own older backend, and the main gain is lower energy use. All numbers are Google's own. The text gives one prompt length per machine and no test of answer quality.

## Problem
A model on your own computer works offline, keeps data private and has no price per word. But long prompts take long to read, laptops lose battery, and an app maker had to adapt the model to every chip.

## What they did

### Which model on which machine
| Model | Machine in the test | Suggested for |
|---|---|---|
| Gemma 4 26B-A4B | GeForce RTX 5080, 16 GB of graphics memory; Surface Laptop Ultra with RTX Spark | Coding with long context |
| Gemma 4 12B | Intel Core Ultra 9 386H, on the NPU | Dictation and rewriting, long texts |
| Gemma 4 E2B | MacBook Pro M4 Pro, 48 GB, on the Neural Engine | Summaries in the background |

The 26B and E2B files are 4-bit and were trained for it (quantization-aware training, QAT). The format of the 12B file is not given. The 26B model is a mixture of experts: only some of its parts work on each word.

### How a 26B model fits on a 16 GB card
The experts take about 11.6 GB. LiteRT keeps the conversation memory (the KV cache) on the card and reads the parts that do not fit from the computer's ordinary memory. One setting turns this on. A context of 128k or 256k tokens needs at least 20 GiB of free ordinary memory.

### For an engineer
- **NVIDIA:** TensorRT RTX 1.7 compiles the model for the card at the first start and stores the result. Google adds its own CUDA code for attention and for choosing experts.
- **Apple:** Core AI adapts the model at the first start. Attention is computed in blocks, so that long prompts stay fast.
- **Intel:** OpenVINO runs the supported parts, and the processor takes the rest. One file holds several context lengths, and the smallest that fits is chosen.

### Where to start
The LiteRT-LM command line, converted models in the LiteRT community on Hugging Face, and the sample apps Foresight (meetings) and Eloquent (dictation). In the Antigravity SDK, Google's kit for coding agents, the NVIDIA backend must be switched on.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Reading a 64k prompt | 7,157 tokens a second; first word after 9.0 s, llama.cpp 15.1 s | 26B-A4B, RTX 5080, Windows 11 |
| Writing | 159.8 tokens a second, llama.cpp 108.2 | same |
| Reading a 32k prompt | 3,687 tokens a second; first word after 8.6 s, llama.cpp 14.8 s | 26B-A4B, Surface Laptop Ultra |
| Writing | 72.7 tokens a second; llama.cpp value not in the text | same |
| Summary of 16,000 tokens in 128 | 1.5x faster, 13.2x less energy than LiteRT on the graphics unit; seconds not in the text | E2B, MacBook Pro M4 Pro |
| Reading a 32,640-token prompt | 332.5 tokens a second | 12B, Intel NPU, mean of 3 runs |
| Writing | 11.8 tokens a second; about 1.3x faster at roughly half the energy of LiteRT on the graphics unit | same |

At 332.5 tokens a second, the Intel laptop needs about 98 seconds to read that prompt (our arithmetic).

## Limits
The authors say that results vary, that the Intel comparison is not with the best possible graphics speed, and that all tests ran without the draft helper that guesses words ahead (MTP).

Our caution: Google measured its own engine.
- **"Faster" has two meanings.** On NVIDIA the rival is llama.cpp. On Apple and Intel it is Google's own graphics backend, so nothing shows that LiteRT beats other engines there.
- **The files differ.** LiteRT and llama.cpp used different 4-bit versions of the model, and quality was not compared.
- **The first start is not counted.** The NVIDIA runs used a stored compilation, and the Intel figures leave compiling out. How long it takes is not said.
- Each NVIDIA bar is the mean of one run's repetitions, without a spread. Reading speed on the Intel graphics unit is not in the text, so a gain there cannot be claimed.
- Download sizes and the smallest amount of memory for the 12B and E2B models are missing.

## Use it
- **With a 16 GB NVIDIA card**, try the 26B model for coding or long documents, and have 20 GiB of ordinary memory free before you go beyond 64k.
- **With a recent Mac or Intel laptop**, use the small models for summaries and dictation while you work, because the graphics unit stays free.
- **Do not plan a long-running agent on the Intel NPU.** More than a minute to read a long prompt is fine for one summary and tiring for many steps.
- **With any other computer**, expect no gain from this release. LiteRT still runs on the processor or graphics unit, but no speeds are given.
- **Compare with your present engine** on ten of your own tasks, for speed and for correct answers.

## Quotes
> The backend also supports 256k context on this 16 GB VRAM card.

> Performance varies by configuration

## Related
- [Qwen4-35B-A3B for Strata](strata-qwen4-35b.md) uses the same idea, experts partly outside the card, down to 6 GB cards.
- [Local models on a consumer Mac](arxiv-2612.39960.md) measured what is missing here, correct answers, and found the same weakness with long documents.
- [Tideway](arxiv-2611.14848.md) also treats reading and writing as separate phases, for models larger than the card.
