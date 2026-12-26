# What happens when your own safety check crashes?

Our own test, run on 2026-12-26. The manuals of LangChain, OpenAI and Google don't fully answer
this question, so we asked the code. A fake model always asks for a tool called `pay`. The check
that should guard the tool raises an error. Then we look at whether `pay` ran. No network or key
is needed.

| Library | Which check crashes | Did the tool run? | The run |
|---|---|---|---|
| LangChain 1.7.1 | `wrap_tool_call` or `after_model` middleware | No | stops with the error |
| OpenAI Agents SDK 0.30.0 | tool guardrail, `needs_approval` function, or `on_tool_start` hook | No | stops with the error |
| OpenAI Agents SDK 0.30.0 | input guardrail in its default, parallel mode | **Yes** | stops with the error, too late |
| OpenAI Agents SDK 0.30.0 | input guardrail with `run_in_parallel=False` | No | stops with the error |
| Google ADK 2.17.1 | `before_tool_callback` on the agent or in a plugin, or the `require_confirmation` function | No | stops with the error |
| Google ADK 2.17.1 | a callback that catches its own error and returns `None` | **Yes** | goes on as if approved |

In the third row the check took half a second before it crashed. A check that crashes at once may
still win the race.

We also gave ADK an endless loop with `max_llm_calls=3`: the tool ran three times, then the run
stopped with `LlmCallsLimitExceededError`.

**Limits:** one tool, Python only, one version of each library, no streaming. Claude's SDK, Grok's
SDK and the hosted services aren't in this test. For those the summaries rely on the manuals.

```sh
python3 -m venv v && v/bin/pip install langchain==1.7.1 openai-agents==0.30.0 google-adk==2.17.1
v/bin/python langchain_test.py; v/bin/python openai_agents_test.py; v/bin/python google_adk_test.py
```
