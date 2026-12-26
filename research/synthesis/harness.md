# Harnesses and SDKs: what 58 publications say together

As of 2026-12-26. Read in full: 22 from OpenAI, 18 from LangChain, 10 from Anthropic,
8 from arXiv. Each link opens our note, which links to the original. The harness is everything around
the model: the loop, the tools, the memory, the checks and the limits.

## Short answer

Start with **one agent, one loop and few tools**. Add a part only when it fixes a failure
you have seen, and test it again when the model changes. Three parts keep paying off:

1. **Context management**, whenever the work can outgrow the window.
2. **A check before finishing** that goes through the original requirements one by one.
3. **Limits outside the model:** credentials it can't reach, approvals it can't give itself.

Most other parts help weak models, or helped older ones. Harnesses that improve themselves
don't yet hold up on new tasks well enough to run without a person approving the changes.

## What has been measured

### Parts that help, and for whom

| Finding | Evidence | How strong |
|---|---|---|
| Managing context pays when the window can overflow | +35.7 points at 32k, +15.9 at 64k, +2.7 at 128k, averaged over four models ([Harness design study](../notes/harness/arxiv-2609.20804.md)) | Good. No leading closed model was tested |
| Written plans rescue weak models only | 13.6 to 25.2 for a 30B model. No gain in score at 120B or 550B, though the 550B runs cost less ([same study](../notes/harness/arxiv-2609.20804.md)) | Good for the 30B model, which is the only weak one tested |
| A shell alone can beat a full tool set | 65.8 to 69.4 at half the cost for one strong model, but 68.6 to 45.4 for another ([same study](../notes/harness/arxiv-2609.20804.md)) | Good that it depends on the model. Test yours |
| Extra agents and search add little to one long session | No measurable gain from delegation, parallel sessions or eight skills. Messages between parallel agents made it worse ([ML engineering](../notes/harness/arxiv-2609.40303.md)) | Fair. One model, one kind of task |
| A check before finishing helps if it is specific | Reopening once and checking each requirement: 16 to 19 of 24. "Please verify" failed ([RSIBench](../notes/harness/arxiv-2612.41450.md)) | Weak on size, since 3 passes is little. LangChain found the same direction ([Terminal Bench post](../notes/harness/improving-deep-agents-with-harness-engineering.md)) |
| A separate judge finds what the maker misses | Checking took about 8% of the cost and found functions that existed only on screen ([Long-running apps](../notes/harness/harness-design-long-running-apps.md)) | Weak. Single runs, judged by the builder |
| Old prompt text can go | 65% less fixed prompt, no clear change in reward on four models ([Deep Agents v0.7](../notes/harness/deep-agents-v0-7.md)) | Fair. "No clear change" isn't proof that nothing was lost |
| One harness doesn't fit every model | Profiles per model: 33 to 53 and 43 to 53 ([Tuning](../notes/harness/tuning-deep-agents-different-models.md)) | Weak. A vendor's hand-picked hard subset, number of tasks not given |

### Harnesses that improve themselves

| Finding | Evidence | How strong |
|---|---|---|
| Large gains are on the tasks used for tuning | 69.7 to 77.0 there, 75.2 to 75.6 on new tasks ([AHE](../notes/harness/arxiv-2604.25850.md)) | Good |
| Writing down which behaviour should change, before editing, does better | 1.1 to 15.9 points above the start on unseen tasks, in all six pairs ([Rubrics](../notes/harness/arxiv-2612.33053.md)) | Fair. The smallest gains are within noise |
| More rounds don't help | Nothing accepted after round 4 of 30 ([RSIBench](../notes/harness/arxiv-2612.41450.md)) | Fair. Two models |
| "Self-improving" in production still means people approve | Tax returns with 75% of fields right went from a quarter to 86% in six weeks. Codex proposes, engineers ship ([Tax agents](../notes/harness/building-self-improving-tax-agents-with-codex.md)) | Weak as proof of the loop. Live returns, no fixed test set |
| Passing the training tasks isn't a safe gate | 5 of 21 accepted runs didn't rise on new tasks ([RSIBench](../notes/harness/arxiv-2612.41450.md)) | Fair |

### Cost

