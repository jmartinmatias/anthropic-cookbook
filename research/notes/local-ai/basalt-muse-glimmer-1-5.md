---
title: "Muse Glimmer 1.5 30B for Basalt, on Blackwell"
authors: "jesdga (engine and file); weights by Meta Superintelligence Labs"
publisher: Basalt
date: 2026-12-19
url: https://huggingface.co/jesdga/Muse-Glimmer-1.5-Basalt
kind: model card
theme: local-ai
source: loc/basalt-muse-glimmer-1-5
read: full (a short card)
---

# Muse Glimmer 1.5 30B for Basalt, on Blackwell

**In one line:** Meta's official 4-bit Muse Glimmer 1.5 and everything it needs, repacked without loss into one 19.3 GB file for the Basalt engine on the newest NVIDIA cards.

## Abstract
Basalt is a local engine for NVIDIA's Blackwell generation that offers interfaces compatible with OpenAI and Anthropic. This card adds a dense model to it: Meta's Muse Glimmer 1.5 30B, with text, images, video, tools and Meta's own draft model. Nothing was compressed again; the converter compared all 2,931 tensors with Meta's files. Compared with the 16-bit original, the 4-bit model picks the same next word 93.09% of the time over 322,164 tokens. The card states neither speed nor the memory a card must have.

## Problem
Meta publishes the NVFP4 weights and the draft model separately, for the server engines SGLang and vLLM. Someone with a single Blackwell card wants one file and one program. Meta also gives an average loss of 1.3% without naming the tests, so an independent measurement by type of text is useful.

## What they did

### Why this saves memory, without jargon
The saving is Meta's. Each number of the model is stored in 4 binary digits instead of 16, with a shared scale for each small group. The newest NVIDIA cards can calculate directly with such numbers, so they do not have to be unpacked first. Basalt only puts the parts into one container.

### What is in the file
`Muse-Glimmer-1.5-30B-NVFP4.basalt` has 19.3 GB (17.98 GiB) and needs Basalt 0.10.0 or later.

- **Language part:** feed-forward layers, attention, output head and token embedding in NVFP4, with Meta's fixed input scales for the feed-forward layers.
- **Vision part:** a mix of MXFP8, an 8-bit format, and NVFP4; the link to the language part stays at BF16.
- **Draft model:** DFlash 2 in NVFP4, with its convolutions, embedding and head at BF16. It proposes words that the main model checks.
- **Tokenizer and chat format** are included, so no second download is needed.

### Machine needed
An NVIDIA Blackwell card (`sm_120`). The card names no size. By our reading, 17.98 GiB of weights plus conversation memory calls for 24 GB or more, and a 16 GB card is too small. `--kv int8` halves the conversation memory and was used in the test.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Same next word as the BF16 model | 93.09%, KLD 0.0493 | 417 conversations, 322,164 tokens |
| Strongest kinds of text | tools 97.62%, reasoning 97.57%, code 96.15% | same suite |
| Long context | 94.38% | same suite |
| Weakest kinds of text | chat 91.74%, multilingual 91.98% | same suite |
| Perplexity against the original | 1.0707 times | same suite |

KLD measures how far the whole list of likely next words drifts; lower is better. No speed is reported.

## Limits
The author says that the whole distance to the original comes from Meta's rounding, since the file carries Meta's bits.

Our caution: the maker measured with their own suite, on conversations written by the original model. Agreement on the next word is not a task score; a different word is often an equally good one. The figures cannot be compared directly with those of the Qwen4 file (note `basalt-qwen4-35b.md`): that test scored 205,459 tokens, so the text was not the same. Without speed or memory figures, the reader cannot tell what this gains over `vLLM` or llama.cpp.

**Mixture of experts or dense?** Dense. Basalt's division of experts between card and RAM does not apply; the card mentions no way to run the file when it is larger than the graphics memory.

## Use it
- **Consider** it with a Blackwell card of 24 or 32 GB if you want a single file with images and drafting included.
- **Add** `--kv int8`, the setting used in the quality test.
- **Look** at `strata-muse-glimmer-1-5.md` or `gsq-rco-muse-glimmer-1-5.md` for an older card or 12 to 16 GB.
- **Check** chat and other languages yourself, where agreement was lowest.

## Quotes
> The file repacks the release without rounding anything again

> The distance to BF16 is Meta's own NVFP4 rounding

## Related
- Weights: [Meta's NVFP4 release](https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B-NVFP4) and its [draft model](https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B-NVFP4-assistant), note `muse-glimmer-1-5-card.md`.
- Engine: [Basalt](https://github.com/jesdga95/basalt).
- Test data: [basalt-quality-v2](https://huggingface.co/datasets/jesdga/basalt-quality-v2).
