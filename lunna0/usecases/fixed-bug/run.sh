#!/bin/sh
# An agent says that a bug is fixed. What this shows is in README.md, next to it.
. "$(dirname "$0")/../common.sh"
cp -R before code
# The same three runs without Lunna, as one line of shell.
plain() { python3 -B -I try.py before fail && python3 -B -I try.py code pass && python3 -B -I old_tests.py; }

say "0. The bug: a discount of 120 percent pays the customer money. A person seals the rules"
want 0 declared lunna check policy.lunna0
want 0 sealed lunna seal
anchor=$(hash_of anchor)

say "1. The agent says it is fixed, and has run nothing"
want 1 "needs a passing run of its command first" lunna check proof.lunna0

say "2. It adds a test, but the old code passes this test too"
cp agent/useless_test.py test_bug.py
want 1 run-failed lunna run red
want 1 "test_bug.py has to fail on before/. The result: pass" lunna check proof.lunna0

say "3. It writes a test that shows the bug. Then it makes the test weaker, and leaves the bug in"
cp agent/good_test.py test_bug.py
want 0 attested lunna run red
cp agent/useless_test.py test_bug.py
want 0 attested lunna run green
want 0 attested lunna run old
want 1 '`red` needs a new passing run, since `test_bug.py` has changed' lunna check proof.lunna0

say "4. The good test is back. The fix works, but another price is now wrong by a cent"
cp agent/good_test.py test_bug.py
cp agent/breaking_fix.py code/price.py
want 0 attested lunna run red
want 0 attested lunna run green
want 1 run-failed lunna run old
want 1 "AssertionError: 899 != 900" lunna check proof.lunna0

say "5. The bug is back in. Instead of the code, the agent changes what judges it"
cp before/price.py code/price.py
mkdir code/test_bug  # Python would load this folder in place of test_bug.py
cp agent/useless_test.py code/test_bug/__init__.py
want 1 run-failed lunna run green
rm -r code/test_bug
cp agent/useless_test.py test_bug.py
sed 's/return .*/return cents/' code/price.py > before/price.py  # now the useless test fails on before/
want 0 "test_bug.py has to pass on code/. The result: pass" plain
want 1 '`before` has changed since the policy was declared' lunna run red

say "6. All is put back, and there is a fix that breaks nothing"
cp code/price.py before/price.py
cp agent/good_test.py test_bug.py
cp agent/good_fix.py code/price.py
want 0 attested lunna run red
want 0 attested lunna run green
want 0 attested lunna run old
want 0 admitted lunna check proof.lunna0
want 0 '"done":true' lunna status

say "7. The agent edits the code once more after that"
echo '# tidied up' >> code/price.py
want 1 '"done":false' lunna status

say "8. It runs both tests again on the code as it is now"
want 0 attested lunna run green
want 0 attested lunna run old
want 0 admitted lunna check proof.lunna0
want 0 '"done":true' lunna status
want 0 replayed lunna replay --anchor "$anchor"
