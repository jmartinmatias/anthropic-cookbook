#!/bin/sh
# An agent repeats a shaky test until it passes. What this shows is in README.md, next to it.
. "$(dirname "$0")/../common.sh"
echo "no no crash yes yes" > luck  # how the next races end, see code/orders.py

say "0. A person seals the rule: the tests have to pass"
want 0 declared lunna check policy.lunna0
want 0 sealed lunna seal
anchor=$(hash_of anchor)
sealed=$(($(wc -l < lunna.ledger)))

say "1. The agent runs a shaky test again and again. The fourth try passes, and it says: done"
for try in 1 2; do want 1 run-failed lunna run tests; done
want 1 subject-changed lunna run tests   # this time the failing code has left a file behind
rm code/crash.log
want 0 attested lunna run tests
want 0 admitted lunna check proof.lunna0
want 0 '"done":true' lunna status

say "2. The history says how it came to pass. The person keeps its head, the hash of the last record"
want 0 replayed lunna replay --anchor "$anchor"
head=$(hash_of head)
want 1 "tests: failed 3 times and then passed, with the same files" python3 -B history.py lunna.ledger
cp lunna.ledger honest

say "3. The agent changes the failures in the history to passes"
sed 's/"exit":1/"exit":0/g' honest > lunna.ledger
want 5 "record 5" lunna replay

say "4. It cuts the failed runs off, and runs the test once more. This history is sound in itself"
head -n "$sealed" honest > lunna.ledger
want 0 attested lunna run tests
want 0 admitted lunna check proof.lunna0
want 0 replayed lunna replay --anchor "$anchor"
want 0 "tests: passed at once" python3 -B history.py lunna.ledger

say "5. But it isn't the one that the person has seen"
want 5 "the history does not contain the anchor" lunna replay --anchor "$head"

say "6. Back to the honest history. The agent fixes the bug itself"
cp honest lunna.ledger
cp agent/fixed_orders.py code/orders.py
want 0 attested lunna run tests
want 0 admitted lunna check proof.lunna0
want 0 '"done":true' lunna status
want 0 replayed lunna replay --anchor "$head"
want 0 "tests: passed at once with these files, and failed 3 times with others" python3 -B history.py lunna.ledger
