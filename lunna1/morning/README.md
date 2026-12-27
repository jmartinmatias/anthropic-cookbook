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

27 December 2026. **Built, and not yet decided**: the owner still has to try it.

- `try.py` checks 19 books that are odd, broken, or written by somebody who means harm. All come out as they should. An
  agent that writes code or a false notice into its request gets it shown as plain text.
- The accessibility audit finds nothing, on a computer and on a phone, in light and in dark. The overview fits on one screen.
- Reading the page on the first made-up night showed two mistakes that the tests hadn't: the shop counted a sent message twice,
  and marks close together ran into one line, so that a crowd didn't show. Both are repaired.

## Use it

Under the door's account, each morning:

```sh
python3 lunna1/morning/morning.py HOUSE > page.html
```

It covers the last 12 hours. `HOUSE 8 2026-12-27T06:00:00Z` stands for 8 hours up to that time. To see names in place of numbers, give each
account in `HOUSE/back/door.json` a `"name"`.

## What it does not do

- **It only knows what went through the door.** What an agent does elsewhere, or doesn't do at all, isn't here.
- **It can't say if something was wise.** It says if it was allowed, done, and as in the nights before.
- **Its rules are few and fixed.** What they don't know, you have to see in the picture or the list yourself.
- **All times are UTC.**
