"""The rival of the proofs: the same promises as plain tests with inputs drawn by lot. Makes every small mistake it can in each
function, one at a time, and counts how many of them the tests notice. Usage: python3 tests_only.py REPOSITORY [HOW_MANY]"""
import ast
import copy
import random
import signal
import sys

from compare import CASES, TEXTS, UNITS, load, nums, source


def raises(run):
    try:
        run()
    except ValueError:
        return True
    return False


def front(xs, whole):
    return whole[:len(xs)] == xs


def matches(ps, ts):
    if not ps:
        return not ts
    if not ts:
        return False
    if ps[0] == "**":
        return ts[0] != "" and (matches(ps[1:], ts[1:]) or matches(ps, ts[1:]))
    return (ts[0] != "" if ps[0] == "*" else ps[0] == ts[0]) and matches(ps[1:], ts[1:])


def right_batches(xs, n, out):
    return sum(out, []) == xs and all(len(b) == n for b in out[:-1]) and all(0 < len(b) <= n for b in out)


def right_windows(xs, w, s, out):
    return out == [xs[i * s:i * s + w] for i in range(len(xs) + 1) if i * s + w <= len(xs)]


def grouped(xs, key, out):
    return sum(out, []) == xs and all(c and len({key(x) for x in c}) == 1 for c in out) and all(key(a[0]) != key(b[0]) for a, b in zip(out, out[1:]))


def as_python_reads(units):
    return [ord(c) for c in "".join(map(chr, units)).encode("utf-16-le", "surrogatepass").decode("utf-16-le", "surrogatepass")]


# Each promise, as something that can be tried for one input.
PROMISE = {
    "01-skip": lambda f, d: (lambda xs, n: f(xs, n) == xs[len(xs) - max(0, len(xs) - n):])(nums(d), d.randrange(12)),
    "02-take_while": lambda f, d: (lambda xs, k: (lambda out: front(out, xs) and all(x < k for x in out) and (len(out) == len(xs) or xs[len(out)] >= k))(f(xs, lambda x: x < k)))(nums(d), d.randrange(5)),
    "03-distinct": lambda f, d: (lambda xs, ys: all(f(xs).count(x) == (x in xs) for x in range(5)) and front(f(xs), f(xs + ys)))(nums(d), nums(d)),
    "04-tally": lambda f, d: (lambda xs: all(dict(reversed(f(xs))).get(x, 0) == xs.count(x) for x in range(5)) and sum(n for _, n in f(xs)) == len(xs))(nums(d)),
    "05-batch": lambda f, d: (lambda xs, n: raises(lambda: f(xs, 0)) and right_batches(xs, n, f(xs, n)))(nums(d), d.randrange(1, 12)),
    "06-windowed": lambda f, d: (lambda xs, w, s: raises(lambda: f(xs, 0, s)) and raises(lambda: f(xs, w, 0)) and right_windows(xs, w, s, f(xs, w, s)))(nums(d), d.randrange(1, 6), d.randrange(1, 5)),
    "07-in_batches": lambda f, d: (lambda xs, n: raises(lambda: f(xs, 0, len)) and f(xs, n, lambda b: [x * 3 for x in b]) == [x * 3 for x in xs] and f(xs, n, tuple) == [tuple(xs[i:i + n]) for i in range(0, len(xs), n)])(nums(d), d.randrange(1, 12)),
    "08-chunk_by": lambda f, d: (lambda xs, k: grouped(xs, lambda x: x // k, f(xs, lambda x: x // k)))(nums(d), d.randrange(1, 4)),
    "09-joined": lambda f, d: (lambda xs: f(xs) == as_python_reads(xs))([d.choice(UNITS[:-2]) for _ in range(d.randrange(8))]),
    "10-match_parts": lambda f, d: (lambda ps, ts: f(ps, ts) == matches(ps, ts))([d.choice(TEXTS) for _ in range(d.randrange(5))], [d.choice(TEXTS) for _ in range(d.randrange(6))]),
}
OTHER = {ast.Lt: ast.LtE, ast.LtE: ast.Lt, ast.Gt: ast.GtE, ast.GtE: ast.Gt, ast.Eq: ast.NotEq, ast.NotEq: ast.Eq, ast.In: ast.NotIn, ast.NotIn: ast.In,
         ast.Add: ast.Sub, ast.Sub: ast.Add, ast.Mult: ast.Add, ast.And: ast.Or, ast.Or: ast.And}


def mistakes(text):
    """Every version of the function with one small mistake in it."""
    tree = ast.parse("from __future__ import annotations\n" + text)
    body = tree.body[1]
    skipped = {id(n) for a in ast.walk(body) for part in (getattr(a, "annotation", None), getattr(a, "returns", None)) if part for n in ast.walk(part)}
    places = [n for n in ast.walk(body) if id(n) not in skipped]
    for i, node in enumerate(places):
        def change(do):
            seen = {}
            new = copy.deepcopy(tree, seen)
            do(seen[id(node)])
            return ast.unparse(new.body[1])
        if isinstance(node, ast.Compare):
            for k, op in enumerate(node.ops):
                if type(op) in OTHER:
                    yield change(lambda n, k=k, op=op: n.ops.__setitem__(k, OTHER[type(op)]()))
        elif isinstance(node, (ast.BinOp, ast.BoolOp)) and type(node.op) in OTHER:
            yield change(lambda n: setattr(n, "op", OTHER[type(node.op)]()))
        elif isinstance(node, ast.Constant) and type(node.value) is int:
            for by in 1, -1:
                yield change(lambda n, by=by: setattr(n, "value", n.value + by))
        elif isinstance(node, ast.Constant) and type(node.value) is bool:
            yield change(lambda n: setattr(n, "value", not n.value))
        for field in ("body", "orelse"):
            lines = getattr(node, field, None)
            if isinstance(lines, list):
                for k in range(len(lines)):
                    if not (isinstance(lines[k], ast.Expr) and isinstance(lines[k].value, ast.Constant)):
                        yield change(lambda n, field=field, k=k: getattr(n, field).__setitem__(k, ast.Pass()))


class TooLong(BaseException):
    pass


def notices(name, f, how_many, seed=0):
    draw = random.Random(f"{seed}/{name}")

    def late(*_):
        raise TooLong
    signal.signal(signal.SIGALRM, late)
    signal.setitimer(signal.ITIMER_REAL, 5)
    try:
        for n in range(1, how_many + 1):
            if not PROMISE[name](f, draw):
                return n
    except (Exception, TooLong):
        return n
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
    return 0


if __name__ == "__main__":
    repository, how_many = sys.argv[1], int((sys.argv[2:] or [1000])[0])
    total = noticed = 0
    for name in CASES:
        text, function = source(repository, name)
        found = [(notices(name, load(m, function), how_many), m) for m in dict.fromkeys(mistakes(text))]
        missed = [m for n, m in found if not n]
        total, noticed = total + len(found), noticed + len(found) - len(missed)
        print(f"{name}: the real one {'BREAKS THE PROMISE' if notices(name, load(text, function), 20 * how_many) else 'is fine'}. {len(found) - len(missed)} of {len(found)} mistakes noticed", flush=True)
        for m in missed if "show" in sys.argv else ():
            print("   ", "\n    ".join(m.splitlines()))
    print(f"{noticed} of {total}")
