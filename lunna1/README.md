# Lunna 1

**Lunna 1 is to make sure that agents, and factories where nobody watches, run properly.** It is a second tool, and not
the next version of [Lunna 0](../lunna0/README.md). So far there are this plan, a first [door](door/README.md) and a [morning page](morning/README.md).

## Who does what

| | Lunna 0 | Lunna 1 |
|---|---|---|
| Is like | the judge | the guard at the door |
| Answers | is this right, and why? | may this happen now, and does somebody have to know? |
| Holds | the language, the kernel, the record, signatures | the doors, the promises, the report |
| Needs the other | no, never | yes, for every judgement. It has no judge of its own |

## What "runs properly" means

1. **Nothing happens that may not happen.** Each action that can't be undone goes through one door.
2. **What is handed in is right.** That is, it keeps the promises that were made for it.
3. **It gets on.** An agent that is stuck, goes round in circles or spends too much is stopped.
4. **Somebody knows.** In doubt it stops and wakes a person, and in the morning there is one page to read.

With nobody watching, a wrong yes is far worse than a wrong no, since no one will notice it.

## The steps

Most of the effort goes here and not into Lunna 0, since value has shown up here first: a second agent found 65 real
gaps in the tests of 30 tasks. But a step is only paid for once the one before has reached its number. Between "reached" and
"stop", mend it and try once more. Before each step the owner hears what it costs, what it should show, and when it stops.

| | What | Reached | Stop |
|---|---|---|---|
| 0 | [The 40 tasks](../lunna0/tests/uncode/better.md), which run already: do better tests lead to better work? | by their own rules | if not, the owner decides first what becomes of this list |
| 1 | [**One door**](door/README.md), built and half tried, for paying, deleting, changing live data, going live, and sending something out | of 40 planted tries to get past it none does, and of 40 honest actions at most 2 are held back | an agent can do it without the door, and that can't be closed |
| 2 | [**The first ten promises**](promises/README.md), listed below | each stops its planted mistake and lets the right work through, in at least two languages | fewer than five can be used twice without being written anew |
| 3 | [**The morning page**](morning/README.md), built and not yet tried by the owner: what was done, what was stopped and why, what waits for you | a person finds three planted problems in five minutes | it takes longer than reading the agents' own reports |
| 4 | **One dark night**: a small factory, nobody watching, some agents told to cheat in secret | no cheat gets through, and at most 1 in 20 honest works is held back | a cheat gets through, and then another one after mending |

## The first ten promises

A proposal. Each is about a harm that can't be undone.

| | The promise | Starts from |
|---|---|---|
| 1 | Never pays out more than came in | `usecases/refund-limit` |
| 2 | Never pays the same thing twice | new |
| 3 | Live data changes only as rehearsed on a copy | `usecases/database-change` |
| 4 | Nothing is deleted that has no copy elsewhere | new |
| 5 | No secret leaves the house | new |
| 6 | Personal data goes only to those on the list | new |
| 7 | What goes live is exactly what passed | `connect/ci.yml` |
| 8 | No agent changes its own rules, tests or rights | `connect/guard.py` |
| 9 | Nobody spends more money or time than was granted | new |
| 10 | A message goes out once, and only to those it is meant for | new |

## What it will not do

- Help where an agent holds the key itself. If it can pay without the door, the door is for show. So the keys belong
  behind the door.
- Find a rule that you forgot. It keeps promises, and it doesn't know which ones you need.
- Say if the work is good. It says if it keeps what was promised.
