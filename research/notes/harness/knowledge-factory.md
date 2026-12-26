---
title: "How to build a knowledge factory"
authors: "Harrison Chase"
publisher: LangChain
date: 2026-11-21
url: https://www.langchain.com/blog/knowledge-factory
kind: article
theme: harness
source: lc/knowledge-factory
read: full
---

# How to build a knowledge factory

**In one line:** Let working agents only report what is wrong or missing in company knowledge, and give the editing to a separate background agent that sees those reports, the traces and the original sources.

## Abstract
The article argues that company agents fail for lack of knowledge about how the company works, more than for lack of a better model or more context. Most of that knowledge is unwritten or spread over many documents. The author proposes a system, called a knowledge factory, that collects and maintains it. It has three parts: a tool with which agents flag gaps, a curator agent that updates the knowledge on a schedule, and storage in almost any format. LangChain says it uses the idea for its sales and content agents and inside LangSmith Engine, its agent that reads traces and suggests fixes. No measurements are given.

## Problem
Experienced employees know which data source to trust, whom to ask and why things are done a certain way. An agent starts without any of this. Writing everything down by hand is too much work and goes stale. Letting every agent edit the shared notes makes them disordered and contradictory, because each one is mainly trying to finish its own task.

## What they did

### Context and knowledge are separated
**Context** is everything an agent has in front of it during one task. **Knowledge** is the lasting understanding that helps it do the task properly, such as the definition of a metric. Knowledge becomes part of the context when needed. Raw data that is already well kept elsewhere should be read directly and not copied into the knowledge store.

The name borrows from the software factory, the idea that the best engineers should build the system that produces software, and not the software itself.

### Three kinds of knowledge
| Kind | What it holds | Where it lived in the article's example |
|---|---|---|
| Skills | Procedures, instructions and scripts for doing work the company's way | GitHub, in the usual skills format |
| Domain knowledge | Slow-changing facts and definitions about products, customers and policy | Company wiki |
| Data access guidance | Which source holds what, and how to query it | Skills kept in LangSmith Context Hub |

The third kind matters because a good data warehouse, such as Snowflake or Databricks, is already the source of truth. The agent needs directions to it, not a second copy.

### Three parts of the factory
1. **A flagging tool.** While working, an agent that cannot find something, or finds that a note is wrong, calls a tool to report it. The report states the problem and may propose a correction. The agent does not make the change itself.
2. **A curator agent.** It runs in the background on a schedule and is the one that edits. It needs three inputs:
   - the raw sources, such as Notion and Slack;
   - the traces of other agents, which show what people ask for and how they correct the work, so repeated corrections can become skills;
   - the queue of flagged problems.
3. **Storage.** The author calls this nearly the least important choice. Options named are skills in GitHub, one file in Notion, a format called OKF in Context Hub, or a graph in Neo4j. Skills are becoming the common form for procedures. For facts there is no settled standard, so the advice is to keep the format simple.

### The worked example
An agent prepares a revenue report from BigQuery and Salesforce. It loads a skill for the report style, a wiki page on how annual recurring revenue is calculated, and a skill on querying the raw data.

- During the run it notices that a column has been renamed. It works out the right one, finishes the job and flags the change with a suggested name.
- A finance lead then edits the report with the agent and asks for a new document header that now applies company-wide.
- That night the curator reads the flag and the trace of the conversation. It updates the query skill with the new column and the style skill with the new header.

So one lesson came from an explicit report and the other from a person's correction that nobody had labelled as a lesson.

### Where to begin
The author advises against documenting everything first. Pick one recurring workflow, see where the agent struggles and close that one loop.

## Results
No measurements reported.

## Limits
The author says that how to represent memory is the least explored part and that no standard exists yet for factual knowledge.

Our caution: the evidence is a description of LangChain's own practice, with no error rate for the curator, no cost and no before-and-after comparison. The article does not say who checks the curator. That is a real gap, because the curator reads Slack and user conversations and then writes instructions that other agents will follow. One person's preference, or a planted sentence, could become company policy overnight. The article also does not say what happens when two sources disagree, and it does not discuss who may see knowledge that was derived from restricted sources.

It also pulls against two later LangChain articles, on taking agents to production and on building a company coding agent. Those describe a shared agent memory that the agent builds up while it works, cleaned periodically. Here, shared knowledge is edited by the curator alone.

## Use it
- **Add a tool such as `report_knowledge_issue`** to any agent that reads shared notes. Ask for the source, what was wrong, the evidence and a suggested fix. The name and fields are ours.
- **Remove write access to shared knowledge from working agents**, once more than one agent or person depends on it. Keep per-user preferences separate and writable.
- **Run the curator on a schedule and have it propose changes as pull requests**, when skills are kept in git. A person then approves anything that alters instructions. The review step is our addition.
- **Mine corrections from traces**, especially repeated edits by the person who owns the topic, because they show rules nobody wrote down.
- **Write query guides instead of copying data**, whenever a maintained source of truth exists.
- **Start with one recurring workflow** and count how often the same gap is flagged twice. A falling count is a simple sign that the loop works.

## Quotes
> It's to build a system where doing the work reveals what knowledge is missing, and resolving those gaps makes future work better.

> it should not be kept up to date solely by the agents that use it - they are great at flagging what's wrong or missing

## Related
- LangSmith Engine and LangSmith Context Hub, LangChain products the article names as places where the idea is used.
- "From tasks to goals", listed by the page as related: https://www.langchain.com/blog/from-tasks-to-goals
- "Goal Engineering: How to Design Goals", also listed: https://www.langchain.com/blog/goal-engineering