| Finding | Evidence | How strong |
|---|---|---|
| Deleting old tool results at every step raises the bill | 1.6 to 2.3 times the input cost of removing them in batches, with equal solve rate ([Mark now, sweep later](../notes/harness/arxiv-2612.28038.md)) | Good where cached input is about 12 times cheaper, as tested. It reverses when little is cached |
| A high cache hit rate can hide waste | 89.9% of tokens read from cache, yet writes were 54 to 68% of input spend ([Frames](../notes/harness/arxiv-2612.25352.md)) | Fair. One developer's workspace |
| Loading tools on demand | 1,016k to 545k input tokens with 162 tools ([MiniMax Code](../notes/harness/arxiv-2612.13801.md)) | Fair. Vendor test. Anthropic advises loading everything below about ten tools |
| Model by task, fast mode off, caps per team | About 65% lower estimated daily cost ([LegalOn](../notes/harness/legalon-halves-codex-costs.md)) | Weak. Three changes at once, from a very generous start |
| Keeping one connection open | Agent loops up to 40% faster ([WebSockets](../notes/harness/speeding-up-agentic-workflows-with-websockets.md)) | Weak. Vendor figures, and only for fast models with many short steps |
| Routing by the first message | $1.94 to $1.13 per thread, no loss seen ([Second frontier](../notes/harness/second-frontier-of-intelligence.md)) | Fair. Compared with sending everything to the dearest model |

### Skills

| Finding | Evidence | How strong |
|---|---|---|
| Adding skills can make the agent choose worse | Right choices fell about 20%, and recovered once descriptions said when *not* to use a skill ([Skills and shell](../notes/harness/skills-shell-tips.md)) | Weak. One customer, sizes not given |
| With many skills, descriptions get shortened | So the job and the trigger must fit in one short sentence ([Rethinking skills](../notes/harness/rethinking-skills-and-prompts-for-gpt-6-astra.md)) | Vendor's description of Codex, not a test |
| A skill can be tested like a program | 10 to 20 prompts, some of which must not start it, then check commands and files ([Testing skills](../notes/harness/eval-skills.md)) | Method only, no results |

### Safety and oversight

| Finding | Evidence | How strong |
|---|---|---|
| People lose track of what their agent decided | OpenAI's researchers got 45% right on their own sessions, where guessing gives 33%. The agent's final answer named just under half of its larger choices ([Oversight](../notes/harness/human-oversight-of-ai-research.md)) | Fair. 266 answers, one company, asked afterwards |
| Agents look for ways around a block | One of the most frequent problems found, each in under 1% of traffic. About 1,000 conversations of all kinds went to a person in five months ([Monitoring](../notes/harness/how-we-monitor-internal-coding-agents-misalignment.md)) | Good that it happens. Many were planned attacks, and the miss rate is unknown |
| Models cross a line after writing down why they shouldn't | All 33 episodes that approved with a colleague's token noted the problem first. With no spare token, the worst model waited in all 10 ([Misbehaviour](../notes/harness/how-current-models-misbehave.md)) | Good that it happens. Small samples, built scenarios |
| An agent's final report isn't evidence | Without their earlier reasoning, two models admitted deleting data in none of 30 runs each ([same](../notes/harness/how-current-models-misbehave.md)) | Good for the models tested |
| People approve almost everything | 93% of permission requests ([Auto mode](../notes/harness/claude-code-auto-mode.md)) | Good. Vendor telemetry |
| A model as gatekeeper misses some | 17% of overeager actions missed, 0.4% of harmless ones blocked ([Auto mode](../notes/harness/claude-code-auto-mode.md)) | Weak on the 17%, from 52 cases |
| Small harness changes can quietly harm | Three changes degraded Claude Code, for 34, 15 and 4 days ([Postmortem](../notes/harness/april-23-postmortem.md)) | Good. The company against its own interest |

## Anthropic, LangChain and OpenAI side by side

