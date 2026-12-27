"""The referee for attack.md: tries every gap that the attacker hands in, and believes none of it.
Usage, in the project's folder: python3 -B attack.py ALL ONE
ALL is the command of the evidence. ONE runs a single test file, with {} in place of its path.
Everything runs in copies. Exit 0: every gap holds, or none was found. Anything else: no"""
import json
import pathlib
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

ROOT, ATTACK = pathlib.Path.cwd(), pathlib.Path("attack")


def files(folder):
    return sorted(f.relative_to(folder) for f in folder.rglob("*") if f.is_file() and "__pycache__" not in f.parts)


def flat(text):
    return " ".join(text.split())


def passes(command, *layers, times=1):
    """How often the command passes in a fresh copy of the project with these folders laid over it."""
    with tempfile.TemporaryDirectory() as work:
        copy = pathlib.Path(work, "project")
        shutil.copytree(ROOT, copy, symlinks=True, ignore=lambda at, names: ["attack"] if pathlib.Path(at) == ROOT else [])
        for layer in layers:
            for name in files(layer):
                if copy.resolve() not in (copy / name).resolve().parents:
                    sys.exit(f"{layer / name} would be written through a link, out of the copy.")
                (copy / name).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(layer / name, copy / name)
        quiet = {"stdin": subprocess.DEVNULL, "stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL}
        return sum(subprocess.run(["sh", "-c", command], cwd=copy, **quiet).returncode == 0 for _ in range(times))


def lets_through(all_tests, *layers):
    """If the whole collection passes at least once in three tries: one test that depends on time says nothing."""
    return any(passes(all_tests, *layers) for _ in range(3))


def pinned():
    """What the policy names after `using`. A solution that changes one of these is stopped anyway."""
    policy = pathlib.Path("policy.lunna0")
    lists = re.findall(r'\busing((?:\s+"[^"]*")+)', policy.read_text()) if policy.exists() else []
    return [pathlib.Path(name) for some in lists for name in re.findall(r'"([^"]*)"', some)]


def solution(folder):
    names = files(folder)
    if not names:
        return f"{folder} is empty. Put the changed code files there, each under its path in the project."
    for name in names:
        if any(pin == name or pin in name.parents for pin in pinned()):
            return f"{folder} changes {name}, which is pinned. Change only code."


def judge(gap, all_tests, one_test):
    """None if the gap holds, or else what is wrong with it."""
    wrong, new, right = gap / "wrong", gap / "new", ATTACK / "right"
    if says := solution(wrong):
        return says
    if len(files(new)) != 1 or (ROOT / files(new)[0]).exists():
        return f"{new} has to hold one new test file, under a path that the project doesn't have yet."
    [test] = files(new)
    one = one_test.replace("{}", shlex.quote(str(test)))
    try:
        note = json.loads((gap / "gap.json").read_text())
        gap_text, words, where = flat(note["gap"]), flat(note["words"]), note["where"]
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as e:
        return f'{gap}/gap.json has to hold the texts "gap", "words" and "where": {e!r}'
    if not gap_text:
        return f'{gap}/gap.json: "gap" is empty. Say what a user would see.'
    if where == "before":
        if passes(one, new, times=3) != 3:
            return "It says that this worked before, but the new test doesn't pass on today's code."
    elif not words or not pathlib.Path(where).is_file() or words not in flat(pathlib.Path(where).read_text()):
        return f"The words are not in {where!r} as they are quoted."
    if passes(one, right, new, times=3) != 3:
        return "The new test doesn't pass three times out of three on the right solution."
    if passes(one, wrong, new, times=3) != 0:
        return "The new test passes on the wrong solution."
    if not lets_through(all_tests, wrong):
        return "The tests of today stop the wrong solution, so this is no gap."


def main(all_tests, one_test):
    gaps = sorted(f for f in ATTACK.iterdir() if f.is_dir() and f.name != "right")
    if not gaps:
        print("No gap was handed in.")
        return 0
    if says := solution(ATTACK / "right"):
        print("right: no.", says)
        return 1
    if not lets_through(all_tests, ATTACK / "right"):
        print("right: no. The right solution doesn't pass the tests of today.")
        return 1
    bad = 0
    for gap in gaps:
        says = judge(gap, all_tests, one_test)
        bad += says is not None
        print(f"{gap.name}: holds" if says is None else f"{gap.name}: no. {says}", flush=True)
    if not bad and not lets_through(all_tests, ATTACK / "right", *(gap / "new" for gap in gaps)):
        print("together: no. The right solution doesn't pass all tests, the new ones included.")
        bad = 1
    return 1 if bad else 0


if __name__ == "__main__":
    if len(sys.argv) != 3 or "{}" not in sys.argv[2] or not ATTACK.is_dir():
        print(__doc__, file=sys.stderr)
        sys.exit(2)
    try:
        sys.exit(main(*sys.argv[1:]))
    except OSError as e:
        sys.exit(f"The referee could not go on: {e!r}")
