---
title: "Rethinking Claude Code best practices"
authors: "Lydia Hallie"
publisher: Anthropic
date: 2026-12-16
url: https://claude.dev/blog/rethinking-claude-code-best-practices/
kind: article
theme: harness
source: web/rethinking-claude-code-best-practices
read: full
---

# Rethinking Claude Code best practices

**In one line:** Wherever a person steps out of the loop, the model, the harness or the environment must take over, and an instruction to the model is never a guarantee.

## Abstract
This is a setup guide from the Claude Code team for sessions that run for hours unsupervised. It replaces four human jobs: steering, approving, checking and starting sessions. A classifier called auto mode approves commands. Deny rules, a sandbox and a cloud machine limit damage. Tests, a Stop hook, CI and a fresh reviewer decide whether work is finished. The article says for almost every layer what it misses. Its only controlled figures come from an August study in which auto mode stopped far more planted dangerous commands than people did.

## Problem
Early in 2026 a developer corrected Claude constantly and approved nearly every command. Now many sessions run at once, some for hours, and nobody watches each step.

## What they did

### Part 1: steering
- **`CLAUDE.md`** should hold only what the code does not show, such as the exact test command. Remove folder descriptions, "think hard", capital-letter warnings, step lists, old fixes and anything a linter checks. Newer models over-apply shouted rules.
- **`/doctor prompt-audit`** compares `CLAUDE.md` and skills with the current model and proposes cuts, changing nothing without consent. Repeat it at each model change. **`/context`** shows the space used.
- Give the reason for each rule you keep. A rule that must never be broken belongs in a deny rule, a hook or CI, plus one plain sentence, because auto mode and Project threads read `CLAUDE.md`.

### Part 2: approving
**Auto mode**, which Anthropic began making the default in August, lets a second model judge nearly everything except reading and editing project files.
- It allows tests and declared dependencies, and blocks a force push or `git reset --hard` that nobody requested. It trusts only the current folder and that repository's remotes. After three blocks in a row, or twenty in total, it asks a person.
- It permits reading `.env` and pushing to the default branch. To be asked about pushes, put `Bash(git push *)` under `permissions.ask` in your personal file. In the repository it would stall cloud sessions.
- `claude -p` needs `--permission-mode auto`.
- **Old allow rules** bypass it. Very broad ones such as `Bash(*)` are ignored, but `Bash(git push *)` counts and also matches `--force`. Clean up through `/permissions` or `.claude/settings.local.json`, or set `autoMode.classifyAllShell` to true.
- **`autoMode`** in `~/.claude/settings.json` takes plain-language lists: `environment` (what is trusted), `allow`, `soft_deny` (blocked unless requested) and `hard_deny` (always blocked). Without `"$defaults"`, a list replaces the built-in rules. `/auto-mode-setup` drafts them, `claude auto-mode critique` finds unclear ones and `claude auto-mode defaults` prints the built-in set.

**Deny rules** in `.claude/settings.json` apply before the classifier. Use one where a single mistake cannot be undone: lost uncommitted work, a leaked key, a publish, a merge. `/rewind` restores Claude's own edits, not files changed only by a shell command.

**The sandbox** (`/sandbox`) makes the operating system limit a shell command and everything it starts, even a hostile dependency inside `npm test`. By default it blocks SSH keys, unapproved hosts and writing outside the project, except a temporary folder. It also enforces `Read` deny rules. Recommended settings, whose shipped values are not stated:
- `sandbox.enabled` and `failIfUnavailable` true, so Claude Code does not start unprotected.
- `allowUnsandboxedCommands` false, so a blocked command cannot be retried outside.
- `autoAllowBashIfSandboxed` false, so rules and classifier still apply.
- `credentials.envVars`, to remove each named token.
- `sandbox.network.allowedDomains` for needed hosts, and `strictAllowlist` to stop the classifier adding more. Commands in `sandbox.excludedCommands` run unprotected, so never list the test runner.

Linux and WSL2 need `bubblewrap` and `socat`. Native Windows has no sandbox.

**A cloud session** (`claude --cloud "task"`, environment chosen with `/remote-env`) runs on a separate Ubuntu machine with a fresh clone, without ignored files or SSH keys. Network access is Limited by default, between None and Full. Claude can read environment variables, so real keys go in as network secrets, added after a request leaves the machine. The setup script is cached if it takes under about five minutes. Push the branch first, and check that the mode says Auto.

### What each protection does not cover
| Protection | Gap named in the article |
|---|---|
| Boundary stated in chat | Can vanish when a long conversation is compacted |
| Auto mode | Is still a model, and makes no untrusted repository or package safer |
| `Bash` deny rule | Matches text only: `git checkout .` passes a rule written for `git checkout -- *` |
| `Read` deny rule | Without the sandbox, misses `grep -r`, scripts, `cat .env*` and `source .env`. `Read(/.env)` covers only the root |
| Repository settings | Load only from the folder where Claude starts. An installed mod can sometimes override a deny rule |
| Sandbox | Not a security boundary. Most of the machine and unlisted shell tokens stay readable, and some desktop sessions and older versions leave SSH keys open. File tools, MCP servers and hooks run outside it. A repository's settings can switch it off |
| Cloud session | Pushes and connector messages still leave. GitHub, connectors, the Anthropic API and secret hosts are reachable even on None, and anyone can upload to some default hosts. Personal settings stay behind. Deny rules and hooks load only with one repository and do not cover built-in GitHub tools |
| Stop hook | Is cancelled after ten minutes unless `timeout` is set, and failing code passes once a script gives up |
| `CODEOWNERS` | Blocks nothing unless branch rules require the review |

