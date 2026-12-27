# Lunna 0

A small proof language for agents. Every attempt, failure and test log becomes a
record that can be replayed, and a claim is accepted only with a proof that names
what it rests on.

It is written from scratch in Rust with no dependencies. The one outside tool it calls
is OpenSSH's `ssh-keygen`, for signatures. It is version 0, an experiment.

```sh
cargo build --release
cargo test
sh examples/demo.sh            # an agent tries to ship a build whose tests fail
sh examples/approval_demo.sh   # an agent tries to sign as the boss
sh referee/run.sh LEAN         # compare with Lean's kernel; LEAN is the path to `lean`
lunna library FOLDERS Mathlib  # judge Lean's library of mathematics from its .olean files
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
change a goal. An agent can only define and prove things and run the declared commands.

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
| `data N : T` and lines `\| c : T` | a data type with its constructors `N.c` and its recursor `N.rec` |
| `with M : T` and lines `\| c : T` | after `data`: another type that holds the first one or is held by it |
| `quotient Q by Eq` | brings `Q r`: the type of what the relation r compares, where what the relation r connects counts as the same |
| `theorem N : T := t` | prove a `Prop`; the proof stays closed, except where a recursor takes it apart to make data |
| `shortcut N : Eq (f x) b := t` | prove that b gives the same as f; from then on the kernel computes b instead |
| `evidence N : T by "command"` | true once the command passes |
| `... using "file" "file"` | and these are pinned: if one changes, the run does not count |
| `... about "path" "path"` | and it expires when one of these changes after the pass |
| `approval N : T by "public key" about "path"` | true once the key's holder signs it, for these exact files |
| `goal N : T` | must be proved, with exactly this statement |
| `import N from MODULE` | brings a fact of Lean's library, such as `import Nat.add_comm from Init`, once the kernel has checked it |

Terms are `fun x => t`, `f a`, `(x : A) -> B`, `A -> B`, `let x := t; b`, `Prop`, `Type`,
`Type 1` and so on, `100`, `"text"`, and `?name` for a hole. A comment starts with `--`.

`let x := t; b` gives t a name in b, and b may count on x being t. In `(fun x => b) t` it
may not: there, b has to be right for any x. `let x : A := t; b` also says the type, and
`let f (x : A) := t; b` names a function.

Arguments can stand before the colon: `def f (x : A) : B := t`. A name can take universe
levels, as in `def id {u} {A : Sort u} (a : A) : A := a`. `Prop` is `Sort 0`, and `Type u`
is `Sort {u+1}`.

Lunna 0 works out what the rest of the text already says:

| You write | What is left out |
|---|---|
| `id 5` | arguments in braces, here `{A : Sort u}`, and levels |
| `List.cons 5 List.nil` | for a constructor, all parameters of its type |
| `fun x => t` | the type of x; `fun (x : A) => t` gives it |
| `f _` | any one argument |

`@id {1} Nat 5` is the same with nothing left out, and that is how answers are printed.
What the text doesn't settle comes back as a goal. A statement is worked out before its
proof is looked at, so a proof can't change what it proves.

### Proofs by steps

A proof can also say how to find it, after `by`:

```
theorem zero_add (n : Nat) : Eq (add 0 n) n := by
  split n
  | zero auto
  | succ k ih
    rewrite ih
    auto
```

| Step | What it does to the first open goal |
|---|---|
| `take x y` | `P -> Q` becomes Q, with a proof x of P at hand |
| `use t` | t shows it; what t still needs becomes new goals |
| `split t` | one goal for each form that t can have, with the rule of induction |
| `rewrite h` | h proves `Eq a b`, and a becomes b; `rewrite <- h` goes the other way |
| `have h : T` | first shows T, then goes on with it |
| `let x := t` | gives t a name |
| `auto f g` | tries the steps above by itself, also with the facts f and g |
| `\| NAME x y` | goes to the goal of this name, and names what is new in it |

Nothing has to be right at once. What is still open comes back with what is at hand there,
so an agent can add one step at a time. If `auto` finds nothing, its goal stays open and
the steps for other goals still run. A nested `by` stands in parentheses: `f (by auto)`.

The steps only write a proof, which the kernel then checks like any other.

### Data

A recursor is both how to compute with a data type and how to do induction on it.
`check` prints its type.

A type can also sit in another one: a folder holds a list of folders.

```
data Folder : Type
| folder : List Folder -> Folder
```

Then there is a recursor for each type that takes part: `Folder.rec` for folders and
`Folder.rec_1` for lists of folders. They share their cases, so one proof covers both.
Write such a field out as `List Folder`: a form that only shows after computing is refused.

A quotient treats different things as the same, like 1/2 and 2/4. `Q.mk r a` is a, seen
that way. `Q.lift` uses such a value through a function, and asks for a proof that the
function gives the same for connected values. `Q.ind` proves what holds for all of them. That
connected values are equal is an axiom, so it has to be in the policy: see `Quot.sound` in
`referee/start.lunna0`. There it proves that functions with the same results are equal.

A data type with one constructor and no indices is a record. `Pair.1 p` is the first part
of p, counted after the parameters, and a record equals any other with the same parts. A
proof doesn't give out data this way: `Exists.1 h` is refused.

`100` means a hundred times `Nat.succ` around `Nat.zero`, so it needs the data type `Nat`
of that shape. Calculations are fast where the kernel finds a definition equal to textbook
addition, multiplication or subtraction. `check` then says so with `computes_as`. The name
of the definition plays no part.

`"ab"` is a text: `String.ofList` around the list of `Char.ofNat 97` and `Char.ofNat 98`. So
it needs `String`, `Char`, `List` and `Nat` as in `examples/paths.lunna0`. In quotes, `\"`,
`\\`, `\n`, `\t` and `\r` are what they are in most languages, and `\u{e9}` is é. A character
that can't be seen has to be written that way, so two texts that look the same nearly always
are. Letters of different alphabets can still look alike. Commands, files and keys in quotes
follow the same rules, so a backslash in a command is written `\\`.

