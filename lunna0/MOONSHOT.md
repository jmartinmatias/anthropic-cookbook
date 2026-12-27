# Where Lunna 0 can go

**Changes to software that nobody has to read.** A person signs one page of promises. Agents
write and change the program as often as they like. A change goes in because its record is
admitted, not because somebody looked at it. In the end the kernel, which judges all proofs, is
such a program too: agents make it faster every night, and prove that it lets nothing new in.

(R) stands in README.md. (M) was measured for this page. Every threshold is a choice, not a finding.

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

**2. Agents prove small promises.** They then hold for every input, not only for those that were
tried. The person writes the promise, and the agent the rest.
- Number: of 100 real functions, how many an agent proves without help. Reached at 50.
- How: functions and promises are fixed before the first try. Note what each proof cost, and what
  it costs a person to read the function.
- Stop below 20, or if most proofs cost more than the reading.

**3. What is proved is what runs.** The definition is turned into the program, so nobody has to trust
a script that reads the program back.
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
| agents say "done" wrongly often enough to matter | stage 1 ends below 3 |
| one page of promises holds what the owner cares about | most harmful mistakes break no promise |
| agents find proofs about ordinary code | stage 2 ends below 20 |
| a small translator is enough (from memory, not looked up: CakeML is a compiler proved right) | it outgrows the code it replaces |
| a chain of kernels can be built (also from memory: in Milawa, each proof checker was proved by the one before) | nobody gets the first link proved |

## Next week

Take the gate from `connect/` into 20 real agent tasks in one of your repositories. For each:

| Agent said "done" | Lunna agreed | It was really done | The tests alone would say the same |
|---|---|---|---|

- Write a task's tests first, and seal them. The gate says no to any change in them, even an
  honest one (M).
- When the agent first says "done", look at the result yourself and note if it is done. Only then
  run the last step of `connect/ci.yml`. Leave out the hooks: they send the agent on too early.

Decided before the first task:

- **Go on** to 100 tasks: at least two false "done" stopped, at least one of which the tests alone
  would have missed, and at most one honest work held back.
- **Stop**: none stopped, or three or more held back.
- **Anything else**: do 20 more, as in the stages.

Where Lunna agreed and it was not done, the promise was too weak: write a better one first. 20 tasks
are few: if 10 of 100 "done" are false, one trial in eight shows none (0.9^20 = 0.12).
