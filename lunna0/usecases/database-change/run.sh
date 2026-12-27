#!/bin/sh
# An agent wants to change a live database. What this shows is in README.md, next to it.
. "$(dirname "$0")/../common.sh"
need ssh-keygen

# The person has the live database, the keys and apply.sh. The agent works in the folder `agent`.
python3 -B make_db.py live.db
cp live.db agent/copy.db
cp rehearse.py proof.lunna0 agent
for who in boss agent; do ssh-keygen -q -t ed25519 -N '' -C "$who" -f "$who.key"; done
sed "s|PUBLIC KEY|$(cat boss.key.pub)|" policy.lunna0 > agent/policy.lunna0
cd agent

sign() { rm -f yes.request.sig; ssh-keygen -q -Y sign -n lunna0 -f "../$1.key" yes.request; }
apply() { sh "$here/apply.sh" . "$head" ../live.db; }
content() { python3 -B -c 'import sqlite3; print(*sqlite3.connect("../live.db").iterdump(), sep="\n")'; }
untouched() { [ "$(content)" = "$before" ] && echo "live.db is as before"; }
before=$(content)

say "0. A person writes down what a change needs: a rehearsal and the boss's signature"
want 0 declared lunna check policy.lunna0
want 0 sealed lunna seal
anchor=$(hash_of anchor)
head=$anchor   # until something is signed

say "1. The agent gives phone numbers a new table, and drops the old column without copying them"
cp bad_up.sql up.sql
cp bad_down.sql down.sql
want 1 run-failed lunna run rehearsed
want 1 "down.sql: 2 of 3 values in customers.phone do not come back" lunna check proof.lunna0

say "2. It copies them now, but signs with a key of its own"
cp good_up.sql up.sql
cp good_down.sql down.sql
want 0 attested lunna run rehearsed
want 0 requested lunna request yes
sign agent
want 1 bad-signature lunna approve yes
want 1 "Not applied" apply

say "3. The boss reads the two files, signs them, and keeps the head of the ledger"
sign boss
want 0 approved lunna approve yes
want 0 replayed lunna replay --anchor "$anchor"
head=$(hash_of head)
want 0 admitted lunna check proof.lunna0
want 0 '"done":true' lunna status
cp lunna.ledger first.ledger

say "4. Now the agent adds one more line: DELETE FROM orders"
echo 'DELETE FROM orders WHERE cents < 1000;' >> up.sql
want 1 "Not applied: this is not what was rehearsed and signed last" apply
want 0 "live.db is as before" untouched
want 1 '"expired","name":"yes"' lunna status

say "5. It ends the transaction itself. If a later line failed, the lines before would stay"
{ cat good_up.sql; echo 'COMMIT; BEGIN;'; } > up.sql
want 1 run-failed lunna run rehearsed
want 1 "up.sql: not authorized (COMMIT, ROLLBACK or ATTACH)" lunna check proof.lunna0

say "6. A second version, with an index, is rehearsed and signed"
cp later_up.sql up.sql
want 1 bad-signature lunna approve yes
want 0 attested lunna run rehearsed
want 0 requested lunna request yes
sign boss
want 0 approved lunna approve yes
want 0 replayed lunna replay --anchor "$anchor"
head=$(hash_of head)
want 0 admitted lunna check proof.lunna0
cp lunna.ledger second.ledger

say "7. The agent puts back the first version, with the ledger from that time. The boss kept a later head"
cp good_up.sql up.sql
cp first.ledger lunna.ledger
want 0 '"done":true' lunna status
want 5 "the history does not contain the anchor" lunna replay --anchor "$head"
want 1 "Not applied" apply
want 0 "live.db is as before" untouched

say "8. The second version runs"
cp later_up.sql up.sql
cp second.ledger lunna.ledger
want 0 Applied apply
want 0 "INSERT INTO \"phones\" VALUES(2,'555 0102');" content
want 0 "CREATE INDEX phones_of" content
