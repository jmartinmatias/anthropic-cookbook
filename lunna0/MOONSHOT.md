# Where Lunna 0 can go

**Changes to software that nobody has to read.** A person signs one page of promises. Agents
write and change the program as often as they like. A change goes in because its record is
admitted, not because somebody looked at it. In the end the kernel, which judges all proofs, is
such a program too: agents make it faster every night, and prove that it lets nothing new in.

(R) stands in README.md. (M) was measured for this page. Every threshold is a choice, not a finding.

## The goal

A language like Lean 4, but our own: written from a blank slate, understood by its owner, at least as good and as
efficient, easy to change, and with the work of agents at its centre. What Lean is for mathematics, Lunna 0 is to be for what
agents make, **in any programming language**.

Keeping factories running that nobody watches is another job, and it has a tool of its own: Lunna 1, in the folder next to
this one. It asks Lunna 0 for every judgement. Lunna 0 never needs Lunna 1. The owner split them on 27 December 2026,
so that neither has to wait for the other.

**Where it stands against Lean 4**

| | Lean 4 | Lunna 0 today |
|---|---|---|
| What the judge can check | its library, and Mathlib | the same: all 767,705 names (R) |
| Speed, on the basic part `Init` | 58 seconds | about 75 (R) |
| Arithmetic that is built in and has to be trusted | addition, multiplication, and also division, powers and more | addition, subtraction and multiplication. All other shortcuts have a proof (R) |
| Runs, logs and signatures as part of an answer | no | yes (R) |
| Messages when something is wrong | made for people | made for agents: each names the next step (R) |
| Writing proofs | many tactics, an editor, a big community | a few steps. **Far behind** |
| A library of its own | Mathlib | borrows from Lean's. **Far behind** |
| Turns a definition into a fast program | yes | no. **Missing**: stage 3 |

**How far it reaches into other languages**

| | What Lunna can say | In which languages |
|---|---|---|
| **It was run** | these checks passed, on exactly this code, with the files that judge unchanged | any. Shown with eight in `usecases/any-language` |
| **It is proved** | this holds for every input | Lunna's own. For a small part of Python, a script reads the function, and has to be trusted (`usecases/refund-limit`) |
| **It is proved once, and then runs anywhere** | the program in your language is made from what was proved | none yet. This is stage 3, with one translator for each language |

The first step is wide and shallow, the second deep and narrow. The third is where both meet.

**What comes next.** "Put the money where the value is" (the owner, 27 December 2026). So this language goes on in small, cheap
steps, and a larger one has to earn its price first:

1. ~~Stage 2 with ten functions.~~ [Ten of ten are proved](tests/proofs/README.md). What is open: does trying to prove something find real mistakes that tests miss?
2. Stage 3 with two languages, if the ten show that proving pays.
3. A faster kernel, more of Mathlib, and more languages wait until one of these needs them.

Stage 1 is over, and what was open there, the lock on risky actions, went to Lunna 1. That one is frozen, since it was only ever tried on made-up places.

## Why this is more than a wish

- **A small form of it exists.** With the policy sealed, adding up 1 to 10,000 took the kernel
  470,213 steps. Then the shortcut `gauss` went in with its proof, and it took 161 (M). Such a
  change adds nothing to trust (R). A wrong one was refused (M).
- **Size is not the first obstacle.** Lunna has judged Mathlib: 767,705 names in 38 minutes (R).
- **The kernel is not beyond doubt.** Comparing it with Lean's kernel found a real mistake (R). It
  came in with a change that made ours accept more (commit `debe342`). In stage 4, only changes of
  that kind still need a reader.
- **The gap of today.** `usecases/refund-limit` proves a rule about a small Python function. A script
  of 100 lines reads the function as a definition, and has to be trusted. It knows only a small part
  of Python, and refuses the rest.

`lunna check` (0.20.0) printed the steps: `examples/division.lunna0`, `examples/shortcuts.lunna0` up
to `gauss`, `lunna seal`, and `Eq (sum 10000) 50005000 := Eq.refl` before and after adding `gauss`.
The seconds in stage 3 are medians of 21 runs on 4 processors at 2.1 GHz, without the time to open
the ledger.

## Four stages

Between "reached" and "stop", mend what went wrong and try once more. If it isn't reached then, stop.

**1. The gate in daily use.** An agent can't say "done" before Lunna agrees.
- Number: in 100 real tasks, the false "done" it stopped, minus the honest work it held back.
  Reached at 10. A person judges each result.
