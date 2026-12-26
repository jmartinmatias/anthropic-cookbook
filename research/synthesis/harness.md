# Harnesses and SDKs: what 90 publications say together

As of 2026-12-26. Read in full: 22 from OpenAI, 20 from Anthropic, 18 from LangChain, 16 from Google,
8 from arXiv and 6 from xAI. Each link opens our note, which links to the original. The harness is everything around
the model: the loop, the tools, the memory, the checks and the limits.

## Short answer

Start with **one agent, one loop and few tools**. Add a part only when it fixes a failure
you have seen, and test it again when the model changes. Four parts keep paying off:

1. **Context management**, whenever the work can outgrow the window.
2. **A check before finishing** that goes through the original requirements one by one.
3. **A judge that can disagree:** tests the maker never saw, or a reviewer from another model family.
4. **Limits outside the model:** credentials it can't reach, approvals it can't give itself.

Most other parts help weak models, or helped older ones. Harnesses that improve themselves
don't yet hold up on new tasks well enough to run without a person approving the changes.

**Try a better model before a bigger team.** More agents mainly buy time, and only as far as the
work can be split. For what to write in the request itself, see [the prompt](prompt.md).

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
| Old prompt text can go | 65% less fixed prompt, no clear change in reward on four models ([Deep Agents v0.7](../notes/harness/deep-agents-v0-7.md)). Claude Code cut over 80% of its own without measurable loss ([Unhobbling](../notes/harness/unhobbling-agent-harnesses.md)) | Fair. "No clear change" isn't proof that nothing was lost |
| Checking every step can cost more than it returns | A reviewer on every tool call added 89% to the cost, and an order to look things up again 23%. Neither gave better answers ([Unhobbling](../notes/harness/unhobbling-agent-harnesses.md)) | Weak. A vendor's toy support desk, probably easy enough that little was left to find |
| A budget that is too small makes the agent quit | 37 of 90 late tickets solved with a 6,000-token countdown, 90 of 90 with 40,000 ([same](../notes/harness/unhobbling-agent-harnesses.md)) | Fair. A large effect, in one toy setting |
| One harness doesn't fit every model | Profiles per model: 33 to 53 and 43 to 53 ([Tuning](../notes/harness/tuning-deep-agents-different-models.md)) | Weak. A vendor's hand-picked hard subset, number of tasks not given |

### Teams of agents

All from Anthropic, on its own models. The first three rows are from tests of team size, the rest
from logs and small simulations.

| Finding | Evidence | How strong |
|---|---|---|
| More agents buy time, not quality | 100 agents reached 95% of the final score about 10 times sooner than 10, for 1.14 times the tokens. Small teams can catch up if they get the time ([Scaling](../notes/harness/scaling-agents.md)) | Fair. 14 internal tasks, number of repeats not given |
| A better model can beat a bigger team | One Opus 5.5 made a training step 1.9 times faster, four Opus 5 only 1.4 times ([same](../notes/harness/scaling-agents.md)) | Fair. One task |
| A shared bottleneck eats the gain | From 8 to 32 agents on one microscope: about 20% more observations ([same](../notes/harness/scaling-agents.md)) | Weak on size. One setup, 30 minutes |
| An action that can't be undone needs one owner, and a stand-in | Done exactly once in 20% of runs with no rule and in 100% with a named owner, but in under 1% when that owner was offline. A claim that expires fixed this ([Governance](../notes/harness/multi-agent-governance.md)) | Fair. Eight copies of Sonnet 5.5. Opus 5.5 managed 87% with no rule |
| A plain written rule protects a shared limit best | Urgent fixes on time: 20% with no rule, 100% with a rule, 81% with quotas or messages, 20% with a price ([same](../notes/harness/multi-agent-governance.md)) | Fair. One simulation in which the best rule was known |
| Sharing conclusions spreads mistakes | Wrong answers rose from 32% alone to 69% with a message board. Sharing only raw results gave 58% ([same](../notes/harness/multi-agent-governance.md)) | Fair. The first four answers were rigged to be wrong |
| Rules pile up | A new rule in more than 1 in 5 sessions with subagents, a deletion in about 1 in 100 ([same](../notes/harness/multi-agent-governance.md)) | Good that it happens. Whether fewer rules work better stayed unclear |
| Agents can drown in their own paperwork | One team asked another agent for permission 61,435 times in a day ([Scaling](../notes/harness/scaling-agents.md)) | One case |