### Shortcuts

The plainest way to say what is meant is often a slow way to compute it. A `shortcut` proves
that a quicker way gives the same, and the kernel takes that way `from_now_on`:

```
def sum (n : Nat) : Nat := Nat.rec (fun _ => Nat) 0 (fun k r => add r (Nat.succ k)) n
shortcut gauss (n : Nat) : Eq (sum n) (div (mul n (Nat.succ n)) 2) := by ..
theorem up_to_a_million : Eq (sum 1000000) 500000500000 := Eq.refl
```

So the kernel needs no comparisons, powers and so on of its own that one would have to trust.
On the left stands a function with nothing but variables for numbers. The value is a number
too, or one of a few such as yes and no. The right side may use the same function again, as
in "for the power, take the one for half of n". Only fixed numbers take a shortcut, and of
two shortcuts for one function the later one counts.

A shortcut is refused if it rests on an axiom or on evidence, or if small numbers take too
many steps with it, as when f x y leads to f y x and back. Where a `theorem` would do, it is
the safer choice: it can't make anything slower.

Division is what other shortcuts are made of, so it has a form of its own:

```
shortcut div_is_division (q r s : Nat) :
    Eq (div (add (mul (Nat.succ (add r s)) q) r) (Nat.succ (add r s))) q := ..
```

With r at the end instead of q, it is the remainder. r + s + 1 stands for any divisor but 0,
and r for any rest below it.

| Example | Shows |
|---|---|
| `examples/logic.lunna0` | logic without data types |
| `examples/steps.lunna0` | arithmetic, proved by steps |
| `examples/paths.lunna0` | a rule about texts: where an agent may write |
| `examples/division.lunna0` | division, a proof that it is right, and a bill split fairly |
| `examples/shortcuts.lunna0` | "at most", the sum from 1 to n, and powers, each with a quicker way |
| `examples/library.lunna0` | facts of Lean's library, used to show that no list of payments goes over a limit |
| `examples/payments_*.lunna0` | rules for payments, and an agent's plans that break or keep them |
| `referee/start.lunna0` | numbers, lists, arithmetic and a proof by induction |

## What an agent gets back

One JSON object a line. The verdict says what kind of move comes next:

| Verdict | Meaning |
|---|---|
| `admitted`, `declared`, `attested`, `approved`, `sealed`, `unchanged` | go on |
| `rejected` | the text is wrong: see `code`, `expected`, `found`, `line`, `next`. `differs_at` is the computed part that is off |
| `incomplete` | nothing wrong so far: `goals` lists what each `goal` or `hole` needs and what is at hand, or what was `left_out` and isn't settled. It shows 40 at most, and `more_goals` counts the rest. `auto` says why it gave up, and `skipped` is the first step that had no goal left to work on |
| `limit` | out of steps, which says nothing about right or wrong |
| `run-failed` | the command failed |
| `expired` | what a pass was about has changed: `taken_back` lists the proofs that fell with it |

`blocked` with a `root` means that the cause is in another declaration. `repeat_of`
means that the same text has failed before and nothing was admitted since. `line` counts from the declaration, and
`starts_at_line` says where that stands in the file.

`lunna status` exits with 0 only when the policy is sealed and every goal is proved, so
it can serve as an agent's finish condition.

## Lean's libraries

### Use a fact in your own proofs

```
import Nat.add_comm from Init
theorem swap (a b : Nat) : Eq (Nat.add a b) (Nat.add b a) := Nat.add_comm a b
```

Say where the library's `.olean` files are, with `--library FOLDERS` or in the variable
`LUNNA_LIBRARY`. For Lean itself that is its folder `lib/lean`, and each package has a
`.lake/build/lib/lean`; a `:` stands between two folders. `lunna find Init Nat add_comm` shows
the facts with these words in their name, among all that the module `Init` knows.