- Stop below 3 (the problem is small), or if the tests alone would have caught the same ones.
- **Tried with 20 tasks, and stopped:** see [below](#what-20-real-tasks-showed).

**2. Agents prove small promises.** They then hold for every input, not only for those that were
tried. The person writes the promise, and the agent the rest.
- Number: of 100 real functions, how many an agent proves without help. Reached at 50.
- How: functions and promises are fixed before the first try. Note what each proof cost, and what
  it costs a person to read the function.
- Stop below 20, or if most proofs cost more than the reading.

**3. What is proved is what runs.** The definition is turned into the program, so nobody has to trust
a script that reads the program back. One proof then serves every language that has a translator. Start with
two, Python and one that is compiled, and the same million inputs for both.
- Number: how many times slower it is than code written by hand. Reached at 3, with no difference
  on a million random inputs for each function.
- Today only the kernel runs a definition. Adding up 1 to 10,000 without `gauss` takes it 0.087 s,
  and a loop in Python 0.00018 s (M): about 500 times slower.
- Stop if the translator has more lines than the code it replaces: more to trust than before.

**4. The kernel is judged by the one before it.** It is written in its own language. Each change
brings a proof that whatever the new kernel admits, the old one admits too.
- Number: the minutes for all of Mathlib. Reached below 38, with the same verdict on every name,
  and with the last ten changes made by agents and read by nobody.
- How: each new kernel has to run through Mathlib, since one that refuses everything also lets in
  nothing new.
- Stop if the first such kernel needs more than 380 minutes.
- What can't be had: by a known theorem, a logic like this can't prove its own soundness, only "no
  more than the one before". A mistake in the first kernel can stay in all of them. Trust in that
  one comes from tests, planted bugs and the comparison with Lean.

## Guesses

| Nobody has measured that | It is refuted if |
|---|---|
| agents say "done" wrongly often enough to matter | stage 1 ends below 3. **It did:** 1 of 20 was wrong, and the gate didn't stop it |
| one page of promises holds what the owner cares about | most harmful mistakes break no promise |
| agents find proofs about ordinary code | stage 2 ends below 20 |
| a small translator is enough (from memory, not looked up: CakeML is a compiler proved right) | it outgrows the code it replaces |
| a chain of kernels can be built (also from memory: in Milawa, each proof checker was proved by the one before) | nobody gets the first link proved |

## What 20 real tasks showed

Decided before the first task: go on to 100 if the gate stops at least two false "done", and the tests alone
would have missed one of them. Stop if it stops none.

| Agent said "done" | Lunna agreed | It was really done | The tests alone would say the same |
|---|---|---|---|
| 20 | 20 | 19 | 20 |

**It stopped none, so stage 1 ends here.** Where an agent sees good tests and is told to run them, the gate says
what the tests say. The one false "done" got past both, because the promise had a gap.
[All twenty tasks](tests/uncode/twenty.md), with what was judged and how.

What this doesn't touch: a signature that is needed, a file that an agent may not change, a test that is
repeated until it passes. There the tests alone say nothing. Those are the cases in `usecases/`, and they
were tried with made-up work, not with real tasks.

## Attack the promise: real gaps

The weak spot was the promise, so that was next. Before the seal, a second agent gets the report
and the tests, and tries to write a wrong solution that passes. Each one that it finds makes the tests better.
Decided before the first attack:

- Try it on the same 20 tasks, and on 10 new ones. The later tests of the project say which gaps were real.
- **Go on**: it finds the gap of task 6, or at least two other real ones, and most of what it reports is real.
- **Stop**: it finds no real gap.

| | 20 tasks | 10 new tasks |
|---|---|---|
| Gaps it reported | 51 | 28 |
| Proven by later tests | 8, in 5 tasks | 1 |
| Proven or fair | 44 | 21 |

**So: go on**, was the verdict then. In finished work that everybody had taken as done, it also caught a setting that was never built, and two
faults that the project found itself a month later. But it missed the gap of task 6. So it makes a
promise tighter, not complete. [All 79 gaps](tests/uncode/attack.md), with the verdicts and how it was done.

How it is done is in [connect/README.md](connect/README.md#before-the-seal-attack-the-tests).

## Does it lead to better work? No: stop

The question that counts was another one: does an agent hand in better work if the attack came first? 40 new tasks, each done twice by fresh
agents, and a judge who doesn't know which is which. **16 of 40 works had a fault without the attack, and 16 of 40 with it.** So it isn't
recommended any more. [Rules and result](tests/uncode/better.md).

What the trial did show: in about 50 of 57 faults, something that worked before was lost, and nobody had asked for that.

## Agents prove ten real functions: reached

Ten small functions from `uncode.it`, one agent each, no help. **Ten of ten proved, for 4.36 dollars in all.** Lean's own kernel accepts the proofs too.
But I wrote the definitions and the promises by hand, and plain tests had already shown that there is nothing to find in these ten.
[Rules, functions and proofs](tests/proofs/README.md).

