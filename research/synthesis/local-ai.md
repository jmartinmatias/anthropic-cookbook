# Local AI: running bigger models in less memory

As of 2026-12-26. Read in full: 9 arXiv papers, 9 model cards from Hugging Face
and 1 article from Google.
Each link opens our note, which links to the original.

## Short answer

Two different ideas make big models fit on small machines, and they add up:

1. **Streaming.** Some models are a *mixture of experts*: only a few parts work on each word.
   The busy parts stay on the graphics card and the idle ones wait in RAM or on the drive.
   **Strata** is the best-known engine for this.
2. **Smarter compression.** Each part of the model gets as many bits as it needs, about 3 on
   average instead of 16. **GSQ-RCO** is the strongest example we read. It works on any model
   type and gives ordinary files for llama.cpp.

So the framework to look at first is **Strata**, and the files to look at first are **GSQ-RCO**.

| Model | Type | What saves the memory |
|---|---|---|
| Qwen4-35B-A3B | Mixture of experts | Streaming and compression |
| Muse Glimmer 1.5 30B | Dense: every part works on every word | Compression only, so the whole file must fit on the card. A [community version of Strata](../notes/local-ai/strata-muse-glimmer-1-5.md) runs it that way, about twice as fast as llama.cpp with drafting on and 1.3 times without, in its maker's test |

## What to run on what

Sizes are what goes on the graphics card. Qwen4 also needs a lookup table of 11 to 41 GB in
RAM or on a fast drive. "Kept" compares with the uncompressed model, in the makers' own tests.

