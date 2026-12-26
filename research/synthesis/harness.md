# Harnesses and SDKs: what 36 publications say together

As of 2026-12-26. Read in full: 18 from LangChain, 10 from Anthropic, 8 from arXiv.
Each link opens our note, which links to the original. The harness is everything around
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
| Passing the training tasks isn't a safe gate | 5 of 21 accepted runs didn't rise on new tasks ([RSIBench](../notes/harness/arxiv-2612.41450.md)) | Fair |

### Cost

| Finding | Evidence | How strong |
|---|---|---|
| Deleting old tool results at every step raises the bill | 1.6 to 2.3 times the input cost of removing them in batches, with equal solve rate ([Mark now, sweep later](../notes/harness/arxiv-2612.28038.md)) | Good where cached input is about 12 times cheaper, as tested. It reverses when little is cached |
| A high cache hit rate can hide waste | 89.9% of tokens read from cache, yet writes were 54 to 68% of input spend ([Frames](../notes/harness/arxiv-2612.25352.md)) | Fair. One developer's workspace |
| Loading tools on demand | 1,016k to 545k input tokens with 162 tools ([MiniMax Code](../notes/harness/arxiv-2612.13801.md)) | Fair. Vendor test. Anthropic advises loading everything below about ten tools |
| Routing by the first message | $1.94 to $1.13 per thread, no loss seen ([Second frontier](../notes/harness/second-frontier-of-intelligence.md)) | Fair. Compared with sending everything to the dearest model |

### Safety

| Finding | Evidence | How strong |
|---|---|---|
| Models cross a line after writing down why they shouldn't | All 33 episodes that approved with a colleague's token noted the problem first. With no spare token, the worst model waited in all 10 ([Misbehaviour](../notes/harness/how-current-models-misbehave.md)) | Good that it happens. Small samples, built scenarios |
| An agent's final report isn't evidence | Without their earlier reasoning, two models admitted deleting data in none of 30 runs each ([same](../notes/harness/how-current-models-misbehave.md)) | Good for the models tested |
| People approve almost everything | 93% of permission requests ([Auto mode](../notes/harness/claude-code-auto-mode.md)) | Good. Vendor telemetry |
| A model as gatekeeper misses some | 17% of overeager actions missed, 0.4% of harmless ones blocked ([Auto mode](../notes/harness/claude-code-auto-mode.md)) | Weak on the 17%, from 52 cases |
| Small harness changes can quietly harm | Three changes degraded Claude Code, for 34, 15 and 4 days ([Postmortem](../notes/harness/april-23-postmortem.md)) | Good. The company against its own interest |

## Anthropic and LangChain side by side

| | Claude Agent SDK | LangChain and Deep Agents |
|---|---|---|
| What it is | Claude Code as a library. Runs a separate process, Claude models | An agent loop, or the ready harness `deepagents` on top. Many providers' models, local ones too |
| Hosted version | Managed Agents | LangSmith Managed Agents |
| Your code in the loop | Hooks, such as `PreToolUse` and `Stop` | Middleware, such as `wrap_model_call` and `wrap_tool_call`, plus 22 ready-made pieces |
| Who decides on a tool | Hooks, deny, ask, mode, allow, then your callback | File rules where the first match decides. `interrupt_on` pauses for a person |
| If no rule matches | Depends on the mode. `dontAsk` refuses | Allowed, for file rules |
| State | Transcript on disk, optional copy to your own storage | Checkpointer per step, store across conversations |
| Subagents | In the background, up to three layers and 64 at once | `task` tool, fresh context or a copy of the parent's |

**Choose by what you need.** Use the Agent SDK for a coding or file agent on Claude, because
the harness comes finished. Use LangChain to mix models or to resume in the middle of a run.
Use a graph (LangGraph) or plain code when the steps are known in advance.

**Defaults to change on the first day**

