---
title: "Tideway: Phase-Aware Tiered Memory Management for MoE Inference on Consumer Devices"
authors: "Yifei Wang, Tsun-yu Yang, Yechen Xu, Hancheng Ye, Qinsi Wang, Baijun Zhou, Tingjun Chen, Hai Li, Danyang Zhuo, Yiran Chen (Duke University)"
publisher: arXiv
date: 2026-11-10
url: https://arxiv.org/abs/2611.14848
kind: paper
theme: local-ai
source: loc/2611.14848
read: full; the main speed charts have no values in the text, only ratios
---

# Tideway: Phase-Aware Tiered Memory Management for MoE Inference on Consumer Devices

**In one line:** treat the graphics card's memory and the computer's RAM as one store without duplicates, and arrange it differently while the model reads a prompt than while it writes an answer.

## Abstract
An agent on a home PC alternates all day between reading long input and writing short output. Engines that keep part of a mixture-of-experts model on the drive handle this badly: reading a prompt sweeps useful experts out of memory, and writing then starts cold. Tideway keeps one shared store across graphics memory and RAM, protects experts that will be needed again, and avoids second copies. With a 32 GB RTX 5090 and 16 to 128 GiB of RAM it finished requests 1.97 times faster on average than the fastest competitor, and the first word came 2.40 times sooner. The code is public. Absolute speeds are only in charts, and the two rival drive-based systems were rebuilt by the authors.

## Problem
Most people do not own hundreds of gigabytes of RAM. The authors collected four sets of data: 99% of Steam users' machines have 16 to 64 GiB, and even among owners of an RTX 5090 this range covers 64–84%. A PC with 256 GiB was quoted at about $26k. A model such as DeepSeek-V4-Flash needs 155 GiB, so part of it must stay on the drive.

They then found two causes of slowness. First, a prompt is read in chunks and each chunk uses almost every expert. With the usual rule of discarding what was used longest ago, the end of the model pushes out the beginning just before it is needed again; 86–99% of the experts came from the drive although RAM could hold 44% of them. Second, the graphics unit normally replays a recorded list of commands, but a missing expert breaks the recording, and the processor must issue commands one by one.

## What they did

### Why this saves memory, without jargon
Imagine two shelves, a small one beside the desk and a larger one across the room, and an archive in the cellar. Others put a copy of each popular book on both shelves. Tideway keeps mostly one copy, so the two shelves together hold more different books and fewer trips to the cellar are needed. When a long text must be read from start to finish, it nails the useful books to the shelf and passes the rest through a small free space, instead of clearing the shelf each time.

### The memory manager
- **One pool.** A *residency table* records for each expert whether it is on the card, in RAM, in both, or only on the drive.
- **Two layouts.** While reading a prompt, part of the card becomes a double buffer (one half is computed on while the other is filled), and experts in RAM are *anchored*, that is, protected. Only a small streaming window changes. While writing, the borrowed space goes back to storing experts.
- **Removing duplicates.** When an expert moves from RAM to the card, its RAM copy is marked as replaceable and is the first to go. A few very popular experts may stay in both places.
- **Saving the evicted.** If the card discards an expert that has no other copy, it is sent back to RAM when there is a free or replaceable place. That direction of the connection is nearly idle.

### The execution engine
- **Prompt reading** overlaps the loading of the next layer with the calculation of the current one, in chunks of 8K tokens.
- **Writing** cuts each layer into three recorded pieces (attention, router, experts). The processor steps in between them to fetch a missing expert, and the recordings stay valid because experts always sit in numbered slots.

Tideway is about 11.8K lines of Python and C with graphics code in Triton and CuTe DSL. It does not change the calculation, so it can be combined with compression or drafting.

### Machine needed
Tests ran on a PC with an RTX 5090 (32 GB), PCIe 5.0, a 32-core AMD processor and a WD_BLACK SN850X drive reading 6.8 GB/s. The machine had 251 GiB of RAM, limited to 16–128 GiB. Smaller graphics cards were not tested. Models: Gemma4-26B-A4B and Qwen3.6-35B-A3B at 16 bits, and DeepSeek-V4-Flash at 4 bits.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Time to finish a request | 1.97 times faster on average, from 1.13 to 3.18 | 270 combinations of input, output and RAM, three models |
| The same for coding agents | 1.20 to 3.14 times | eight recorded sessions from TraceLab |
| Time to the first word | 2.40 times faster on average, from 1.15 to 9.04 | the fixed combinations of input and output |
| Writing speed | 1.61 times on average, from 1.20 to 2.28 | the fixed combinations of input and output |
| When everything fits in memory | 1.13 to 1.58 times | largest RAM setting |
| Share of experts read from the drive during a prompt | 52%, against 86–99% for others | DeepSeek-V4-Flash, 64 GiB RAM, 32K prompt |
| Contribution of each part | memory manager 1.23, loading ahead 1.36, recorded pieces 1.36, together 2.28 | same model, 32K input, 1K output |
| Extra graphics memory for bookkeeping | under 3% of 32 GB | same machine |

All ratios are against the fastest of FreeToken, llama.cpp, SSD-LLaMA and FlashMoE.

## Limits
The authors say that conversation memory is reserved first, so a growing context leaves less room for experts, and that several sessions at once are future work.

Our caution:
- **No tokens per second in the text.** The reader learns that it is faster than others but not whether it is fast enough.
- The makers measured their own system. SSD-LLaMA and FlashMoE were rebuilt on top of another engine because their code was not public; a rebuilt rival may be slower than the original. FreeToken had to be extended to use the drive at all.
- One graphics card, and the most capable consumer one. On an 8 or 12 GB card the double buffer and the experts would compete for much less space.
- RAM was limited by software on a 251 GiB machine with 32 processor cores.
- No check of output quality is described, except that recorded and normal calculation agree during warm-up. Since weights are not altered, loss should come only from the 4-bit file.

**Mixture of experts or dense?** Mixture of experts only. With a dense model there are no idle experts to leave behind.

## Use it
- **Look** at time to first word, not only at writing speed, when you choose an engine for an agent; each tool result triggers another round of reading.
- **Prefer** engines that hold an expert either on the card or in RAM when card plus RAM is just short of the model size.
- **Set** the prompt chunk to 8K tokens where the engine allows it and memory suffices; all engines tested became faster from 1K to 8K.
- **Try** the published code if you own a 32 GB NVIDIA card and 32 to 64 GiB of RAM.
- **Keep** the agent's context short, because it takes space from the experts.

## Quotes
> Our core insight is to manage host RAM and GPU VRAM as a unified memory pool.

> Even owners of the top consumer GPU stop at 64 GiB.

## Related
- [Source code](https://github.com/Afterglow231/Tideway).
- [SSD-LLaMA](https://arxiv.org/abs/2609.18110), note `arxiv-2609.18110.md`, and FlashMoE ([arXiv 2601.17063](https://arxiv.org/abs/2601.17063)), both compared here.
- TraceLab ([arXiv 2606.30560](https://arxiv.org/abs/2606.30560)), recorded sessions of coding agents.
- [llama.cpp](https://github.com/ggml-org/llama.cpp) and FreeToken, the engines compared.
