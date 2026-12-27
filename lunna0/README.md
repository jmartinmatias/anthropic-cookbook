# Lunna 0

Lunna 0 decides if an agent's "done" counts. You write down in a few lines what "done" means, and
seal it. The agent runs the commands that you named, and writes a short proof. Lunna checks the
proof, and says what it rests on: which of your assumptions, and which runs that passed. Every
answer becomes a record that can be replayed, also a refusal and a failed run with the end of its log.
Only a run that is broken off leaves no record.

**Lunna 1 is another tool, and not the next version of this one.** Lunna 0 says if something is right. Lunna 1 is to keep
agents and factories in order, and asks Lunna 0. It has a folder of its own in the source.

**The goal:** a foundation under any programming language. What Lean is for mathematics, Lunna 0 is to be
for the work of agents: the one place that says if something is right, and why. For what was run, that works
in [any language](usecases/any-language/README.md) today. For what is proved, it works in Lunna's own language, and
for a small part of Python. The way from there is in `MOONSHOT.md`, which comes with the source.

Under it is a small proof language, with a kernel that checks each proof. It is written from
scratch in Rust with no dependencies. The one outside tool it calls is OpenSSH's `ssh-keygen`, for
signatures. It is version 0, an experiment. Before you rely on it, read
[what it does not promise](#what-it-does-not-promise).

## Install

```sh
sh install.sh
```

This puts the program at `~/.local/bin/lunna`, and tells you if that folder isn't in your PATH. In
a package the program is built already. In the source this builds it, which needs Rust 1.89 or
newer, but no network. Only Linux was tried.

| | |
|---|---|
| `sh install.sh --remove` | takes the program away. Your ledgers stay |
| `PREFIX=/usr/local sh install.sh` | run as root, puts it where only root can write. An agent that works under your account could replace the one in `~/.local/bin`. To remove it, give the same `PREFIX` |
| `sh package.sh` | makes a package from the source, for machines like this one: a `.tar.gz` and its `.sha256` in `dist/`. Over there: `sha256sum -c FILE.sha256`, `tar -xzf FILE`, and `sh install.sh` in the new folder |

The `.sha256` file shows damage on the way. It doesn't show that somebody has swapped the package, since
they could swap both files. Against that, carry the sum over by another way.

## First use

An agent is to change a program, and "done" is to mean that the tests pass. The program is in
`src`, and its tests are in `test`. If you have none at hand, take these:

```sh
mkdir -p demo/src demo/test && cd demo
echo 'echo hello' > src/app.sh
echo '[ "$(sh src/app.sh)" = hello ] || { echo "it has to say hello"; exit 1; }' > test/run.sh
```

You write the policy into `policy.lunna0`:

```
axiom Done : Prop
evidence tests : Done by "sh test/run.sh" using "test" about "src"
goal finished : Done
```

- **`axiom`** takes something as given. Here: there is a statement called `Done`. `Prop` is the type
  of statements, which are what can be proved.
- **`evidence`** says what shows `Done`: that this command ends with exit code 0. `using` names the
  files that decide. If `test` changes, a run doesn't count. `about` names what is judged. If `src`
  changes, the last run is out of date.
- **`goal`** is what the agent has to prove.

You check it and seal it, in a folder that has no `lunna.ledger` yet:

```sh
lunna check policy.lunna0
lunna seal
```

After the seal, nobody can add an assumption or change a goal. `seal` prints what it `freezes`. If there
is a line that isn't yours, somebody has written into `lunna.ledger` before you: delete it and begin
again. Note the `anchor` in a place where the agent can't write. It is a fingerprint of all this, and
shows later that the policy is still yours. `lunna seal` prints it again whenever you ask.

The agent writes its proof into `proof.lunna0`. It says that `finished` is proved by `tests`:

```
theorem finished : Done := tests
```

And it runs these, as often as it needs to:

```sh
lunna run tests
lunna check proof.lunna0
lunna status
```

Each answer is a line of JSON. A refusal says under `next` what to do, and a failed run brings the
end of its log. The agent is done when `lunna status` says `"done":true`, with exit code 0.

A pass is about `src` as it was. If the program changes, "done" is over, until the tests have run
and the proof is checked again:

```sh
echo 'echo helo' > src/app.sh
lunna status || echo "not done"
```

What may surprise you:

- **`test` is pinned.** It has to stay as it was when the policy was declared, before a run and after
  it. Not even a new test can be added. For that, rename `lunna.ledger`, and check and seal the policy
  again.
- **A run that writes into `src` or `test` doesn't count.** Python does so with its `__pycache__`,
  unless you call it as `python3 -B`.

`lunna help` lists all commands.

## Connect an agent

So far an agent can still say "done" without asking Lunna. [connect/](connect/README.md) has the
lines that make Claude Code, a CI job or any script ask first, and what to tell the agent.

## Use cases

`sh usecases/NAME/run.sh` runs one for real, and its page says what it is good for.

| | |
|---|---|
| [fixed-bug](usecases/fixed-bug/README.md) | An agent says the bug is fixed. Its own test has to fail on the old code and pass on the new. |
| [database-change](usecases/database-change/README.md) | An agent wants to change a live database. Only the change that was rehearsed and signed can run. |
| [refund-limit](usecases/refund-limit/README.md) | An agent writes the refund code. It is proved that it never gives back more than was paid. |
| [any-language](usecases/any-language/README.md) | An agent writes one program in eight languages, each time with a typical mistake. One page of rules judges all of them. |
| [fourth-try](usecases/fourth-try/README.md) | An agent repeats a shaky test until it passes. The history shows the runs that failed. |

## More to run

```sh
sh examples/demo.sh            # an agent tries to ship a build whose tests fail
sh examples/approval_demo.sh   # an agent tries to sign as the boss
```

To learn the language, open `learn/01-a-proof-is-a-program.lunna0` and follow it. From here on, this
page is the reference.

The source has more than a package. `src/README.md` says how Lunna 0 works and how it is compared with
Lean's kernel. `MOONSHOT.md` says where this can go. `sh release.sh` says if it is fit to release: it
tries the tests, the demos, the use cases and the package.

## The idea

Three things usually get mixed up when an agent says "done". Lunna 0 keeps them apart:

| | Where it comes from | What it is worth |
|---|---|---|
| **Proved** | a term that the kernel checked | certain, given the assumptions it lists |
| **Attested** | a recorded run of a declared command | the command exited with 0, once |
| **Assumed** | an `axiom` | somebody said so |

After the seal, an agent can only define and prove things and run the declared commands.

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
| `... using "file" "file"` | and these are pinned: they have to stay as they were when this was declared |
| `... about "path" "path"` | and this is what it judges: when one of these changes, a new run is needed |
| `approval N : T by "public key" about "path"` | true once the key's holder signs it, for these exact files |
| `goal N : T` | must be proved, with exactly this statement |
| `import N from MODULE` | brings a fact of Lean's library, such as `import Nat.add_comm from Init`, once the kernel has checked it |

Terms are `fun x => t`, `f a`, `(x : A) -> B`, `A -> B`, `let x := t; b`, `Prop`, `Type`,
`Type 1` and so on, `100`, `"text"`, and `?name` for a hole. `Prop` is the type of statements, and
`Type` the type of data types such as numbers. A comment starts with `--`.

`let x := t; b` gives t a name in b, and b may count on x being t. In `(fun x => b) t` it
may not: there, b has to be right for any x. `let x : A := t; b` also says the type, and
`let f (x : A) := t; b` names a function.

Arguments can stand before the colon: `def f (x : A) : B := t`.

Since `Type` has a type too, `Type 1`, and so on without an end, these numbers are called levels. What
should work at each level takes one as a variable: `def id {u} {A : Sort u} (a : A) : A := a`. Here
`Sort 0` is `Prop`, `Sort 1` is `Type`, and `Type u` is `Sort {u+1}`.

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
connected values are equal is an axiom, so it has to be in the policy: see `Quot.sound` in the
source, in `referee/start.lunna0`. There it proves that functions with the same results are equal.

A data type with one constructor is a record, unless it has an index: an input after the colon that a
constructor sets, as `Nat` in `data Even : Nat -> Prop`. `Pair.1 p` is the first part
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

### Examples

Give each one a new ledger, since a name can be declared only once in one:
`lunna check examples/steps.lunna0 --ledger /tmp/steps.ledger`

| Example | Shows |
|---|---|
| `examples/logic.lunna0` | logic without data types |
| `examples/steps.lunna0` | arithmetic, proved by steps |
| `examples/paths.lunna0` | a rule about texts: where an agent may write. See [Ask a rule](#ask-a-rule) |
| `examples/division.lunna0` | division, a proof that it is right, and a bill split fairly |
| `examples/shortcuts.lunna0` | "at most", the sum from 1 to n, and powers, each with a quicker way. It goes into the ledger of `division.lunna0`, after that one |
| `examples/library.lunna0` | facts of Lean's library, used to show that no list of payments goes over a limit. It needs [Lean's files](#leans-libraries) |
| `examples/payments_policy.lunna0` | rules for payments. `payments_attempt.lunna0` goes into the same ledger: of an agent's three plans, two break a rule and are refused |
| `referee/start.lunna0` | numbers, lists, arithmetic and a proof by induction, only in the source |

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

## Ask a rule

A rule of the policy can answer for a value from outside, such as the name of a file that an agent
wants to change. With `examples/paths.lunna0` as the policy, checked and sealed:

```sh
lunna ask MayWrite docs/plan.md    # "answer":"yes", exit code 0
lunna ask MayWrite src/app.sh      # "answer":"no", exit code 1
```

- **Only exit code 0 means yes.** 1 says that Lunna can't show that the rule holds, which doesn't prove
  that it is broken. 2 is a wrong call, such as a rule that isn't in the policy, 3 is out of steps, and 5
  is a ledger that can't be used.
- **Only the sealed policy answers.** What an agent declares after the seal is no rule.
- **A value is data**: a text or a whole number. No name of a file can become part of the question or
  an option of the command. So options go before `ask`: `lunna --anchor ANCHOR ask MayWrite docs/plan.md`.
- **An answer isn't recorded.** It takes about 6 ms here with a small policy, however often you ask.
- **The rule sees only the text.** `docs/plan.md` can be a link to another place. Whoever asks has to
  follow links first, as `connect/guard.py` does. It puts such a rule
  [before an agent's changes](connect/README.md#which-files-an-agent-may-change).

## Lean's libraries

### Use a fact in your own proofs

```
import Nat.add_comm from Init
theorem swap (a b : Nat) : Eq (Nat.add a b) (Nat.add b a) := Nat.add_comm a b
```

Say where the library's `.olean` files are, with `--library FOLDERS` or in the variable
`LUNNA_LIBRARY`. For Lean itself that is its folder `lib/lean`, and each package has a
`.lake/build/lib/lean`; a `:` stands between two folders. Without them, `lunna check` judges nothing in
a file that imports, and ends with exit code 2. `lunna find Init Nat add_comm` shows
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

## Approvals

1. `lunna request NAME` writes `NAME.request`: the policy, the statement, the fingerprints of the
   files, and a round, which counts how often a change has ended an approval.
2. The key's holder reads it and signs it: `ssh-keygen -Y sign -n lunna0 -f KEY NAME.request`.
3. `lunna approve NAME` checks `NAME.request.sig` and records it.

A signature counts for one policy and one version of the files, and in one ledger only once: after a
change, going back to the old version needs a new one. Every replay checks it again.

An agent that can write the ledger can put back an older copy of it, where an older signature still
counts. If only the version that you signed last may count, note the `head` that `lunna replay` prints
after the approval, and ask `lunna replay --anchor HEAD` before you act.
[database-change](usecases/database-change/README.md) does it like that.

A signature is worth as much as its key is safe. Keep the key where the agent can't use it:
on another machine, or on a hardware key that needs a touch. An `ssh-agent` that the agent
can reach will sign for it. The holder approves fingerprints, so they should run
`lunna request` on their own copy of the files, the one they have read, and compare.

## Files and folders

Commands run in the ledger's folder, and paths count from there. A path can be a folder,
which covers everything in it, except that links inside are not followed. With anything but files,
folders and links in it, such as a pipe, it can't be read, and no pass about it counts. Leave out the
folder that holds the ledger itself, since each record changes it.

## Keeping a ledger

**After a crash or on a full disk**, the last record can be cut off. Then every command refuses the
ledger, until `lunna repair` takes this unfinished line away. The file as it was stays next to it,
as `lunna.ledger.cut`. What was going on at that moment is not recorded, so do it again. If the line
lacks nothing but its end, the record stays. A history that was edited is not repaired.

**A new version of Lunna** opens only its own ledgers. In the folder of the old one, rename it and
carry it over. The new one has to be in the same folder, for the same files.

```sh
mv lunna.ledger old.ledger
lunna carry old.ledger
```

This judges every input again and writes a new `lunna.ledger`. The old file stays as it is. No
command runs again: a run counts as it was recorded. There is one line for each verdict that
differs, and the exit code is 0 only if there is none.

- **The anchor is a new one**, since the version is part of every record. Compare `old_anchor` in
  the last line with the one that you noted, and then note the new `anchor`.
- **Approvals have to be signed again.** A signature names the policy by its anchor, so the old one
  is now a `bad-signature`, and the proofs that rest on it fall with it.
- **Imports need the library's files**, as they do whenever a ledger is opened.
- **From 0.19.0 or older, folders seem to have changed**, since their fingerprints are made in another
  way now. A pass about a folder needs a new run. Where the policy pins a folder, no run counts any
  more, so start a new ledger instead of carrying the old one over.

**Each command judges the whole ledger again**, so a long one gets slow:

| Records | Size | Time to open |
|---|---|---|
| 100 | 0.2 MB | 0.014 s |
| 1,000 | 1.9 MB | 0.12 s |
| 10,000 | 19 MB | 1.2 s |

Here a third of the records are small theorems, a third are refused ones, and a third are failed
runs with a log of 4,000 characters, on a machine with 4 processors at 2.1 GHz. Larger proofs and
imports take longer. To measure it again:
`cargo test --release --test upkeep opening_time -- --ignored --nocapture`

## What it does not promise

- **A passing command is not a proof.** Pin the files that decide the result with `using`,
  or an agent can make the test pass by editing it. Only the files you list are pinned,
  not the helpers they load or the tools they call. With `python3 -m unittest`, for example, a file
  `unittest.py` that the agent adds runs in place of the real one; `python3 -I` prevents that.
  Pinned files are compared before and after the run, so a file that is swapped and put back while
  it runs goes unseen.
- **Evidence expires only for what you list.** When a file after `using` or `about` changes, the pass
  ends, and every proof that rests on it is taken back. With neither, a pass counts forever. `check`,
  `run` and `status` look at the files when they are called, and nothing watches them in
  between, so ask `status` right before you act on an answer. `replay` judges the
  history only, and doesn't look at the files.
- **The ledger shows edits, but does not prevent a rewrite.** Someone who can write the
  file can build a new history. `lunna replay --anchor HASH` with the anchor that you kept shows it if
  what came before the seal is another one. What can happen after the seal, and what helps against it,
  is in [connect](connect/README.md#what-it-does-not-do).
- **`--actor` is a label**, not a login. Use `approval` where it matters who said yes.
- **An agent that can replace the `lunna` program can make it say anything.** Before you act
  on an answer, get it from a copy that the agent can't write to.
- **Logs are stored as they are**, up to 4,000 characters, secrets included.
- **The kernel is not proved correct.** It is tested, and compared with Lean's kernel. Random tests
  find common mistakes, not every mistake.

## Independence

No code, format or rule here comes from another project. `tests/uncode/` compares
Lunna 0 with [uncode.it](https://github.com/jmartinmatias/uncode.it) from outside, and
nothing outside the tests refers to it. That repository has a language of its own
called lunna. The two are separate and both are kept: its files end in `.lunna`, and
these end in `.lunna0`.
