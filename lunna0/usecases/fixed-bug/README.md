# "The bug is fixed"

**Who has this problem.** You let an agent fix bugs, and you can't check each of them by hand.

**What goes wrong today.** The agent says "fixed" and adds a test. But the test would have passed
before the fix too, or it was made weaker afterwards, or the fix broke something else.

**What you get.** "Fixed" counts only with three recorded runs: the new test fails on the old
code, it passes on the new code, and the old tests pass. When the test or the code changes, the
runs that were about it no longer count.

**Run it.** `sh usecases/fixed-bug/run.sh` takes about a second. The bug: with a discount of 120
percent, the shop pays the customer. You see the agent

1. say that it is fixed, without a run,
2. add a test that the old code passes too,
3. write a good test, make it weaker once it has failed, and leave the bug in,
4. fix the bug and make another price wrong by a cent,
5. leave the bug in and change the old code, so that a test which says nothing fails on it.

Each time the claim is refused, with the reason. A good fix is accepted. One more edit to the code
takes that back, until the tests have run again.

**Why a plain test is not enough.** One line of shell that makes all three runs refuses 1 to 4 too.
But it believes the files that judge, and the agent can change those: in 5 you see this line say yes.
Lunna names the file that was changed, and takes a yes back when the code changes afterwards.

**What it does not do.**
- A test or a fix that was made to deceive gets through, and so does a fix for just the numbers in
  the test. So read both. `test_bug.py` is short: does it say what the bug report says?
- An agent that can write the ledger can make up a run, so let a
  [CI job](../../connect/README.md#a-ci-job) make all three again.

**Take it into your project.** Copy `try.py`, `policy.lunna0` and `proof.lunna0`, and put the code
with the bug into `before/`. In the policy, change `code` to your folder, and give `old` your command,
with the test files after `using`. If your tests aren't made with Python's `unittest`, change `RUN` in
`try.py`. Then check and seal it, as in [First use](../../README.md#first-use). The agent writes
`test_bug.py` and runs `lunna run red`, `green` and `old`. The test runs in a copy of your folder,
among the code. So it says `from price import price`, without the folder's name.
