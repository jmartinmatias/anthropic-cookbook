---
title: "Loyal 6GB"
authors: "Loyal AI"
publisher: Loyal AI
date: 2026-12
url: https://huggingface.co/LoyalAI/loyal-6gb
kind: model card
theme: local-ai
source: loc/loyal-6gb
read: full
---

# Loyal 6GB

**In one line:** a dense 27-billion-parameter assistant squeezed into one 6.16 GB file by storing almost every weight as minus one, zero or plus one.

## Abstract
Loyal AI offers a compressed and further trained version of Qwen3.8-27B for personal assistants that run on a laptop. Nearly all weights take one of three values, which makes the file 8.7 times smaller than the 53.8 GB original. The maker reports scores equal to or above the 16-bit original on six tests of instruction following and tool use. It gives no speed on any machine and no scores for maths, coding or general knowledge. The file only runs in a patched build of llama.cpp, a widely used free engine for local models. The maker calls it a first checkpoint that is still being trained.

## Problem
A dense model of this size uses all its weights for every word. It cannot leave idle parts on the drive as a mixture-of-experts model can, so the only way to fit it beside other programs on a laptop is to make each weight much smaller. Ordinary rounding to so few levels usually ruins a model.

## What they did

### Why this saves memory, without jargon
A normal model stores each of its 27 billion numbers with 16 binary digits. Here a number may only be minus one, zero or plus one. Three choices need less than two binary digits, so the file shrinks by almost nine times. It resembles replacing a dimmer switch with a switch that has three positions: each one is crude, and billions of them together can still do the work if the model is adapted to it.

### For an engineer
- `loyal-6gb.gguf` is almost entirely three-valued: the decoder takes 5.13 GB in the llama.cpp format `TQ1_0`. Two parts are stored less coarsely, the output head at 0.55 GB (`Q3_K`) and the table that turns tokens into vectors at 0.42 GB (`Q2_K`).
- The architecture is that of Qwen3.8-27B, which mixes linear attention and full attention. The model has 26.90B parameters and a context of 262,144 tokens.
- The three-valued weights are stored in a **rotated basis**: the numbers were mixed by a mathematical transform before rounding, and the engine must apply the matching transform. Standard llama.cpp does not.
- The repository therefore ships `runtime/llama-cpp-base-commit.txt` (the exact version to check out) and `runtime/llama-cpp-explicit-post.patch` (the change to apply before compiling).
- The card does not describe the training that made the weights ternary or the data used.

### Running it
- `llama-server` serves a chat page and an OpenAI-compatible interface on port 8080 of your own machine. `--jinja` turns on the built-in chat template, which tool calls need.
- With an NVIDIA card, compile with `-DGGML_CUDA=ON` and use `--gpu-layers 99`. For processor only, leave that option out and use `--gpu-layers 0`.
- `--ctx-size` sets the conversation length. The sample command asks for the full 262,144 tokens; the card says to lower it if the conversation memory does not fit, because the 6.16 GB covers weights only.
- Sampling: temperature 1.0, top-p 0.95, top-k 20, min-p 0. For conversations with tool calls, a **presence penalty** of 1.5, which discourages the model from reusing words. If it starts altering names, identifiers or code that must be repeated exactly, lower the value toward 0.
- Thinking is on by default and can be turned off per request with `enable_thinking: false` in `chat_template_kwargs`.

### Machine needed
The maker says "a laptop next to your other apps" without naming a minimum. By our reading, 6.16 GB of weights plus conversation memory does not fit on a 6 GB graphics card; an 8 GB card with a short context, or a computer with 16 GB of RAM, is a more realistic starting point.

## Results
Loyal AI's own table. Bonsai 2.5 27B is another three-valued model built on the same original.

| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Following instructions | Loyal 91.8, Bonsai 90.8, original 91.3 | IFEval |
| Following unfamiliar rules | Loyal 75.9, Bonsai 71.0, original 71.0 | IFBench |
| Solving a user's problem in conversation | Loyal 82.4, Bonsai 82.0, original 80.6 | τ²-bench |
| Calling tools | Loyal 76.2, Bonsai 72.6, original 71.2 | BFCL v3 |
| Tools and memory | Loyal 75.0, Bonsai 67.2, original 70.8 | BFCL v4 |
| Completing tasks | Loyal 84.2, Bonsai 73.9, original 72.8 | τ³-bench |
| Weakest part of the tool test | 53.0 in conversations of several turns | BFCL v4, multi-turn |

No speed is reported.

## Limits
The maker states that training is not finished and that the τ²-bench run used the three-valued weights expanded back to 16 bits, not the published file in the published engine.

Our caution: the maker measured its own model, with no sample sizes, number of runs or error margins. Scores above the full-size original mean the model received extra training for these skills; they do not show that compression is free. Maths, coding, knowledge and long documents are missing, and those are where severe compression would be expected to hurt. The multi-turn score of 53.0 matters for anyone planning long agent sessions. There is no speed, on any hardware. A model that needs one specific llama.cpp version plus a patch will not receive later fixes automatically.

**Mixture of experts or dense?** Dense. All weights are used for every word, so the saving comes only from smaller numbers, not from idle experts left on the drive. The whole file has to be in fast memory to run at a useful speed.

## Use it
- **Try** it for a private assistant that follows instructions and calls tools on a machine with 8 to 16 GB of memory.
- **Start** with a context of 8,000 to 32,000 tokens and raise it while watching memory, rather than copying the full-length setting from the sample command.
- **Test** exact repetition of names, file paths and identifiers with the presence penalty at 1.5, and reduce it if they change.
- **Check** coding, maths and factual questions on your own examples first, because the card is silent on them.
- **Read** the patch before compiling, and keep this build separate from your normal llama.cpp.

## Quotes
> This is the first checkpoint of Loyal 6GB. We are still training it.

> Almost every weight is stored as -1, 0 or +1

## Related
- Original model: Qwen3.8-27B by the Qwen team, Apache 2.0.
- Compared with: Bonsai 2.5 27B, another ternary model.
- Tests used: [τ²-bench](https://github.com/sierra-research/tau2-bench/tree/v0.2.0) and [τ³-bench](https://github.com/sierra-research/tau2-bench/tree/v1.0.1).