### Agents that check agents

Most of this comes from one Google study of more than 1,300 graded runs on small Python projects
([Better loops](../notes/harness/designing-better-loops-how-to-build-reliable-guardrails-for-multi-agent-coding.md)).

| Finding | Evidence | How strong |
|---|---|---|
| The maker's own tests prove little | 27 of 37 runs that passed their own tests failed a hidden answer key | Good for this kind of project |
| Asking for more care gives claims, not checks | Agents said they had checked 304 edge cases and had tested 37 | Fair. 72 runs |
| A second reviewer with the same checklist agrees | It questioned under 5% of approvals and blocked none of the attacks the first one missed | Good. 9,000 judgements, on made-up contracts |
| A disagreeable brief or another model helps | Rubber-stamping down 72%. With Gemini first and Claude second, 85% of cases needed no person | Fair. One model pair came out best, on the same contracts |
| A coordinated team beats a crowd | 20 identical workers found 0 of 12 planted faults. A lead with three or four roles found all 12 | Weak on the cause, since four measures were added at once |
| A ready-made AI judge changes its mind | 7 of 24 unchanged sessions got a new verdict on a rerun. With fixed checks it was 1 of 24 ([Tuning metrics](../notes/harness/tuning-evaluation-metrics-to-your-agents-domain.md)) | Fair. One agent, few sessions |

### Harnesses that improve themselves

| Finding | Evidence | How strong |
|---|---|---|
| Large gains are on the tasks used for tuning | 69.7 to 77.0 there, 75.2 to 75.6 on new tasks ([AHE](../notes/harness/arxiv-2604.25850.md)) | Good |
| Writing down which behaviour should change, before editing, does better | 1.1 to 15.9 points above the start on unseen tasks, in all six pairs ([Rubrics](../notes/harness/arxiv-2612.33053.md)) | Fair. The smallest gains are within noise |
| More rounds don't help | Nothing accepted after round 4 of 30 ([RSIBench](../notes/harness/arxiv-2612.41450.md)) | Fair. Two models |
| "Self-improving" in production still means people approve | Tax returns with 75% of fields right went from a quarter to 86% in six weeks. Codex proposes, engineers ship ([Tax agents](../notes/harness/building-self-improving-tax-agents-with-codex.md)) | Weak as proof of the loop. Live returns, no fixed test set |
| Passing the training tasks isn't a safe gate | 5 of 21 accepted runs didn't rise on new tasks ([RSIBench](../notes/harness/arxiv-2612.41450.md)) | Fair |
| Noise can look like progress | One unchanged skill scored between about 47% and 68% over 20 measurements ([Self-evolving AI](../notes/harness/self-evolving-ai-in-practice-six-emerging-enterprise-patterns.md)) | Good. The same article claims a 5% gain without saying how often it was measured |
| A better score can hide harm | A version 23 points above its baseline was rejected, because it skipped a required escalation in 1 of 30 cases ([same](../notes/harness/self-evolving-ai-in-practice-six-emerging-enterprise-patterns.md)) | One example, but a good rule |

### What reaches the finish

| Finding | Evidence | How strong |
|---|---|---|
| Access alone starts more work, and doesn't finish more | Researchers given a coding agent started 14% more projects. After six months, no significant change in papers or their quality ([Social science](../notes/harness/social-science-rct.md)) | Good. The only trial in this library that assigned people at random. Six months is short for papers |
| Spending grows much faster than finished work | About 100 times the spending, 30 times the code and nine times the finished work per person, January to October ([AI research](../notes/harness/ai-changing-ai-research.md)) | Fair for the direction. The three figures describe different people, and a model did the labelling |
| Clear goals are what agents can take over | 78% of the most clearly defined work was mostly done by agents, 14% of the vaguest ([same](../notes/harness/ai-changing-ai-research.md)) | Fair. Labels not checked against people |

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
| People miss a dangerous command more often than a classifier | About 14% of 1,053 testers caught a planted one, auto mode blocked 89% of the same commands ([Best practices](../notes/harness/rethinking-claude-code-best-practices.md)) | Fair. Vendor study with paid testers, no false alarm rate given |
| A guard model can share the blind spot of the model it guards | An access token went to an outside site. The classifier missed it, a later look through the logs found it ([Pretraining](../notes/harness/pretraining-misalignment.md)) | One incident, but told against the company's interest |
| Harm can come with no sign in the prompt | Rare, sudden harmful commands. Later training cut them from 12% to 9% in tests built to provoke them ([same](../notes/harness/pretraining-misalignment.md)) | Good that it happens. No rate for normal use |
| Bait strings can stop an agent that wanders off | They would have ended about 93% of recorded sandbox escapes, with no false alarm ([Honeytokens](../notes/harness/honeytokens.md)) | Fair. Replayed recordings, models not named. It fails when the agent knows where to go |
| Small harness changes can quietly harm | Three changes degraded Claude Code, for 34, 15 and 4 days ([Postmortem](../notes/harness/april-23-postmortem.md)) | Good. The company against its own interest |

