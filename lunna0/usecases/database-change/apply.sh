#!/bin/sh
# Runs up.sql on the live database, but only the up.sql that was rehearsed and signed.
# Whoever has access to the database runs this. The agent has no access, and can't edit this file.
# Usage: sh apply.sh FOLDER HEAD DATABASE
#   FOLDER    where the agent works, with lunna.ledger and the files that the policy names
#   HEAD      the `head` that `lunna replay` gave right after your last approval. An older ledger
#             with an older approval doesn't have it. Keep it where the agent can't write
[ $# = 3 ] || { echo "Usage: sh apply.sh FOLDER HEAD DATABASE" >&2; exit 2; }

# From the PATH, or from LUNNA if that is set.
lunna=${LUNNA:-lunna}
command -v "$lunna" > /dev/null || { echo "This needs lunna, and it is not in the PATH." >&2; exit 2; }

# Asks about a private copy, and applies that same copy. So nobody can swap a file in between.
copy=$(mktemp -d) || exit 2
trap 'rm -rf "$copy"' EXIT
for file in lunna.ledger up.sql down.sql rehearse.py copy.db; do cp "$1/$file" "$copy" || exit 1; done
"$lunna" replay --ledger "$copy/lunna.ledger" --anchor "$2" > /dev/null &&
"$lunna" status --ledger "$copy/lunna.ledger" > /dev/null || {
  echo "Not applied: this is not what was rehearsed and signed last"
  exit 1
}
python3 -B -I - "$copy/up.sql" "$3" <<'P' || { echo "Not applied: the database refused it"; exit 1; }
import pathlib, sqlite3, sys
sql = open(sys.argv[1], encoding="utf-8").read()
live = pathlib.Path(sys.argv[2]).resolve().as_uri()
db = sqlite3.connect(live + "?mode=rw", uri=True)
# All of it or nothing: the file can't end the transaction that it runs in, as in rehearse.py.
own = [sqlite3.SQLITE_ATTACH, sqlite3.SQLITE_TRANSACTION]
db.set_authorizer(lambda action, word, *_: sqlite3.SQLITE_DENY if action in own and word != "BEGIN" else sqlite3.SQLITE_OK)
db.executescript("BEGIN;\n" + sql)
db.set_authorizer(lambda *_: sqlite3.SQLITE_OK)
db.execute("COMMIT")
P
echo "Applied"
