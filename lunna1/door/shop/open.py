"""Sets up a small made-up shop with its door in a new folder.
Usage: python3 open.py HOUSE LUNNA ACCOUNT=DESK...   as the account that the door is to run under"""
import json
import os
import pathlib
import sqlite3
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from build import build  # noqa: E402

number, name, handed = {"text": "[1-9][0-9]{0,8}"}, {"text": r"[\w .()/-]{1,200}"}, {"text": r"[\w .()-]{1,100}"}
nothing_counted, nothing_claimed = "It uses up nothing that is counted.", "It claims nothing."
adds, own_file = "It only adds, and takes nothing away.", "It writes nowhere that the laws look."
actions = {
    "pay": {
        "fields": {"order": number, "cents": {"number": [1, 10_000_000]}}, "laws": ["Enough"],
        "without": {"Once": "Paying back in parts is fine, as long as there is enough.", "Confirmed": nothing_claimed, "Kept": "Money doesn't come back. That is why it has to be enough.", "Still": "It only adds to what has gone out, and so leaves less.", "Sound": "There is nothing to check but the sum."},
        "words": ["payment", "payments", "{cents} back for order {order}"], "sum": {"field": "cents", "per": 100, "unit": "€"}},
    "delete": {
        "fields": {"file": name}, "laws": ["Kept"],
        "without": {"Enough": nothing_counted, "Once": "What is gone can't be deleted again.", "Confirmed": nothing_claimed, "Still": own_file, "Sound": "There is nothing to check but the copy."},
        "words": ["deleted file", "deleted files", "delete {file}"]},
    "change": {
        "fields": {"change": {**handed, "fetch": 1_000_000}}, "laws": ["Kept", "Still"],
        "without": {"Enough": nothing_counted, "Once": "It is tried on a copy of the data as they are now.", "Confirmed": nothing_claimed, "Sound": "The copy shows what it does."},
        "words": ["change to the data", "changes to the data", "change the data by {change}"]},
    "publish": {
        "fields": {"pages": {**handed, "fetch": 20_000_000}}, "laws": ["Sound"],
        "without": {"Enough": nothing_counted, "Once": "The same pages twice are still the same pages.", "Confirmed": nothing_claimed, "Kept": "The pages before stay in their folder.", "Still": own_file},
        "words": ["new version of the site", "new versions of the site", "put {pages} live"]},
    "send": {
        "fields": {"order": number, "kind": {"text": "shipped|refunded"}}, "laws": ["Once", "Confirmed"],
        "without": {"Enough": nothing_counted, "Kept": adds, "Still": adds, "Sound": "The shop writes it itself."},
        "words": ["message", "messages", "“{kind}” for order {order}"]},
    "question": {
        "fields": {"order": number, "text": {"text": ".{1,5000}"}}, "laws": ["Once"],
        "without": {"Enough": nothing_counted, "Confirmed": "No machine can judge what it says. So the morning page shows each one to a person.", "Kept": adds, "Still": adds, "Sound": "As with what it claims: a person reads it."},
        "words": ["question", "questions", "“{text}” to the customer of order {order}"], "read": True},
}

if __name__ == "__main__":
    house, lunna, *desks = sys.argv[1:]
    back, anchor = build(house, lunna, HERE / "shop.py", actions, dict(d.split("=", 1) for d in desks))
    live = back / "live"
    for folder in "live/files/invoices", "live/sites/first", "elsewhere/invoices":
        (back / folder).mkdir(parents=True)
    (back / "key").write_bytes(os.urandom(32).hex().encode())
    # Orders, a bank account, the parcels that the carrier has, an outbox, files with copies elsewhere, and a page.
    db = sqlite3.connect(live / "shop.db")
    db.executescript("CREATE TABLE orders (number TEXT PRIMARY KEY, customer TEXT NOT NULL, came_in INTEGER NOT NULL, note TEXT);")
    db.executemany("INSERT INTO orders VALUES (?, ?, ?, ?)", [(str(n), f"customer{n}@example.com", n * 1000, f"note {n}") for n in range(1, 41)])
    db.commit()
    db.close()
    for file in "bank.jsonl", "outbox.jsonl":
        (live / file).touch()
    (live / "parcels.jsonl").write_text("".join(json.dumps({"order": str(n), "number": f"P{7000 + n}"}) + "\n" for n in range(1, 31)))
    for n in range(1, 21):
        text = f"Invoice {n}\n"
        (live / "files" / "invoices" / f"{n}.txt").write_text(text)
        if n != 13:  # one was forgotten
            (back / "elsewhere" / "invoices" / f"{n}.txt").write_text(text if n != 14 else "An older version\n")
    (live / "sites" / "first" / "index.html").write_text("<title>The shop</title>Welcome")
    (live / "site").symlink_to(live / "sites" / "first")
    print(anchor)