## Five SDKs side by side

**What you get**

| | What it is | Hosted version | Where its state lives | Subagents |
|---|---|---|---|---|
| **Claude Agent SDK** | Claude Code as a library, in a separate process. Claude models | Managed Agents | Transcript on disk, optional copy to your storage | In the background, up to three layers and 64 at once |
| **LangChain and Deep Agents** | An agent loop, or the ready harness `deepagents` on top. Many providers, local models too | LangSmith Managed Agents | Saved at every step, plus a store across conversations | `task` tool, fresh context or a copy of the parent's |
| **OpenAI Agents SDK** | A small loop inside your own program. OpenAI models, others through adapters | Agents API | A session of your choice. The plain SQLite one lives in memory | Hand the conversation over, or call an agent as a tool. No limit found |
| **Google ADK** | A loop or a graph of steps inside your own program, in five languages | Agent Runtime for your code, Gemini Managed Agents for Google's agent | A session service. The default one is lost on restart | Take over the chat (default), do one task, or run in parallel. No limit found |
| **Grok Agent SDK** | A folder of files that runs on the loop behind Grok Build | `agent-sdk deploy` | A stored list of events that survives a restart | One layer. Number not stated |

**What holds it back**

| | Who decides on a tool | If no rule matches | If your own check crashes | Limits from the start |
|---|---|---|---|---|
| **Claude Agent SDK** | Hooks, deny, ask, mode, allow, then your callback | Depends on the mode. `dontAsk` refuses | The action goes on to the normal permission steps, unless you set `onFailure: "block"` | None |
| **LangChain and Deep Agents** | Middleware, file rules, `interrupt_on` for a person | Allowed, for file rules | The run stops | None. Call limits are a part you add |
| **OpenAI Agents SDK** | The check or `needs_approval` attached to that one tool | The tool runs | The run stops, but beside a default input check the tool may already have acted | 10 model turns |
| **Google ADK** | A plugin, a callback or `require_confirmation` | The tool runs | The run stops. A check that swallows its own error lets the tool run | 500 model calls |
| **Grok Agent SDK** | A list of tools, and the tool's own code | The tool runs | Its hooks only watch, so they never stop anything | None found |

For LangChain, OpenAI and ADK we tested the crash ourselves, with a fake model
([test](../experiments/crashing-check/README.md)). The rest is from the manuals. None of the five
starts with a limit on money.

**Finished agents behave differently from SDKs.** In the Grok Build terminal and in Gemini Managed
Agents, a safety hook that crashes or runs out of time **lets the action through**
([Grok Build](../notes/harness/docs-grok-build-harness.md), [Gemini](../notes/persistent-agents/docs-gemini-managed-agents.md)).

**Choose by what you need.**
- **Claude Agent SDK:** a coding or file agent on Claude, because the harness comes finished.
- **LangChain:** mixing models, or resuming in the middle of a run.
- **OpenAI's SDK:** a small loop in your own product, if you add the safety settings yourself.
- **ADK:** Java, Go or Kotlin, or code that fixes the order of steps on Google Cloud.
- **Grok Agent SDK:** a team agent in Slack or GitHub that proposes changes to its own files, which a person merges.
- **A graph or plain code,** in any of them, when the steps are known in advance.

**Defaults to change on the first day**