| Memory | First choice | Kept | Watch out |
|---|---|---|---|
| 6 to 8 GB | Qwen4-35B with [Strata](../notes/local-ai/strata-qwen4-35b.md), Compact pack | 89.3% same next word | It starts on 6 GB. Nobody states the speed there |
| 12 GB | Muse Glimmer 1.5 [`IQ3_XXS`](../notes/local-ai/gsq-rco-muse-glimmer-1-5.md), 9.94 GB | 99.7% of the task average | Tight: with a 256K context it peaked at 11,760 MiB of the card's 12,288, at 54.9 tokens a second |
| 16 GB | The same file plus its drafter, or Qwen4 [`IQ3_XXS`](../notes/local-ai/gsq-rco-qwen4-35b.md), 14.03 GB | 99.7%, or 76.08 against 75.91 | Muse Glimmer: 14,102 MiB with a 256K context, 210.9 tokens a second. The Qwen4 file leaves little room for a long conversation |
| 24 GB | Muse Glimmer 1.5 in [Meta's own 4-bit files](../notes/local-ai/muse-glimmer-1-5-card.md), 17.4 GB, or Strata's Balanced pack, 22.64 GB | 1.3% or 2.0% lost on average, or 96.8% same next word | Meta doesn't name the tests behind its average |
| 32 GB | Qwen4 with [Basalt](../notes/local-ai/basalt-qwen4-35b.md) on a recent NVIDIA card | 93.67% same next word | Fastest by far: 312 tokens a second without drafting |
| Mac, 48 GB | A 4-bit mixture of experts | 55 of 56 short tasks solved | A 32,000-token document takes [70 to 89 seconds](../notes/local-ai/arxiv-2612.39960.md) before the answer |

"Same next word" and "task average" are different yardsticks, so don't compare one with the other.
The Muse Glimmer speeds for 12 and 16 GB come from a 24 GB RTX 3090 held to that limit, using the
Strata fork. A real 12 or 16 GB card will probably be slower.

**A third choice for a real 16 GB card:** Gemma 4 26B with Google's engine [LiteRT](../notes/local-ai/run-gemma-4-faster-on-desktop-with-new-litert-accelerators.md). On an RTX 5080
it gave the first word of an answer to a 64,000-token prompt after 9.0 seconds, against 15.1 for llama.cpp.
That makes it worth trying for agents, which read a lot. Quality wasn't compared, and Google measured itself.
Above 64,000 tokens, keep at least 20 GB of ordinary memory free.

**Between the two models:** on Meta's own card, Muse Glimmer 1.5 beats Qwen4-35B as an agent
(34 against 25 on an outside index) and writes a third as many tokens per task. It is worse at
facts from memory (-5.9 against 2.0), so give it search or documents
([card](../notes/local-ai/muse-glimmer-1-5-card.md)).

## The three names you will meet

| | Strata | GSQ-RCO | Basalt |
|---|---|---|---|
| What it is | An engine with its own packs | A way to compress, delivered as normal files | An engine with its own files |
| Hardware | Graphics cards from 6 GB and Macs from 16 GB | Anything llama.cpp runs on | Recent NVIDIA cards only (Blackwell) |
| Qwen4-35B | Official packs | 8 sizes, 11.88 to 19.42 GB | Official, plus community files for small cards |
| Muse Glimmer 1.5 | Community versions only, for RTX 30 cards | 4 sizes, 8.30 to 10.75 GB | [Official](../notes/local-ai/basalt-muse-glimmer-1-5.md), one file of 19.3 GB |
| Best evidence | Agreement with the original on 36 prompts | Five tests, including agent work | Agreement on 417 conversations |

## What the tests show

| Finding | Evidence | How strong |
|---|---|---|
| About 3 bits per weight is the sweet spot | Losses within noise from 3.0 bits (Muse Glimmer) and 3.25 bits (Qwen4). At 2.5 bits Muse Glimmer keeps 95.9% ([1](../notes/local-ai/gsq-rco-muse-glimmer-1-5.md), [2](../notes/local-ai/gsq-rco-qwen4-35b.md)) | Fair. The lab tested its own files, on real tasks |
| Streaming works far beyond a home card | One trillion parameters on a gaming PC, at 1.03 tokens a second ([SSD-LLaMA](../notes/local-ai/arxiv-2609.18110.md)) | Fair. It runs, but too slowly for agents |
| Careful rounding beats ordinary files below 4 bits | A 2-bit file went from 50.03 to 56.28, where the original has 65.16 ([GSQ](../notes/local-ai/arxiv-2604.18556.md)). Spreading the bits by search saves the makers time more than it adds quality ([RCO](../notes/local-ai/arxiv-2605.00649.md)) | Fair. One run per setting |
| Newer engines still find large gains | 1.97 times faster than the best rival on average ([Tideway](../notes/local-ai/arxiv-2611.14848.md)). 30.0 against 11.6 tokens a second for an older Strata ([DGX Spark](../notes/local-ai/arxiv-2612.15161.md)) | Fair. Makers' tests on top hardware |
| Google's engine beats llama.cpp on a new NVIDIA card | Writing 159.8 against 108.2 tokens a second after a 64,000-token prompt ([LiteRT](../notes/local-ai/run-gemma-4-faster-on-desktop-with-new-litert-accelerators.md)) | Fair. The maker's own test, with different 4-bit files. On Apple and Intel it is only compared with Google's older version |
| Dense models suffer when they don't fit | A method for exactly this case doubles llama.cpp's speed but gives no absolute figure ([AdapLLM](../notes/local-ai/arxiv-2612.22987.md)) | Weak. A 4-bit file that fits is usually the better answer |
| A local model can match the cloud on short tasks | 55 of 56, against 54 to 56 for cloud models ([Mac study](../notes/local-ai/arxiv-2612.39960.md)) | Fair. One run, and the tasks were easy |

## Before you use one for agents

1. **Look at reading speed, not writing speed.** An agent re-reads long files and histories. That
   is where local machines are slowest, and most cards don't mention it.
2. **One request at a time.** Engines that stream from a drive slow down when several agents share
   them. Only [APRO-MoE](../notes/local-ai/arxiv-2612.16084.md) was built for that, on a server.
3. **Stay near 3 bits or above.** Below that, multi-step work suffers first. The smallest dense
   file we read, [Loyal](../notes/local-ai/loyal-6gb.md) at 6.16 GB, scored 53.0 on tool use over several turns.
4. **Keep the limits outside the model.** Hidden instructions still got through in 28.4% of cases
   with the [first Muse Glimmer](../notes/local-ai/arxiv-2610.24628.md). Meta reports 1.3% for version 1.5.
5. **Test your own task** on two sizes before settling. Ten real jobs tell you more than any table here.

## What nobody has shown

- **Speed on real 6, 8 and 12 GB cards.** The only figures for 12 GB are the simulated ones above. For 16 GB there is
  one maker's test with one model ([LiteRT](../notes/local-ai/run-gemma-4-faster-on-desktop-with-new-litert-accelerators.md)).
- **A comparison by an outsider** of Strata, Basalt and llama.cpp on the same machine and model.
- **Long agent jobs on compressed models** beyond single runs of two coding tests.
- **Power and drive use** over months of streaming.

## Read these first

1. [Strata for Qwen4](../notes/local-ai/strata-qwen4-35b.md): how the streaming works.
2. [GSQ-RCO for Muse Glimmer](../notes/local-ai/gsq-rco-muse-glimmer-1-5.md): the best option for a 12 or 16 GB card.
3. [The Mac study](../notes/local-ai/arxiv-2612.39960.md): the most honest picture of daily use.

About the community Strata version of Muse Glimmer: its download also contains an optional file
that switches off the model's refusals. The engine runs the original ISTA-DASLab files without it.
