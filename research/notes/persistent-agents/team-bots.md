---
title: "Team Bots: shared AI teammates that learn as they work"
authors: "xAI (no person named)"
publisher: xAI
date: 2026-09-28
url: https://grok.com/news/team-bots
kind: article
theme: persistent-agents
source: gk/team-bots
read: full text; the launch film is not in the text; the product documentation was checked for one point, named in Limits
---

# Team Bots: shared AI teammates that learn as they work

**In one line:** One shared agent per account, project or function, with private conversations for each person and shared skills for all, becomes the place where a team's knowledge collects.

## Abstract
xAI (SpaceXSI in the text) launches Team Bots, persistent agents that a whole team uses. Each combines files and instructions, app connections, credentials and memory for one role. The post describes four that run inside the company, for sales accounts, engineering, marketing and data questions, and shows where people still decide in some of them. The most reusable ideas are a daily briefing prepared overnight, read-only access for the data agent, and a preview before final sign-off. The figures are the company's own and one customer's, and they measure volume or money recovered, not errors.

## Problem
When everyone builds their own agent, each has to be given the same files, access and know-how, and what one person teaches it stays with that person. Teams also wait on a few experts: for an analyst, an engineer or an approval from headquarters in another time zone.

## What they did

### What a Team Bot holds
- **Context:** files, instructions and skills, such as brand guides.
- **Plugins:** connections to apps, set up by each person or once for the team.
- **Credentials:** access to outside APIs that have no plugin.
- **Memories:** what it learns in its role.

Conversations are private to each person, and the Bot keeps separate context and memories for each user. Skills are shared. In Slack the Bot has its own handle, and everyone in the channel sees its answers.

### Four Bots in use

| Bot | Work it does | What stays with people or is limited |
|---|---|---|
| Customer Bot, one per major account | Reads news, recorded calls, documents and Slack every night; posts a morning briefing with next steps and drafts for each role | People act on the drafts |
| Engineering Bot | Follows decisions, sorts bug reports, creates tickets, starts cloud agents for well-defined fixes | Skills say when to ask for help and what evidence a finished change needs |
| Marketing Bot | Reviews drafts against brand rules; makes website changes that passed review | Posts a preview link for final sign-off; anyone on the marketing team can ship |
| Data Bot | Queries approved tables, investigates, draws charts, updates dashboards by a set procedure | Shared read-only credentials for the warehouse |

The Customer Bot keeps the account's decisions while people come and go, and the post calls it the system of record. Data Bot received an existing library of skills that analysts had spent two years writing. It remembers corrections to its queries, so one person's correction improves the answers for everyone.

### Building it with itself
While making this feature, the team let its Engineering Bot steer a project of hundreds of cloud agents and report progress and blockers in Slack.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| Money saved for customers | over $120,000, from hundreds of policies | Harper, an insurance firm; statement by its chief executive on a Bot that finds lapsed policies; no period given |
| Time to build that Bot | 24 hours | same statement |
| Pull requests shipped | more than 100 a day | five-person team building Team Bots, by the company's own count |
| Time to launch Team Bots | a few weeks | same team; no planned time given |
| Tables covered by Data Bot's skills | more than 45,000 | the company's own warehouse |

## Limits
The feature is a public beta. The authors name no weakness.

Our caution: pull requests per day measure volume, and the post does not say how many were reviewed, reverted or faulty. The Harper figure comes from a customer chosen by the vendor, with no comparison to the manual process it replaced.

Two statements about memory pull against each other. Memories are separate for each user, yet corrections to Data Bot reach everyone. The post does not explain what crosses that line or who checks it. The product documentation (note: [docs-grok-bot](docs-grok-bot.md)) does: lessons for the whole team wait until the owner or a manager of the Bot approves them. Shared credentials raise a similar question, because anyone who can talk to the Bot gets the reach of its login. Read-only access limits damage but not who sees the data. An agent's memory as system of record is also risky, since it holds what the agent noted, not necessarily what was decided.

## Use it
- **Build one agent per shared role or account**, when several people need the same context and would otherwise each teach their own.
- **Keep conversations private and share skills.** Send lessons that change the agent for everyone through one owner.
- **Give a question-answering agent read-only credentials for approved tables**, and only ones that everyone allowed to talk to it may see.
- **Hand the agent existing written procedures first.** The data team's two years of skills came before the Bot.
- **Ask for a preview and a final yes before anything goes public**, as the Marketing Bot does.
- **Write decisions into the team's own system as well**, so that the agent's memory is never the only record.

## Quotes
> what evidence a change needs before it is complete

> what it learns from one person improves the answers it gives everyone

## Related
The post links to no other publication. Closest in this library:
- [Introducing Grok Bot 1.0](https://grok.com/news/grok-bot-1-0) (note: [grok-bot-1-0](grok-bot-1-0.md)) extends these shared agents and adds safeguards.
- [How we rebuilt LangSmith Chat into a persistent agent](https://www.langchain.com/blog/how-we-rebuilt-langsmith-chat-into-a-persistent-agent) (note: [how-we-rebuilt-langsmith-chat-into-a-persistent-agent](how-we-rebuilt-langsmith-chat-into-a-persistent-agent.md)) makes the opposite choice on access: its agent has none of its own and always uses the asker's.
- [Goal Engineering](https://www.langchain.com/blog/goal-engineering) (note: [goal-engineering](goal-engineering.md)) reports that one agent per customer account made review harder and kept lessons apart, a warning for the Customer Bot.
- [How to build a knowledge factory](https://www.langchain.com/blog/knowledge-factory) (note: [knowledge-factory](../harness/knowledge-factory.md)) gives the upkeep of shared knowledge to a separate agent.
