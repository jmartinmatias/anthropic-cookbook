---
title: "Qwen4-35B-A3B"
authors: "Qwen Team, Alibaba Group"
publisher: Qwen
date: 2026-12
url: https://huggingface.co/Qwen/Qwen4-35B-A3B
kind: model card
theme: local-ai
source: loc/qwen4-35b-card
read: full; the benchmark chart is an image whose values are not in the text
---

# Qwen4-35B-A3B

**In one line:** an open model with 35 billion parameters that uses only about 3 billion per token, which is why so many home engines are built around it.

## Abstract
Qwen4-35B-A3B is the first small open member of the Qwen4 family, released under Apache 2.0. It is a mixture of experts: a router picks 8 of 256 small specialist blocks in each layer for every token. It combines two memory-saving kinds of attention and adds a large lookup table that does not need graphics memory. It reads text, images and video and accepts a context of 1,048,576 tokens. The card explains the design and the settings but prints no scores in text, no file size, no memory need and no speed, so a buyer of a home machine has to look at the notes on compressed versions.

## Problem
Long agent tasks fill a model's memory in two ways: with weights and with the record of the conversation. Qwen wanted a model that stays cheap when a task runs for hundreds of thousands of tokens and that thinks at less length without losing quality.

## What they did

### Why this design needs less memory and time, without jargon
Picture a company with a large staff in which any single question is handled by a handful of people. The whole staff must live somewhere, but only those few must be at the counter. That is the mixture of experts. The company also has a very large printed dictionary (20 billion numbers) that can stay on the shelf. And its minutes of the conversation are short, because most layers keep a running summary instead of a full transcript.

### The parts, for an engineer
- **Size:** 35B parameters with 3B active, plus 20B in an n-gram embedding and 2B in a draft module.
- **40 layers**, in ten groups of four. Three use **Gated DeltaNet**, a linear attention that keeps a fixed-size summary. The fourth uses **Qwen Sparse Attention**, in which a small indexer selects at most 512 blocks or 2,048 tokens to look at.
- **Experts:** 256 per layer; 8 chosen by the router and 1 shared by all tokens. Each has an inner width of 512.
- **N-gram embedding:** a table addressed by the last two or three tokens and added at the second layer. Qwen says it improves quality without more computation or accelerator memory.
- **Gated residual:** four parallel branches with a bottleneck rank of 256.
- **MTP (multi-token prediction):** one extra layer that guesses following tokens so that generation is faster. It was replaced on 7 December 2026; the main weights did not change.

### Thinking control
| `reasoning_effort` | Meant for |
|---|---|
| `xhigh` | hard tasks where quality comes first |
| `high` | normal work, the default |
| `low` | quick replies |
| `off` | no thinking, same as `enable_thinking=False` |

`preserve_thinking` is on by default and keeps earlier reasoning in the conversation. The model may skip thinking on an easy question at any level. Qwen warns that low effort can make a multi-step agent task slower overall, because weaker analysis leads to failures and retries.

### Settings
- With thinking: temperature 1.0, `top_p` 0.95, `top_k` 20, no penalties. Without: 0.7, 0.80, 20 and `presence_penalty` 1.5.
- `presence_penalty` between 0 and 2 reduces endless repetition; high values can mix languages.
- For agents, allow up to 262,144 tokens of reasoning and 131,072 tokens of final answer.
- For videos of an hour or more, raise `longest_edge` in `video_preprocessor_config.json` to 469,762,048.
- Use the supplied tokenizer code where possible. The template in `tokenizer-compat/` yields the same text but may yield different token numbers.

### Where it runs
SGLang, vLLM and TokenSpeed for servers; llama.cpp, Ollama, Unsloth, mlx-vlm and LiteRT-LM for local use, besides engines written only for Qwen4.

### Machine needed
Not stated. Other notes give the picture: the compressed-file authors count 69.06 GB for the main weights at 16 bits (`gsq-rco-qwen4-35b.md`), and Strata starts a compressed copy on a 6 GB card or a 16 GB Mac (`strata-qwen4-35b.md`).

## Results
No measurements reported in the text. The card shows a chart with Terminal Bench 4.1, FrontierCode-AA 2.0, AA-Briefcase v1.1, AutomationBench-AA, APEX-Agents v1.1, Work360 and ChartoGraphy; the values are not in the text. Its footnotes say that the first four come from Artificial Analysis, APEX-Agents from the Mercor leaderboard, and that Work360 is Qwen's own test.

## Limits
Qwen gives no section on weaknesses. It notes only that efficiency differs greatly between engines and that a high presence penalty may lower quality slightly.

Our caution: claims such as shorter thinking and better long tasks come without figures here. Another maker's table (note `muse-glimmer-1-5-card.md`) shows this model writing 205.1K tokens per task on an outside index, about three times as many as its rival, which matters on a slow home machine. The card says nothing about quality after compression. "3B active" describes computation, not memory: the whole model still has to be stored in fast memory, system memory or on the drive.

**Mixture of experts or dense?** Mixture of experts. This is the property that lets Strata, Basalt and similar engines keep part of the model in RAM or on the drive. Both engines also have versions for the dense Muse Glimmer 1.5, but there the compressed file has to fit on the card (notes `strata-muse-glimmer-1-5.md` and `basalt-muse-glimmer-1-5.md`).

## Use it
- **Prefer** this model over a dense one of similar size when your graphics card is smaller than the model file, because idle experts can wait in system memory.
- **Keep** the lookup table out of graphics memory; it is read a few rows at a time.
- **Leave** effort at `high` for agents, and test `low` on total task time, not on the time of one reply.
- **Set** generous output limits in the harness, otherwise long reasoning is cut off.
- **Download** files made after 7 December 2026 to get the faster draft layer.

## Quotes
> lower reasoning effort does not always reduce overall task completion time

> the main model weights remain unchanged, so output quality should be unaffected

## Related
- Architecture report cited by the card: "On the Design of Qwen3.8-Next Architecture: Evaluation, Efficiency, and Training Stability", Qwen Team, August 2026.
- Larger sibling: [Qwen4-Max](https://qwen.ai/blog?id=qwen4-max).
- Compressed versions in this library: `strata-qwen4-35b.md`, `basalt-qwen4-35b.md`, `gsq-rco-qwen4-35b.md`.
