# "It is right, in every language"

**Who has this problem.** Your agents write in many languages: Python here, Go there, TypeScript for
the website. Each has its own test tool, and its own way to say "all is well".

**What goes wrong today.** You believe a different tool for each language, or the agent's word. And
each language has mistakes of its own, which a reader who knows another one doesn't see.

**What you get.** One page of rules for all of them. Lunna doesn't care what a program is written in:
it runs the command that you named, and it holds the agent to the result. "The shop is right" counts
only when the program is right in every language on the page.

**Run it.** `sh usecases/any-language/run.sh` takes about 15 seconds. The program works out a refund:
so many percent of the price, never less than nothing and never more than was paid. It is there in
Python, JavaScript, TypeScript, Go, Rust, C, Java and Ruby, and what isn't installed is left out. You see
the agent

1. say that all of it is right, without a run,
2. hand in eight programs, each with a mistake that is typical of its language,
3. mend all but one,
4. mend the last,
5. edit one of them once more. Only this one has to run again.

| Language | The mistake | What the answer says |
|---|---|---|
| Python | `100 * 0.57` is 56.99999999999999 | wanted 57, got 56 |
| JavaScript | as texts, `"50"` is more than `"100"` | wanted 500, got 1000 |
| TypeScript | 0 counts as "not given" | wanted 0, got 1000 |
| Go, Java | too big for 32 bits, and it wraps around | wanted 27000000, got -15949672 |
| Rust | a number below 0 has no place in a `u8` | it stops with `TryFromIntError` |
| C | `=` in place of `==` or `<` | wanted 1000, got 0 |
| Ruby | `50 / 100` is 0 | wanted 499, got 0 |

**To add a language**, write one line for it in `judge.sh`, one in the proof, and one in each of the three lists of
the policy. Then a person seals the policy again. Lunna itself stays as it is.

**What it does not do.**
- Lunna doesn't read any of these languages. It knows that eight cases came out right, and not that all do.
  A program that is made for just these eight gets through. That something holds for *every* input takes a
  proof, as in [refund-limit](../refund-limit/README.md). So far that works for a small part of Python only.
- It believes the compilers and the tools that `judge.sh` calls.
