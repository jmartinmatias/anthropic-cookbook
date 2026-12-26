---
title: "Grok Bot overview, and 24 more pages of its manual"
authors: "xAI"
publisher: xAI
date: 2026-12-26
url: https://docs.grok.com/grok-bot/overview
kind: docs
theme: persistent-agents
source: gk/docs-grok-bot
read: 25 pages in full as served on 2026-12-26, which is the date read because no page prints a "last updated" date (overview, how it works, Bots, chats, files, computer and apps, skills and routines, initiative, vault, two Team Bot pages, settings, routine triggers, MCP, FAQ, approvals, teams and enterprises, seven security pages, troubleshooting); the pages on inference hooks, private networks, managing computers, Slack, meetings and mobile are not in the cached text
---

# Grok Bot overview, and 24 more pages of its manual

**In one line:** A second model lets most of a Bot's actions through, only Enterprise can force that review or close the network, and all your Bots share one computer, one set of sign-ins and one vault.

## Abstract
Grok Bot is xAI's always-on agent for people and teams. You create named Bots that work on a cloud computer, use connected apps, keep memory, run on schedules and events, and pass work to each other. These pages are a manual without measurements. Their value is the exact line between what a Bot does alone and what it asks about, and the list of settings xAI tells security teams to change. The weak points are open network access by default, approval rules that a model may misjudge, and no switch for the Bot's own check-ins.

## Problem
An assistant that works while you are away needs your accounts, a computer, and rules for when to interrupt you. The owner must know which of these can be limited.

## What they did

### Names and plans
The pages call the company SpaceXSI in places, and some links and identifiers still say Cursor. Grok Bot comes with Premium, Super and Ultra on The X Subscription (not Free or Plus), and with older paid Grok Build plans. On Teams it is on for everyone and cannot be switched off. On Enterprise it is off until an admin enables it. Nobody can choose or see the model, and a team's list of allowed models does not apply.

### What a Bot does without asking

| Action | Default | How to change it |
|---|---|---|
| Shell commands, app calls, computer use, changes to routines, starting Cloud Agents | Auto Review decides, and most go ahead | **Custom rules**: **Ask first** or **Allow automatically** |
| Saving a memory | Never asks and is not reviewed | No switch described |
| Reaching any website | Allowed | **Network Controls**, Enterprise only |
| Email or Slack message | Draft marked **Needs approval** | **Disable drafts for Bot**, per Bot |
| Email from the Bot's own address | Sent after review if you asked in chat, otherwise always a draft | The draft step cannot be removed |
| Paying with a card saved in the vault | No approval for each use | Do not save the card |
| Commands on your own desktop | **Ask every time** | **Always allow** or **Never allow**; an admin can set a stricter ceiling |
| Moving its own routine from a timer to an event | Does it, then tells you | Change it back |

### Auto Review and its limits
**Auto Review** is a separate model that lets an action run, asks you, or blocks it. It counts only your own messages as requests, so text in an email or web page is not one. On a card, **Allow once** saves nothing, **Always allow** saves a rule for similar actions, and **Deny** stops the Bot from trying again until you write.

When rules conflict, **Ask first** wins. Yet the security pages admit that such a rule only guides the reviewing model. For anything that must never happen alone, they advise a limit outside the model, such as read-only app tools or a network list.

Any member can turn Auto Review off. Actions then run unchecked and the rules are ignored. Only an Enterprise admin can prevent this, with **Enforce Auto-review**, which is off by default. Team rules work only while it is on, and **Don't enforce for this group** exempts a group. What happens when the reviewing model fails or does not answer is not stated.

A card raised by unattended work expires after 30 minutes and the action is not done. A card in your chat has no timer, but it closes if you send another message or change the review settings.

### Initiative
One Bot, the **primary Bot**, reaches out by itself. From time to time it checks in: it reads your connected apps, chats, memory and routines, and stays quiet if nothing is worth raising. It offers work, reports apps that signed you out, and suggests routines on a card with **Add** and **Dismiss**. It never creates a routine alone, and moves one to an event only if it merely reports.

