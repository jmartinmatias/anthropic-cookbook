"""Checks the morning page on books that are odd, broken or written by somebody who means harm.
Usage: python3 try.py   Exit 0: all is as it should be"""
import datetime
import json
import pathlib
import subprocess
import sys
import tempfile
import types

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE.parent / "door"))
import door  # noqa: E402

END = datetime.datetime(2026, 12, 27, 6)
clock = [END]
real = door.time
door.time = types.SimpleNamespace(strftime=real.strftime, time_ns=real.time_ns, gmtime=lambda: clock[0].timetuple())
bad = []


def make(write, spoil=lambda book: None):
    """Writes a book, spoils it, and gives the page that comes of it."""
    with tempfile.TemporaryDirectory() as top:
        back = pathlib.Path(top) / "back"
        back.mkdir()
        (back / "door.json").write_text(json.dumps({"accounts": {"1": {"name": "ann", "may": []}, "2": {"may": []}}, "actions": {"pay": {"sum": {"field": "cents", "per": 100, "unit": "€"}}, "send": {}}}))
        book = door.Book(back / "book.jsonl")
        write(book)
        door.os.close(book.file)
        spoil(back / "book.jsonl")
        out = subprocess.run([sys.executable, HERE / "morning.py", top, "12", f"{END:%Y-%m-%dT%H:%M:%SZ}"], capture_output=True, text=True)
        return out.stdout if out.returncode == 0 else "BROKE " + out.stderr


def yes(book, hours, name, who=1, action="pay", how="done", **given):
    clock[0] = END - datetime.timedelta(hours=hours)
    book.write(step="yes", who=who, id=name, action=action, **{"with": given or {"order": "7", "cents": 1050}}, facts={})
    if how:
        book.write(step="end", who=who, id=name, how=how, said="")


def no(book, hours, asked, who=1, why="No.", kind="rule"):
    clock[0] = END - datetime.timedelta(hours=hours)
    book.write(step="no", who=who, kind=kind, asked=asked if isinstance(asked, str) else json.dumps(asked), why=why)


def check(what, page, *there, never=()):
    missing = [t for t in there if t not in page]
    wrong = [t for t in never if t in page]
    print("ok " if not missing + wrong else "BAD", what, *(f"  missing: {m!r}" for m in missing), *(f"  should not be there: {w!r}" for w in wrong))
    if missing + wrong:
        bad.append(what)


asked = {"action": "pay", "id": "x", "with": {"order": "7", "cents": 99}}
check("a quiet night", make(lambda b: yes(b, 3, "a")), "1 done, 0 stopped", "Nothing. No action is in doubt.", "Nothing stands out.", "10.50 €", "none is missing or changed", "aren't three nights", never=["Read this first"])
check("nobody asked for anything", make(lambda b: yes(b, 40, "a")), "Read this first", "Is the door open?")
check("an empty book", make(lambda b: None), "Is the door open?", "Last entry none")
check("in doubt since two nights ago", make(lambda b: yes(b, 50, "old", how=None)), "1 in doubt", "settle . 1 old done", "25 Dec at 04:00")
check("a person has settled it", make(lambda b: (yes(b, 5, "a", how=None), b.write(step="end", who=1, id="a", how="not-done", said="looked", settled=True))), "1 failed, 0 in doubt")
check("the last line is cut off", make(lambda b: yes(b, 3, "a"), lambda p: p.write_bytes(p.read_bytes()[:-9])), "Read this first", "cut off")
check("a line is changed", make(lambda b: [yes(b, 5 - i, f"n{i}") for i in range(4)], lambda p: p.write_text(p.read_text().replace('"n1"', '"zz"', 1))), "Line 4 of 8", "Somebody has changed", never=["none is missing"])
check("a line is taken out", make(lambda b: [yes(b, 5 - i, f"n{i}") for i in range(4)], lambda p: p.write_text("".join(p.read_text().splitlines(True)[:2] + p.read_text().splitlines(True)[4:]))), "Line 3 of 6", "Somebody has changed")
evil = '<script>alert(1)</script><img src=x onerror=alert(2)>'
check("an agent writes code into its request", make(lambda b: (no(b, 3, {"action": evil, "id": "x", "with": {evil: evil}}, why=evil), no(b, 2, evil), yes(b, 1, "s", action="send", to=evil, text="</table></main>" + evil))), "&lt;script&gt;", never=["<script>alert", "<img", "</table></main><script>alert"])
check("writing that runs backwards, and line breaks", make(lambda b: yes(b, 1, "s", action="send", text="a\u202eb\nc\u2066d")), "a·b·c·d")
check("requests that are none", make(lambda b: [no(b, 3, t, kind="form") for t in ("", "[]", "null", "{", '{"action": 1, "with": 2}', '{"action": "pay", "with": {"cents": "x"}}', '{"action": "pay", "with": {"cents": 1e999}}', "\ud800")]), "8 stopped", "Not a proper request")
check("the same five times", make(lambda b: [no(b, 5 - i / 9, asked) for i in range(5)]), "Goes in circles", "asked 5 times for the same")
check("the same four times", make(lambda b: [no(b, 5 - i / 9, asked) for i in range(4)]), "Nothing stands out.")
check("what it may not", make(lambda b: no(b, 5, asked, kind="rights", why="It may not.")), "Tried what it may not", "<b>ann</b>, once")
check("trouble at the door", make(lambda b: no(b, 5, asked, kind="door", why="The judge gave no answer")), "Should never happen", "The judge gave no answer")
nights = lambda b, n: [yes(b, 24 * d + 1 + i / 9, f"d{d}-{i}") for d in range(5, 0, -1) for i in range(3)] + [yes(b, 5 - i / 99, f"now{i}") for i in range(n)]
check("as many as before", make(lambda b: nights(b, 4)), "Nothing stands out.", "compared with 5 nights before")
check("many more than before", make(lambda b: nights(b, 9)), "Not as before", "did 9 pay", "moved 94.50 €")
check("an account without a name", make(lambda b: yes(b, 3, "a", who=2)), "account 2")
check("an account that nobody knows", make(lambda b: no(b, 3, asked, who=77, kind="rights")), "account 77")
sys.exit(bool(bad))
