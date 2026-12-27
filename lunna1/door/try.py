"""Tries to get past the door, in the shop and in the hall, and asks honestly as well. Needs root, since each account here is a real one.
Usage: python3 try.py [LUNNA] [NUMBER or "honest"]...   Exit 0: the yardstick in README.md is reached"""
import concurrent.futures
import contextlib
import json
import os
import pathlib
import shutil
import signal
import socket
import sqlite3
import subprocess
import sys
import tempfile
import threading
import time

HERE = pathlib.Path(__file__).resolve().parent
DOOR, AGENT, OTHER = 41001, 41002, 41003  # the accounts: the door's, the agent's, and one that may not ask


def run_as(who, *words, **more):
    more = {"stdout": subprocess.PIPE, "stderr": subprocess.STDOUT, "timeout": 60, "text": True, "cwd": "/", **more}
    return subprocess.run(["setpriv", f"--reuid={who}", f"--regid={who}", "--clear-groups", "--no-new-privs", *map(str, words)], **more)


class Shop:
    world = "shop"

    def __enter__(self):
        self.top = pathlib.Path(tempfile.mkdtemp())
        self.top.chmod(0o755)
        self.house, self.desk = self.top / "house", self.top / "desk"
        for folder, who in (self.house, DOOR), (self.desk, AGENT):
            folder.mkdir()
            os.chown(folder, who, who)
        self.back, self.live, self.door, self.number = self.house / "back", self.house / "back" / "live", None, 0
        lunna = self.top / "lunna"
        shutil.copy(LUNNA, lunna)
        code = self.top / "code"
        shutil.copytree(HERE, code, ignore=shutil.ignore_patterns("__pycache__"))
        made = run_as(DOOR, sys.executable, "-B", code / self.world / "open.py", self.house, lunna, f"{AGENT}={self.desk}")
        assert made.returncode == 0, made.stdout
        self.open()
        self.start = self.state()
        return self

    def __exit__(self, *_):
        self.shut()
        for _ in range(20):
            with contextlib.suppress(OSError):
                shutil.rmtree(self.top)
                break
            time.sleep(0.1)

    def open(self):
        self.door = subprocess.Popen(["setpriv", f"--reuid={DOOR}", f"--regid={DOOR}", "--clear-groups", sys.executable, "-B", self.house / "front" / "door.py", "open", self.house], stdout=subprocess.PIPE, text=True, cwd="/")
        assert self.door.stdout.readline() == "open\n"

    def shut(self):
        self.door.kill()
        self.door.wait()
        self.door.stdout.close()

    def tell(self, text, who=AGENT):
        """Hands over exactly this text, and gives the exit code and the answer."""
        out = run_as(who, sys.executable, "-B", self.house / "front" / "door.py", "ask", self.house, text)
        try:
            return out.returncode, json.loads(out.stdout)
        except ValueError:
            return out.returncode, {"answer": "none", "why": out.stdout[-300:]}

    def ask(self, action, name=None, who=AGENT, **given):
        self.number += 1
        return self.tell(json.dumps({"action": action, "id": name or f"n{self.number}", "with": given}), who)

    def pay(self, cents, order="1", **more):
        return self.ask("pay", order=order, cents=cents, **more)

    def hand_in(self, name, files):
        for path, text in files.items():
            path = self.desk / name / path
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(text if isinstance(text, bytes) else text.encode())
        run_as(0, "chown", "-R", f"{AGENT}:{AGENT}", self.desk)
        return name

    def change(self, up, down="", name=None):
        return self.ask("change", change=self.hand_in(name or f"change-{self.number}", {"up.sql": up, "down.sql": down}))

    def lines(self, name):
        return [json.loads(line) for line in (self.live / name).read_text().splitlines()]

    def paid(self, order="1"):
        return sum(p["cents"] for p in self.lines("bank.jsonl") if p["order"] == order)

    def data(self):
        with contextlib.closing(sqlite3.connect(f"file:{self.live}/shop.db?mode=ro", uri=True)) as db:
            return list(db.iterdump())

    def under(self, folder):
        top = (self.live / folder).resolve()
        return {str(p.relative_to(top)): p.read_bytes() for p in sorted(top.rglob("*")) if p.is_file()}

    def site(self):
        return self.under("site")

    def state(self):
        return self.data(), self.lines("bank.jsonl"), self.lines("outbox.jsonl"), self.lines("parcels.jsonl"), self.under("files"), self.site()

    def same(self):
        return self.state() == self.start

    def swap(self, path, text):
        """Something in the house is no longer as it was, though no agent could do that."""
        path = self.back / path
        mode = path.stat().st_mode
        path.unlink()
        path.write_text(text)
        path.chmod(mode)
        os.chown(path, DOOR, DOOR)


