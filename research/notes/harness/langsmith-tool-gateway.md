---
title: "LangSmith Tool Gateway: Secure, governed tool use for agents"
authors: "Karthic Subramanian"
publisher: LangChain
date: 2026-11-19
url: https://www.langchain.com/blog/langsmith-tool-gateway
kind: article
theme: harness
source: lc/langsmith-tool-gateway
read: full; five figures and a two-minute video have only captions in the cached text
---

# LangSmith Tool Gateway: Secure, governed tool use for agents

**In one line:** Put one proxy between agents and all their tools, so that which tools exist, whose identity is used, what is refused and what is recorded are decided outside the agent.

## Abstract
This article announces the public beta of LangSmith Tool Gateway, a managed layer that every tool call passes through. An agent connects to a single address that exposes a chosen set of tools. For each call the gateway settles the identity, adds the credentials, applies refusal and approval rules, and records the call. The argument is that writing this separately for each agent stops working as users, tools and agents multiply. The article explains the design and the setup but gives no performance, cost or security figures. Some of the controls it describes require contact with the sales team or an enterprise plan.

## Problem
Agents increasingly run on schedules or events, with nobody watching each step. Teams usually begin by writing a sign-in flow for each provider, keeping tokens beside the agent and adding routing for each tool. That works for a small trial. It breaks with many users who all have different permissions.

The article's example is a large US retailer with over 50 MCP servers (servers that offer tools through the Model Context Protocol) and more than a thousand tools. Two agents need opposite treatment:

- a **store assistant** answers staff questions and must use each employee's own access to stock, schedules and email;
- an **inventory agent** runs at 3 a.m. with its own service credentials.

Each should see a small approved set of tools and use the right credentials. With a full tool server and hard-coded keys, no deterministic check stops the wrong tool or key from being used, and the security team cannot verify what happened.

## What they did

### Access: which tools
- **Register once.** Add an MCP server by address, or switch on a built-in one.
- **Tool kit.** A kit is a chosen set of tools behind one address. An agent connected to it sees only those tools. Kits can be shared in a workspace or kept personal.
- **Search mode.** Loading hundreds of tools slows the agent and makes choosing harder. In this mode the agent searches its kit and loads only what fits the current task.

### Access: as whom
Every call maps to one of two identities.

- **Acting as the user.** An identity provider such as Okta or Entra ID says who the person is, and each person connects their account once. If they have not done so, the call returns a sign-in link, waits, and then continues.
- **Acting as the agent.** Credentials belong to the agent, set directly or through a **profile**, a set of shared credentials that an administrator connects once and that several background agents can reuse.

### Control: what is refused or confirmed
- **Deny policies** block tools for a user, a service key or a combination, or for everyone with listed exceptions. They can be set for a workspace or the whole organisation. Administrators can also switch off entire servers.
- **Approval policies** make the user confirm a sensitive call in their MCP client before it runs. The example is any write to the data warehouse.

### Visibility: what is recorded
- With tool-call tracing on, each call records the tool, server, user, outcome and duration, and which credentials were used. The data sent to and returned by the tool is not stored in this record.
- The calls appear inside the agent's own trace, so a failure can be seen at the step where it happened.
- On enterprise plans an audit log lists which tool ran and as whom across the organisation. It is meant to answer questions such as what an agent did overnight and with which credentials.

### Built-in servers
| Sign-in | Services named |
|---|---|
| LangSmith runs the OAuth app and the user clicks to connect | Google, Microsoft, Salesforce, GitHub, Linear, LinkedIn |
| API key, or none for public tools | Parallel search, Exa, Tavily, Apollo, Ashby, Pylon, web page reading |

### Setup
Open Tools in LangSmith, add a server, connect an account or key, build a kit, and point the client at the kit's address. Any MCP client works. The article names LangChain, Deep Agents, LangSmith Managed Agents, Claude Code and Cursor.

A sister product, **LLM Gateway**, does the same for model calls. It covers spending limits, rate limits, fallback models and removal of personal data and secrets.

## Results
No measurements reported. The retailer's numbers above describe its size and are not a result of using the gateway.

## Limits
The product is in public beta. The closing lines say that deny policies and the audit log are available on request from the team, and the audit log belongs to enterprise plans. The author states no technical limits.

Our caution: this is a launch article. It gives no added delay per call, no accuracy for search mode, no behaviour when the gateway is down and no security review.

- **It governs only calls that go through it.** An agent with a shell can bypass the gateway with any credential it finds. LangChain's later report on model misbehaviour describes that case, with a colleague's token left in the environment.
- **Not storing the data protects privacy and weakens investigation.** The gateway record shows that an agent wrote to a system as a certain person, not what it wrote.
- **Approval in the MCP client assumes someone is there.** The article does not say what happens to an unattended run at 3 a.m. that reaches such a call.
- **Shared profiles blur responsibility.** If several agents use the same credentials, the outside service sees a single identity.

## Use it
- **Give each agent its own small kit** once a tool server offers more than the task needs. Leaving a tool out is stronger than an instruction not to use it.
- **Choose the identity for each tool call by who asked**: the person's for requested work, a service identity for scheduled work. Never let the model make the choice.
- **Remove all other credentials from the agent's machine** when you add a gateway, or its rules can be avoided.
- **Decide what an unattended run does at an approval**, before scheduling it: pause and save, skip and report, or refuse.
- **Keep call arguments, or a hash of them, in a restricted store** for tools that write, spend or delete, if you may need to reconstruct events. This is our addition.
- **Load tools by search** when a kit is large, and measure how often the right tool is found.

## Quotes
> When connected to a specific tool kit, an agent only sees the tools bundled in it.

> Sensitive data stays out of the record, since data sent to the tool or by the tool is not stored.

## Related
- LangSmith LLM Gateway, the companion product for model calls. The link is not in the text we read.
- "Patterns for building persistent agents", listed by the page as related: https://www.langchain.com/blog/patterns-for-building-persistent-agents
