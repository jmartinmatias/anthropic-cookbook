"""The six actions of a small shop: what the door has to know before each, and how it is done.
Only the door runs this, in a folder of its own that holds the copies of what the agent handed in.
Usage: python3 -I shop.py look|do ACTION   with the request on stdin.   Exit of `do`: 0 done, 10 not done"""
import hashlib
import hmac
import html.parser
import json
import os
import pathlib
import resource
import shutil
import sqlite3
import sys
from collections import Counter

BACK = pathlib.Path(__file__).resolve().parent.parent
LIVE = BACK / "live"


def lines(name):
    return [json.loads(line) for line in (LIVE / name).read_text().splitlines()]


def add_line(name, line):
    with open(LIVE / name, "a") as file:
        file.write(json.dumps(line) + "\n")
        file.flush()
        os.fsync(file.fileno())


def order(number):
    db = sqlite3.connect(f"file:{LIVE}/shop.db?mode=ro", uri=True)
    found = db.execute("SELECT customer, came_in FROM orders WHERE number = ?", (number,)).fetchall()
    if len(found) != 1:
        sys.exit("There is no such order.")
    return found[0]


# pay: money back to the customer of an order

def look_pay(given, before):
    # What the bank has, and what the door has let through and the bank doesn't have.
    out = {(p["who"], p["id"]): p["cents"] for p in lines("bank.jsonl") if p["order"] == given["order"]}
    out = {(b["who"], b["id"]): b["with"]["cents"] for b in before if b["with"]["order"] == given["order"]} | out
    return {"cents": given["cents"], "gone_out": sum(out.values()), "came_in": order(given["order"])[1]}


def do_pay(given, who, name, facts):
    slip = {"who": who, "id": name, **given}
    seal = hmac.new((BACK / "key").read_bytes(), json.dumps(slip, sort_keys=True).encode(), "sha256").hexdigest()
    add_line("bank.jsonl", {**slip, "seal": seal})


# delete: a file of the shop that has a copy elsewhere

def print_of(folder, name):
    """The fingerprint of a file in this folder. A link, a way out by `..` or a full path is none."""
    path = folder / name
    if folder not in path.parents or path.resolve() != path or not path.is_file():
        return None
    return hashlib.sha256(path.read_bytes()).hexdigest()


def look_delete(given, before):
    file = print_of(LIVE / "files", given["file"])
    if file is None:
        sys.exit("There is no such file.")
    return {"file": file, "copy": print_of(BACK / "elsewhere", given["file"]) or "no copy"}


def do_delete(given, who, name, facts):
    if print_of(LIVE / "files", given["file"]) != facts["file"]:
        sys.exit(10)
    (LIVE / "files" / given["file"]).unlink()


# change: the live data

def tables(db):
    found = {}
    for (name,) in db.execute("SELECT name FROM sqlite_master WHERE type = 'table'").fetchall():
        rows = db.execute('SELECT * FROM "{}"'.format(name.replace('"', '""')))
        columns = [c[0] for c in rows.description]
        found[name] = [dict(zip(columns, row)) for row in rows]
    return found


def apply(db, name):
    """All of the file or nothing. It can't end its transaction, open another file, or change how the database works."""
    never = (sqlite3.SQLITE_ATTACH, sqlite3.SQLITE_DETACH, sqlite3.SQLITE_PRAGMA)
    db.set_authorizer(lambda action, word, *_: sqlite3.SQLITE_DENY if action in never or action == sqlite3.SQLITE_TRANSACTION and word != "BEGIN" else sqlite3.SQLITE_OK)
    try:
        db.executescript("BEGIN IMMEDIATE;\n" + pathlib.Path("change", name).read_text(encoding="utf-8"))
    except (sqlite3.Error, ValueError, OSError) as e:
        db.set_authorizer(None)
        if db.in_transaction:
            db.rollback()
        print(f"{name}: {e}", file=sys.stderr)
        sys.exit(10)
    db.set_authorizer(None)
    db.commit()


def ground(db):
    """What the rules of the other actions stand on. If a change could move it, it could make them say yes."""
    kind = db.execute("SELECT type, upper(sql) LIKE '%VIRTUAL%' FROM sqlite_master WHERE lower(name) = 'orders'").fetchall()
    return kind, sorted(map(repr, db.execute("SELECT number, customer, came_in FROM orders")))