To keep check-ins out of an app you must disconnect it for every Bot. To stop check-ins you must contact support, and the admin pages list no switch either. Their frequency, their cost and quiet hours are not stated.

### Memory
- **Scope:** each Bot has its own memory. A few facts, such as name and time zone, are shared by all your Bots.
- **Seeing it:** a personal Bot has no memory screen. You ask what it remembers, and tell it to correct or forget.
- **Trust:** web pages, app results and command output reach the model marked as untrusted. But Auto Review skips memory writes, and no page warns about planted memories.

### One computer for all Bots
Each user has one cloud computer, a small virtual machine (Firecracker) in the US, described as sealed off from other users. All of that user's Bots share its files, browser sessions and command-line credentials. Bots can run commands as root unless Enterprise turns off **Allow Sudo on Bot Computers**.

| Event | Kept | Lost |
|---|---|---|
| Full computer update, **Recover** or **Reset** | Chats, Bots, synced files, sign-ins | Installed packages, folders such as `node_modules`, and with the last two perhaps very recent changes |
| **Delete** a Bot | Files and sign-ins on the computer | Its chats, memory and routines |
| Delete the account | Files on your own machine | Everything else, within 30 days |

Durable files belong in `/workspace`. **Recover** and **Reset** interrupt running work, and whether it resumes is not stated.

### Network
A Bot's computer can reach any destination. Teams customers cannot change that. Enterprise can choose **Allow All Sites Except These**, **Defaults + Team Allowlist** or **Team Allowlist Only**. The blocked list is best effort. Connected apps are called from xAI's servers, so an allowlist misses them until **Apply to MCP servers** is on. Cloud Agents follow their own network settings.

### Sign-ins and the vault
For a password the Bot tries the **Vault**, then 1Password, then a **Secure Form** in the chat. The value goes straight into the page. App tokens stay on xAI's servers, and API keys go through a masked card. Single sign-on and passkeys are handed to you. Cards are different: in app chats the Bot can see a saved card's number and security code. Every vault item is open to all your Bots. A personal Bot otherwise acts through your accounts; the only one of its own is a mailbox.

### Team Bots
Everyone uses the same Bot, with the apps, secrets and files its owner added, so it can reach more than a teammate could alone.

| | Your own chat | A shared channel or group |
|---|---|---|
| Computer | Yours | One belonging to the Bot |
| Your apps | Asks with an **Allow** card | Uses the owner's apps |
| Who approves | You | Disputed, see Limits |

- In shared channels a Team Bot runs without Auto Review unless **Enforce Auto-review** is on.
- What a **Collaborator** teaches it for the team waits for the owner or a Manager under **Review learnings**.
- With a **shared connector**, everyone acts as one account. **Allow Shared Logins** is off by default.
- Your vault is never available to it.

### Routines and how work ends
A routine starts one Bot at a time, or on an event from Slack, GitHub, Teams, Linear, Sentry, PagerDuty, Gmail, the Bot's mailbox or a webhook. Admins get no team-wide list of routines.

"Stop now" ends work but undoes nothing. Runs show as **Running**, **Succeeded** or **Failed**; what counts as success is not explained, and no built-in check of the result or time limit is described.

### Data, logs and training
- **Kept:** chats, memory and routines stay until you delete them. Enterprise can set retention periods, all off by default. Only human messages restart the clock, so a Bot that merely runs routines counts as idle.
- **Leavers:** removing a member ends access. Their data stays unless organisation cleanup is on, which deletes it 48 hours later.
- **Training:** none with **Privacy Mode** on, or if that setting cannot be verified. What applies with it off, and which is the default, is not stated. Model providers keep nothing except content flagged for abuse.
- **Audit log:** records what people change. It always runs, but only Enterprise can read it. How long it is kept is not stated.
- **Action Recording:** records tool calls, commands, page visits and approvals, without arguments or message text. It is Enterprise only and off by default. xAI keeps it 90 days, and **OpenTelemetry Export** sends it to you. Events marked `client` can be missing or false if the computer was tampered with.

### Money
Work draws on a weekly allowance, then on prepaid credit or on-demand spending if enabled, up to a monthly limit for the account. There is no separate spending cap for Grok Bot, and none per Bot or routine is described.