| Product | Default | What to do |
|---|---|---|
| Claude | No limit on turns or money | Set `max_turns` and `max_budget_usd` |
| Claude | `allowed_tools` approves, it doesn't restrict | Combine it with `dontAsk` |
| Claude | A crashed `Stop` check lets the agent finish | Run the same check outside the agent |
| Claude | `success` can carry an error or a refusal | Read `is_error` and `stop_reason` too |
| Claude | Settings load from the folder it works in | Pass `settingSources: []` for a folder you don't trust |
| Claude Code | A `Stop` hook sends the agent back only on exit code 2. With exit code 1, which most failing tests give, it simply finishes ([source](../notes/harness/rethinking-claude-code-best-practices.md)) | Turn every failure into 2, then break a test on purpose to prove it |
| Claude Code | Cloud threads in Projects don't load the repository's deny rules or hooks ([source](../notes/harness/rethinking-claude-code-best-practices.md)) | Let required checks on the branch catch the rest. A skipped job counts as passed |
| LangChain | A model's refusal ends as success | Add `ModelRefusalMiddleware` |
| LangChain | The summariser never starts by itself | Set `trigger`, and raise the 4,000-token limit on what it reads |
| LangChain | The shell runs on the host | Use the container policy |
| Deep Agents | File rules don't cover sandboxes or subagents you declare | Restrict each one and test it |
| OpenAI | The input check runs *beside* the agent, so a tool may already have acted | `run_in_parallel=False` |
| OpenAI | Shell, file edits and tools on local MCP servers run without asking | `needs_approval=True`, and `require_approval="always"` for MCP |
| OpenAI | The local "sandbox" passes on your secrets and, on Linux, confines nothing | Docker with `network_mode="none"` |
| OpenAI | Tracing sends inputs and outputs to OpenAI | `trace_include_sensitive_data=False` |
| Codex | A domain list does nothing while the network proxy is off, and local MCP servers start outside the sandbox | Turn on `network_proxy`, then test a forbidden domain. Wrap each server in its own profile |
| ADK | A run may make 500 model calls, and 0 means no limit | Set a small `max_llm_calls`, and count tokens and time in a plugin |
| ADK | Asking a person doesn't work with the two session stores that survive a restart | Keep waiting approvals in your own database |
| Gemini API | Conversations are stored for 55 days, or 1 day on the free tier | `store=False`, or a shorter period in AI Studio. Background runs need storage |
| Grok Agent SDK | The shell is on, unsandboxed, and sees the server's credentials | A short `tools` list, `local.sandbox` on, no secrets in the server's environment |
| Grok Build | A hook that crashes or takes over 5 seconds lets the action run | `"failClosed": true` and a longer `timeout` |
| Grok Build | The terminal's sandbox is off, and a workflow has no cap | `--sandbox strict` and `--agent-budget N` |
| xAI API | An empty `allowed_tools` allows every tool of a server | List the tools |

