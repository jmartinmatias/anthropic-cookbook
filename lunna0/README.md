# Lunna 0

A small proof language for agents. Every attempt, failure and test log becomes a
record that can be replayed, and a claim is accepted only with a proof that names
what it rests on.

It is written from scratch in Rust with no dependencies: the kernel, the parser,
the JSON and the SHA-256 are all here to read. The one exception is on purpose: signatures
are checked by OpenSSH's `ssh-keygen`. It is version 0, an experiment.

```sh
cargo build --release
sh examples/approval_demo.sh   # an agent tries to sign as the boss
sh examples/demo.sh      # an agent tries to ship a build whose tests fail
cargo test
```

To learn it step by step, start with `learn/01-a-proof-is-a-program.lunna0`.

## The idea

Three things usually get mixed up when an agent says "done". Lunna 0 keeps them apart:

| | Where it comes from | What it is worth |
|---|---|---|
| **Proved** | a term that the kernel checked | certain, given the assumptions it lists |
| **Attested** | a recorded run of a declared command | the command exited with 0, once |
| **Assumed** | an `axiom` | somebody said so |

A person writes the policy and seals it. After that nobody can add an assumption or
change a goal. An agent can only prove things and run the declared commands.

```
axiom release_rule : (b : Build) -> TestsPass b -> SizeOk b -> Releasable b
evidence tests42 : TestsPass build42 by "sh build42/test.sh" using "build42/test.sh" about "build42/app.sh"
goal ship42 : Releasable build42
```

`tests42` can't be used in a proof until its command passes. Until then, a proof that
needs it is refused, and the refusal carries the last run's exit code and log.

## The language

| | |
|---|---|
| `axiom N : T` | assume it |
| `def N : T := t` | define it; it can be unfolded |
| `theorem N : T := t` | prove a `Prop`; the proof is never unfolded |
| `evidence N : T by "command"` | true once the command passes |
| `... using "file" "file"` | and these are pinned: if one changes, the run does not count |
| `... about "path" "path"` | and it expires when one of these changes after the pass |
| `approval N : T by "public key" about "path"` | true once the key's holder signs it, for these exact files |
| `goal N : T` | must be proved, with exactly this statement |

Terms are `fun (x : A) => t`, `f a`, `(x : A) -> B`, `A -> B`, `Prop`, `Type`, `Type 1`
and so on, and `?name` for a hole. A comment starts with `--`. See `examples/logic.lunna0`.

## What an agent gets back

One JSON object a line. The verdict says what kind of move comes next:

| Verdict | Meaning |
|---|---|
| `admitted`, `declared`, `attested`, `approved`, `sealed`, `unchanged` | go on |
| `rejected` | the text is wrong: see `code`, `expected`, `found`, `line`, `next` |
| `incomplete` | right so far: `goals` lists what each hole needs and what is at hand |
| `limit` | out of steps, which says nothing about right or wrong |
| `run-failed` | the command failed |
| `expired` | what a pass was about has changed: `taken_back` lists the proofs that fell with it |

`blocked` with a `root` means that the cause is in another declaration. `repeat_of`
means that the same text has failed before and nothing was admitted since. `line` counts from the declaration, and
`starts_at_line` says where that stands in the file.

`lunna status` exits with 0 only when the policy is sealed and every goal is proved, so
it can serve as an agent's finish condition.

## How it works

| File | Job | Trusted for |
|---|---|---|
| `src/kernel.rs` | checks terms; nothing else can admit one | every proof |
| `src/syntax.rs` | text to terms and back | what a statement says |
| `src/engine.rs` | goals, evidence, the seal, explanations | the policy |
| `src/signature.rs` | asks `ssh-keygen` whether a signature is good | approvals |
| `src/ledger.rs` | the hash chain; replays it on each opening | the history |

Start with `infer` in the kernel: it is the whole logic, one rule for each kind of term.
`check` compares the type found with the type wanted, and `equal` decides whether two
types compute to the same thing.

The logic is a subset of Lean's: dependent functions, an impredicative `Prop`, layered
universes and definitions. So far there are no data types, no induction and no
universe variables. That is why it can't read Mathlib yet.

## Approvals

1. `lunna request NAME` writes `NAME.request`: the policy, the statement and the
   fingerprints of the files.
2. The key's holder reads it and signs it: `ssh-keygen -Y sign -n lunna0 -f KEY NAME.request`.
3. `lunna approve NAME` checks `NAME.request.sig` and records it.

A signature counts for one policy, one version of the files, and once: after a change, going
back to the old version needs a new one. Every replay checks it again.

A signature is worth as much as its key is safe. Keep the key where the agent can't use it:
on another machine, or on a hardware key that needs a touch. An `ssh-agent` that the agent
can reach will sign for it. The holder approves fingerprints, so they should run
`lunna request` on their own copy of the files, the one they have read, and compare.

## Files and folders

Commands run in the ledger's folder, and paths count from there. A path can be a folder,
which covers everything in it, except that links inside are not followed. Leave out the
folder that holds the ledger itself, since each record changes it.

## What it does not promise

- **A passing command is not a proof.** Pin the files that decide the result with `using`,
  or an agent can make the test pass by editing it. Only the files you list are pinned,
  not the helpers they load or the tools they call. They are compared before and after
  the run, so a file that is swapped and put back while it runs goes unseen.
- **Evidence expires only for what you list.** With `about`, a changed file ends the pass
  and takes back every proof that rests on it. Without it, a pass counts forever. `check`,
  `run` and `status` look at the files when they are called, and nothing watches them in
  between, so ask `status` right before you act on an answer. `replay` judges the
  history only, and doesn't look at the files.
- **The ledger shows edits, but does not prevent a rewrite.** Someone who can write the
  file can build a new history. Keep the `anchor` that `seal` prints somewhere else, and
  check with `lunna replay --anchor HASH`.
- **`--actor` is a label**, not a login. Use `approval` where it matters who said yes.
- **An agent that can replace the `lunna` program can make it say anything.** Before you act
  on an answer, get it from a copy that the agent can't write to.
- **Logs are stored as they are**, up to 4,000 characters, secrets included.
- **The kernel is new.** It has been tested, including against false proofs, but it has
  been neither proved correct nor compared with Lean's kernel on the same input.
- **Opening a ledger re-judges all of it**, so a very long history will get slow.

## Independence

No code, format or rule here comes from another project. `tests/uncode/` compares
Lunna 0 with [uncode.it](https://github.com/jmartinmatias/uncode.it) from outside, and
nothing outside the tests refers to it. That repository has a language of its own
called lunna. The two are separate and both are kept: its files end in `.lunna`, and
these end in `.lunna0`.