### What xAI tells security teams to change
Its reasoning: stealing data takes private data, hostile content and a way out. A useful Bot has the first two, so most steps close the third.

1. Start with a small group, allow only reviewed apps, and make lookup apps read-only.
2. Set **Team Allowlist Only**, turn on **Apply to MCP servers** and **Lock for all groups**.
3. Turn on **Enforce Auto-review**, with **Ask first** rules for outside email, permission changes, production, contracts and deletions.
4. Set **Execution on Local Computer** to **Never allow** and **Local Egress Routing** to **Always off**.
5. Turn off sudo, Cloud Agents and **Agent Email** if unused, and limit template, page and Bot sharing.
6. Turn on **Action Recording** and set retention periods.

Steps 2, 3 and 6 need Enterprise, as do the pilot group, **Local Egress Routing** and the sudo switch.

### Settings that do less than their name says
- **Ask first** is advice to a model, not a lock.
- **Notifications** off silences alerts. The check-ins go on.
- **Hide from sidebar** leaves routines running.
- **Test** on a routine performs the real work.
- **Monthly limit** does not stop a task in progress.
- **Disabled by team admin** blocks an app, not the website of the same service.
- **Always allow**, as the team value for local execution, means each member chooses.

## Results
No experiments. The limits printed on the pages:

| Limit | Value | Applies to |
|---|---|---|
| Routines | 50 | one Bot |
| Time between scheduled runs | at least 5 minutes | one routine |
| Runs in an hour | 200, and 300 for all together | one routine, one owner |
| Custom rules | 20 of each kind | one member |
| Unattended approval | 30 minutes | work started without you |
| One payment approval | up to 500 card payments, valid 24 hours | one order card |
| Retention for Bots | 60 to 365 days, owner warned 30 days before | Enterprise |
| Retention for computers, and for messages | 30 to 365 days, no warning | Enterprise |

## Limits
The manual says these steps lower the risk from hostile content without removing it.

Contradictions between the pages:
- In shared channels, two pages say the person being answered can approve. A security page says nobody can.
- **Ask first** "always" stops an action on the user pages, but is only a hint on the security pages.
- No setting forces approval of each use of a saved card, yet other pages advise **Ask first** rules for payments. Whether such a rule stops a saved card is not said.
- The security overview lets admins on all plans decide what needs approval. Elsewhere, team rules and enforcement are Enterprise only.
- Turning sudo off takes effect after a restart on one page, and only after the computer is recreated on another.

Our caution: this is a vendor's manual, and we did not use the product. On a personal or Teams plan the network stays open, review can be switched off by the user, and no log of the Bot's actions can be exported.

## Use it
- Add **Ask first** rules for sending, publishing, deleting and purchasing on the first day, then test that each one stops the action.
- Put a limit outside the model, such as a read-only connection, behind every action that must never happen alone.
- Leave cards out of the vault if every payment needs your approval.
- Use separate accounts, not separate Bots, when two jobs must not see each other's data.
- Hold what one person teaches a shared agent until a named person accepts it.
- Design each routine so that an expired approval leaves nothing half done.

## Quotes
> Notifications control alerts, not the check-ins themselves.

> A saved card fills in at checkout without asking you each time.

> They guide the reviewer; they aren't a hard block.

## Related
- [Recommended configuration](https://docs.grok.com/grok-bot/security/recommended-configuration), the ten steps for security teams
- [Inference hooks](https://docs.grok.com/grok-bot/inference-hooks), which let your own server refuse a model request (not read)
- [Cloud Agents](https://docs.grok.com/build/agents-window/cloud-agent), to which a Bot can hand coding work (note: [docs-grok-cloud-agents](docs-grok-cloud-agents.md))
- In this library: [introducing-grok-bot](introducing-grok-bot.md), [designing-grok-bot](designing-grok-bot.md), [what-weve-learned-building-proactive-agents](what-weve-learned-building-proactive-agents.md) and [time-awareness-and-async-input-for-personal-agents](time-awareness-and-async-input-for-personal-agents.md)