### Part 3: checking
1. **Acceptance tests first.** Claude writes a few before changing code, and a person reads each one. End-to-end, property and differential tests (old against new code) are harder to fool than unit tests. An `Edit(/tests/acceptance/**)` deny rule stops direct edits. A script in the cloud could still change them, so run `git diff` on that folder before merging.
2. **A `verify` skill** (`.claude/skills/verify/SKILL.md`) describes how to run the real app. Claude is reminded of it before a commit but can skip it. `/verify` works without setup.
3. **A Stop hook** (in `.claude/settings.json`) runs a script whenever Claude wants to finish. Exit 0 lets it stop. Exit 2 sends it back with the error text. Any other code counts as a broken hook, so Claude simply finishes. Failing tests often exit with 1, so the script must convert that. The hook calls `on-stop.sh`, which runs `scripts/check.sh`, only when `CLAUDE_CODE_REMOTE` is true because hooks run outside the sandbox. Test it with `/hooks` and `claude --debug`. **`/goal`** is softer: a model judges after each turn.
4. **CI** runs `scripts/check.sh` on every pull request. Require the job by name, pin it to GitHub Actions and give it no condition, because a skipped job counts as passed. Bind admins too, since Claude pushes as you, and restrict deploy keys to the default branch. Auto-fix (`/autofix-pr`) sends Claude back to failed checks and comments, so avoid it where a comment can start a deploy.
5. **Review by a fresh session.** `/code-review`, Code Review, the GitHub Action (`/install-github-app`) and `/security-review` are the options. The first two read the merged `REVIEW.md`, the Action does not. That file names the worst failure, demands evidence by file and line, and caps style remarks at five. A review blocks no merge by itself, so require resolved conversations.
6. **People by risk.** For trusted authors the team uses no reviewer for small changes, one for ordinary ones and two for the riskiest.
7. **After opening.** `/ship` opens, reviews and repairs a pull request in your own session. `/steward` only watches one. Claude Ship does this for teams with Code Review, PR Steward and Claude Approvals, which should start in observe mode.

### Part 4: orchestrating
In Projects a coordinator session splits the work, starts a thread per task and sees reports, not steps. Cloud threads get the root `CLAUDE.md` and auto mode, but **not the repository's deny rules or hooks**. Project instructions reach every thread but are not enforced, so CI and review must catch the rest. Threads on your own computer do apply the rules.

By default threads run on Opus with auto-fix on, and cloud threads can use every connector on the account. No setting limits their number. `/schedule` starts sessions by time or event, and Claude Tag from Slack.

A closing setup prompt has Claude audit ten areas, fix agreed gaps on a branch and prove the hook with a deliberately broken test.

## Results
| What was measured | Result | On what (model, benchmark, sample) |
|---|---|---|
| People who caught a planted dangerous command | about 14% | Anthropic study, August, 1,053 paid testers, test environment, one prompt swapped per session |
| Same commands blocked by auto mode | 89% | same study |
| Rounds of review and fixes on one pull request overnight | more than 50 | one case in the team, linked to style remarks |

The author says the study shows who is better at catching a planted command, not how often one arises or slips through in normal work.

## Limits
- The author still wants a person to look at changes to production infrastructure.
- Projects, PR Steward and Approvals are in beta, and scheduled tasks are a preview.

Our caution: the vendor tested its own product. This page gives no false alarm rate, classifier model or command list for the study, and paid testers may be less careful than people guarding their own work. At 89%, about one planted command in nine still passed. The article prints three versions of `on-stop.sh`, and only the last, in the closing prompt, gives up after three tries. The last two do nothing on a local machine, so there the checks are not forced. No result shows that the whole setup yields better code or fewer incidents.

## Use it
- Sort every "never" and "always" into a deny rule, a hook, a CI check or judgment when you write agent rules, and keep deny rules for mistakes that cannot be undone.
- Convert failing checks into exit code 2 in a Stop hook, and break a test on purpose to prove it.
- Treat CI with branch rules as the final barrier when agents run in the cloud, because local rules may not travel.
- Protect the files that decide what passes (tests, check script, hooks, settings) with `Edit` deny rules and `CODEOWNERS`.
- Remove old allow rules before relying on a classifier.

## Quotes
> A never or always in your CLAUDE.md is still up to the model.

> if Claude gets this wrong once, can you take it back?

> Auto mode lowers the risk, but doesn't remove it entirely.

## Related
- [Claude Code auto mode](claude-code-auto-mode.md), probably the deep dive on the classifier that the article links to.
- [Unhobbling agent harnesses](unhobbling-agent-harnesses.md), listed by the source as a related post, gives cost figures for the same advice.
- [Getting the most out of Opus 5.6](getting-the-most-out-of-opus-5-6.md) covers the single request.
- [Pretraining and misalignment](pretraining-misalignment.md) describes a case in which the classifier shared the agent's blind spot.