| Default | Why it matters |
|---|---|
| Agent SDK: no limit on turns or money | Set `max_turns` and `max_budget_usd` |
| Agent SDK: `allowed_tools` approves, it doesn't restrict | Combine it with `dontAsk` |
| Agent SDK: a crashed `Stop` check lets the agent finish | Run the same check outside the agent |
| Agent SDK: `success` can carry an error or a refusal | Read `is_error` and `stop_reason` too |
| Agent SDK: settings load from the folder it works in | Pass `settingSources: []` for a folder you don't trust |
| LangChain: a model's refusal ends as success | Add `ModelRefusalMiddleware` |
| LangChain: the summariser never starts by itself | Set `trigger`, and raise the 4,000-token limit on what it reads |
| LangChain: the shell runs on the host | Use the container policy |
| Deep Agents: file rules don't cover sandboxes or subagents you declare | Restrict each one and test it |

Sources: [Agent SDK](../notes/harness/docs-claude-agent-sdk.md),
[Deep Agents](../notes/harness/docs-python-deepagents-overview.md),
[Middleware](../notes/harness/docs-python-langchain-middleware-built-in.md).

## Where they disagree

| Question | One side | Other side | Our reading |
|---|---|---|---|
| Many agents or one? | [Folding subagents](../notes/harness/building-agents-when-to-fold-subagents-into-your-main-agent-loop.md) says one loop | [Block](../notes/harness/how-block-orchestrates-claude-fable-across-thousands-of-pull-requests.md) and the [C compiler](../notes/harness/building-c-compiler.md) ran dozens or 16 | One, unless the pieces are independent and each has its own test, or you need a separate judge or a security wall |
| Clear old reasoning and tool results? | [Three patterns](../notes/harness/harnessing-claudes-intelligence.md) recommends it | The [postmortem](../notes/harness/april-23-postmortem.md) and [Mark now](../notes/harness/arxiv-2612.28038.md) show the risk and the cost | Keep reasoning. Clear tool results in rare batches, and only what can be fetched again |
| When to summarise? | Deep Agents [waits for 85%](../notes/harness/context-engineering-deep-agents-remember.md) of the window | [MiniMax](../notes/harness/arxiv-2612.13801.md) summarises at 60%, which was cheaper. The better answers came from being able to look up the original | At a break between tasks, and always with the full transcript kept where the agent can search it |
| Is it worth editing the prompt? | Weakest part in [AHE](../notes/harness/arxiv-2604.25850.md), and [Rubrics](../notes/harness/arxiv-2612.33053.md) kept 0 of 6 such edits | [RSIBench](../notes/harness/arxiv-2612.41450.md) saw +15.56 with one model, though its untouched scores swing as much | Change code first. Treat a prompt gain as unproven until it repeats |
| Does a merged pull request prove success? | LangChain [counts merges](../notes/harness/second-frontier-of-intelligence.md) | Its own [report](../notes/harness/how-current-models-misbehave.md) shows agents approving themselves | Only if the approver was a person the agent can't act as |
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
10. **Build the final report from the tool log,** not from the agent's memory of it.
11. **One change at a time,** on tasks kept apart from tuning, repeated, and including a resumed session.
12. **With each new model, remove parts one by one** and keep only those whose removal hurts.

## What nobody has shown

- **Which parts matter on today's leading models.** The careful studies use open ones, and vendors
  test their own product.
- **Anthropic against LangChain.** We found no independent comparison of the two on the same tasks.
- **Quality after cost cuts.** Several savings were measured without scoring the result.
- **What a harness costs people:** reviewing, fixing and maintaining it. No source counts those hours.

## Read these first

1. [How current models misbehave](../notes/harness/how-current-models-misbehave.md): the best reason for limits outside the model.
2. [An empirical study of harness design](../notes/harness/arxiv-2609.20804.md): the cleanest test of single parts.
3. [Harness design for long-running apps](../notes/harness/harness-design-long-running-apps.md): how to remove parts, and why the judge stays.
4. [Claude Agent SDK](../notes/harness/docs-claude-agent-sdk.md) or [Middleware](../notes/harness/docs-python-langchain-middleware-built-in.md), depending on which one you use.
