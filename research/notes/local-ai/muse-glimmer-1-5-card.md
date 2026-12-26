---
title: "Muse Glimmer 1.5 Model Card"
authors: "Meta Superintelligence Labs"
publisher: Meta
date: 2026-12
url: https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B
kind: model card
theme: local-ai
source: loc/muse-glimmer-1-5-card
read: full (model card and GETTING_STARTED.md); the linked evaluation report was not in the cache
---

# Muse Glimmer 1.5 Model Card

**In one line:** an open, dense 30B model built for agents that run on your own computer, shipped by Meta in 4-bit files of about 17.4 GB for machines with 24 or 32 GB of memory.

## Abstract
Muse Glimmer 1.5 is Meta's update of a dense 30-billion-parameter model that reads text, images and video and is tuned for coding and multi-step tool use. Meta trained the 4-bit versions to imitate the full model, and reports an average accuracy loss of 1.3% for the NVFP4 format and 2.0% for INT4. On Meta's table it beats four other small open models on most agent tests, including Qwen4-35B-A3B. The licence is Apache 2.0. The card states no speed in tokens per second on any computer, and at release the usual engines still needed draft patches to run it.

## Problem
An assistant that works through many steps on a private machine must be good at using tools, fit in consumer memory and stay fast when the conversation becomes long. The previous version was weak at this: it scored 4.4 on a software repair test where the new one scores 74.1.

## What they did

### Why this fits in less memory, without jargon
Two things take memory: the model itself and its notes on the conversation. Meta shrank both. The model's numbers went from 16 to 4 binary digits, and a copy of the model was then trained to give the same answers with those coarse numbers. For the notes, 39 of the 52 layers only remember the latest 2,048 tokens, so their share stops growing. Only the 13 remaining layers keep the whole conversation.

### The model
- 29.6B parameters including a vision encoder of about 1.8B, 52 layers, knowledge up to 28 February 2026.
- Layers repeat as three local and one global. Each has 32 query heads and 2 key-value heads, which keeps conversation memory small.
- Context of more than 1M tokens. Input is text, image and video; output is text. There is no audio.

### The two 4-bit versions
| | NVFP4 | INT4 |
|---|---|---|
| Made for | NVIDIA Blackwell cards | Apple M5 and later, older NVIDIA, AMD, Intel, plain processors |
| Average accuracy loss, by Meta | 1.3% | 2.0% |
| Conversation memory of global layers | 4 bits, NVFP4 | 4 bits, groups of 32 |
| Conversation memory of local layers | BF16 | BF16 or FP16 |

Both come from **quantization-aware distillation**: the small-number model learns from the BF16 model during training. INT4 uses one scale for 256 weights, a larger group than llama.cpp's usual 32, and rounds activations to 8 bits while running.

### Files
| Repository | Size with draft model | For |
|---|---|---|
| `Muse-Glimmer-1.5-30B-GGUF` | 17.4 GB + 1.9 GB | `llama.cpp`: Macs, AMD, Intel, older NVIDIA, processors |
| `…-NVFP4` plus `-assistant` | 17.4 GB + 1.9 GB | `SGLang` or `vLLM` on Blackwell |
| `…-INT4` plus `-assistant` | 16.0 GB + 1.8 GB | authors of engines and converters |
| `…-ExecuTorch` | varies | Meta's own `muse-inference` |
| `Muse-Glimmer-1.5-30B` | 59.6 GB + 5.5 GB | research and fine-tuning |

The **DFlash-2 drafter** is a small model of about 2.8B parameters that proposes up to 15 or 16 tokens at a time for the large one to check.