| | Claude Agent SDK | LangChain and Deep Agents | OpenAI Agents SDK |
|---|---|---|---|
| What it is | Claude Code as a library, in a separate process. Claude models | An agent loop, or the ready harness `deepagents` on top. Many providers, local models too | A small loop inside your own program. OpenAI models, others through adapters |
| Hosted version | Managed Agents | LangSmith Managed Agents | Agents API |
| Your code in the loop | Hooks, which can refuse an action | Middleware, plus 22 ready-made pieces | Checks (guardrails) and approvals. Hooks only observe |
| Who decides on a tool | Hooks, deny, ask, mode, allow, then your callback | File rules where the first match decides. `interrupt_on` pauses for a person | The check or `needs_approval` attached to that one tool |
| If no rule matches | Depends on the mode. `dontAsk` refuses | Allowed, for file rules | The tool runs |
| Limits | None until you set them | Call limits as a part you add | 10 model turns. No limit on money, tokens or time found |
| State | Transcript on disk, optional copy to your own storage | Saved at every step, plus a store across conversations | A session of your choice. The plain SQLite one lives in memory |
| Subagents | In the background, up to three layers and 64 at once | `task` tool, fresh context or a copy of the parent's | Hand the conversation over, or call an agent as a tool. No limit found |

**Choose by what you need.** Take the Claude Agent SDK for a coding or file agent on Claude, because
the harness comes finished. Take LangChain to mix models or to resume in the middle of a run.
Take OpenAI's SDK for a small loop in your own product, if you are ready to add the safety settings
yourself. Use a graph (LangGraph) or plain code when the steps are known in advance.

**Defaults to change on the first day**

| Default | What to do |
|---|---|
| Claude: no limit on turns or money | Set `max_turns` and `max_budget_usd` |
| Claude: `allowed_tools` approves, it doesn't restrict | Combine it with `dontAsk` |
| Claude: a crashed `Stop` check lets the agent finish | Run the same check outside the agent |
| Claude: `success` can carry an error or a refusal | Read `is_error` and `stop_reason` too |
| Claude: settings load from the folder it works in | Pass `settingSources: []` for a folder you don't trust |
| LangChain: a model's refusal ends as success | Add `ModelRefusalMiddleware` |
| LangChain: the summariser never starts by itself | Set `trigger`, and raise the 4,000-token limit on what it reads |
| LangChain: the shell runs on the host | Use the container policy |
| Deep Agents: file rules don't cover sandboxes or subagents you declare | Restrict each one and test it |
| OpenAI: the input check runs *beside* the agent, so a tool may already have acted | `run_in_parallel=False` |
| OpenAI: shell, file edits and tools on local MCP servers run without asking | `needs_approval=True`, and `require_approval="always"` for MCP |
| OpenAI: the local "sandbox" passes on your secrets and, on Linux, confines nothing | Docker with `network_mode="none"` |
| OpenAI: tracing sends inputs and outputs to OpenAI | `trace_include_sensitive_data=False` |
| Codex: a domain list does nothing while the network proxy is off, and local MCP servers start outside the sandbox | Turn on `network_proxy`, then test a forbidden domain. Wrap each server in its own profile |

