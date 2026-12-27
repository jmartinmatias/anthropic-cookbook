# How Lunna 0 works, and what it was compared with

This is for whoever wants to change Lunna 0, or to know what they trust. [README.md](../README.md) says
how to use it.

## How it works

| File | Job | Trusted for |
|---|---|---|
| `src/kernel.rs` | checks terms; nothing else can admit one | every proof |
| `src/kernel/data.rs` | checks data types, also those that hold each other, and makes their recursors | every proof |
| `src/kernel/record.rs` | parts of records, and when two records are equal | every proof |
| `src/kernel/quotient.rs` | quotients, which compute like recursors | every proof |
| `src/kernel/level.rs` | compares universe levels | every proof |
| `src/kernel/once.rs` | keeps each term only once, so that nothing is worked out twice | every proof |
| `src/kernel/number.rs` | numbers, and which definitions count as arithmetic | every proof |
| `src/kernel/shortcut.rs` | which theorems count as shortcuts, and computing with them | every proof |
| `src/kernel/text.rs` | text in quotes, and what it needs to have a type | every proof |
| `src/kernel/fill.rs` | works out what was left out | nothing: its answers are checked like any text |
| `src/kernel/steps.rs`, `steps/` | writes a proof from steps; `auto.rs` searches, `simpler.rs` makes goals readable | nothing: the same |
| `src/syntax.rs` | text to terms and back | what a statement says |
| `src/engine.rs` | goals, evidence, the seal, explanations | the policy |
| `src/ask.rs` | asks a rule of the sealed policy about values from outside, and writes them down so that they stay values | the answers of `lunna ask` |
| `src/signature.rs` | asks `ssh-keygen` whether a signature is good | approvals |
| `src/ledger.rs` | the history on disk, where each record names the hash of the one before; replays it on each opening, repairs it, and carries it over to a new version | the history |
| `src/export.rs` | writes what is in force for another checker | nothing |
| `src/library.rs` | reads Lean's `.olean` files | what a statement in a library says |
| `src/shelf.rs` | brings library facts into a ledger, and finds the files that they need | that no axiom comes in unasked |
| `library/lean.lunna0` | proves the quicker ways for Lean's arithmetic | nothing: the kernel checks it |

Start with `infer` in the kernel: it is the whole logic, one rule for each kind of term.
`check` compares the type found with the type wanted, and `equal` decides whether two
types compute to the same thing.

The logic is a subset of Lean's: functions whose result type may depend on the input, statements about
all statements that are statements themselves, a type of types at each level, definitions, quotients,
and data types with parameters and indices, which may hold each other. Any two proofs of one
statement are equal, so nothing can depend on which was given.

Limits of the steps: `rewrite` works on the goal, but not on what is at hand, and not on parts
that are about the variable of an inner `fun`. `split` on a type with a fixed index, such as
`Even 1`, forgets that index if the goal doesn't mention it. `auto` never makes up data, so give it:
`use Exists.intro 2`.

## The second opinion

`sh referee/run.sh LEAN` compares Lunna 0 with Lean's kernel, where LEAN is the path to `lean`.

`lunna export` prints everything in force, in a format that `src/export.rs` describes.
`referee/Referee.lean` gives it to Lean's own kernel, and compares each recursor and its
computation rules with the ones that Lean makes. What was imported, Lean has by itself, and it
judges what was built on that.

`referee/fuzz.rs` makes random declarations, right and wrong, for the same comparison. An
alarm means that Lunna 0 accepts something that Lean refuses, or makes another recursor.
Lean has one quotient, so only `quotient Quot by Eq` can be compared. Lean's kernel takes a
text for a `String` without a look at what `String` is, since its own library declares it.
Here anyone can, so Lunna 0 looks, and `tests/texts.rs` checks that it does.

`referee/shortcuts.lunna0` has shortcuts, and theorems that are true and look like one, but
would make the kernel compute something false. Lean gets both as theorems, and then judges
what the functions give for random numbers.

`referee/traps.lunna0` has false claims, each right after something true that looks the same.
A kernel that remembers too much of what it has seen would let them in.

The last run had no alarm in 400,000 random declarations. An earlier one found a real
mistake: a constructor could return `T y` instead of `T x` when x and y were proofs. On a
few data types that Lunna 0 refuses, Lean's kernel never ends. After five seconds the referee
counts these as "gave up" and goes on.

`referee/steps.py` does the same for proofs by steps. Like an agent, it adds one random step
at a time and takes back what is refused. Lean agreed with all 1,975 proofs that this found.

`referee/planted.py` checks that silence means something. It plants 100 bugs in copies of
the kernel: 73 raise an alarm, 8 show because true things are refused, and 19 are stopped
by another check. The ten in `fill.rs` and the steps let nothing false in.

Lunna 0 is right to accept one thing that Lean refuses: `max (imax u v) v` and `imax u v`
are equal levels. The referee tries the numbers 0 to 3 before it counts such a case as fine.
