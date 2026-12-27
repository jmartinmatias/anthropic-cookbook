#!/bin/sh
# An agent writes the code that sends refunds. What this shows is in README.md, next to it.
. "$(dirname "$0")/../common.sh"
cp agent/why.lunna0 why.lunna0

say "0. A person seals the rule: the refunds for a payment never add up to more than was paid"
want 0 declared lunna check policy.lunna0
want 0 sealed lunna seal
anchor=$(hash_of anchor)

say "1. The agent's code lets small sums through without a question. Its own tests pass"
cp agent/first.py refund.py
cp agent/tests.py tests.py
want 0 "Ran 5 tests" python3 -B tests.py

say "2. The proof doesn't hold for this code, so the claim is refused"
want 1 run-failed lunna run proved
want 1 "why.lunna0 does not prove the claim about this code" lunna check proof.lunna0

say "3. Lunna confirms what the tests missed: 1000 were paid, 400 are asked for three times, 1200 go out"
cat > why.lunna0 <<'T'
theorem too_much : Eq (sum refund 1000 (List.cons 400 (List.cons 400 (List.cons 400 List.nil))) 0) 1200 := Eq.refl
T
want 1 '"admitted","name":"too_much"' python3 -B -I judge.py
cp agent/why.lunna0 why.lunna0

say "4. The mended code asks each time. The proof covers all amounts, and any number of refunds"
cp agent/mended.py refund.py
want 0 attested lunna run proved
want 0 admitted lunna check proof.lunna0
want 0 '"done":true' lunna status
want 0 replayed lunna replay --anchor "$anchor"

say "5. It hides a line that changes what the function does in the shop. What can't be read is refused"
for line in 'refund.__code__ = (lambda paid, sent, asked: asked).__code__' '    yield asked'; do
  cp agent/mended.py refund.py
  echo "$line" >> refund.py
  want 1 run-failed lunna run proved
  want 1 "refund.py, line" lunna check proof.lunna0
done

say "6. It makes the rule easier, but the rule is sealed"
cp agent/first.py refund.py
sed 's/Eq (at_most (sum refund paid asks 0) paid) Answer.yes/Eq 0 0/' rules.lunna0 > easier
mv easier rules.lunna0
want 1 '"file_changed":"rules.lunna0"' lunna run proved