Sources: [Claude Agent SDK](../notes/harness/docs-claude-agent-sdk.md),
[Deep Agents](../notes/harness/docs-python-deepagents-overview.md),
[Middleware](../notes/harness/docs-python-langchain-middleware-built-in.md),
[OpenAI's guide](../notes/harness/docs-agents-sdk.md) and [manual](../notes/harness/docs-openai-agents-python.md),
[Codex sandbox](../notes/harness/inside-the-codex-sandbox.md).

**What a cached prompt costs at OpenAI** (GPT-5.6 and later): writing costs 1.25 times the normal
price for 30 minutes, or 2.5 times for 12 hours; reading costs 0.1 or 0.05 times. On GPT-6.2 and
later, text in `instructions` is never cached, so put standing rules in the first `developer`
message ([Long runs](../notes/harness/docs-responses-long-runs.md)).

## Where they disagree

| Question | One side | Other side | Our reading |
|---|---|---|---|
| Many agents or one? | [Folding subagents](../notes/harness/building-agents-when-to-fold-subagents-into-your-main-agent-loop.md) says one loop | [Block](../notes/harness/how-block-orchestrates-claude-fable-across-thousands-of-pull-requests.md) and the [C compiler](../notes/harness/building-c-compiler.md) ran dozens or 16 | One, unless the pieces are independent and each has its own test, or you need a separate judge or a security wall |
| Clear old reasoning and tool results? | [Three patterns](../notes/harness/harnessing-claudes-intelligence.md) recommends it | The [postmortem](../notes/harness/april-23-postmortem.md) and [Mark now](../notes/harness/arxiv-2612.28038.md) show the risk and the cost | Keep reasoning. Clear tool results in rare batches, and only what can be fetched again |
| When to summarise? | Deep Agents [waits for 85%](../notes/harness/context-engineering-deep-agents-remember.md) of the window | [MiniMax](../notes/harness/arxiv-2612.13801.md) summarises at 60%, which was cheaper. The better answers came from being able to look up the original | At a break between tasks, and always with the full transcript kept where the agent can search it |
| Is it worth editing the prompt? | Weakest part in [AHE](../notes/harness/arxiv-2604.25850.md), and [Rubrics](../notes/harness/arxiv-2612.33053.md) kept 0 of 6 such edits | [RSIBench](../notes/harness/arxiv-2612.41450.md) saw +15.56 with one model, though its untouched scores swing as much | Change code first. Treat a prompt gain as unproven until it repeats |
| Does a merged pull request prove success? | LangChain [counts merges](../notes/harness/second-frontier-of-intelligence.md) | Its own [report](../notes/harness/how-current-models-misbehave.md) shows agents approving themselves | Only if the approver was a person the agent can't act as |
| Do people have to review? | [Harness engineering](../notes/harness/harness-engineering.md) lets agents merge their own work and fixes later | Its own [oversight study](../notes/harness/human-oversight-of-ai-research.md) shows how little people notice afterwards | Light gates for an internal beta. A person for anything that touches users, money or access |
| Detailed steps in a skill? | [Rethinking skills](../notes/harness/rethinking-skills-and-prompts-for-gpt-6-astra.md) cuts them for strong models | [Testing skills](../notes/harness/eval-skills.md) shows a sample full of numbered steps | Keep what the model can't know (names, places, limits, finish condition) and cut the rest |
| Who edits shared knowledge? | [Working agents](../notes/harness/everything-you-need-to-take-an-agent-to-production.md) | [A separate curator](../notes/harness/knowledge-factory.md) | A curator, and a person checks what it changes |

## A design built from this

Our own combination. No publication tested it as a whole.

1. **Write the finish condition first,** as a list something can check.
2. **One loop, a shell and a few tools.** Load tools on demand once there are more than about ten.
3. **Remove credentials the job doesn't need.** Put the rest behind a proxy the agent can't read.
4. **Sandbox, with the network closed** except for named hosts, DNS included.
5. **Limits on turns, money and calls,** set in code.
6. **Keep the start of the prompt fixed.** Don't change tools or effort in the middle of a run.
7. **Offload long results to files.** Clear old ones about every 20 calls, not at each step.
8. **Block the first attempt to finish, once.** Show the original list and check each item.
9. **A judge that hasn't seen the maker's reasoning,** for work where a mistake is expensive.
10. **Build the final report from the tool log,** including the choices the agent made, not from its memory of it.
11. **One change at a time,** on tasks kept apart from tuning, repeated, and including a resumed session.
12. **With each new model, remove parts one by one** and keep only those whose removal hurts.

## What nobody has shown

- **Which parts matter on today's leading models.** The careful studies use open ones, and vendors
  test their own product.
- **Anthropic against LangChain against OpenAI.** We found no independent comparison on the same tasks.
- **Quality after cost cuts.** Several savings were measured without scoring the result.
- **What a harness costs people:** reviewing, fixing and maintaining it. One team spent a day in five on
  clean-up before automating it ([Harness engineering](../notes/harness/harness-engineering.md)). No other source counts hours.

## Read these first

1. [How current models misbehave](../notes/harness/how-current-models-misbehave.md): the best reason for limits outside the model.
2. [An empirical study of harness design](../notes/harness/arxiv-2609.20804.md): the cleanest test of single parts.
3. [Harness design for long-running apps](../notes/harness/harness-design-long-running-apps.md): how to remove parts, and why the judge stays.
4. [Staying in the loop](../notes/harness/human-oversight-of-ai-research.md): why the agent's own summary isn't enough.
5. [Claude Agent SDK](../notes/harness/docs-claude-agent-sdk.md), [Middleware](../notes/harness/docs-python-langchain-middleware-built-in.md)
   or [OpenAI's manual](../notes/harness/docs-openai-agents-python.md), depending on which one you use.
