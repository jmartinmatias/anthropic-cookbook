---
title: "Local Large Language Models on a Consumer Mac Approach Cloud Accuracy but Lag on Long Contexts"
authors: "Sarvardin Arman, Adiyet Yerlanuly (Kazakh-British Technical University)"
publisher: arXiv
date: 2026-12-23
url: https://arxiv.org/abs/2612.39960
kind: paper
theme: local-ai
source: loc/2612.39960
read: full
---

# Local Large Language Models on a Consumer Mac Approach Cloud Accuracy

**In one line:** on a 48 GB Mac, a 4-bit mixture-of-experts model solved 55 of 56 short tasks, as many as good cloud models, but needed over a minute to answer about a long document.

## Abstract
Two researchers set up a private model server on an ordinary Mac and sent it the same 57 tasks as seven models in the cloud. A 4-bit mixture-of-experts model gave correct answers to 55 of 56 graded tasks; the best cloud models reached 56. The Mac began to answer sooner, in 0.19 to 0.35 seconds, but wrote more slowly. The real gap appeared with a document of 32,000 tokens: 70 to 89 seconds locally against 2.0 to 3.7 seconds in the cloud. A first trial showed that a mixture-of-experts model writes six times faster than a dense model on this machine. The tasks were easy and each ran once.

## Problem
Studies of compression, memory use and home hardware each use their own machine and tests. Someone deciding between a private machine and a paid service could not find both measured on the same requests, with accuracy, waiting time, long documents and cost side by side.

## What they did

### The machine and the server
- Apple M4 Pro with 48 GB of unified memory, shared by processor and graphics unit; about 36 GB of it is usable by the graphics unit. Memory speed is 273 GB/s.
- Apple's **MLX** framework with the packages `mlx_lm` (text) and `mlx_vlm` (images). The server listens only on `127.0.0.1:8080` and speaks the OpenAI format, so an existing program needs only a new address. The macOS service manager `launchd` starts it at boot.
- Two lessons from daily use. Several very long prompts at once filled the memory and crashed the server, so long prompts now wait in a queue and run one at a time. Coding agents needed a request timeout of 6 hours, and the conversation log is compressed at roughly 57,000 tokens.

### Why one model writes faster than the other
**For everyone:** to write one word, the computer must read every active number of the model from memory. A dense model reads all its numbers each time. A mixture of experts reads only the few specialists chosen for that word. Fewer numbers to read means more words per second.

**For an engineer:** the upper limit on speed is memory bandwidth divided by the bytes read per token. A dense 27B model at 4 bits reads about 15.6 GB per token, so 273 GB/s allows at most about 17.5 tokens a second. The real run reached 78% of that. Reading a prompt is different: it is limited by computing power, not by memory speed, and there a laptop chip is far behind a data centre.

Note that this saves **time**, not memory. The mixture-of-experts model needed more memory in the trial because all 35B parameters are loaded.

### The comparison
1. **Trial:** a dense 27B model against a 35B-A3B model (35B in total, about 3B active), both at 4 bits, on 16 starter tasks.
2. **Main study:** three local set-ups, all 4-bit mixtures of experts: Qwen3.6 35B-A3B Heretic (a community version with refusals removed), the same with thinking, and Ornith-1.5 35B-A3B.
3. **Cloud side:** Claude Opus 5.5, Sonnet 5.5 and Haiku 5.5, GPT-6 Astra and Luna, DeepSeek V4.1 Flash, and Qwen3.6 35B-A3B at full precision, called through OpenRouter.

The 57 tasks (`suite_v2`) imitate known tests: maths, knowledge, instructions, code, tool calls, false refusals, data extraction, and finding one fact in texts of 4k, 16k and 32k tokens. A program checks 56 of them. Temperature was 0, and the main run took place on 30 October 2026.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Writing speed, dense against mixture | 13.7 against 83.7 tokens a second | 27B and 35B-A3B at 4 bits, trial |
| Reading an 8k prompt | 145 s against 10.3 s | same trial |
| Reading a 32k prompt | 464 s against 55.6 s | same trial |
| Peak memory with a 32k prompt | 26.6 GB against 31.3 GB | same trial |
| Correct answers, local | Heretic 55, with thinking 55, Ornith 52 | 56 graded tasks, one run |
| Correct answers, cloud | 56 for Claude Opus 5.5 and GPT-6 Astra, 54 or 55 for the others | same tasks |
| Time to the first word | 0.19–0.35 s local, 0.86–2.30 s cloud | same tasks |
| Writing speed, main study | 57 to 71 tokens a second local, 89–345 cloud | same tasks |
| Question about a 32k document | 70–89 s local, 2.0–3.7 s cloud | same tasks |
| Cost of all cloud runs | $1.81 | seven models, 57 tasks each |

Thinking mode raised the total time of the Heretic run from 279 to 1,420 seconds without a better score.

## Limits
The authors say that each task ran once, that a difference of one task is noise, and that the tasks are too easy to rank strong models. Heretic has different weights from the hosted Qwen model, so 55 against 54 does not prove that 4-bit compression is harmless. The trial and the main study used different models, which explains the different speeds. One person used one machine; electricity was not measured.

Our caution: "approach cloud accuracy" holds for short, simple tasks only. The three document tests hide a single fact, which is much easier than reasoning over a document. The paper names no storage size for the models. Several statements of suitability, for instance for clinics and law firms, go beyond what 57 small tasks can show. No long agent task was scored, although the authors run agents on the machine.

**Mixture of experts or dense?** Both run on this Mac. The dense one is six times slower at the same score on 14 tasks.

## Use it
- **Pick** a mixture-of-experts model for a Mac with 48 GB when speed matters; at 31.3 GB peak it does not leave room on a 32 GB Mac at this compression and context.
- **Queue** long prompts one at a time in the harness, since parallel ones crashed the server.
- **Shorten** the conversation regularly; at about a minute per 32,000 tokens, each full rereading is costly for an agent.
- **Keep** the beginning of the prompt unchanged so that the server can reuse it, where the engine supports that (our suggestion, not tested in the paper).
- **Route** short private work and overnight batches to the Mac, and long, non-confidential documents to the cloud.
- **Turn** thinking off for simple tasks.

## Quotes
> A one-task difference is therefore within the noise of a single run

> Long documents were by far the Achilles heel of the local system

## Related
- [MLX](https://github.com/ml-explore/mlx) and [OpenRouter](https://openrouter.ai).
- Giedra and co-authors, "Benchmarking large language model inference on limited-resource edge systems", 2026: speed must be weighed against memory and energy.
- AWQ and SmoothQuant, two methods for storing models in 4 and 8 bits.