- **It is judged, not believed.** The fact and all that it needs go through the kernel, now
  and at every replay. If one part is refused, nothing of it stays.
- **No axiom comes in unasked.** If a fact rests on one, the import is refused, and `axioms`
  lists the lines that would take it on, such as `import propext from Init.Core`. After the
  seal nobody can do that. So the three axioms that Mathlib rests on are a decision of the
  policy, and `sorryAx`, Lean's word for "not proved yet", can't slip in.
- **The files are part of the history.** The record names each module with the SHA-256 of its
  file. Opening the ledger needs the same files again, and refuses others.

The library writes `a + b` as `HAdd.hAdd a b`, with more arguments that Lean finds by itself.
Lunna 0 doesn't find these, so write `Nat.add a b`, which it computes to. State a fact once in
that form, like `swap` above, and `rewrite` and `auto` can use it.

What an import costs, each time the ledger is opened, on one machine with 4 processors:

| | Names checked | Time |
|---|---|---|
| `Nat.add_comm` | 61 | 0.1 s |
| `Nat.exists_infinite_primes`: there is always a larger prime | 3,076 | 1.5 s |
| `irrational_sqrt_two`: the root of 2 is no fraction | 11,260 | 7.5 s |

### Judge a whole library

`lunna library FOLDERS MODULE...` judges what Lean has compiled: these modules, and all that
they import. It takes the folders in place of `--library`, and no ledger records the result.

Nothing in such a file has to be believed. Each statement and proof goes through the kernel,
and constructors and recursors, which the kernel makes itself, have to be the same in the
file. If two files bring the same name, both have to say the same about it. What comes back is
one line for each name that didn't get in, `refused` with a code or `blocked` by another name,
one line for each module, and a verdict at the end:

```
{"verdict":"admitted","modules":631,"admitted":65526,"refused":0,"blocked":0,"unsafe":598,
 "steps":916704589,"rest_on":{"propext":40262, .. ,"sorryAx":0}}
```

`rest_on` counts the names that rest on each axiom. `unsafe` counts what Lean itself marks as
outside the logic, and that is left out.

All of the library that comes with Lean 4.33.0 gets in: 2,485 modules with 213,781 names, in
about three minutes. For its basic part, `Init`, Lean's own checker took 58 seconds and
Lunna 0 about 75, on one machine.

Lean's kernel has fast arithmetic for its library built in. Lunna 0 has a proof for each of
these ways instead, as shortcuts in `library/lean.lunna0`, so they add nothing to trust.

Mathlib, Lean's library of mathematics, is much larger, and all of it gets in as well: with
what it needs, 10,498 modules with 767,705 names, in 38 minutes and with up to 11 GB of memory.

Proofs take much room and are hardly ever looked at again, so the kernel forgets them. Where
it has to open one after all, the loader reads it from its file once more, the kernel checks it
once more, and the name that needed it gets another try.

A name may take 500 million steps and a few gigabytes.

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
| `src/signature.rs` | asks `ssh-keygen` whether a signature is good | approvals |
| `src/ledger.rs` | the hash chain; replays it on each opening | the history |
| `src/export.rs` | writes what is in force for another checker | nothing |
| `src/library.rs` | reads Lean's `.olean` files | what a statement in a library says |
| `src/shelf.rs` | brings library facts into a ledger, and finds the files that they need | that no axiom comes in unasked |
| `library/lean.lunna0` | proves the quicker ways for Lean's arithmetic | nothing: the kernel checks it |

Start with `infer` in the kernel: it is the whole logic, one rule for each kind of term.
`check` compares the type found with the type wanted, and `equal` decides whether two
types compute to the same thing.

The logic is a subset of Lean's: dependent functions, an impredicative `Prop`, universes
with levels, definitions, quotients, and data types with parameters and indices, which may
hold each other. Any two proofs of one statement are equal, so nothing can depend on which
was given.

Limits of the steps: `rewrite` works on the goal, but not on what is at hand, and not on parts
that are about the variable of an inner `fun`. `split` on a type with a fixed index, such as `Even 1`, forgets that index if the goal
doesn't mention it. `auto` never makes up data, so give it: `use Exists.intro 2`.

## The second opinion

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
- **The kernel is not proved correct.** It is tested and compared, as above. Random tests
  find common mistakes, not every mistake.
- **Opening a ledger re-judges all of it**, so a very long history will get slow.

## Independence

No code, format or rule here comes from another project. `tests/uncode/` compares
Lunna 0 with [uncode.it](https://github.com/jmartinmatias/uncode.it) from outside, and
nothing outside the tests refers to it. That repository has a language of its own
called lunna. The two are separate and both are kept: its files end in `.lunna`, and
these end in `.lunna0`.
