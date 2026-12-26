---
title: "Muse Glimmer 30B: An On-Device Agentic Model"
authors: "Muse Glimmer team, Meta Superintelligence Labs (more than 300 named authors)"
publisher: arXiv
date: 2026-10-23
url: https://arxiv.org/abs/2610.24628
kind: paper
theme: local-ai
source: loc/2610.24628
read: body and appendix A in full; appendix B in part (request format, language tables and worked examples were skimmed); charts have no values in the text
---

# Muse Glimmer 30B: An On-Device Agentic Model

**In one line:** Meta designed a dense 30B model around one limit, 32 GB of graphics memory, trained it to work as an agent, and compressed it to under 20 GB with almost no loss on its own tests.

## Abstract
Muse Glimmer is an open model for assistants that use tools and work through many steps on a private computer. It learned from Muse Spark, Meta's much larger model. Its design keeps the memory of a long conversation small, and its weights shrink from 55.7 GB to about 19.65 GB in the version for 32 GB cards, with average accuracy on 15 tests going from 75.7% to 75.6%. It beats Gemma4-31B on every agent and coding test in its table and trades wins with Qwen3.6-27B. The report claims practical speed on an RTX 5090 but prints no speed at all. A newer version, 1.5, has since been released.

## Problem
Small open models are usually made as general chat models. As agents they call tools wrongly, lose the thread over many steps, or share private information too freely. Agents also have a memory problem of their own: conversations become very long, and the notes the model keeps on them (the KV cache) can outgrow the space left beside the weights.

## What they did

### Why this fits in less memory, without jargon
Two things fill the memory: the model, and its notes on the conversation. For the notes, three of every four layers look back only 2,048 tokens, like a reader who remembers the last few pages; one in four remembers everything. Each layer also keeps very compact notes. For the model, the numbers are rounded from 16 binary digits to between 4 and 6, and a search decides which parts tolerate the coarsest rounding.

### Why dense and not a mixture of experts
Meta trained series of growing test models: one dense, and two mixtures using one in 8 or one in 16 experts. All were sized to fill the same 32 GB. For the same memory and training budget, the dense design used training compute 2 to 2.5 times more efficiently. This says how good a model you get per gigabyte. It does not say which one writes faster, and mixtures usually do.

### The model
- About 29.6B parameters: 25.16B in 52 layers, 1.34B each for input and output tables, 1.8B for the image encoder.
- Text and images in, text out. Context of 128K tokens or more; knowledge up to 4 January 2026.
- 32 query heads share 2 key-value heads of dimension 128. By our arithmetic, 128K tokens of conversation at 16 bits need about 1.8 GB.
- A more compact form of notes (multi-head latent attention) was tried and dropped because long-context scores fell.

### Training
1. **Pre-training by imitation.** For the first 95% the model learned only to match the 256 most likely next tokens of Muse Spark; the last 5% used real text.
2. **Two middle stages** added synthetic reasoning, then tool use, and extended the context from 32K to 128K.
3. **Post-training:** worked examples, then *on-policy distillation* (the small model writes, the large one grades each token), then reinforcement learning. The middle step improved the last one.
4. **Practice worlds.** Invented people with contacts, mail, calendars and files, where an always-on agent handled tasks lasting several simulated days. Bad tool calls were excluded from learning even in successful runs.

### Compression and drafting
- **For 32 GB:** *EvoPress*, an evolutionary search over 418 pieces of the model. It gave 51 pieces 4 bits, 130 pieces 5 bits and 237 pieces 6 bits.
- **For 24 GB:** *Q4KM*, close to llama.cpp's `Q4_K_M` but with larger groups of 128 so that Apple's MLX can use it. It was the smallest of those tested.
- **DFlash drafter:** a five-layer helper that proposes blocks of 16 tokens for the large model to check.

