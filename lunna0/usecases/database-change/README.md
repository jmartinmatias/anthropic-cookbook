# A change to the live database

**Who has this problem.** An agent writes changes for a database that real customers depend on.

**What goes wrong today.** You said yes to version 1, and version 2 ran. Or the change dropped a
column, and the way back brought the column, but not what was in it.

**What you get.** A change runs only if exactly these files were tried on a copy of the data without
a loss, and are what you signed last. If one letter changes, neither the trial nor the signature counts.

**Run it.** `sh usecases/database-change/run.sh` takes less than a second and needs `ssh-keygen`. The
agent moves phone numbers into a table of their own. You see that

1. it drops the old column without copying, and the log says `2 of 3 values in customers.phone`,
2. its own signature is refused, and yours is accepted,
3. it adds a `DELETE` after you have signed, and the live database stays as it was,
4. it puts a `COMMIT` in between, which could leave half a change, and the trial refuses the file,
5. you sign a second version, and it puts back the first one, with the signature and the ledger from
   that time: `apply.sh` refuses it, and then runs the second one.

**Why a plain test is not enough.** The trial alone is a plain test: `rehearse.py` finds the lost
column without Lunna. But a test doesn't know which version you said yes to. A code platform that
drops an approval at each new commit does, if nothing but its pipeline can reach the database.
This here needs no platform, and the agent can't make the signature.

**What it does not do.**
- It is worth nothing if the agent has the password of the database, or can use your key.
- The trial knows the data in `copy.db`. What was added since then was not tried.
- An agent that can write the ledger can make up the trial, but not the signature. So run
  `rehearse.py` yourself before you sign, on your own copy of the files.
- An older ledger with an older signature is sound in itself. So `apply.sh` needs the head: after you
  have signed, call `lunna approve yes` and `lunna replay --anchor ANCHOR`, and note the `head`.
- `apply.sh` doesn't remember what it has run. If you call it twice, it runs the change twice.

**Take it into your project.** Put `up.sql`, `down.sql`, `rehearse.py`, `proof.lunna0`, the policy and
`copy.db` into the agent's folder, without data that the agent may not see. In the policy, put the
line from your `.pub` file in place of `PUBLIC KEY`, then check and seal it, as in
[First use](../../README.md#first-use). Tables that may lose rows go into `MAY_SHRINK` in
`rehearse.py`. For another database than SQLite, `rehearse.py` and the end of `apply.sh` need its
commands. `apply.sh`, the key, the password, the anchor and the head stay out of the agent's reach.