Sources: [Claude Agent SDK](../notes/harness/docs-claude-agent-sdk.md),
[Deep Agents](../notes/harness/docs-python-deepagents-overview.md),
[Middleware](../notes/harness/docs-python-langchain-middleware-built-in.md),
[OpenAI's guide](../notes/harness/docs-agents-sdk.md) and [manual](../notes/harness/docs-openai-agents-python.md),
[Codex sandbox](../notes/harness/inside-the-codex-sandbox.md),
[ADK](../notes/harness/docs-adk.md) and [its storage](../notes/persistent-agents/docs-adk-persistence.md),
[Gemini API](../notes/harness/docs-gemini-long-runs.md),
[Grok Agent SDK](../notes/harness/docs-grok-agent-sdk.md),
[Grok Build](../notes/harness/docs-grok-build-harness.md),
[xAI API](../notes/harness/docs-grok-api-long-runs.md).

**What a cached prompt costs**

| | Writing | Reading | Watch out |
|---|---|---|---|
| OpenAI, GPT-5.6 and later | 1.25 times the normal price for 30 minutes, 2.5 times for 12 hours | 0.1 or 0.05 times | On GPT-6.2 and later, text in `instructions` is never cached. Put standing rules in the first `developer` message |
| Google, Gemini 4 | Free. From 12 January 2027, 1.25 times | 0.05 times | Prompts under 4,096 tokens aren't cached, and changing the thinking level loses the saved prompt |
| xAI | No fee or lifetime stated | Price not on the pages we read | Set `prompt_cache_key`, or the next request may reach a server without the cache |

Sources: [OpenAI](../notes/harness/docs-responses-long-runs.md), [Google](../notes/harness/docs-gemini-long-runs.md), [xAI](../notes/harness/docs-grok-api-long-runs.md).

## Where they disagree

| Question | One side | Other side | Our reading |
|---|---|---|---|
| Many agents or one? | [Folding subagents](../notes/harness/building-agents-when-to-fold-subagents-into-your-main-agent-loop.md) says one loop | [Block](../notes/harness/how-block-orchestrates-claude-fable-across-thousands-of-pull-requests.md) and the [C compiler](../notes/harness/building-c-compiler.md) ran dozens or 16. [Grok workflows](../notes/harness/workflows.md) go up to 1,024, and [1,000 agents](../notes/harness/safely-scaling-multi-agent-teams-with-fable-5-2.md) rebuilt a proof in 28.7 hours | One, on the best model you can pay for, unless the pieces are independent and each has its own test, or you need a separate judge or a security wall. The proof and the compiler had an automatic test for every piece. Then a lead with different roles, never identical copies |
| Check every step or only the end? | [Unhobbling](../notes/harness/unhobbling-agent-harnesses.md) wants one check of the finished work | [Better loops](../notes/harness/designing-better-loops-how-to-build-reliable-guardrails-for-multi-agent-coding.md) shows how much a maker's own checks miss | One strict check at the end, with tests the maker hasn't seen. A gate in the middle only before a step that can't be undone |
| Push an agent that wants to stop? | [Unfinished-Bench](../notes/persistent-agents/arxiv-2611.17460.md) shows that pressure to go on makes agents break rules | In the [proof with 1,000 agents](../notes/harness/safely-scaling-multi-agent-teams-with-fable-5-2.md), helpers called 47 of 60 statements impossible, and 54 were done in the end | Order one short attempt when it says "can't be done". Never push past a rule or a failed gate |
| Clear old reasoning and tool results? | [Three patterns](../notes/harness/harnessing-claudes-intelligence.md) recommends it | The [postmortem](../notes/harness/april-23-postmortem.md) and [Mark now](../notes/harness/arxiv-2612.28038.md) show the risk and the cost | Keep reasoning. Clear tool results in rare batches, and only what can be fetched again |
| Load tools on demand? | [MiniMax](../notes/harness/arxiv-2612.13801.md) halved its input tokens that way | [Google's manual](../notes/harness/docs-gemini-long-runs.md) says each search on its servers adds a model call with the full context, which its [announcement](../notes/harness/gemini-api-tool-retrieval.md) leaves out | Send them all while there are few: up to about 10 (Anthropic) or 20 (Google). Above that, compare the whole bill |
| Switch models inside a task? | [Antigravity](../notes/harness/google-antigravity-varun-mohan.md) does, and reports 19% less time | [Second frontier](../notes/harness/second-frontier-of-intelligence.md) decides once, at the first message | Decide at the start, or give the work to a subagent. Antigravity's figure comes without scores or the number of runs |
| When to summarise? | Deep Agents [waits for 85%](../notes/harness/context-engineering-deep-agents-remember.md) of the window | [MiniMax](../notes/harness/arxiv-2612.13801.md) summarises at 60%, which was cheaper. The better answers came from being able to look up the original | At a break between tasks, and always with the full transcript kept where the agent can search it |
| Is it worth editing the prompt? | Weakest part in [AHE](../notes/harness/arxiv-2604.25850.md), and [Rubrics](../notes/harness/arxiv-2612.33053.md) kept 0 of 6 such edits | [RSIBench](../notes/harness/arxiv-2612.41450.md) saw +15.56 with one model, though its untouched scores swing as much | Change code first. Treat a prompt gain as unproven until it repeats |
| Does a merged pull request prove success? | LangChain [counts merges](../notes/harness/second-frontier-of-intelligence.md) | Its own [report](../notes/harness/how-current-models-misbehave.md) shows agents approving themselves | Only if the approver was a person the agent can't act as |
| Do people have to review? | [Harness engineering](../notes/harness/harness-engineering.md) lets agents merge their own work and fixes later | Its own [oversight study](../notes/harness/human-oversight-of-ai-research.md) shows how little people notice afterwards, and people caught only 14% of planted commands [while approving](../notes/harness/rethinking-claude-code-best-practices.md) | Light gates for an internal beta. A person for anything that touches users, money or access, asked rarely and shown the evidence |
| Detailed steps in a skill? | [Rethinking skills](../notes/harness/rethinking-skills-and-prompts-for-gpt-6-astra.md) cuts them for strong models | [Testing skills](../notes/harness/eval-skills.md) shows a sample full of numbered steps | [Anthropic](../notes/harness/rethinking-claude-code-best-practices.md) now sides with cutting. Keep what the model can't know (names, places, limits, finish condition) and cut the rest |
| Who edits shared knowledge? | [Working agents](../notes/harness/everything-you-need-to-take-an-agent-to-production.md) | [A separate curator](../notes/harness/knowledge-factory.md) | A curator, and a person checks what it changes |

## A design built from this

Our own combination. No publication tested it as a whole.

1. **Write the goal, the reason and the finish condition first,** the last as a list something can check. Leave the route open.
2. **One loop, a shell and a few tools.** Load tools on demand only once there are more than 10 to 20.
3. **Remove credentials the job doesn't need.** Put the rest behind a proxy the agent can't read.
4. **Sandbox, with the network closed** except for named hosts, DNS included. Plant bait strings next to what the agent must never open.
5. **Limits on turns, money and calls,** set in code, with room for the longest real job. Show the agent the time that is left. Test before you show it a large token budget: on Fable 5.2, taking one out of the prompt lowered cost at equal performance ([Anthropic](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-fable-5-2)). Stop at the third identical tool call ([Runtime controls](../notes/harness/which-adk-runtime-control-to-choose-and-when.md)).
6. **Keep the start of the prompt fixed.** Don't change tools or effort in the middle of a run.
7. **Offload long results to files.** Clear old ones about every 20 calls, not at each step.
8. **Block the first attempt to finish, once.** Show the original list and check each item.
9. **Keep the deciding tests where the maker can't read or change them.**
10. **A judge from another model family, or told to disagree,** that hasn't seen the maker's reasoning. Count how often it overturns the maker. If the answer is never, it isn't a judge.
11. **Crash each safety check on purpose** before going live, and see whether the action still happens.
12. **Build the final report from the tool log,** including the choices the agent made, not from its memory of it.
13. **Measure the unchanged version several times first.** Then make one change at a time, on tasks kept apart from tuning, and accept only gains larger than the spread. A limit on harm overrules the score.
14. **With each new model, remove parts one by one** and keep only those whose removal hurts. Rules age too: give each a reason and an end date.
15. **Add agents last.** First a better model. Then one owner for each action that can't be undone, one written rule for each shared limit, and evidence passed on instead of verdicts.

## What nobody has shown

- **Which parts matter on today's leading models.** The careful studies use open ones, and vendors
  test their own product.
- **The five SDKs against each other.** We found no independent comparison on the same tasks.
- **How often a model that approves actions is wrong,** except at Anthropic. Grok Build and
  Grok Bot let one decide most actions, and their pages give no error rate.
- **That big teams work without an automatic judge.** The proof and the compiler had one for every piece.
- **That one shape of prompt beats another on today's leading models.** The vendor guides report the effect of single sentences, mostly without sample sizes. In [our own small test](../experiments/prompt-shape/README.md) an old-style prompt and a new one both led to correct code.
- **Quality after cost cuts.** Several savings were measured without scoring the result.
- **What a harness costs people:** reviewing, fixing and maintaining it. One team spent a day in five on
  clean-up before automating it ([Harness engineering](../notes/harness/harness-engineering.md)). No other source counts hours.

## Read these first

1. [How current models misbehave](../notes/harness/how-current-models-misbehave.md): the best reason for limits outside the model.
2. [Designing better loops](../notes/harness/designing-better-loops-how-to-build-reliable-guardrails-for-multi-agent-coding.md): what goes wrong when agents check agents, with numbers.
3. [An empirical study of harness design](../notes/harness/arxiv-2609.20804.md): the cleanest test of single parts.
4. [Harness design for long-running apps](../notes/harness/harness-design-long-running-apps.md): how to remove parts, and why the judge stays.
5. [Staying in the loop](../notes/harness/human-oversight-of-ai-research.md): why the agent's own summary isn't enough.
6. [Governing groups of agents](../notes/harness/multi-agent-governance.md): what goes wrong between agents, and which rule fixes it.
7. [Evidence from scaling agents](../notes/harness/scaling-agents.md): when a bigger team is worth it.
8. The manual of the one you use: [Claude Agent SDK](../notes/harness/docs-claude-agent-sdk.md),
   [Middleware](../notes/harness/docs-python-langchain-middleware-built-in.md), [OpenAI](../notes/harness/docs-openai-agents-python.md),
   [ADK](../notes/harness/docs-adk.md) or [Grok Agent SDK](../notes/harness/docs-grok-agent-sdk.md).
