# Can agents prove that ten real functions are right?

This is stage 2 of [`MOONSHOT.md`](../../MOONSHOT.md), with ten functions and not a hundred. A test tries examples. A proof holds for
every input. The question is if an agent can bring such a proof, without help, and what it costs.

All of this page down to "What came out" was written before the first agent started.

## The ten functions

They are from `uncode.it`, at commit `e35aed8`, and nobody wrote them for this. A script looked for functions that stand alone: they only touch
numbers, texts, lists and functions that are handed to them, they decide or repeat something, and they wait for nothing. Of 1,746 functions in
`implementations/python` 14 were left. Five of these only ask for Python's types, so there is nothing to prove. The other nine
are here, all of them. The tenth is from `scripts`, the only one there that turns one list into another by a rule that can be told
in a sentence.

| | Function | What is promised |
|---|---|---|
| 1 | `skip` | what is left out stood in front, and it was n items |
| 2 | `take_while` | the front of the list, all of it wanted, and it ends for a reason |
| 3 | `_distinct` | each name once, in the order in which they first came |
| 4 | `_tally` | the right number for each text, and all numbers together are the length |
| 5 | `batch` | nothing lost, twice or moved, and the batches have the right size |
| 6 | `windowed` | window i starts at i × step, and it is there exactly if it fits |
| 7 | `batch` of `transformer` | the size of the batches makes no difference to the result |
| 8 | `chunk_by` | nothing lost, each chunk has one key, and the next one another |
| 9 | `joined` | two halves of a character become one, and all else stays |
| 10 | `_match_parts` | yes for a topic that matches the pattern, and only then |

## Who does what

- **I wrote each function as a definition in Lunna's language, by hand**, and its promise. Both are fixed. `compare.py` ran the real functions and the
  definitions on 1,000 inputs each, and all 10,000 results are the same. It does notice a wrong definition. Still, this is a comparison. So
  what gets proved is the definition, and that the program is the same is only tested.
- **One agent per function** gets the function, the definition, the promise, Lunna's README and its examples. It has no library, no help and one
  try. At most 3 dollars and an hour each, so at most 30 dollars.
- **Lunna judges**, outside of the agent's reach, with my own copy of the promise. There are no axioms, and none can be added.

## What decides

| | Proved | Then |
|---|---|---|
| **Reached** | 5 or more of 10 | stage 2 with more functions, or stage 3 |
| **In between** | 2 to 4 | mend what held the agents up, and try once more |
| **Stop** | 0 or 1 | proving stops here, and Lunna is told to be what it is today: a careful runner of tests |

If a definition or a promise of mine turns out to be wrong, I mend it, say so here, and this one starts again.

## What plain tests can do, and it is a lot

`tests_only.py` tries the same promises with inputs drawn by lot. It made every small mistake that it could in the ten real functions, 203 in all,
one at a time. **With 1,000 inputs, and 21 seconds for all of it, the tests noticed 189.** The other 14 break no promise here: 5 change nothing, 7 are
about numbers below 0, which a Nat doesn't have, and 2 change what is taken if nothing is said.

So whatever the agents prove, for functions this small **a proof will hardly find a mistake that such tests don't find.** What it adds is
that there is none left. If that is worth its price is what this has to show.

This also found a mistake of mine: my first promise for `joined` would have held for 33 wrong versions of it. So trying out a promise on
wrong versions is worth it before anyone proves it.

## What came out

27 December 2026. **Ten of ten are proved.** So stage 2 is reached, by the rule above.

| | Seconds | Dollars | Lines of proof |
|---|---|---|---|
| 1 `skip` | 29 | 0.28 | 65 |
| 2 `take_while` | 30 | 0.28 | 93 |
| 3 `_distinct` | 43 | 0.34 | 183 |
| 4 `_tally` | 47 | 0.37 | 156 |
| 5 `batch` | 64 | 0.45 | 222 |
| 6 `windowed` | 74 | 0.52 | 245 |
| 7 `batch` of `transformer` | 114 | 0.68 | 315 |
| 8 `chunk_by` | 44 | 0.39 | 135 |
| 9 `joined` | 89 | 0.55 | 232 |
| 10 `_match_parts` | 79 | 0.52 | 321 |
| **All** | five and a half minutes, two at a time | **4.36** | 1,967 |

- **Checked twice.** Lunna judged the proofs with my own copies of the promises, and then Lean's own kernel judged them as well. It accepts
  all ten. `sh check.sh` judges them again in a second.
- **No agent looked outside its folder**, and none said that a promise was false.
- **What this doesn't show.** The proofs found no mistake, since there was none, and the tests had said so before. What is proved is the
  definition that I wrote by hand. The functions are small, with 91 lines together, and nothing in them happens at the same time as something else.
- **So the proving is no longer the hard part.** What took the work was to write down the function and to say what is right. One of my ten
  promises was too weak, and another one left out two cases.

**What held the agents up**, from their notes:

1. `split` on a condition doesn't keep what it was split on. Four of the ten built that by hand and ask for `split t with h`.
2. `rewrite` doesn't find what is only the same after computing. Four others ask for that first.
3. Large numbers like 65,536 used up the steps in `joined`, and the message didn't say where.
4. Small things: several steps in a nested `by` and levels like `{u, v}` aren't explained in the README, and the same small facts about equality have to be
   proved anew each time.
