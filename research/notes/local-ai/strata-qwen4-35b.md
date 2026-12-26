---
title: "Qwen4-35B-A3B for Strata"
authors: "strata-engine (Niko1221 and contributors); base model by the Qwen team"
publisher: Strata
date: 2026-12
url: https://huggingface.co/strata-engine/Qwen4-35B-A3B-Strata
kind: model card
theme: local-ai
source: loc/strata-qwen4-35b
read: full
---

# Qwen4-35B-A3B for Strata

**In one line:** Strata starts a 35-billion-parameter model on a 6 GB graphics card or a 16 GB Mac by keeping only the busy parts on the card and the rest in ordinary memory or on the drive.

## Abstract
Strata is a free engine for running large models on home computers. This card offers three compressed copies ("packs") of Qwen4-35B-A3B, from 11.49 GB to 28.08 GB, each of which also needs a lookup table of at least 11.52 GB. All three start on a 6 GB graphics card or a 16 GB Mac, and a bigger card makes them faster. The makers compared each pack's next-word choice with the full model on 36 prompts: the largest agrees 97.6% of the time, the smallest 89.3%. The card gives almost no speed figures, only one for an Apple M5 Max. The method depends on the model being a mixture of experts.

## Problem
A 35B model at its original 16 bits per weight is far too large for a home graphics card. Shrinking it until it all fits costs quality. The usual alternative, leaving part of it in slower memory, makes every word wait for that memory. Owners of gaming PCs and Macs want to choose their own balance of size, speed and quality.

## What they did

### Why this saves memory, without jargon
Think of a workshop with 10,240 specialists, where each word needs only a few of them. Qwen4-35B-A3B is built this way: 35 billion parameters in total, about 3 billion used per word. Strata seats the specialists who are called most often at the front desk (the graphics card), keeps the others in the back room (system RAM) or the warehouse (the drive), and guesses who will be needed next so they can be fetched early. Each specialist is also stored in a compressed form.

### The packs
| Pack | Download | Card it is designed for | Average bits per expert weight |
|---|---|---|---|
| Compact | 11.49 GB | 12 GB | 2.13 |
| Balanced | 22.64 GB | 24 GB | 4.85 |
| Ultra | 28.08 GB | 32 GB | 6.21 |

The original uses 16 bits. Strata 0.2.26 or newer is required.

### What else has to be on the disk
- **Lookup table, compulsory.** `Qwen4-35B-A3B-PLE-Q4.gguf`, 11.52 GB. On a PC with plenty of RAM the engine picks the more precise `PLE-Q8_0` file of 21.76 GB. It never uses graphics memory. So the smallest complete download is about 23 GB, not 11.49 GB (our addition).
- **Draft file, optional.** `MTP.strata`, 0.38 GB. MTP means multi-token prediction: a small helper guesses several words ahead and the full model checks them.
- **Loop, optional.** 0.15 GB, lets the model go over its reasoning a second time.
- **Vision, optional.** 0.89 GB, reads images. The makers have not measured it with these packs.

### For an engineer
- A pack is one `.strata` file holding the shared part of the model, all 10,240 experts and a guide of about 0.16 GiB that predicts which experts to load from RAM or the drive.
- Precision is uneven on purpose. Frequently used experts and the first and last layers get more bits. In Compact, 64.1% of the experts sit at 1.81 bits, 25.2% at 2.19 bits and the rest between 3.19 and 4.19 bits.
- The packs come from quantization-aware training, meaning the model was trained further while already using the coarse numbers, instead of only being rounded afterwards.
- Conversation memory (the KV cache) costs 10,560 bytes per token, about 0.32 GiB for 32K tokens.

### Settings
The Qwen team's recommendations are repeated. With thinking (the default): `temperature` 1.0, `top_p` 0.95, `top_k` 20. Without: 0.7, 0.80, 20 and `presence_penalty` 1.5.

## Results
The makers ran the full model at BF16 (16 bits) and each pack over the same prompts and compared the choice at every token. "Sure word" means the original gave its choice a probability of 90% or more.

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Same next word as the original | Ultra 97.6%, Balanced 96.8%, Compact 89.3% | 36 prompts, 160 tokens each, 5,760 tokens |
| Sure words changed | Ultra 0.04%, Balanced 0.13%, Compact 3.69% | same test |
| Drift of the whole word list (KL, lower is better) | Ultra 0.013379, Balanced 0.026649, Compact 0.213052 | same test |
| Agreement on the hardest prompt | Ultra 91.87%, Balanced 90.62%, Compact 75.62% | worst of the 36 prompts |
| Speed of Compact | 79–80 tokens a second, 51–53 with Loop | Apple M5 Max |

## Limits
The makers say that 36 prompts do not show how the packs behave on every kind of task, that Compact is clearly further from the original, that vision is unmeasured, and that answers come slower when memory is short.

Our caution: the makers measured their own product. Agreement on the next word is not a task score; nothing here says how many coding or maths problems each pack still solves. No speed is given for a 6, 12 or 24 GB graphics card or for a 16 GB Mac, so "it starts" should not be read as "it is pleasant to use". The RAM needed beside a 6 GB card is not stated. The claim that a machine short of memory gives the same answers rests on the makers' own unpublished tests; an independent paper (2612.15161) found that older releases, up to 0.2.6, could change the text when experts were computed on the processor or skipped.

**Mixture of experts or dense?** Everything that lets this start on 6 GB relies on experts that sit idle. A dense model needs every weight for every word, so this streaming does not help it. A community fork of Strata does run the dense Muse Glimmer 1.5, but only because the compressed file fits on the card as a whole (note `strata-muse-glimmer-1-5.md`).

## Use it
- **Choose** Compact for a 12 GB card, Balanced for 24 GB and Ultra for 32 GB; these are the sizes at which the makers say each pack works best.
- **Try** Balanced before Compact on a smaller card if the machine has spare RAM and you can wait, because Compact changes a sure word far more often.
- **Reserve** disk space for the pack and the lookup table together, on a fast drive.
- **Leave** the Loop add-on off at first: in the makers' test quality stayed about the same and answers were about a third slower.
- **Measure** tokens per second and ten of your own tasks on your own machine before building an agent on it, since the card does not provide either for ordinary hardware.

## Quotes
> Less memory than recommended? It still runs.

> Choose it for a small graphics card or a small download, not for the best quality.

> These 36 prompts do not show how the packs behave on every kind of task.

## Related
- Base model: [Qwen/Qwen4-35B-A3B](https://huggingface.co/Qwen/Qwen4-35B-A3B), see the note `qwen4-35b-card.md`.
- Engine: [Strata on GitHub](https://github.com/Niko1221/Strata), MIT licence.
- Independent measurements of older Strata releases: [Expert Tiering on Unified Memory](https://arxiv.org/abs/2612.15161), see `arxiv-2612.15161.md` (our link, not the card's).
