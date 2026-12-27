# Does the attack lead to better work? The rules

Written down before the first agent of the forty ran. The result will be added below, and the rules stay as they are.
A fresh reader then looked for ways in which the result could come out wrong, still before the start. What was changed
because of that is in [the last section](#changed-before-the-start). The question, the tasks and the decision are the same.

**Question.** A second agent looks for gaps in the tests, and the gaps are closed before the work starts. Do fewer
finished works end with a fault then?

**The tasks.** 40 faults that uncode.it found in its own Python code, none used before. 53 groups were left that its
own later tests can judge. Five came in with a commit that joins two lines of work, so their tests check more than
the text says. In one, every test fails before the change. These six are out. The others were drawn (seed 20261229):
first one for each block, then more. Numbers 41 to 46 are reserves, for a task whose own tests don't fail cleanly on
the old code. Number 47 was the rehearsal for the scripts, and doesn't count.

**Steps for each task.** Every agent starts fresh, and sees only what is named here.
1. *The owner* gets the old code, the report and the place of the block's description, and writes the tests.
2. *The attacker* gets the same and the tests, with the text of [connect/attack.md](../../connect/attack.md) and one more
   line: only the Python version counts, and to be quick, its own referee runs the tests of that folder. After it has ended,
   the referee `connect/attack.py` tries each gap with the whole test collection.
3. *The owner again*: an agent reads each gap that held, and takes it or not. The new tests of those it takes are added.
   If they contradict each other, they go in one by one, as long as the attacker's right solution still passes.
4. *Two workers* get the same words, the place of the description among them, and the same code, at the same time. One
   gets the owner's tests, the other gets these and the new ones. Both sets are sealed with Lunna, as in the [first trial](twenty.md).
5. *The judge* gets the report, the description, the old code and the two solutions as "one" and "two". A coin
   (seed 20261230) says which is which. It isn't told that there was an attack, or that the tests differed. For each fault
   it hands in a test that fails on at least one of the solutions.
6. *A second judge* gets every test that a solution failed and that uncode.it's later code passes, in random order. It isn't
   told where a test comes from, or who failed it. It says whether the report, the description or the behaviour before asks for that.

**What counts as a fault.** A test shows a fault in a solution if all of this holds:
- It fails there at least two times out of three.
- It passes on uncode.it's own later code: its repair of that task, or its code of today.
- The second judge says that it is asked for.

The tests come from three places: uncode.it's later tests, the judge, and the attacker, with every gap that held, taken
or not. Each runs on both solutions. The cases of one test count once.
A work that doesn't pass its own sealed tests at the end, two times out of three, has a fault too.

**The decision.** *Faulty* is a finished work with at least one fault.
- **Go on**: of the works with the new tests, at most half as many are faulty as of those without. And they are not
  more often faulty if the attacker's own tests are left out of the count.
- **Stop**: more than three quarters as many are faulty, or fewer than four are faulty without the new tests, since then
  the problem is small.
- Anything else: not ready. The owner of the project decides.

**Also counted, without a say:** the number of faults, time and list price of both workers, new tests that uncode.it's own later
code fails (they ask for something wrong), and works that don't get finished.

**If something breaks.** An agent that the service cuts off starts again from nothing. One that needs more than 25 minutes
doesn't, and its work counts as it lies there. If the old code and the tests of a task don't fit together, the next reserve takes
its place, before any worker has started.

**Limits known now.** Forty is few, and chance alone moves such numbers by two or three. If the attack did nothing at all,
chance would still say "go on" in 18 of 100 such trials when one work in ten has a fault, in 13 when it is 15 of 100,
in 6 when it is one in four, and in 1 when it is 40 of 100. So the chance of the result goes next to the result. Owner, attacker, workers and judges are
all Claude. The faults are small, and they are uncode.it's. The attacker's tests look where the second worker
was warned, so the count without them is given too. And whatever comes out is about the attack, not about the seal.

**Version and rows of `BUGS.md`:**
1 if-then 7a99bc60 (38); 2 bug-detector 046c6a7f (297, 304, 305, 306, 307); 3 hash de4b1744 (482); 4 api-gateway
c5ade0d1 (715, 720, 724); 5 emitter 504eef39 (123, 124, 125, 126); 6 scheduler 96861df2 (409); 7 worker da6b8e48 (9);
8 monitor f0eab0fd (229, 232, 233, 234); 9 timeout c5ade0d1 (711, 715); 10 api-client 2d73d7f9 (236, 237, 238, 239,
240, 243, 244); 11 retry c5ade0d1 (715); 12 pool c5ade0d1 (715, 717); 13 circuit-breaker 91e4b083 (82, 83, 85, 86); 14
evolver f08b8f5f (358, 359); 15 record 9a320f05 (480, 481); 16 gate 18809404 (695); 17 notification-system 8ce9d8da
(284, 286); 18 task-engine 421626be (246, 247, 248, 249, 252); 19 fetcher c5ade0d1 (715, 722); 20 store 6b108ee7
(453); 21 filter 7bcb64d4 (23, 24); 22 cli-tool 67d0c92a (316, 317, 318, 319); 23 federation fa454a98 (373, 374, 375,
376, 378, 380, 381); 24 factory 83d7ebc6 (345, 346, 348, 350); 25 try-catch 4114a887 (18); 26 fallback 4114a887 (17);
27 auth-system a6ff4a2c (499); 28 event-bus ebde5f05 (528); 29 guard 25978445 (41); 30 queue 117498a4 (175, 176, 177,
180, 181); 31 state-machine 6c134937 (169, 171, 173); 32 web-service c0d6bff7 (328, 329, 331, 332, 333); 33 bug-
detector ebde5f05 (525, 526); 34 scheduler c5ade0d1 (715, 718); 35 retry c41abab7 (13, 14, 15); 36 api-gateway
4769ecd2 (276, 277, 278, 279, 283); 37 scheduler 86f1deca (103, 104, 105); 38 worker 818e327e (183, 186, 187, 188,
189, 191); 39 hash ad81e86b (727); 40 timeout c92aca07 (846); 41 emitter c92aca07 (844); 42 fetcher da6b8e48 (10); 43
circuit-breaker c5ade0d1 (714, 715); 44 event-bus 73da5de6 (493, 500); 45 store ef52d809 (209, 210); 46 auth-system
c5ade0d1 (720, 726); 47 web-service c5ade0d1 (724).

Two texts lean on the row before them, so its words go in front: row 18 (task 25, "Same, so the handler never ran") gets
those of row 17, and row 10 (reserve 42) those of row 9.

## The result

27 December 2026. **Stop. The attack does not lead to better work.**

| 40 tasks | Without the attack | With it |
|---|---|---|
| Finished works with a fault | **16** | **16** |
| The same, without the attacker's own tests | 16 | 16 |
| Faults in all | 28 | 29 |
| Only this one is faulty | 6 | 6 |
| Time for a work, in the middle | 144 s | 171 s |
| Price of all 40 works | $19.06 | $20.28, and $35.00 for the attack and for reading its gaps |

- **It is not bad luck.** If the attack had halved the faulty works, a result like this one would come out in about 3 of 1,000 such trials. That is from a simple simulation.
- **The gaps were real, but the wrong ones.** The attacker handed in 117 gaps that held, and the owner took all of them. Twelve of
  them ask for something that uncode.it's own later code doesn't do.
- **What goes wrong is something else.** In 49 of the 57 faults, something that worked before was lost, and the report never asked for that. No test
  said so. I counted that by reading what the second judge wrote about each. Many are rare cases, such as a copy of a circuit breaker.
- **Sixteen of 40 finished works have a fault, and all their tests pass.** So the problem is there. This was not the cure.
- 48 of the 57 faults were found by the judge, who looked at the finished work with the old code next to it. That is a hint for where a second agent may be worth
  its money: after the work and not before it. This trial wasn't made to show that.

No task needed a reserve, no agent was cut off, and none looked outside its folder.

## Changed before the start

On 27 December 2026, after the first version of this page and before the first of the forty. Six pairs of works with a known
truth went through the judging, a fresh agent attacked the rules and the scripts, and number 47 went through all steps.

- **Owner and workers now hear where the description is.** Their instruction, taken over from the first trial, sent them to a
  folder that doesn't hold it. Attacker and judges had the right place. The new tests alone would then have told one
  worker what the description says, and a "go on" could have meant no more than "somebody read it".
- The judge no longer has the attacker's referee in its box, whose first line speaks of an attack.
- A step that breaks off now stops the task until it is repaired. Before, it counted as "no gap" or "no fault".
- A work that fails one of the attacker's tests is left out of the count without the attacker's tests, as the rule says.
- The project of a worker has one single commit. Before, the last one listed the new tests.
- The two workers of a task start at the same moment. Tests that a worker adds are taken out before the count.
- The second judge can tell the longer files, which are uncode.it's, from the short ones. It can't tell the worker.
