# Never refund more than was paid

**Who has this problem.** An agent writes code that moves money, for instance refunds in parts.

**What goes wrong today.** The code lets one case through that nobody thought of. The tests pass, and
the shop pays out more than it took in.

**What you get.** Whatever was paid, and whatever is asked for how often, the refunds never add up to
more than was paid. This is proved about the code itself: `judge.py` doesn't run `refund.py`, but reads
it and writes it down as a definition in Lunna's language. The agent proves the claim about this
definition, and Lunna checks the proof.

**Run it.** `sh usecases/refund-limit/run.sh` takes about a second. You see that

1. the agent's code gives small refunds without a question, and its 5 tests pass,
2. the proof doesn't hold for this code, so the claim is refused,
3. Lunna confirms an example: 1000 were paid, 400 are asked for three times, and 1200 go out,
4. the mended code passes, with the same proof,
5. a hidden line that would change the function in the shop is refused, since it can't be read,
6. an easier claim is refused, since the claim is sealed.

**Why a plain test is not enough.** There is no end of amounts, and none of refunds in a row, so no test
tries them all. Random ones would probably find this mistake too, with less work, but they never say
"there is none".

**What it does not do.**
- `judge.py` reads one small function: `if`, `return`, names, whole numbers, `+`, `*` and comparisons.
  Keep the rule in such a function, and all else outside.
- The code around it isn't judged. It has to call `refund` before each payment, with whole numbers from 0
  up, add what went out to `sent`, and not do this twice at the same moment.
- If the claim is too weak, so is the answer. `rules.lunna0` is the file to read.
- Whoever starts the run also chooses the `lunna` that judges the proof, by the PATH or the variable
  `LUNNA`. So let a [CI job](../../connect/README.md#a-ci-job) run it, with `proved` in place of `tests`.

**Take it into your project.** Put your function's name and inputs into `judge.py`, where it says
`refund`, `paid`, `sent` and `asked`. Write your claim into `rules.lunna0`, and your files into the
policy. Then check and seal it, as in [First use](../../README.md#first-use). The agent writes
`why.lunna0`. With `python3 -B -I judge.py` it sees what Lunna says about each step of the proof.
