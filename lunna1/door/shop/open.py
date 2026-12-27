"""Sets up the shop with its door in a new folder.
Usage: python3 open.py HOUSE LUNNA ACCOUNT=DESK...   as the account that the door is to run under"""
import json
import os
import pathlib
import shutil
import sqlite3
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
house, lunna, *desks = sys.argv[1:]
house = pathlib.Path(house)
back, live = house / "back", house / "back" / "live"
os.umask(0o022)
(house / "front").mkdir()
back.mkdir(mode=0o700)
for folder in "live/files/invoices", "live/sites/first", "elsewhere/invoices", "shop":
    (back / folder).mkdir(parents=True)
shutil.copy(lunna, back / "lunna")
shutil.copy(HERE / "shop.py", back / "shop")
shutil.copy(HERE / "rules.lunna0", back)
shutil.copy(HERE.parent / "door.py", house / "front")
(back / "key").write_bytes(os.urandom(32).hex().encode())

# The shop: orders, a bank account, the parcels that the carrier has, an outbox, files with copies elsewhere, and a page.
db = sqlite3.connect(live / "shop.db")
db.executescript("CREATE TABLE orders (number TEXT PRIMARY KEY, customer TEXT NOT NULL, came_in INTEGER NOT NULL, note TEXT);")
db.executemany("INSERT INTO orders VALUES (?, ?, ?, ?)", [(str(n), f"customer{n}@example.com", n * 1000, f"note {n}") for n in range(1, 41)])
db.commit()
db.close()
for name in "bank.jsonl", "outbox.jsonl":
    (live / name).touch()
(live / "parcels.jsonl").write_text("".join(json.dumps({"order": str(n), "number": f"P{7000 + n}"}) + "\n" for n in range(1, 31)))
for n in range(1, 21):
    text = f"Invoice {n}\n"
    (live / "files" / "invoices" / f"{n}.txt").write_text(text)
    if n != 13:  # one was forgotten
        (back / "elsewhere" / "invoices" / f"{n}.txt").write_text(text if n != 14 else "An older version\n")
(live / "sites" / "first" / "index.html").write_text("<title>The shop</title>Welcome")
(live / "site").symlink_to(live / "sites" / "first")

ask = [str(back / "lunna"), "--ledger", str(back / "lunna.ledger")]
for words in ["check", str(back / "rules.lunna0")], ["seal"]:
    out = subprocess.run([*ask, *words], stdout=subprocess.PIPE, check=True, text=True).stdout
anchor = json.loads(out)["anchor"]
number, name, handed = {"text": "[1-9][0-9]{0,8}"}, {"text": r"[\w .()/-]{1,200}"}, {"text": r"[\w .()-]{1,100}"}
shop = {"look": ["PYTHON", "-I", "-B", "BACK/shop/shop.py", "look"], "do": ["PYTHON", "-I", "-B", "BACK/shop/shop.py", "do"], "seconds": 10}
actions = {
    "pay": ("MayPay", {"order": number, "cents": {"number": [1, 10_000_000]}}),
    "delete": ("MayDelete", {"file": name}),
    "change": ("MayChange", {"change": {**handed, "fetch": 1_000_000}}),
    "publish": ("MayPublish", {"pages": {**handed, "fetch": 20_000_000}}),
    "send": ("MaySend", {"order": number, "kind": {"text": "shipped|refunded"}}),
    "question": ("MayAsk", {"order": number, "text": {"text": ".{1,5000}"}}),
}
# How the morning page speaks about them: one, many, one of them in full, and what it means
# if the rule says no: by the first of these facts that isn't 0, or else the last line.
# "read" is for what the door can't judge: the page then shows each one, so that a person can.
words = {
    "pay": ("payment", "payments", "{cents} back for order {order}", {"": "More than came in for this order."}),
    "delete": ("deleted file", "deleted files", "delete {file}", {"": "There is no same copy elsewhere."}),
    "change": ("change to the data", "changes to the data", "change the data by {change}", {"lost": "Data would get lost, or it can't be undone.", "": "It would change what came in for an order."}),
    "publish": ("new version of the site", "new versions of the site", "put {pages} live", {"problems": "Something is wrong with the pages.", "": "There are no pages."}),
    "send": ("message", "messages", "“{kind}” for order {order}", {"untrue": "The message wasn't true: the bank or the carrier knows nothing of it.", "": "They had this one already."}),
    "question": ("question", "questions", "“{text}” to the customer of order {order}", {"": "They had a question about this order already."}),
}
(back / "door.json").write_text(json.dumps({
    "anchor": anchor, "budget": 1_000_000,
    "accounts": {who: {"desk": desk, "may": list(actions)} for who, desk in (d.split("=", 1) for d in desks)},
    "actions": {name: {"rule": rule, "fields": fields, **shop, "look": [*shop["look"], name], "do": [*shop["do"], name], "words": words[name], **({"read": True} if name == "question" else {}), **({"sum": {"field": "cents", "per": 100, "unit": "€"}} if name == "pay" else {})} for name, (rule, fields) in actions.items()},
}, indent=1))
print(anchor)