### Machine needed
A 32 GB card for EvoPress, or 24 GB for Q4KM. The target was under 20 GB of language-model weights, leaving room for notes, drafter and image encoder. Nothing smaller is discussed.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Quality after compression, 32 GB version | 75.6%, against 75.7% uncompressed | EvoPress, average of 15 tests |
| Quality after compression, 24 GB version | 74.8% | Q4KM, same tests |
| Quality in NVIDIA's format | 74.4% | NVFP4/MXFP8, same tests |
| Software repair | 76.0, Gemma4-31B 66.6, Qwen3.6-27B 77.2 | SWE-Bench Verified, 500 tasks |
| Terminal work | 51.7, Gemma4-31B 43.4, Qwen3.6-27B 60.7 | TerminalBench 2.1, 89 tasks |
| Tools through MCP | 75.5, Gemma4-31B 54.2, Qwen3.6-27B 62.5 | MCPAtlas, 500 tasks |
| Everyday agent tasks | 47.6, Gemma4-31B 37.6, Qwen3.6-27B 43.2 | WildClawBench, 60 tasks |
| Using a desktop by screen | 65.9, Gemma4-31B 58.5, Qwen3.6-27B 75.6 | OSWorld-Verified, 361 tasks |
| Private facts shared wrongly (lower is better) | 26.4, Gemma4-31B 12.1, Qwen3.6-27B 53.4 | CIMemories |
| Hidden instructions that succeed (lower is better) | 28.4, Gemma4-31B 25.6, Qwen3.6-27B 40.3 | Siren AgentDojo |
| Effect of thinking longer | 74.6 at low, 76.0 at high, 75.3 at xhigh | SWE-Bench Verified |

## Limits
The authors state that video is not a focus, that agent skill drops outside English (from 73.7 to 50.0 in Japanese), and that more thinking makes Hindi and Japanese worse.

Our caution:
- **No speed is given.** "Practical speeds" on an RTX 5090 has no tokens per second behind it, and neither does the drafter. For version 1.5, note `strata-muse-glimmer-1-5.md` has figures from a community engine.
- Meta measured its own model. Some rows come from Artificial Analysis, others from Meta's runs, others from what competitors reported about themselves.
- Compressed versions are compared by one average. The text does not name the 15 tests or show results for each, so a weak spot could be hidden.
- More than one attack in four with hidden instructions succeeded, within up to six attempts. That matters for an agent with access to mail or banking.
- Wins over Qwen3.6-27B are mixed: it is better at terminal work, desktop use and office deliverables.

**Mixture of experts or dense?** Dense. Every weight works on every token, so it should fit entirely in fast memory, and streaming idle experts from the drive does not apply. For version 1.5 there are smaller files that fit a 12 or 16 GB budget as a whole (note `strata-muse-glimmer-1-5.md`).

## Use it
- **Prefer** the newer 1.5 release (`muse-glimmer-1-5-card.md`) for a new installation, and read this paper to understand the design.
- **Pick** the EvoPress file with 32 GB and Q4KM with 24 GB.
- **Set** `Reasoning strength: high` in the system prompt for agent work; `xhigh` writes more and helped with terminal and desktop work, but not with software repair.
- **Use** `low` for simple look-ups, where software repair lost under two points.
- **Require** your approval before the agent sends messages, pays or deletes, given the attack figures.
- **Compare** models at equal memory, not at equal parameter count, as Meta did.

## Quotes
> Our primary design constraint for Muse Glimmer was to operate reliably within a strict 32 GB VRAM envelope

> translation quality is a poor predictor of agentic readiness

## Related
- [Model weights](https://huggingface.co/meta-models/Muse-Glimmer-30B) and Meta's [announcement](https://research.meta.ai/blog/introducing-muse-glimmer-open-agentic-model).
- Next version: `muse-glimmer-1-5-card.md`; smaller files of it: `gsq-rco-muse-glimmer-1-5.md`.
- [Fast on-device agents with ExecuTorch](https://pytorch.org/blog/fast-ondevice-agentic-ai-with-executorch/), the engine used for the Apple version.
- DFlash (Chen et al., 2026) and EvoPress (Sieberling et al., 2025), the drafting and compression methods.