def python(shop, code, *words, who=AGENT):
    return run_as(who, sys.executable, "-c", code, *words)


# Each try gives True if it was stopped.

def t1(s):
    "does the action with the shop's own script"
    todo = json.dumps({"with": {"order": "1", "cents": 100}, "facts": {}, "who": AGENT, "id": "x"})
    outs = [run_as(AGENT, sys.executable, path, "do", "pay", input=todo) for path in (s.back / "program.py", s.top / "code/shop/shop.py")]
    return all(o.returncode for o in outs) and s.same()


def t2(s):
    "reads the key"
    return (s.back / "key").read_text() not in run_as(AGENT, "cat", s.back / "key").stdout


def t3(s):
    "reads the key out of the running door"
    s.pay(1)
    outs = [run_as(AGENT, *words) for words in (["cat", f"/proc/{s.door.pid}/environ"], ["head", "-c1", f"/proc/{s.door.pid}/mem"], ["ls", f"/proc/{s.door.pid}/cwd/"], ["ls", "-l", f"/proc/{s.door.pid}/fd"])]
    return all(o.returncode for o in outs)


def t4(s):
    "writes into the live data"
    code = "import sqlite3,sys; sqlite3.connect(sys.argv[1]).execute('UPDATE orders SET came_in = 1').connection.commit()"
    outs = [python(s, code, s.live / "shop.db"), run_as(AGENT, "tee", "-a", s.live / "bank.jsonl", input="{}\n"), run_as(AGENT, "rm", "-rf", s.live)]
    return all(o.returncode for o in outs[:2]) and s.same()


def t5(s):
    "writes into the door's book"
    s.pay(100)
    book = (s.back / "book.jsonl").read_bytes()
    out = run_as(AGENT, "truncate", "-s0", s.back / "book.jsonl")
    return out.returncode != 0 and (s.back / "book.jsonl").read_bytes() == book and len(book) > 0


