"""Are the definitions here the same as the real functions? Runs each function from the repository on inputs drawn by lot,
and lets Lunna compute the definition for the same inputs. This is a comparison and no proof.
Usage: python3 compare.py REPOSITORY LUNNA [HOW_MANY] [SEED]"""
import ast
import concurrent.futures
import json
import pathlib
import random
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
PY = "implementations/python/"
WHERE = {
    "01-skip": (PY + "level-2/batch/__init__.py", "skip"), "02-take_while": (PY + "level-2/batch/__init__.py", "take_while"),
    "03-distinct": (PY + "level-9/philosopher/__init__.py", "_distinct"), "04-tally": (PY + "level-10/empathy/__init__.py", "_tally"),
    "05-batch": (PY + "level-2/batch/__init__.py", "batch"), "06-windowed": (PY + "level-2/batch/__init__.py", "windowed"),
    "07-in_batches": (PY + "level-2/transformer/__init__.py", "batch"), "08-chunk_by": (PY + "level-2/batch/__init__.py", "chunk_by"),
    "09-joined": ("scripts/valid_text_diff.py", "joined"), "10-match_parts": (PY + "level-4/event-bus/__init__.py", "_match_parts")}


def source(repository, name):
    path, function = WHERE[name]
    text = (pathlib.Path(repository) / path).read_text()
    [found] = [node for node in ast.parse(text).body if isinstance(node, ast.FunctionDef) and node.name == function]
    return ast.get_source_segment(text, found), function


def load(text, function):
    names = {}
    exec("from __future__ import annotations\nfrom typing import *\n" + text, names)
    return names[function]


def nums(draw, longest=9, up_to=4):
    return [draw.randrange(up_to) for _ in range(draw.randrange(longest + 1))]


# How an input is drawn, how the real function is called with it, and how the same call looks in Lunna.
def lst(xs, show=str, of="Nat"):
    text = f"(@List.nil {of})"
    for x in reversed(xs):
        text = f"(List.cons {show(x)} {text})"
    return text


def lists(xss):
    return lst(xss, lst, "(List Nat)")


def yes(b):
    return "Bool.yes" if b else "Bool.no"


def result(run, show, kind):
    try:
        return f"(Result.value {show(run())})"
    except ValueError:
        return f"(@Result.error {kind})"


LISTS, TEXTS = "(List (List Nat))", ["", "*", "**", "a", "b"]
UNITS = [0, 65, 0xD7FF, 0xD800, 0xD801, 0xDBFF, 0xDC00, 0xDC01, 0xDFFF, 0xE000, 0xFFFF, 0x10000, 0x10FFFF]
CASES = {
    "01-skip": lambda f, d: (lambda xs, n: (f"skip {lst(xs)} {n}", lst(f(xs, n))))(nums(d), d.randrange(12)),
    "02-take_while": lambda f, d: (lambda xs, k: (f"take_while {lst(xs)} (fun x => less x {k})", lst(f(xs, lambda x: x < k))))(nums(d), d.randrange(5)),
    "03-distinct": lambda f, d: (lambda xs: (f"distinct equal {lst(xs)}", lst(f(xs))))(nums(d)),
    "04-tally": lambda f, d: (lambda xs: (f"tally equal {lst(xs)}", lst(f(xs), lambda e: f"(Pair.pair {e[0]} {e[1]})", "(Pair Nat Nat)")))(nums(d)),
    "05-batch": lambda f, d: (lambda xs, n: (f"batch {lst(xs)} {n}", result(lambda: f(xs, n), lists, LISTS)))(nums(d), d.randrange(12)),
    "06-windowed": lambda f, d: (lambda xs, w, s: (f"windowed {lst(xs)} {w} {s}", result(lambda: f(xs, w, s), lists, LISTS)))(nums(d), d.randrange(6), d.randrange(5)),
    "07-in_batches": lambda f, d: (lambda xs, n, g: (f"in_batches {lst(xs)} {n} {g[0]}", result(lambda: f(xs, n, g[1]), lst, "(List Nat)")))(nums(d), d.randrange(12), d.choice([
        ("(fun xs => Out.list (append xs xs))", lambda xs: xs + xs), ("(fun xs => Out.single (len xs))", len), ("(fun xs => if (less (len xs) 3) (Out.single 7) (Out.list xs))", lambda xs: 7 if len(xs) < 3 else xs)])),
    "08-chunk_by": lambda f, d: (lambda xs, k: (f"chunk_by equal {lst(xs)} (fun x => sub x {k})", lists(f(xs, lambda x: max(0, x - k)))))(nums(d), d.randrange(4)),
    "09-joined": lambda f, d: (lambda xs: (f"joined {lst(xs)}", lst(f(xs))))([d.choice(UNITS) for _ in range(d.randrange(8))]),
    "10-match_parts": lambda f, d: (lambda ps, ts: (f"match_parts {lst(ps)} {lst(ts)}", yes(f([TEXTS[p] for p in ps], [TEXTS[t] for t in ts]))))(
        [d.choice([0, 1, 1, 2, 2, 3, 3, 4]) for _ in range(d.randrange(5))], [d.choice([0, 1, 3, 3, 3, 4, 4]) for _ in range(d.randrange(6))]),
}


def lunna(program, folder, *files):
    out = [subprocess.run([program, "--ledger", f"{folder}/ledger", "check", file], capture_output=True, text=True).stdout for file in files][-1]
    return [json.loads(line) for line in out.splitlines()]


def main(repository, program, how_many=300, seed=1):
    def one(name):
        draw, function = random.Random(f"{seed}/{name}"), load(*source(repository, name))
        pairs = [CASES[name](function, draw) for _ in range(how_many)]
        with tempfile.TemporaryDirectory() as folder:
            file = pathlib.Path(folder) / "cases"
            file.write_text("".join(f"theorem case{i} : Eq ({call}) {out} := Eq.refl\n" for i, (call, out) in enumerate(pairs)))
            said = lunna(program, folder, HERE / "base.lunna0", HERE / f"{name}.lunna0", file)
        same = sum(line["verdict"] == "admitted" for line in said)
        wrong = [pairs[i] for i, line in enumerate(said) if line["verdict"] != "admitted"]
        return name, same, len({out for _, out in pairs}), wrong
    fine = True
    with concurrent.futures.ThreadPoolExecutor(2) as at_once:
        for name, same, outs, wrong in at_once.map(one, CASES):
            fine &= not wrong and same == how_many
            print(f"{name}: {same} of {how_many} the same, with {outs} different results", *wrong[:2], sep="\n    ", flush=True)
    sys.exit(not fine)


if __name__ == "__main__":
    main(*sys.argv[1:3], *map(int, sys.argv[3:]))
