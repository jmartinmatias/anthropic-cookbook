# The morning page

**One page to read after a night when nobody watched:** what waits for you, what stands out and why, and what was done.

It is made from [the door's](../door/README.md) book, and not from what the agents say about themselves. This page was written before
the morning page was built. What came out goes below it.

## How it is meant to work

1. **First what waits for you**, with the one thing to do next.
2. **Then what stands out.** Each line says why: it waits for a person, it crossed a limit, or it is not as in the nights before.
   If nothing does, the page says so.
3. **Then the rest**, for looking things up.
4. **It doesn't soothe.** If the book has a gap, was changed or is old, that stands above everything else.

## The yardstick

A made-up night of a small shop with the real door, five nights before it for comparison, and three planted problems. At least one of them
is of a kind that the page has no rule for, so it can only show it.

**Reached**: a person who hasn't seen the night before finds all three in five minutes. **Stop**: it takes them longer than reading what the
agents wrote. Only the owner can try this, since I know what is planted.

## What came out

27 December 2026.

**The first page failed.** The owner told me one of the three problems, saw a second and gave up on telling me: "too much info". The page showed
a picture, two boxes and a table of everything, and left the thinking to the reader.

**The second page says it.** "3 things to look at", one plain sentence each, and a button to flag it. All the rest is folded away, and
there the same things stand out with the same numbers. The owner hasn't tried it on a night they don't know yet.

- **What it showed was then stopped at the door.** The shop now writes such messages itself, and only if they are true. So on that night the 12
  don't go out, and the page says "mail was stopped 14 times. The message wasn't true: the bank or the carrier knows nothing of it."
- On that same night it names all three. That proves little, since by then I knew them.
- **Of ten problems it had never seen, it named six.** Another agent thought them up without looking at the page. For two of the six it
  gives only a clue: "mail was stopped 16 times", and not that customers' details were to go to a stranger.
- After that I added two rules, "it failed" and "the same a second time". Now it names eight of these ten, which is no fair test any more.
- Two it still misses. A message asks customers for their card number: the page doesn't read what messages say. And an order is
  paid back, and then "shipped": no rule tells it that these don't go together.
- On 40 ordinary nights it says "Nothing to look at" each time.
- `try.py` checks 31 books that are odd, broken, or written by somebody who means harm. All come out as they should.
- The accessibility audit finds nothing, on a computer and on a phone, in light and in dark, folded and unfolded.

## Use it

Under the door's account, each morning:

```sh
python3 lunna1/morning/morning.py HOUSE > page.html
```

It covers the last 12 hours. `HOUSE 8 2026-12-27T06:00:00Z` stands for 8 hours up to that time. To see names in place of numbers, give each
account in `HOUSE/back/door.json` a `"name"`. For an action, `"words"` says how to speak about it, and `"claims"` what has to be true when
something is said to a customer: "your money is on its way" needs a payment. It is for shops whose door doesn't check that. [Ours](../door/shop/open.py) does, and shows
only the first.

## What it does not do

- **It only knows what went through the door.** What an agent does elsewhere, or doesn't do at all, isn't here.
- **It can't say if something was wise.** It says if it was allowed, done, and as in the nights before.
- **Its rules are few and fixed.** What they don't know, you have to see under "The whole night" yourself.
- **A flag goes nowhere by itself.** "Copy" gives you the agent, the time and the lines of the book, to paste to whoever looks into it. It holds
  nothing that an agent wrote, so nobody can slip an order into it.
- **All times are UTC.**
