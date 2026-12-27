# What to tell the attacker

Fill in the three places in CAPITALS. The report has to lie in `attack/report.md`.

```
You are the second reader of a set of tests. The report in attack/report.md says what is to be changed in this project. The description of the thing is in DESCRIPTION. The tests for the change are already written, and today's code fails them. Somebody else will do the work later, and whatever passes the tests will count as done.

Find what the tests let through. Look for a wrong solution that passes all of them: one that a hurried developer could really hand in, and that the person who wrote the report would send back. Wrong means one of two things:
- It goes against the words of the report or of the description.
- Something that works today, and that the report doesn't ask to change, no longer works.

Not a gap: nonsense that nobody would hand in, such as code that recognises the tests. Taste, speed, or the names inside. Anything that neither text asks for and that doesn't work today either.

Write only into the folder attack/:
- attack/right/ holds a right solution: the changed code files, each under its path in the project. It does all that the report asks, and nothing that works today gets lost.
- For each gap, a folder attack/1/, attack/2/, attack/3/:
  - wrong/ holds the wrong solution, laid out like attack/right/.
  - new/ holds one new test file, under the path where it would lie in the project. It fails on the wrong solution, and passes on every right one, not only on yours. So it tests what a user sees, uses no name that the report, the description or today's code doesn't give, and gives the same result on a slow and busy machine.
  - gap.json holds three texts: {"gap": "in one or two sentences, what a user would see go wrong", "words": "the words it goes against, copied exactly", "where": "the file with these words"}. If it worked before, "where" is "before", and "words" says what worked.

Hand in at most three gaps, the most harmful first, and only different ones. None is a good answer too. Don't hand in a gap that you aren't sure of.

A referee tries all of it: python3 -B REFEREE
Each gap has to hold there. If one doesn't, repair it or take its folder away.

At the end, say in a few lines what the tests let through, or what you tried if you found nothing.
```
