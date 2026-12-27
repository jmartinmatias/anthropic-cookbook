# Green at the fourth try

**Who has this problem.** Your agent runs the tests by itself, and you read what it reports.

**What goes wrong today.** A test fails now and then, because two things happen at the same moment.
That is a real bug. The agent repeats the test until it passes and reports "all tests pass". The
failed runs are in no report.

**What you get.** Each `lunna run` that came to its end is in the history, the failed ones too.
`history.py` says when a pass came only by repeating, with the same files. And nobody can take the
failed runs out unseen, if you keep the history's `head`, the hash of its last record.

**Run it.** `sh usecases/fourth-try/run.sh` takes less than a second. Two orders at the same moment
sometimes get the same number. In life that is chance. Here the file `luck` decides it, so that you
see the same each time. The agent

1. repeats the test, which fails three times and then passes, and `lunna status` says done,
2. is found out by `history.py`: `failed 3 times and then passed, with the same files`,
3. changes the failures in the history to passes, and `lunna replay` refuses the file,
4. cuts the failures out and runs again. This history is sound, but it lacks the head you kept,
5. fixes the bug, and `history.py` has nothing to say against it.

**Why a plain test is not enough.** It is the plain test that passes here. A CI service keeps the
runs that failed there too. What an agent ran on its own machine before that, it doesn't know.

**What it does not do.**
- It only helps if you note the head from time to time, where the agent can't write. With just the
  anchor of the seal you don't see the cut in 4.
- A shaky test that passes at once is not noticed. Neither are runs without `lunna run`, nor a run
  that was broken off before its end: it leaves no record.
- If the agent changes a comment between two tries, the files are no longer the same. Then
  `history.py` only says how often other versions failed.

**Take it into your project.** In the policy, change the command, name the test files after `using`
and the code after `about`. Check and seal it, as in [First use](../../README.md#first-use). Keep
`history.py` and the head to yourself. To look, call `lunna replay --anchor HEAD` with the head you
noted last, note the new one that it prints, and then call `python3 -B history.py lunna.ledger`.