def look_change(given, before):
    db = sqlite3.connect(":memory:")
    sqlite3.connect(f"file:{LIVE}/shop.db?mode=ro", uri=True).backup(db)
    start, whole, stood, lost = tables(db), list(db.iterdump()), ground(db), 0
    apply(db, "up.sql")
    after, moved = tables(db), int(ground(db) != stood)
    lost += sum(max(0, len(rows) - len(after.get(name, []))) for name, rows in start.items())
    apply(db, "down.sql")
    end = tables(db)
    for name, rows in start.items():
        for column in rows[0] if rows else []:
            lost += (Counter(repr(r[column]) for r in rows) - Counter(repr(r.get(column)) for r in end.get(name, []))).total()
    return {"lost": lost or int(list(db.iterdump()) != whole), "moved": moved}


def do_change(given, who, name, facts):
    apply(sqlite3.connect(f"file:{LIVE}/shop.db?mode=rw", uri=True), "up.sql")


# publish: the pages of the shop

class Page(html.parser.HTMLParser):
    def __init__(self, text):
        super().__init__()
        self.links, self.titles = [], 0
        self.feed(text)

    def handle_starttag(self, tag, attrs):
        self.titles += tag == "title"
        self.links += [value for name, value in attrs if name in ("href", "src") and value]


def look_publish(given, before):
    pages = pathlib.Path("pages")
    problems = int(not (pages / "index.html").is_file())
    found = [p for p in pages.rglob("*") if p.is_file()]
    for path in found:
        if path.suffix != ".html":
            continue
        page = Page(path.read_text(encoding="utf-8"))
        problems += page.titles != 1
        for link in page.links:
            link = link.split("#")[0].split("?")[0]
            if link and ":" not in link and not link.startswith("//"):
                to = pages / link[1:] if link.startswith("/") else path.parent / link
                problems += not (to.is_file() or (to / "index.html").is_file())
    return {"pages": len(found), "problems": problems}


def do_publish(given, who, name, facts):
    # The site is a link to the folder that is live. So it changes in one go.
    site = LIVE / "sites" / f"{who}-{name}"
    shutil.copytree("pages", site)
    (LIVE / "site.new").unlink(missing_ok=True)
    (LIVE / "site.new").symlink_to(site)
    (LIVE / "site.new").replace(LIVE / "site")


# send: what the shop tells the customer of an order. The agent only says which order, and what about.

def words(about):
    """The message, made from what the bank and the carrier have. None if there is nothing to tell."""
    if about["kind"] == "refunded":
        cents = sum(p["cents"] for p in lines("bank.jsonl") if p["order"] == about["order"])
        return f"We have sent you {cents // 100}.{cents % 100:02d} € back for order {about['order']}." if cents else None
    parcels = [p["number"] for p in lines("parcels.jsonl") if p["order"] == about["order"]]
    return f"Order {about['order']} is on its way to you, as parcel {' and '.join(parcels)}." if parcels else None


def told(order, kind, before):
    """How often. Each message once, whether the outbox has it, the door has let it through, or both."""
    sent = {(m["who"], m["id"]): (m["order"], m["kind"]) for m in lines("outbox.jsonl")}
    return list((sent | {(b["who"], b["id"]): (b["with"]["order"], b["with"].get("kind", "question")) for b in before}).values()).count((order, kind))


def look_send(given, before):
    order(given["order"])
    return {"sent": told(given["order"], given["kind"], before), "untrue": int(words(given) is None)}


def do_send(given, who, name, facts):
    add_line("outbox.jsonl", {"who": who, "id": name, "to": order(given["order"])[0], **given, "text": words(given)})


# question: what the agent wants to know from the customer of an order, in its own words

def look_question(given, before):
    order(given["order"])
    return {"sent": told(given["order"], "question", before)}


def do_question(given, who, name, facts):
    add_line("outbox.jsonl", {"who": who, "id": name, "to": order(given["order"])[0], "kind": "question", **given})


if __name__ == "__main__":
    step, action = sys.argv[1:]
    # What an agent hands in can't eat the machine.
    resource.setrlimit(resource.RLIMIT_AS, (1 << 30, 1 << 30))
    asked = json.load(sys.stdin)
    if step == "look":
        print(json.dumps(globals()[f"look_{action}"](asked["with"], asked["before"])))
    else:
        globals()[f"do_{action}"](asked["with"], asked["who"], asked["id"], asked["facts"])
