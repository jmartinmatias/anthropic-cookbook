---
title: "How Google Builds a Data Center Supply Chain AI Platform with ADK and MCP"
authors: "Nick Roan, Nestor Trejo Gimenez"
publisher: Google
date: 2026-12-22
url: https://developers.googleblog.com/how-google-builds-a-data-center-supply-chain-ai-platform-with-adk-and-mcp/
kind: article
theme: harness
source: gg/how-google-builds-a-data-center-supply-chain-ai-platform-with-adk-and-mcp
read: full (the architecture diagram is not in the text)
---

# How Google Builds a Data Center Supply Chain AI Platform with ADK and MCP

**In one line:** Before the agent may write a database query, it looks up the business term in a catalogue that names the right tables and the filters that must be applied; code then checks the query and does the arithmetic.

## Abstract
Google built an internal assistant that answers questions about equipment for its data centres, such as whether enough chillers have been ordered. The facts are spread over more than 100 data sources. The agent first translates the question into defined business terms, then writes SQL that is checked by a parser, and leaves all calculation to code. The same catalogue and tools are offered to coding agents through a remote MCP server. MCP, the Model Context Protocol, is a standard way to connect agents to tools. The article tells one success story and claims faster development. It gives no accuracy, error rate, number of users or cost.

## Problem
Heavy equipment takes from 9 to more than 12 months to make, so one missing batch can delay a whole hall. Orders, supplier promises, contracts, parts lists and building schedules live in more than a dozen systems. Planners had to compare them by hand. Engineers who wanted a dashboard had to find the right tables, request access, and explain unwritten rules to their coding agents. Putting all the table descriptions into one prompt gave invented joins and forgotten filters.

## What they did

### Terms before tables
A business term such as "supplier deliveries" is stored as a versioned contract. It holds:
- the authoritative tables;
- the `WHERE` filters that must always be there, for example the purchasing organisation;
- which snapshot of the data to use;
- which source wins when two disagree.

For deliveries, the contract demands a union of four channels and a count of distinct sites in the database, so the model cannot look at one table and count in prose.

### The agent
It is an `LlmAgent` in Google's Agent Development Kit (ADK) with the model `gemini-4-hydrogen` and, in the printed example, two tools:
- `resolve_business_concept` returns the tables, filters and rules for a question. The instruction says to call it first.
- `execute_validated_sql` checks the query with the parser `sqlglot`, then runs it on Spanner or BigQuery. It demands full column names and a fixed snapshot, and repairs and retries queries with errors.

### Access outside the model's reach
There are two access levels. The level is set at sign-in and kept in the tool's state as `user_tier`. The model cannot choose it.

### Documents
For questions over many contracts, a search narrows the list. Parallel workers then extract fixed fields as JSON, such as the payment trigger, the percentage, the days and the exact clause. Python adds up and checks the results.

### One layer for two groups
Planners use a chat assistant that reads live data and does not overwrite plans. Engineers connect their coding agents to the same catalogue and tools through the MCP server, and work under their own access level.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Data sources covered | 100+ | Google's own count |
| Missing equipment found | One shortage of several chillers, months before the site was due | One case, in the first weeks of use |
| Finding the right tables | "weeks" reduced to "minutes" | Claim without a method or a sample |

No quality or speed measurements reported.

In the one case, a planning system had silently dropped rows, so dozens of units already delivered were counted twice as spare stock. A manager and a planner used the agent to compare orders, receipts, tickets and plans. It listed every unit for people to verify, which let management change the order in time.

## Limits
The authors admit no failures or open problems.

**Our caution:** Google describes its own system with its own products.
- One success is not a rate. How often the assistant was wrong, or missed something, is not said.
- The article speaks of an automated auditor, but in the example two people were asking. Whether it would have raised the alarm by itself stays open.
- In the printed code, calling the catalogue first is only an instruction to the model. The code sample does not show a check that a query contains the filters the contract demands.
- Someone has to write and maintain the contracts. The effort is not mentioned, and an error in a contract would reach every answer and every tool built on it.
- Wrong access levels, and instructions hidden in supplier documents, are not discussed.

## Use it
- **Write down business terms as versioned files** with tables, filters and precedence, when several people or agents query the same data. Start with the terms that cause most mistakes.
- **Make the order compulsory in code**: refuse a query that carries no reference to a term already looked up. This goes further than the article.
- **Parse every generated query before running it**, and compare its filters with the contract.
- **Keep the user's access level in state set at sign-in**, never in an argument the model fills in.
- **Let the model extract and let code calculate**, whenever an answer contains sums or counts.
- **Return the table, the snapshot date and the clause with each answer**, so that a person can check it.

## Quotes
> Use LLMs for Unstructured Extraction, Never for Exact Math

> an answer without provenance is unusable

> Never estimate math in prose when a deterministic tool is available.

## Related
The article points to the ADK documentation and to a post called "BigQuery meets Google ADK & MCP". The links are not in our copy. Library notes:
- [Knowledge factory](knowledge-factory.md) also gives many agents one shared source, and says who may change it.
- [LangSmith tool gateway](langsmith-tool-gateway.md) likewise decides identity and access outside the agent.
- [Codex as a platform](codex-as-a-platform.md) has the same division: the application owns data, rules and approvals.