### Running it
- **llama.cpp:** draft pull requests 35153 (images and video) and 35154 (mixed conversation memory). Shrink that memory with `-ctk q4_1 -ctv q4_1 --cache-type-k-swa f16 --cache-type-v-swa f16`; CUDA builds need `q4_1-q4_1` added to `-DGGML_CUDA_FA_QUANTS`.
- **SGLang:** pull request 59492, with `--kv-cache-dtype nvfp4` for the small cache.
- **vLLM:** pull request 75696, with `--kv-cache-dtype nvfp4_swa_fp8`.
- **`muse-inference`:** Meta's engine, a local HTTP server with tool calling and several sessions.
- Do not compress the INT4 weights again at smaller group sizes; Meta says this worsens perplexity by about 3%.
- Sampling: temperature 1.0, `top_p` 0.95, `top_k` 64. `reasoning_effort` is `low`, `medium`, `high` or `xhigh` (default); use the upper two for coding and agents.

### Machine needed
Meta aims the 4-bit files at consumer hardware with 24 or 32 GB. With the draft model the GGUF takes 19.3 GB before any conversation (our sum).

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| General index | 34, against 25 for Qwen4-35B-A3B and 20 for Qwen 3.8-27B | Artificial Analysis Intelligence Index 5.0.2 |
| Tokens written per task | 66.2K, against 205.1K for Qwen4-35B-A3B | same source |
| Software repair | 74.1, against 63.0 for Qwen4-35B-A3B | DeepSWE v1.1 |
| Terminal work | 34.9, against 21.2 for Qwen4-35B-A3B | Terminal-Bench 4.1 |
| Automating office tasks | 65.0, against 57.9 for Qwen4-35B-A3B | AutomationBench |
| Using a desktop by screen | 32.1, against 22.4 for Qwen 3.8-27B | OSWorld v2.1 |
| Attacks hidden in tool results that succeed (lower is better) | 1.3, against 6.5 for Qwen4-35B-A3B | Siren AgentDojo, pass@5 |
| Factual reliability | -5.9, against 2.0 for Qwen4-35B-A3B | AA-Omniscience v1.1 |

## Limits
Meta lists errors in long reasoning, untested languages, small quality differences in compressed versions, and safeguards that can be removed by further training. It warns not to expect full speed until engines include the changes.

Our caution: Meta measured its own model, although rows marked AA carry the name of an outside evaluator, Artificial Analysis. The scores belong to the model at `xhigh` effort; the card does not say that the 4-bit files were run on this table, only that they lose 1.3% or 2.0% on average, without naming the tests. "Faster local inference" has no number behind it. The poorer factual score means it should look things up instead of relying on memory.

**Mixture of experts or dense?** Dense. All the weights work on each token, so moving part of them to system memory slows everything. Streaming idle experts needs a mixture of experts and does not help here. A community fork of the Strata engine still runs this model on small budgets, because it uses files compressed enough to fit entirely on the card (note `strata-muse-glimmer-1-5.md`).

## Use it
- **Choose** this model when you have a 24 GB card or a Mac with 32 GB or more and want an agent for coding or tools.
- **Use** the GGUF on Macs and older cards, and NVFP4 only on Blackwell cards.
- **Switch** to the 4-bit cache for global layers when long conversations fill the memory.
- **Take** the smaller files described in `gsq-rco-muse-glimmer-1-5.md` if you have 12 or 16 GB; `strata-muse-glimmer-1-5.md` gives speeds for them, measured on an RTX 3090.
- **Give** it search or documents for factual work.
- **Require** confirmation before actions that cannot be undone, as Meta itself advises.

## Quotes
> Do not expect optimal speed until the upstream changes have landed.

> nvfp4 shows a 1.3% average accuracy loss vs 2.0% for int4

## Related
- Earlier version: [Muse Glimmer 30B paper](https://arxiv.org/abs/2610.24628), note `arxiv-2610.24628.md`.
- [DFlash-2](https://inco.ai/blog/dflash2/) drafting and Meta's [perception encoder](https://arxiv.org/abs/2504.13181).
- Repacked for the Basalt engine, with agreement scores by type of text: `basalt-muse-glimmer-1-5.md`.
- Engine: [muse-inference](https://github.com/meta-models/muse-inference).
