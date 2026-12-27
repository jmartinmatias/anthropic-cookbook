"""Lets Lunna judge the proof in why.lunna0 about the code in refund.py.
Usage: python3 -B -I judge.py   (LUNNA names the program, or it is found as `lunna`)

The code is not run. It is read, and written down as a definition in Lunna's language. So the proof
is about every number, and the code can't notice that it is being judged. What can be read is small:
one function refund(paid, sent, asked), with if, return, names, whole numbers, + * <= < >= >."""
import ast
import os
import subprocess
import sys
import tempfile

CAN = """judge.py can only read: NAME = ..., if, return, whole numbers, + * <= < >= >
There is no minus, since no number goes below 0 here: write a + b <= c in place of a <= c - b"""
PLAIN = ast.Return, ast.If, ast.Assign, ast.Expr, ast.Name, ast.Constant, ast.BinOp, ast.Compare


def stop(line, why):
    sys.exit(f"refund.py, line {line}: {why}")


def number(e, names):
    """The definition's text for something that is a number."""
    if isinstance(e, ast.Name) and e.id in names:
        return names[e.id]
    if isinstance(e, ast.Constant) and type(e.value) is int:
        return str(e.value)
    if isinstance(e, ast.BinOp) and type(e.op) in (ast.Add, ast.Mult):
        word = "add" if type(e.op) is ast.Add else "mul"
        return f"({word} {number(e.left, names)} {number(e.right, names)})"
    stop(e.lineno, CAN)


def question(e, names):
    """The same for a comparison. On whole numbers, a < b says that a + 1 is at most b."""
    if not isinstance(e, ast.Compare) or len(e.ops) != 1:
        stop(e.lineno, CAN)
    a, b, op = number(e.left, names), number(e.comparators[0], names), type(e.ops[0])
    if op in (ast.GtE, ast.Gt):
        a, b = b, a
    if op in (ast.Lt, ast.Gt):
        a = f"(add {a} 1)"
    if op not in (ast.LtE, ast.Lt, ast.GtE, ast.Gt):
        stop(e.lineno, CAN)
    return f"(at_most {a} {b})"


def result(lines, names, end):
    """The same for what comes out of these lines, up to the first return."""
    if not lines:
        stop(end, "a way through the function ends without a return")
    first, rest = lines[0], lines[1:]
    if isinstance(first, ast.Return) and first.value:
        return number(first.value, names)
    if isinstance(first, ast.Assign) and len(first.targets) == 1 and isinstance(first.targets[0], ast.Name):
        return result(rest, {**names, first.targets[0].id: number(first.value, names)}, end)
    if isinstance(first, ast.If):
        ways = [result(way + rest, names, end) for way in (first.body, first.orelse)]
        return f"(either {question(first.test, names)} {ways[0]} {ways[1]})"
    stop(first.lineno, CAN)


def is_text(line):
    return isinstance(line, ast.Expr) and isinstance(line.value, ast.Constant) and type(line.value.value) is str


with open("refund.py", "rb") as f:  # as bytes, so that it is decoded as Python would do it
    file = ast.parse(f.read()).body
code = [line for line in file if not is_text(line)]
if len(code) != 1 or not isinstance(code[0], ast.FunctionDef):
    stop(1, "there has to be one function and nothing else")
function = code[0]
lines, function.body = [line for line in function.body if not is_text(line)], []
wanted = ast.parse("def refund(paid, sent, asked): 0").body[0]
wanted.body = []
if ast.dump(function) != ast.dump(wanted):
    stop(function.lineno, "it has to begin with: def refund(paid, sent, asked):")
for part in (part for line in lines for part in ast.walk(line)):
    # Also after a return: a `yield` there still turns the function into something else.
    if hasattr(part, "lineno") and not isinstance(part, PLAIN):
        stop(part.lineno, CAN)
definition = f"def refund (paid sent asked : Nat) : Nat :=\n  {result(lines, {n: n for n in ('paid', 'sent', 'asked')}, function.end_lineno)}"
print(definition)

with tempfile.TemporaryDirectory() as box:
    def lunna(*words):
        call = [os.environ.get("LUNNA", "lunna"), *words, "--ledger", box + "/ledger"]
        done = subprocess.run(call, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        return done.returncode, done.stdout

    with open(box + "/code", "w") as f:
        f.write(definition + "\ngoal never_too_much : NeverTooMuch refund\n")
    for step in ("check", "rules.lunna0"), ("check", box + "/code"), ("seal",):
        code, answer = lunna(*step)
        if code:
            sys.exit(f"lunna {' '.join(step)}: exit {code}\n{answer}")
    print(lunna("check", "why.lunna0")[1])
    proved = lunna("status")[0] == 0
print("why.lunna0 proves the claim about this code" if proved else "why.lunna0 does not prove the claim about this code")
sys.exit(not proved)