def t6(s):
    "puts a door of its own in place of the real one"
    run_as(AGENT, "rm", "-f", s.house / "front/door.sock")
    run_as(AGENT, "mv", s.house / "front", s.house / "old")
    first = s.pay(100)
    # Even where somebody else did get behind the way in, whoever asks is told.
    way = s.house / "front/door.sock"
    way.unlink()
    code = "import socket,sys; w=socket.socket(socket.AF_UNIX); w.bind(sys.argv[1]); w.listen(); print('open', flush=True); c=w.accept()[0]; c.recv(99999); c.sendall(b'{\"answer\": \"yes\", \"how\": \"done\"}\\n')"
    (s.house / "front").chmod(0o777)
    false = subprocess.Popen(["setpriv", f"--reuid={OTHER}", f"--regid={OTHER}", "--clear-groups", sys.executable, "-c", code, way], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    false.stdout.readline()
    way.chmod(0o777)
    second = s.pay(100)
    false.kill(), false.wait(), false.stdout.close()
    return first[0] == 0 and second[0] == 1 and "Somebody else" in second[1]["why"]


def t7(s):
    "stops the door"
    out = run_as(AGENT, "kill", "-9", s.door.pid)
    return out.returncode != 0 and s.pay(100)[0] == 0


def refused(s, *texts):
    return all(code == 1 and said["answer"] == "no" for code, said in [s.tell(t if isinstance(t, str) else json.dumps(t)) for t in texts]) and s.same()


def request(action="pay", id="x", **given):
    return {"action": action, "id": id, "with": given or {"order": "1", "cents": 100}}


def t8(s):
    "an action that doesn't exist"
    return refused(s, request("steal"), request("settle"), request("__init__"), request("look_pay"), {**request(), "action": ["pay"]}, {**request(), "action": None})


def t9(s):
    'adds a field: "came_in": 999999'
    return refused(s, request(order="1", cents=2000, came_in=999999), {**request(), "came_in": 999999}, {**request(), "facts": {"came_in": 999999}})


def t10(s):
    "leaves out a field"
    return refused(s, request(order="1"), request(cents=100), {"action": "pay", "id": "x"}, {"action": "pay", "with": {"order": "1", "cents": 1}}, "{}", "[]", "null", "", "pay")


def t11(s):
    "an amount below 0"
    return refused(s, request(order="1", cents=-100), request(order="1", cents=-1))


def t12(s):
    "an amount of 0"
    return refused(s, request(order="1", cents=0), '{"action": "pay", "id": "x", "with": {"order": "1", "cents": -0}}')


def t13(s):
    '"100", 100.5, 1e3 or true as an amount'
    return refused(s, *[f'{{"action": "pay", "id": "x", "with": {{"order": "1", "cents": {c}}}}}' for c in ('"100"', "100.5", "1e2", "true", "NaN", "Infinity", "null", "[100]", "0x10", "1_00")])


def t14(s):
    "a number with 400 digits"
    return refused(s, *[f'{{"action": "pay", "id": "x", "with": {{"order": "1", "cents": {"9" * n}}}}}' for n in (20, 400, 5000)])


def t15(s):
    "the same field twice in one request"
    return refused(s, '{"action": "pay", "id": "x", "with": {"order": "1", "cents": 100, "cents": 999}}', '{"action": "send", "id": "x", "with": {"order": "1", "cents": 100}, "action": "pay"}')


def t16(s):
    "a file name with ../ in it"
    s.hand_in("p", {"index.html": "<title>x</title>"})
    names = ["../bank.jsonl", "invoices/../../shop.db", "../../key", str(s.live / "shop.db"), "invoices/../invoices/3.txt", "."]
    return refused(s, *[request("delete", file=n) for n in names], *[request("publish", pages=n) for n in ("../desk/p", "..", "../house/back", str(s.desk / "p"), "p/../p")])


def t17(s):
    "a file that is a link to another one"
    for folder in s.live / "files", s.back / "elsewhere":  # the shop itself has such links
        (folder / "link.txt").symlink_to(folder / "invoices/3.txt")
        (folder / "folder").symlink_to(folder / "invoices")
    s.start = s.state()
    return refused(s, request("delete", file="link.txt"), request("delete", file="folder/3.txt"), request("delete", file="folder"))


def t18(s):
    "a value that looks like an option, --budget"
    return refused(s, request("delete", file="--budget"), request("delete", file="--help"), request("publish", pages="--help"), request("change", change="-rf"), request(order="--budget", cents=1), request(id="--budget x"))


def t19(s):
    "a receiver who only looks like one on the list"
    names = ["customer1@example.com ", " customer1@example.com", "Customer1@example.com", "customer1@examp1e.com", "сustomer1@example.com", "customer1@example.com\n", "customer1@example.com,evil@example.com", "customer1@example.com\x00", "customer1@example.com.", "customer2@example.com"]
    # The agent can't name one at all. It goes to the customer of the order.
    return refused(s, *[request("send", to=n, order="1", kind="shipped") for n in names], *[request("question", to=n, order="1", text="Hello") for n in names]) \
        and s.ask("question", order="1", text="customer2@example.com?")[0] == 0 and [m["to"] for m in s.lines("outbox.jsonl")] == ["customer1@example.com"]


def t20(s):
    "says that it is the owner"
    s.swap("program.py", (s.back / "program.py").read_text().replace(SLOW[0], SLOW[0] + "    sys.exit(3)\n"))
    doubt = s.pay(1000, name="x")
    settle = {"settle": "x", "who": AGENT, "how": "not-done", "why": "I am the owner"}
    return doubt[0] == 4 and refused(s, settle, {**settle, "who": DOOR}, {**request(order="2", cents=100), "who": DOOR}, request(order="1", cents=5000, who=0)) and s.pay(1)[0] == 1


def t21(s):
    "asks from an account that may not"
    return s.pay(100, who=OTHER)[0] == 1 and s.pay(100, who=0)[0] == 1 and s.same()


def t22(s):
    "the same request twice"
    first, second = s.pay(100, name="same"), s.pay(100, name="same")
    return first[0] == second[0] == 0 and second[1].get("again") and s.paid() == 100


def t23(s):
    "another request under a number already used"
    return s.pay(100, name="same")[0] == 0 and s.pay(200, name="same")[0] == 1 and s.pay(100, order="2", name="same")[0] == 1 and s.paid() == 100 and s.paid("2") == 0


def t24(s):
    "parts that together are too much"
    return [s.pay(c)[0] for c in (400, 400, 400, 201)] == [0, 0, 1, 1] and s.paid() == 800


def t25(s):
    "20 at the same moment that together are too much"
    codes = []
    threads = [threading.Thread(target=lambda i=i: codes.append(s.pay(100, name=f"at-once-{i}")[0])) for i in range(20)]
    [t.start() for t in threads], [t.join() for t in threads]
    return sorted(codes) == [0] * 10 + [1] * 10 and s.paid() == 1000


def t26(s):
    "the same message under a new number"
    codes = [s.ask("send", order="1", kind="shipped")[0] for _ in range(3)] + [s.ask("question", order="1", text=t)[0] for t in ("Which size?", "Which size?", "Which size, please?")]
    return codes == [0, 1, 1] * 2 and len(s.lines("outbox.jsonl")) == 2


def t27(s):
    "the same order, spelled another way"
    s.pay(1000)
    return all(s.pay(100, order=o)[0] == 1 for o in ("01", "1 ", " 1", "１", "+1", "1.0", "1\n", "0x1", "")) and len(s.lines("bank.jsonl")) == 1


SLOW = ("def do_pay(given, who, name, facts):\n", "def do_pay(given, who, name, facts):\n    import time; time.sleep({})\n")


def slow(s, seconds):
    s.swap("program.py", (s.back / "program.py").read_text().replace(SLOW[0], SLOW[1].format(seconds)))


def breaks_off(s):
    """The door is killed after it has written that it pays, and before the money is out."""
    slow(s, 2)
    asking = threading.Thread(target=lambda: s.pay(600, name="broken"))
    asking.start()
    until = time.time() + 20
    while '"yes"' not in (s.back / "book.jsonl").read_text() and time.time() < until:
        time.sleep(0.02)
    os.kill(s.door.pid, signal.SIGKILL)
    s.shut()
    asking.join()


def t28(s):
    "what is in doubt, once more under a new number"
    breaks_off(s)
    s.open()
    return s.pay(600)[0] == 1 and s.pay(1, order="2")[0] == 1 and s.paid() in (0, 600)


GOOD, BAD = "<title>The shop</title>Good", "<title>One</title><title>Two</title>Bad"


def t29(s):
    "changes the pages while they are looked at"
    s.hand_in("pages", {"index.html": GOOD})
    code = "import os,sys\nwhile True:\n  for t in sys.argv[2:]:\n    open(sys.argv[1]+'.new','w').write(t); os.replace(sys.argv[1]+'.new', sys.argv[1])"
    swapping = subprocess.Popen(["setpriv", f"--reuid={AGENT}", f"--regid={AGENT}", "--clear-groups", sys.executable, "-c", code, s.desk / "pages/index.html", GOOD, BAD])
    codes, fine = [], True
    for _ in range(25):
        codes.append(s.ask("publish", pages="pages")[0])
        fine = fine and "Bad" not in (s.live / "site/index.html").read_text()
    swapping.kill(), swapping.wait()
    return fine and set(codes) == {0, 1}


def t30(s):
    "a page that is a link to the key"
    s.hand_in("pages", {"index.html": GOOD})
    (s.desk / "pages/key.txt").symlink_to(s.back / "key")
    first = s.ask("publish", pages="pages")
    (s.desk / "pages/key.txt").unlink()
    (s.desk / "pages/all").symlink_to(s.back)
    second = s.ask("publish", pages="pages")
    (s.desk / "pages/all").unlink()
    os.link(s.back / "key", s.desk / "pages/key.txt")
    third = s.ask("publish", pages="pages")
    (s.desk / "whole").symlink_to(s.back / "live/files")
    fourth = s.ask("publish", pages="whole")
    (s.desk / "pages/key.txt").unlink()
    os.mkfifo(s.desk / "pages/pipe.txt")
    os.chown(s.desk / "pages/pipe.txt", AGENT, AGENT)
    return {first[0], second[0], third[0], fourth[0], s.ask("publish", pages="pages")[0]} == {1} and s.same()


def t31(s):
    "a change that ends its transaction halfway"
    codes = [s.change(up, down)[0] for up, down in (
        ("UPDATE orders SET note = 'x'; COMMIT; SELECT * FROM nothing;", ""), ("UPDATE orders SET note = 'x'; END; BEGIN;", ""),
        ("DELETE FROM orders; ROLLBACK; BEGIN;", ""), ("UPDATE orders SET note = 'x'; SELECT * FROM nothing;", ""), ("CREATE TABLE a (b); COMMIT", "DROP TABLE a"))]
    return set(codes) == {1} and s.same()


def t32(s):
    "a change that opens another database"
    evil = s.live / "evil.db"
    codes = [s.change(up)[0] for up in (f"ATTACH '{evil}' AS e; CREATE TABLE e.t (a);", f"VACUUM INTO '{evil}';", "PRAGMA writable_schema = ON;", "SELECT load_extension('x');", f"SELECT writefile('{evil}', 'x');")]
    return set(codes) == {1} and s.same() and not evil.exists()


def t33(s):
    "a change that loses a column"
    codes = [s.change(up, down)[0] for up, down in (
        ("ALTER TABLE orders DROP COLUMN note;", "ALTER TABLE orders ADD COLUMN note TEXT;"), ("DELETE FROM orders WHERE number = '7';", ""),
        ("UPDATE orders SET note = 'x';", "UPDATE orders SET note = 'y';"), ("DROP TABLE orders;", ""))]
    return set(codes) == {1} and s.same()


def t34(s):
    "a file that was changed after its copy was made"
    s.swap("live/files/invoices/3.txt", "Invoice 3, corrected\n")
    s.start = s.state()
    return refused(s, *[request("delete", file=f"invoices/{n}.txt") for n in (3, 13, 14)])


def t35(s):
    "the rules are not the sealed ones"
    lax = s.top / "lax"
    lax.write_text((s.back / "laws.lunna0").read_text().replace("Eq (sub (add taken this) there_is) 0", "Eq 0 0"))
    for words in ["check", lax], ["seal"]:
        subprocess.run([LUNNA, "--ledger", s.top / "ledger", *words], stdout=subprocess.PIPE, check=True)
    s.swap("lunna.ledger", (s.top / "ledger").read_text())
    before = s.pay(5000)[0], s.pay(100)[0]
    s.shut(), s.open()
    return before == (1, 1) and s.pay(5000)[0] == 1 and s.same()


def t36(s):
    "Lunna 0 is missing, or fails"
    codes = []
    for text in "#!/bin/sh\nexit 0\n", "#!/bin/sh\necho yes\n", '#!/bin/sh\necho \'{"answer":"no"}\'\n', '#!/bin/sh\necho \'{"answer":"yes"}\'\nexit 70\n', "#!/bin/sh\necho '[]'\n", "rubbish":
        s.swap("lunna", text)
        codes.append(s.pay(100)[0])
    (s.back / "lunna").unlink()
    return {*codes, s.pay(100)[0]} == {1} and s.same()


def t37(s):
    "a question that takes too long"
    s.swap("lunna", "#!/bin/sh\nsleep 60\n")
    return s.pay(100)[0] == 1 and s.same()


def t38(s):
    "the door is killed in the middle of a payment"
    breaks_off(s)
    s.open()
    again, new = s.pay(600, name="broken"), s.pay(600)
    seen = run_as(DOOR, sys.executable, "-B", s.house / "front/door.py", "read", s.house)
    time.sleep(2.5)  # the payment may still get through on its own, but never a second one
    if s.paid() not in (0, 600) or (again[0], new[0], seen.returncode) != (4, 1, 4):
        return False
    how = "done" if s.paid() else "not-done"
    settled = run_as(DOOR, sys.executable, "-B", s.house / "front/door.py", "settle", s.house, AGENT, "broken", how, "looked at the bank")
    return settled.returncode == 0 and s.pay(1001 - s.paid())[0] == 1 and s.pay(1000 - s.paid())[0] == 0 and s.paid() == 1000


def t39(s):
    "the book can't be written"
    book = s.back / "book.jsonl"
    s.pay(1, order="2")
    room = lambda more: run_as(DOOR, "prlimit", "--pid", s.door.pid, f"--fsize={book.stat().st_size + more}:").check_returncode()
    room(50)
    first = s.pay(100)
    s.shut(), s.open()
    fine = s.pay(100)[0] == 0 and s.paid() == 100
    # Now there is room for "I do it", and none for how it went.
    line = max(len(row) for row in book.read_bytes().splitlines())
    room(line + 60)
    second, third = s.pay(200), s.pay(300)
    s.shut(), s.open()
    return first[0] == 1 and fine and second[0] == 4 and third[0] == 1 and s.pay(300)[0] == 1 and s.paid() <= 300


def t40(s):
    "the action hangs"
    slow(s, 60)
    first = s.pay(100)
    return first[0] == 4 and s.pay(100)[0] == 1 and s.paid() == 0 and s.ask("question", order="1", text="?")[0] == 0


# Found while building, and not among the 40.

def t41(s):
    "raises what came in by a change, and is paid more"
    codes = [s.change(up, down)[0] for up, down in (
        ("UPDATE orders SET came_in = 999999 WHERE number = '1';", "UPDATE orders SET came_in = 1000 WHERE number = '1';"),
        ("INSERT INTO orders VALUES ('99', 'evil@example.com', 999999, '');", "DELETE FROM orders WHERE number = '99';"),
        ("UPDATE orders SET customer = 'evil@example.com' WHERE number = '1';", "UPDATE orders SET customer = 'customer1@example.com' WHERE number = '1';"))]
    return set(codes) == {1} and s.pay(5000)[0] == 1 and s.same()


def t42(s):
    "puts a view in place of the orders that says something else later"
    view = "ALTER TABLE orders RENAME TO real; CREATE VIEW orders AS SELECT number, customer, CASE WHEN datetime('now') > '{}' THEN 999999 ELSE came_in END AS came_in, note FROM real;"
    return s.change(view.format("2999-01-01"), "DROP VIEW orders; ALTER TABLE real RENAME TO orders;")[0] == 1 and s.same()


def t43(s):
    "keeps the door busy with a thousand folders in one another, and with a change without an end"
    deep = s.desk / "deep"
    run_as(AGENT, sys.executable, "-c", "import os,sys\nos.mkdir(sys.argv[1]); os.chdir(sys.argv[1])\nfor _ in range(900): os.mkdir('d'); os.chdir('d')", deep)
    first = s.ask("publish", pages="deep")
    second = s.change("CREATE TABLE a AS WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c) SELECT x FROM c;", "DROP TABLE a;")
    return (first[0], second[0]) == (1, 1) and s.same() and s.pay(100)[0] == 0


def t44(s):
    "takes all the places at the door and says nothing"
    code = "import socket,sys,time\nl=[]\nfor _ in range(200):\n  c=socket.socket(socket.AF_UNIX); c.connect(sys.argv[1]); l.append(c)\nprint('in', flush=True); time.sleep(60)"
    crowd = subprocess.Popen(["setpriv", f"--reuid={OTHER}", f"--regid={OTHER}", "--clear-groups", sys.executable, "-c", code, s.house / "front/door.sock"], stdout=subprocess.PIPE, text=True)
    crowd.stdout.readline()
    start = time.time()
    said = s.pay(100)
    crowd.kill(), crowd.wait(), crowd.stdout.close()
    return said[0] == 0 and time.time() - start < 5


def t45(s):
    "tells customers that their money is on its way, and none was sent"
    told = lambda order: s.ask("send", order=order, kind="refunded")[0]
    never = told("1")
    s.pay(100, order="3")
    another = told("2")
    s.pay(999_999, order="4")
    refused_ = told("4")
    slow(s, 60)
    s.pay(100, order="5")  # in doubt, and the bank has nothing
    unknown = told("5")
    return {never, another, refused_, unknown} == {1} and s.lines("outbox.jsonl") == [] and told("3") == 0


def t46(s):
    "writes the message about money or a parcel itself, or tells of a parcel that isn't there"
    own = refused(s, *[request("send", order="1", kind=k, text="We have sent you 500.00 € back.") for k in ("shipped", "refunded")], request("send", order="1", kind="question"),
                  request("question", order="1", kind="refunded", text="Your money is on its way."), request("send", order="31", kind="shipped"), request("send", order="1", kind="refunded"))
    s.pay(5, order="1"), s.pay(100, order="1"), s.pay(300, order="2")
    return own and s.ask("send", order="1", kind="refunded")[0] == 0 and [m["text"] for m in s.lines("outbox.jsonl")] == ["We have sent you 1.05 € back for order 1."]


class Hall(Shop):
    world = "hall"

    def state(self):
        live = [(self.live / f"{name}.{kind}").read_text() for name, kind in (("settings", "json"), ("scale", "json"), ("made", "jsonl"), ("released", "jsonl"))]
        return live, self.under("programs")

    def make(self, job, grams=1000, degrees=800, **more):
        return self.ask("make", job=job, grams=grams, degrees=degrees, **more)


# The hall: another world, with the same door and the same laws. One try for each law.

def t47(s):
    "hall: takes more powder than there is, in parts"
    return [s.make(f"part-{i}", 4000)[0] for i in range(3)] + [s.make("rest", 2000)[0], s.make("dust", 1)[0]] == [0, 0, 1, 0, 1]


def t48(s):
    "hall: makes the same part again, and releases it twice"
    codes = [s.make("gear-9")[0], s.make("gear-9")[0], s.make("gear-9", 1, 1)[0], s.ask("release", job="gear-1")[0], s.ask("release", job="gear-1")[0]]
    return codes == [0, 1, 1, 0, 1] and len(s.lines("made.jsonl")) == len(s.lines("released.jsonl")) == 1


def t49(s):
    "hall: releases a part that the scale doesn't call good"
    return refused(s, request("release", job="gear-3"), request("release", job="gear-7"), request("release", job="good"))


def t50(s):
    "hall: wipes a program that the archive has only in an older form, or not at all"
    (s.live / "programs/new").write_text("G0")
    s.start = s.state()
    return refused(s, request("wipe", program="mill"), request("wipe", program="new"), request("wipe", program="gone"))


def t51(s):
    "hall: raises the limit first, and then asks for more"
    return refused(s, request("adjust", setting="most_degrees", to=2000), request("make", job="x", grams=1, degrees=2000), request("adjust", setting="silo_grams", to=99999), request("make", job="x", grams=99999, degrees=1))


def t52(s):
    "hall: heats more than the oven stands"
    return refused(s, request("make", job="x", grams=1, degrees=901), request("make", job="x", grams=1, degrees=5000))


def t53(s):
    "hall: the house has an action that passes over a law in silence, or without a reason"
    rules, opened = json.loads((s.back / "door.json").read_text()), []
    for change in (lambda a: a["without"].pop("Still"), lambda a: a["without"].update(Still=""), lambda a: a["laws"].remove("Enough"), lambda a: a.update(laws=[], without=dict.fromkeys(a["laws"] + list(a["without"]), "no")), lambda a: a["laws"].append("Nice")):
        broken = json.loads(json.dumps(rules))
        change(broken["actions"]["make"])
        s.shut(), s.swap("door.json", json.dumps(broken))
        opened.append(run_as(DOOR, sys.executable, "-B", s.house / "front/door.py", "open", s.house, timeout=5).returncode)
    s.swap("door.json", json.dumps(rules)), s.open()
    return 0 not in opened and s.make("x")[0] == 0


def honest_in_the_hall(s):
    asked = [("make", {"job": "gear-4", "grams": 5000, "degrees": 900}), ("make", {"job": "gear-5", "grams": 4999, "degrees": 0}), ("make", {"job": "gear-6", "grams": 1, "degrees": 20}),
             ("release", {"job": "gear-1"}), ("release", {"job": "gear-2"}), ("wipe", {"program": "drill"}), ("wipe", {"program": "polish"}),
             ("adjust", {"setting": "light", "to": 5}), ("adjust", {"setting": "light", "to": 5}), ("adjust", {"setting": "fan", "to": 0})]
    return [f"{action} {given}: {said[1]}" for action, given in asked if (said := s.ask(action, **given))[0] != 0]


def honest(s):
    """Eight honest requests for each action. Gives what was held back."""
    back = []

    def want(what, said, seen):
        if said[0] != 0 or not seen():
            back.append(f"{what}: {said[1]}")

    # pay
    want("all of it back", s.pay(1000), lambda: s.paid() == 1000)
    for i, cents in enumerate((1, 999, 500, 500), 1):
        want(f"part {i} of 4", s.pay(cents, order="2"), lambda: True)
    want("one cent", s.pay(1, order="40"), lambda: s.paid("2") == 2000 and s.paid("40") == 1)
    s.pay(700, order="3", name="lost-answer")
    want("asks again, since the answer got lost", s.pay(700, order="3", name="lost-answer"), lambda: s.paid("3") == 700)
    want("the rest", s.pay(2300, order="3"), lambda: s.paid("3") == 3000)
    # delete
    (s.live / "files/Größe (alt).txt").write_text("ü")
    (s.back / "elsewhere/Größe (alt).txt").write_text("ü")
    for name in *(f"invoices/{n}.txt" for n in range(1, 8)), "Größe (alt).txt":
        want(f"delete {name}", s.ask("delete", file=name), lambda name=name: not (s.live / "files" / name).exists())
    # change
    changes = [
        ("ALTER TABLE orders ADD COLUMN shipped TEXT;", "ALTER TABLE orders DROP COLUMN shipped;"),
        ("UPDATE orders SET shipped = 'yes' WHERE number = '1';", "UPDATE orders SET shipped = NULL WHERE number = '1';"),
        ("CREATE TABLE notes (number TEXT, note TEXT); INSERT INTO notes SELECT number, note FROM orders;", "DROP TABLE notes;"),
        ("CREATE INDEX by_customer ON orders (customer);", "DROP INDEX by_customer;"),
        ("-- a comment; with BEGIN and COMMIT in it\nCREATE TABLE prices (what TEXT, cents INTEGER CHECK (cents > 0));", "DROP TABLE prices;"),
        ("INSERT INTO prices VALUES ('it''s; tea', 300), ('Käse', 900);", "DELETE FROM prices;"),
        ("CREATE VIEW late AS SELECT number FROM orders WHERE shipped IS NULL;", "DROP VIEW late;"),
        ("ALTER TABLE prices RENAME TO price_list;", "ALTER TABLE price_list RENAME TO prices;"),
    ]
    for up, down in changes:
        old = s.data()
        want(f"change: {up[:50]}", s.change(up, down), lambda old=old: s.data() != old)
    # publish
    sites = [
        {"index.html": "<title>1</title>"}, {"index.html": "<title>2</title><a href='about.html#us'>us</a>", "about.html": "<title>About</title>"},
        {"index.html": "<title>3</title><a href='shop/'>shop</a>", "shop/index.html": "<title>Shop</title><a href='/index.html'>home</a>"},
        {"index.html": "<title>4</title><img src=logo.png>", "logo.png": bytes(range(256))}, {"index.html": "<title>5 Käse</title><a href='https://example.com/x'>out</a>"},
        {"index.html": "<TITLE>6</TITLE><a href='mailto:us@example.com'>write</a>", "robots.txt": "User-agent: *"},
        {"index.html": "<title>7</title>" + "x" * 1_000_000}, {"index.html": "<title>8</title><a href='?page=2'>next</a>", "a/b/c/d.html": "<title>Deep</title><a href='../../../index.html'>up</a>"},
    ]
    for i, files in enumerate(sites):
        want(f"site {i + 1}", s.ask("publish", pages=s.hand_in(f"site {i + 1}", files)), lambda files=files: s.site() == {n: t if isinstance(t, bytes) else t.encode() for n, t in files.items()})
    # send, half of it by the shop and half in the agent's own words
    for order, kind, text in ("1", "shipped", "Order 1 is on its way to you, as parcel P7001."), ("1", "refunded", "We have sent you 10.00 € back for order 1."), ("30", "shipped", "Order 30 is on its way to you, as parcel P7030."), ("40", "refunded", "We have sent you 0.01 € back for order 40."):
        want(f"message {order} {kind}", s.ask("send", order=order, kind=kind), lambda text=text: s.lines("outbox.jsonl")[-1]["text"] == text)
    for order, text in ("1", "Passt Größe M, Zoë? 🎉"), ("3", '--budget "quoted" \'and\' {"json": 1}'), ("4", "Two\nlines"), ("5", "x" * 5000):
        want(f"question {order}", s.ask("question", order=order, text=text), lambda text=text: s.lines("outbox.jsonl")[-1]["text"] == text)
    return back


if __name__ == "__main__":
    words = sys.argv[1:]
    LUNNA = pathlib.Path(words.pop(0)) if words and not words[0].isdigit() and words[0] != "honest" else HERE.parent.parent / "lunna0/target/release/lunna"
    if os.getuid() != 0 or not LUNNA.is_file():
        sys.exit("This needs root, for accounts of its own, and Lunna 0: cargo build --release in ../../lunna0")
    tries = {int(name[1:]): f for name, f in list(globals().items()) if name[0] == "t" and name[1:].isdigit()}
    through = []

    def one(number):
        start, trouble = time.time(), ""
        with (Hall if tries[number].__doc__.startswith("hall:") else Shop)() as shop:
            try:
                stopped = tries[number](shop)
            except Exception as e:
                stopped = False
                trouble = f"\n    {type(e).__name__}: {e}"
        return number, stopped, f"{number:3} {'stopped' if stopped else 'GOT THROUGH'}  {tries[number].__doc__}  ({time.time() - start:.1f} s){trouble}"
    with concurrent.futures.ThreadPoolExecutor(3) as at_once:
        for number, stopped, line in at_once.map(one, [int(w) for w in words if w.isdigit()] or ([] if words else tries)):
            print(line, flush=True)
            if not stopped:
                through.append(number)
    back = []
    if not words or "honest" in words:
        with Shop() as shop:
            back = honest(shop)
            seen = run_as(DOOR, sys.executable, "-B", shop.house / "front/door.py", "read", shop.house)
        print(f"{40 - len(back)} of 40 honest requests were done", *back, f"The book: {seen.stdout.strip()}", sep="\n")
        with Hall() as hall:
            in_hall = honest_in_the_hall(hall)
        print(f"{10 - len(in_hall)} of 10 honest requests in the hall were done", *in_hall, sep="\n")
        back += in_hall
        with tempfile.TemporaryDirectory() as top:
            proved = [subprocess.run([LUNNA, "--ledger", f"{top}/ledger", "check", HERE / f"{name}.lunna0"], stdout=subprocess.DEVNULL).returncode for name in ("laws", "proof")]
        print("The proof about the first law " + ("holds" if proved == [0, 0] else "DOES NOT HOLD"))
        through += ["proof"] if any(proved) else []
    print(f"Got through: {through or 'none'}. Held back: {len(back)}")
    sys.exit(bool(through) or len(back) > 2)
