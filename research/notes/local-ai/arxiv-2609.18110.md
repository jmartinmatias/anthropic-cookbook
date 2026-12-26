---
title: "SSD-LLaMA: SSD-Native Inference for Trillion-Parameter MoE at 1+ Token/s on a Consumer PC"
authors: "Fangzhou Liang, Yibin Shen, Jianmin Hu, Jiayang Xu, Hanchi Gao, Minxian Xu, Zili Meng (Hong Kong University of Science and Technology, WiCi AI and others)"
publisher: arXiv
date: 2026-09-16
url: https://arxiv.org/abs/2609.18110
kind: paper
theme: local-ai
source: loc/2609.18110
read: full; several charts have no values in the text
---

# SSD-LLaMA: SSD-Native Inference for Trillion-Parameter MoE

**In one line:** a gaming PC with an RTX 5090, 32 GB of RAM and a fast drive can run a model of one trillion parameters, at about one token per second.

## Abstract
The largest open models need hundreds of gigabytes even at 4 bits, far beyond the memory of a home PC. SSD-LLaMA leaves the complete set of experts on the drive and brings in only those a token needs, without skipping or replacing any. It repacks each expert into one block, reads many blocks at once, compresses them without loss and keeps the popular ones in graphics memory and RAM. On an RTX 5090 it wrote 1.03 tokens a second with the 1T-parameter Kimi-K2.7-Code and was between 1.35 and 15.61 times as fast as its competitors on three models. That is suited to work left overnight, not to conversation. The paper's own summary and results section disagree about the speed-ups.

## Problem
A mixture-of-experts model calculates with few of its parts per token, but nobody knows beforehand which ones, so all must be within reach. The authors' price list shows why the drive is attractive: storing the 500 GB of Kimi-K2.7-Code would cost about $31,984 in graphics cards, $7,552 in RAM or $340 in drives. Existing engines let the operating system fetch pieces of file on demand. One expert is scattered over several places in the file, so the drive works far below its rated speed and the graphics card waits.

## What they did

### Why this saves memory, without jargon
Think of a mail-order warehouse with more than twenty thousand sealed boxes, one per specialist. Only the boxes named on today's order are fetched. Each box holds everything about one specialist, so a single trip is enough; several couriers run at once; boxes are vacuum-packed to be smaller on the road; and the ones ordered most stay in the shop. The memory needed is that of the shop, not of the warehouse.

### The parts, for an engineer
1. **Expert pack.** An offline step writes the three matrices of each expert (gate, up, down) next to each other in one aligned block, with an index. One direct read (`O_DIRECT`) gets the whole expert.
2. **Many reads at once.** `io_uring`, Linux's interface for parallel input, submits reads in batches. Each expert moves on to the graphics card as soon as it arrives.
3. **Lossless compression.** The 4-bit values are coded with rANS, a form of entropy coding, and unpacked on the graphics card. Every byte is restored exactly. Drive traffic fell from 8.89 to 5.93 GB per token.
4. **Three-level cache.** The most frequently and recently used experts stay in graphics memory, the next group in RAM, the rest on the drive. An expert is kept whole; caching only one of its three matrices was slower.
5. **Who calculates.** The authors tried giving one to six of the selected experts to the processor. Each split was slower than leaving all to the graphics card on their PC.
6. **Prompts.** Tokens that need the same expert are grouped, so that it is loaded only once.

They decided against relying on guesses about the next experts. By their measurement, loading takes so much longer than calculating that prediction hides only about 5% of the delay for GLM-5.2.

### Machine needed
The main test PC has an Intel Ultra5 230F, an RTX 5090 with 32 GB, 16 GB of RAM and a 4 TB drive reading 9 GiB/s. An RTX 5060 Ti with 8 GB of RAM was the smallest set-up mentioned; its speed appears only relative to the main PC, in a chart. The drive must hold the whole model:

| Model | Memory of the 4-bit file | Read by one token |
|---|---|---|
| DeepSeek-V4-Flash | 145.4 GiB | 11.6 GiB |
| GLM-5.2 | 401.0 GiB | 23.4 GiB |
| Kimi-K2.7-Code | 543.6 GiB | 19.7 GiB |

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Writing speed, one trillion parameters | 1.03 tokens a second | Kimi-K2.7-Code, RTX 5090, 32GB RAM |
| Writing speed, 2.8 trillion parameters | 0.465 tokens a second, reading 1.217 | Kimi-K3, questions from MMLU |
| Writing speed against llama.cpp | 1.35 to 3.44 times | three models, prompts from MMLU and Alpaca |
| Writing speed against KTransformers | 1.57 to 15.61 times | same |
| Writing speed against Colibri | 1.78 to 2.09 times | GLM-5.2 only |
| Use of the drive's rated speed | up to 77.7%, best competitor 43.2% | 9 GiB/s drive |
| Effect of the expert pack | 2.6 and 4.1 times | DeepSeek-V4-Flash and Kimi-K2.7-Code |

One more figure stands in the design section. With 22 GiB of experts kept on the card, DeepSeek-V4-Flash needed 148.87 ms per token and found 80.1% of its experts there; without that store it needed 513.95 ms. By our arithmetic that is about 6.7 against 1.9 tokens a second, and the first is the only comfortable speed in the paper.

## Limits
The authors say that they handle only expert weights, not the memory of long conversations or several requests at once. They cite work warning that fetching experts from a drive can use up to 12 times more energy per token than keeping them in fast memory.

Our caution:
- **The figures do not agree.** Summary and conclusion claim 1.52 to 4.19 times for reading and 2.10 to 15.58 for writing. The results section lists 1.06 to 3.61 and 1.35 to 15.61. Use the lower ends.
- **The estimate of drive wear is doubtful.** It divides the drive's rated *write* endurance by the data moved, although the paper itself says nothing is written back. Reading hardly wears a drive.
- One token per second means more than eight minutes for a 512-token answer, and models that think first write far more than that.
- Prompts were short test questions. A coding agent sends tens of thousands of tokens; that case was not measured here. The Tideway paper measured it with its own rebuilt copy of this system.
- The makers measured their own system. No quality test is shown; the method is lossless against the 4-bit file, and that file's loss against the original is not discussed.
- The text gives no address for the code.

**Mixture of experts or dense?** Mixture of experts only.

## Use it
- **Consider** this approach for batch work overnight, when only a very large model is good enough and data must stay at home.
- **Buy** drive speed and RAM before a faster processor; the authors' processor tests brought no gain.
- **Repack** experts into single blocks if you write an engine: this alone raised throughput 2.6 to 4.1 times over the usual file layout.
- **Choose** a model whose popular experts fit on the card, as with DeepSeek-V4-Flash, if you want to wait seconds and not minutes.
- **Avoid** it for interactive agents, and look at Tideway or a 35B model instead.

## Quotes
> SSD-LLaMA executes every selected expert without pruning or substitution.

> No data is written back to SSD because expert weights are immutable

## Related
- [Tideway](https://arxiv.org/abs/2611.14848), note `arxiv-2611.14848.md`, which compares itself with this system.
- [Expert Tiering on Unified Memory](https://arxiv.org/abs/2612.15161), note `arxiv-2612.15161.md`: found that prediction does help on a machine with shared memory.
- KTransformers, Colibri and [llama.cpp](https://github.com/ggml-org/llama.cpp), the systems compared.
