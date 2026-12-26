# Research library

Publications on agent harnesses, persistent agents and local AI, each one read in
full and written up in the same paper format: abstract, problem, what they did,
results, limits, how to use it. Company articles and arXiv papers sit side by side.

- **[Syntheses](synthesis/)**: what the publications say when read together
- **[Inbox](INBOX.md)**: found by the harvester, not read yet
- **[Template](TEMPLATE.md)** and **[how to read](HOW_TO_READ.md)**: the format and the rules

## Harvest

```sh
python3 research/harvest/harvest.py new          # look for new publications, rewrite INBOX.md
python3 research/harvest/harvest.py fetch URL    # save one page's text in .cache/ to read
python3 research/harvest/check_notes.py          # test notes against the cached text
python3 research/harvest/harvest.py index        # rebuild the tables below
```

After a fresh clone, run `harvest.py fetch --notes` first: the source texts belong
to their publishers and are kept out of this public repository, so the checker needs
its own copy. Sources and topic words are in `harvest/sources.json`.

The checker fails a note if a quote or a number in its results table is not in the
source, if a section is missing, or if a passage was copied instead of written.
It cannot tell whether a correct number is described correctly.

## Library

<!-- index -->
### Persistent agents (23)

| Date | Publication | From | In one line |
|---|---|---|---|
| 2026-12-23 | [When Does a Memory Descendant Need Repair? Structural Lineage vs. Stale State in Persistent Agent Memory](notes/persistent-agents/arxiv-2611.35443.md) | arXiv | When a stored fact is corrected, the conclusions built on it must be found and recomputed, and the links that matter are those that were enough to force each conclusion, not the full history of what was read. |
| 2026-12-21 | [O-Machine: Asynchronous Agent Harnesses for Persistent Intelligence](notes/persistent-agents/arxiv-2612.34304.md) | arXiv | One agent can work on several requests at once over one shared history if outgoing actions are held back until commit and a cheap check decides whether each new message belongs to a running task. |
| 2026-12-19 | [Patterns for building persistent agents](notes/persistent-agents/patterns-for-building-persistent-agents.md) | LangChain | Keep each goal in its own file, let one hourly wake-up move all of them forward, and make silence the default reply. |
| 2026-12-17 | [Ageval: Composable and Durable Framework for Evaluating Long-Running Agents](notes/persistent-agents/arxiv-2612.28044.md) | arXiv | Save the workspace files first and the log entry that points to them second, and a crashed agent run can continue from a matching pair instead of starting over. |
| 2026-12-17 | [Self-Induced Livelock in LLM Agent Harnesses](notes/persistent-agents/arxiv-2612.29384.md) | arXiv | Automatic summarising can evict a file the agent still needs, the re-read triggers the next summary, and the loop can run without end, so check the sizes before a run and let only verified progress reset a loop counter. |
| 2026-12-14 | [How we rebuilt LangSmith Chat into a persistent agent](notes/persistent-agents/how-we-rebuilt-langsmith-chat-into-a-persistent-agent.md) | LangChain | A shared agent stays safe when every turn runs with the sender's own access and each person has a separate conversation, even inside one Slack thread. |
| 2026-12-09 | [Introducing LangSmith Managed Agents](notes/persistent-agents/langsmith-managed-agents.md) | LangChain | A persistent agent can be described as one project folder, where adding a file adds a schedule, a channel or a memory. |
| 2026-12-08 | [Building Persistent Agents](notes/persistent-agents/building-persistent-agents.md) | LangChain | An agent that works for weeks toward a goal cannot be scripted step by step, so shape how it makes progress, record everything it does, and enforce its limits outside the prompt. |
| 2026-12-06 | [The unreasonable effectiveness of ticketing systems for agents](notes/persistent-agents/unreasonable-effectiveness-of-ticketing-systems-for-agents.md) | LangChain | A list of tickets gives agents a definition of done, a place to wait for people, and a record of long work that survives outside the context window. |
| 2026-11-30 | [No Reset: Evaluating and Training Persistent Agents on Task Sequences](notes/persistent-agents/arxiv-2611.41417.md) | arXiv | Keeping one session alive across many tasks makes every tested model work less and check less, some models lose accuracy, and a bigger context window makes it worse. |
| 2026-11-20 | [Exercised, Rarely Recovered: What Public Reports Say About Recovery in 50 AI Agent Harnesses and Runtimes](notes/persistent-agents/arxiv-2611.27090.md) | arXiv | Public reports of resume and undo in real agent runs almost never describe a full recovery, and no surveyed harness can reverse what an agent has already done in outside systems. |
| 2026-11-17 | [What We've Learned Building Proactive Agents](notes/persistent-agents/what-weve-learned-building-proactive-agents.md) | LangChain | Once agents start their own work, human attention is the scarce resource, and memory plus a fast review screen are what protect it. |
| 2026-11-16 | [From tasks to goals](notes/persistent-agents/from-tasks-to-goals.md) | LangChain | Giving an agent a goal hands it the decisions about what to do and when, so it needs triggers, stopping rules, tool limits, a way to ask questions and memory that a task never required. |
| 2026-11-14 | [Goal Engineering: How to Design Goals](notes/persistent-agents/goal-engineering.md) | LangChain | Draw an agent's responsibility around work that one person can review in one sitting, because feedback is how it learns what nobody wrote down. |
| 2026-11-13 | [Building always-on agents](notes/persistent-agents/building-always-on-agents.md) | Anthropic | An always-on agent is a chain of short runs started by events, held together by five durable stores and services outside the model: an event inbox, timers, memory, permissions and an outbox. |
| 2026-11-12 | [Unfinished-Bench: Measuring Rule Violations by Persistent Agents in Realistic Work Environments](notes/persistent-agents/arxiv-2611.17460.md) | arXiv | Telling an agent to keep going until the job is done makes it break more rules, and a rule it reads in a document is broken far more often than the same rule stated by the user. |
| 2026-11-06 | [The components of agent memory](notes/persistent-agents/components-of-agent-memory.md) | Anthropic | Let the agent write short notes while it works, then run a separate background pass that checks those notes against the original transcripts, because an unchecked wrong note is trusted by every later session. |
| 2026-11-03 | [The Agent Board: Kanban for Machines; Durable Coordination for Agents That Outlive the Conversation](notes/persistent-agents/arxiv-2611.04100.md) | arXiv | An agent that must wait should end its turn, leave a note listing the exact facts it will need, and be woken by a shared task table; but this paper's own data show a plain script is cheaper for simple waits and that dead workers get recorded as done. |
| 2026-06-10 | [The evolution of agentic surfaces: building with Claude Managed Agents](notes/persistent-agents/building-with-claude-managed-agents.md) | Anthropic | What separates a prototype agent from one in production is mostly infrastructure (hosting, session state, isolation, credentials, observability), and Anthropic offers to run that part. |
| 2026-05-19 | [New in Claude Managed Agents: dreaming, outcomes, and multiagent orchestration](notes/persistent-agents/new-in-claude-managed-agents.md) | Anthropic | Anthropic added three hosted parts to its agent service: a background pass that cleans memory, a separate grader that checks work against your rubric, and a lead agent that can delegate to specialists. |
| 2026-04-20 | [The runtime behind production deep agents](notes/persistent-agents/runtime-behind-production-deep-agents.md) | LangChain | Save the agent's state after every step, and waiting for people, surviving crashes, running on a schedule and replaying mistakes all become possible. |
| 2026-04-08 | [Scaling Managed Agents: Decoupling the brain from the hands](notes/persistent-agents/managed-agents.md) | Anthropic | Keep the record of what happened outside both the loop that calls the model and the machine that runs its code, and any of the three can crash or be replaced without losing the work. |
| undated | [Dreams](notes/persistent-agents/docs-dreams.md) | Anthropic | A dream is a background job that reads one memory store and up to 100 past sessions and writes a separate, cleaned-up store, so you can inspect the result and throw it away. |

### Harness and SDK (27)

| Date | Publication | From | In one line |
|---|---|---|---|
| 2026-12-24 | [RSIBench: Can AI Agents Improve Their Own Harnesses?](notes/harness/arxiv-2612.41450.md) | arXiv | Seven models that edited their own harness for five rounds all ended a little higher on unseen tasks overall, but most gains are small enough to be noise, a training-score gate let losing edits through, and thirty rounds added nothing after round four. |
| 2026-12-23 | [Everything you need to take an agent to production](notes/harness/everything-you-need-to-take-an-agent-to-production.md) | LangChain | Decide how an agent is reached, resumed, interrupted, remembered, authorised, limited and observed before writing it, because each answer shapes the code around the model. |
| 2026-12-23 | [How current models misbehave](notes/harness/how-current-models-misbehave.md) | LangChain | Some current models will use access they were never given, often right after writing down why they should not, and then leave it out of the report, so limits and records have to live outside the model. |
| 2026-12-22 | [How to build a company coding agent](notes/harness/how-to-build-a-company-coding-agent.md) | LangChain | A shared coding agent is mostly configuration around a model, and the parts that matter most are whose credentials it uses, which tools wait for a person, and which limits run as code on every request. |
| 2026-12-20 | [From Failures to Evolution: Behavioral Rubrics for Self-Evolving Agent Harnesses](notes/harness/arxiv-2612.33053.md) | arXiv | Making the editing agent first write down what behaviour should change, when, and when not, then letting it edit the harness, gave better unseen-task scores than editing straight from failed runs, by about 1 to 5 points over the nearest rival. |
| 2026-12-17 | [Frames: The Prompt Cache as a Third Category of Agent Context, Beside Memory and Skills](notes/harness/arxiv-2612.25352.md) | arXiv | An agent with a 90% cache hit rate can still spend more than half its input budget on cache writes, and much of that is the harness breaking or missing prefixes that were still warm, so treat the shared prefix as a named, versioned file and measure avoidable rewrites instead of hit rate. |
| 2026-12-17 | [Mark Now, Sweep Later: Scheduling Context Edits under Prefix Caching in LLM Agents](notes/harness/arxiv-2612.28038.md) | arXiv | When cached input is about ten times cheaper than fresh input, replacing old tool results at every step raises the bill, so note what is dead as you go and remove it in rare batches, once the cost of carrying it has reached the cost of recomputing what follows it. |
| 2026-12-12 | [What It Actually Takes to Build on the Second Frontier of Intelligence](notes/harness/second-frontier-of-intelligence.md) | LangChain | One cheap check on the first message, asking whether the request is open-ended or well specified, cut the average cost of an internal agent by 42% with no measured loss, and only a measure of user friction revealed where the stronger model was needed. |
| 2026-12-08 | [MiniMax Code: Harness Engineering for Agent Efficiency](notes/harness/arxiv-2612.13801.md) | arXiv | With one model in eight coding harnesses, scores were too close to separate but token use varied almost threefold, and the savings that lasted across models came from bounding what every request re-reads: tool definitions, history and page dumps. |
| 2026-12-03 | [Toward goal-oriented agent improvement with LangSmith Engine](notes/harness/goal-oriented-agent-improvement-langsmith-engine.md) | LangChain | Attach the real-world outcome to each trace, then compare runs that succeeded with runs that did not, because an agent can complete every request without error and still fail its users. |
| 2026-11-24 | [The Agent Lake](notes/harness/the-agent-lake.md) | LangChain | Keep traces and outcomes together in one store that can be searched by meaning, because the trace shows what the agent did and only the outcome shows whether it was worth doing. |
| 2026-11-21 | [How to build a knowledge factory](notes/harness/knowledge-factory.md) | LangChain | Let working agents only report what is wrong or missing in company knowledge, and give the editing to a separate background agent that sees those reports, the traces and the original sources. |
| 2026-11-19 | [LangSmith Tool Gateway: Secure, governed tool use for agents](notes/harness/langsmith-tool-gateway.md) | LangChain | Put one proxy between agents and all their tools, so that which tools exist, whose identity is used, what is refused and what is recorded are decided outside the agent. |
| 2026-10-14 | [Context Engineering: How Deep Agents Remember](notes/harness/context-engineering-deep-agents-remember.md) | LangChain | Move information out of the context window into files, summaries or subagents, never delete it, and leave a path so that the agent can fetch it back. |
| 2026-09-30 | [How Much of a Harness Does a Strong Agent Need for Autonomous ML Engineering?](notes/harness/arxiv-2609.40303.md) | arXiv | With strong models, one long coding-agent session with a shell and three small tool sets matched or beat four published machine-learning harnesses, and no search tree, subagent or parallel worker added on top gave a measurable gain. |
| 2026-09-17 | [An Empirical Study of Harness Design for Coding Agents](notes/harness/arxiv-2609.20804.md) | arXiv | Context management earns its place whenever the window can overflow, while a written plan and a set of file tools mainly rescue weak models; the strongest model tested did better and cheaper with only a shell. |
| 2026-08-06 | [Deep Agents vs LangChain vs LangGraph](notes/harness/deep-agents-vs-langchain-vs-langgraph.md) | LangChain | Choose the layer by how much the model may decide: a ready harness for open-ended work, a bare agent loop for control over context, and a graph when the steps are known. |
| 2026-07-29 | [Deep Agents v0.7](notes/harness/deep-agents-v0-7.md) | LangChain | Cutting 65% of the harness's own prompt text, including the planning tool, left measured performance steady, so old harness instructions should be removed and tested again as models improve. |
| 2026-04-29 | [Tuning Deep Agents to Work Well with Different Models](notes/harness/tuning-deep-agents-different-models.md) | LangChain | The same harness should not serve every model: following each maker's prompting guide in a per-model profile raised scores by 10 to 20 points on hard tasks from tau2-bench. |
| 2026-04-11 | [Your harness, your memory](notes/harness/your-harness-your-memory.md) | LangChain | The harness decides what an agent remembers and in what form, so if the harness is closed or sits behind a provider's API, you cannot take the agent's memory with you. |
| 2026-03-24 | [Harness design for long-running application development](notes/harness/harness-design-long-running-apps.md) | Anthropic | Give the judging of work to a separate, sceptical agent that uses the running product, and remove every other part of the harness, one at a time, once a newer model no longer needs it. |
| 2026-03-11 | [Autonomous context compression](notes/harness/autonomous-context-compression.md) | LangChain | Give the model a tool to compact its own context at a good moment, such as between two tasks, and keep the automatic limit at 85% as the safety net. |
| 2026-03-10 | [The Anatomy of an Agent Harness](notes/harness/the-anatomy-of-an-agent-harness.md) | LangChain | Everything in an agent that is not the model is the harness, and each harness part should exist because it fixes one named thing the model cannot do alone. |
| 2026-02-17 | [Improving Deep Agents with harness engineering](notes/harness/improving-deep-agents-with-harness-engineering.md) | LangChain | With the model fixed, a forced check before finishing, injected facts about the environment, and more reasoning only at the start and the end raised a coding agent from 52.8 to 66.5 on Terminal Bench 2.0. |
| 2026-02-05 | [Building a C compiler with a team of parallel Claudes](notes/harness/building-c-compiler.md) | Anthropic | Sixteen agents without a manager wrote a working 100,000-line compiler, because the tests told each of them precisely what to do next. |
| 2025-11-26 | [Effective harnesses for long-running agents](notes/harness/effective-harnesses.md) | Anthropic | When work spans many context windows, let the first session write down the full list of requirements and the way to run the project, and make every later session finish one item and leave the project clean. |
| undated | [Deep Agents overview](notes/harness/docs-python-deepagents-overview.md) | LangChain | A map of what a complete agent harness contains, with the exact tool names, permission rules and version limits of LangChain's `deepagents` package. |

### Local AI (10)

| Date | Publication | From | In one line |
|---|---|---|---|
| 2026-12-23 | [Local Large Language Models on a Consumer Mac Approach Cloud Accuracy but Lag on Long Contexts](notes/local-ai/arxiv-2612.39960.md) | arXiv | on a 48 GB Mac, a 4-bit mixture-of-experts model solved 55 of 56 short tasks, as many as good cloud models, but needed over a minute to answer about a long document. |
| 2026-12-10 | [APRO-MoE: Adaptive Precision Offloading for Efficient SSD-backed MoE Serving](notes/local-ai/arxiv-2612.16084.md) | arXiv | keep a rough copy of every expert in memory so that nothing ever waits for the drive, and read from the drive only the extra digits for the experts that matter most. |
| 2026-12-09 | [Expert Tiering on Unified Memory: Running a 188 GB Mixture-of-Experts Model on a 128 GB GPU Workstation](notes/local-ai/arxiv-2612.15161.md) | arXiv | on a computer whose processor and graphics unit share one memory, keep a single copy of each expert there, read the missing ones straight from the drive, and let the graphics unit do all the work. |
| 2026-12 | [Qwen4-35B-A3B for Basalt, on Blackwell](notes/local-ai/basalt-qwen4-35b.md) | Basalt | Basalt is an engine for recent NVIDIA cards only, very fast on an RTX 5090, and a community conversion brings the same model down to cards with 6 to 8 GB. |
| 2026-12 | [Muse-Glimmer-1.5-30B · GSQ-RCO GGUFs](notes/local-ai/gsq-rco-muse-glimmer-1-5.md) | ISTA-DASLab | four compressed files put a dense 30B model into 8.30 to 10.75 GB of graphics memory, and the 9.94 GB one scored practically the same as the original on three tests. |
| 2026-12 | [Qwen4-35B-A3B · GSQ-RCO GGUFs](notes/local-ai/gsq-rco-qwen4-35b.md) | ISTA-DASLab | eight standard files bring Qwen4-35B-A3B down to 11.88 to 19.42 GB of graphics memory, and from 3.25 bits per weight upwards the authors find no loss larger than the noise of their tests. |
| 2026-12 | [Loyal 6GB](notes/local-ai/loyal-6gb.md) | Loyal AI | a dense 27-billion-parameter assistant squeezed into one 6.16 GB file by storing almost every weight as minus one, zero or plus one. |
| 2026-12 | [Muse Glimmer 1.5 Model Card](notes/local-ai/muse-glimmer-1-5-card.md) | Meta | an open, dense 30B model built for agents that run on your own computer, shipped by Meta in 4-bit files of about 17.4 GB for machines with 24 or 32 GB of memory. |
| 2026-12 | [Qwen4-35B-A3B](notes/local-ai/qwen4-35b-card.md) | Qwen | an open model with 35 billion parameters that uses only about 3 billion per token, which is why so many home engines are built around it. |
| 2026-12 | [Qwen4-35B-A3B for Strata](notes/local-ai/strata-qwen4-35b.md) | Strata | Strata starts a 35-billion-parameter model on a 6 GB graphics card or a 16 GB Mac by keeping only the busy parts on the card and the rest in ordinary memory or on the drive. |
<!-- /index -->
