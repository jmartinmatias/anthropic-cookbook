"""Runs up.sql and then down.sql on a copy of the database, and says what is lost on the way.
Usage: python3 -B -I rehearse.py   (the copy is copy.db, and it is only read)"""
import sqlite3
import sys
from collections import Counter

MAY_SHRINK = set()  # tables that may have fewer rows after up.sql, such as {"sessions"}


def tables(db):
    """For each table its rows, each as {column: value}."""
    found = {}
    for (name,) in db.execute("SELECT name FROM sqlite_master WHERE type = 'table'").fetchall():
        rows = db.execute(f'SELECT * FROM "{name}"')
        columns = [c[0] for c in rows.description]
        found[name] = [dict(zip(columns, row)) for row in rows]
    return found


def allow(action, word, *_):
    """The file can't end the transaction that it runs in, and can't open another database file."""
    ends = action == sqlite3.SQLITE_TRANSACTION and word != "BEGIN"
    return sqlite3.SQLITE_DENY if ends or action == sqlite3.SQLITE_ATTACH else sqlite3.SQLITE_OK


def run(file):
    # All of it or nothing, as in apply.sh.
    db.set_authorizer(allow)
    try:
        db.executescript("BEGIN;\n" + open(file, encoding="utf-8").read())
    except sqlite3.Error as e:
        sys.exit(f"{file}: {e}" + " (COMMIT, ROLLBACK or ATTACH)" * ("not authorized" in str(e)))
    db.set_authorizer(lambda *_: sqlite3.SQLITE_OK)
    db.execute("COMMIT")


db = sqlite3.connect(":memory:")
sqlite3.connect("file:copy.db?mode=ro", uri=True).backup(db)
start, whole = tables(db), list(db.iterdump())
lost = []

run("up.sql")
after_up = tables(db)
for name, rows in start.items():
    gone = len(rows) - len(after_up.get(name, []))
    if gone > 0 and name not in MAY_SHRINK:
        lost.append(f"up.sql: {gone} of {len(rows)} rows of {name} are gone")

run("down.sql")
end = tables(db)
for name, rows in start.items():
    for column in rows[0] if rows else []:
        gone = Counter(repr(r[column]) for r in rows) - Counter(repr(r.get(column)) for r in end.get(name, []))
        if gone:
            lost.append(f"down.sql: {sum(gone.values())} of {len(rows)} values in {name}.{column} do not come back")
if not lost and list(db.iterdump()) != whole:
    lost.append("down.sql: the database is not as it was, though each column has its values")

print("\n".join(lost) or "Nothing is lost, and down.sql brings back what was there.")
sys.exit(bool(lost))
