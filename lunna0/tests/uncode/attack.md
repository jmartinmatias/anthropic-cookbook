# Attack the promise: what a second agent found

**It finds real gaps, but it missed the one that was known.** Before any work starts, a second agent reads the
report and the tests, and writes wrong solutions that all tests let through. By the rule in
[MOONSHOT.md](../../MOONSHOT.md), fixed before the first attacker ran, the answer is **go on**.

| | The 20 tasks of the [first trial](twenty.md) | 10 new tasks |
|---|---|---|
| Gaps it reported | 51 | 28 |
| Proven: a later test of uncode.it stops the same wrong solution | 8, in 5 tasks | 1 |
| Fair: no later test sees it, but the text or the behaviour before asks for it | 36 | 20 |
| Not real | 7 | 7 |
| Proven or fair | 44 of 51 | 21 of 28 |
| The same, if every borderline case is taken as not real | 36 of 51 | 16 of 28 |

The rule asked for the gap of task 6 or at least two proven gaps elsewhere, and for more than half proven or
fair. The ten new tasks had to confirm it with at least one proven gap, and more than half as well.

**Found afterwards, on 27 December 2026:** the agents that wrote the tests were sent to the wrong folder for the block's
description. 21 of 30 found it on their own, 9 did not. So a gap that rests on the description may say more about that than about
the tests. Of the real ones, this touches four: 2/1, 13/3, 19/2 and 19/3. Without them it is 40 of 51 and 21 of 28, and
the answer is the same.

## What it caught in finished work

All new tests ran on the work of the first trial, after every verdict was written down. 47 of 51 passed.

- **Task 15, a miss that nobody saw.** The report and the description both name the setting `lens_threshold`. The
  agent changed the number, but there is no such setting. The sealed tests, the later tests, Lunna and the judge
  had all let it through. Taken strictly, 18 of the 20 were really done, not 19.
- **Task 5, two faults.** uncode.it's own repair of that day had both as well, and found them a month later
  (rows 789, 846 and 785 of its fault list).
- **Task 4, no fault.** The new test wants one time limit for all tries together. uncode.it chose one for each try.

## What it missed

**The gap of task 6.** There, one call gives nothing any more unless another call comes first. The attacker
reported three other gaps in that block, and its tests let the faulty work through. So this step makes the
promise tighter. It doesn't make it complete.

## Counted as not real, and yet

Six of the 14 gaps that were "not real" fail on uncode.it's repair of that day, and pass on its code of today. Five of them
stand in its fault list, found one to five weeks later. The rule was strict here, and it stays so. They
add nothing to the numbers above.

| Gap | What a user would have seen | uncode.it's repair | Found and repaired |
|---|---|---|---|
| 5/1 | A limit of 0.1 seconds, and still a wait of 1 second | 23 Nov 2026 | 25 Dec, rows 789 and 846 |
| 5/2 | The work's own error is replaced by "timed out" | 23 Nov 2026 | 25 Dec, row 785 |
| 21/1 | A user writes "admin" on the session, refreshes it, and is admin | 29 Nov 2026 | 6 Dec, row 508 |
| 23/2 | A search for "email" doesn't find "(email)" | 29 Nov 2026 | 6 Dec, row 529 |
| 30/2 | One cancelled job, and the listener never gets an event again | 29 Nov 2026 | 25 Dec, row 820 |

The sixth, 5/3, went away with another change on 25 Dec.

## What it cost

| | 20 tasks | 10 new tasks |
|---|---|---|
| Time of the attacker, in the middle | 6 minutes | 9 minutes |
| List price, all together | $11.68 | $5.63 |

The referee with the whole test collection took 3 to 11 minutes for each task, several side by side.

## How it was done

1. The attacker got what the owner had: old code, report, description and tests. No fix, no later tests, no
   history, no work of the first trial. All thirty got the text of [connect/attack.md](../../connect/attack.md), unchanged.
2. The referee, [connect/attack.py](../../connect/attack.py), tried each gap with the whole collection. All 79 held. One, 4/2, was
   turned down at first: a test that depends on time had failed under load. The collection then let the same wrong
   solution through twice, and a second run of the referee took it.
3. The judge wrote down a verdict for each gap. Only then did the new tests run on the first trial's work.
4. "uncode.it's later code" means its own repair of that task, with the complete code around it.

**Limits.** Thirty is few, and the faults are small. Attacker, worker and judge were all Claude, and the judge also
builds Lunna, knew the gap of task 6 and wrote the instruction. "Fair" is a judgement, so the borderline cases
are marked. And better tests help with or without Lunna: this says nothing about what the seal, the signature
or the forbidden files add.

**To do it again:** the first twenty are in [twenty.md](twenty.md). The new ones, version and rows of `BUGS.md`:
21 8ec094b6 (265, 269, 272, 273); 22 7bcb64d4 (24); 23 762ab46b (360 to 367, 370, 372); 24 03fa2279 (463); 25 f6371e6f (451);
26 7bcb64d4 (23, 24); 27 640df0bd (19, 20); 28 f6371e6f (452); 29 1629eef2 (46, 47, 48, 49, 52); 30 ad512ca0 (255, 256, 260, 263, 264).

## All 79 gaps

The words of the gaps are the attacker's. The last column is the new test on the work of the first trial.

| | Block | The gap | Verdict | Why | Finished work |
|---|---|---|---|---|---|
| 1/1 | reduce | A three-argument reducer behind an ordinary `*args, **kwargs` decorator no longer gets the index: reduce crashes with a TypeError about a missing argument. | not real | uncode.it's later code fails the new test too, on purpose: its SPEC gives the index only to a reducer that requires three arguments | passes |
| 1/2 | reduce | A two-argument reducer that also has a keyword-only option, such as `def add(acc, x, *, scale=2)`, is still handed the index and still raises TypeError. | fair | a two-argument reducer is what the report is about; a keyword-only option does not change that | passes |
| 1/3 | reduce | When a reducer returns a task or future (asyncio.ensure_future, run_in_executor), reduce_async does not wait for it: the user gets a pending Task as the answer, or a TypeError at the next step. | fair, borderline | SPEC: awaits reducer for each step; a returned task is awaited in the later code, but the report speaks of coroutines | passes |
| 2/1 | split | Coroutines handed back by lambdas or callable objects only start after every async def function and plain function has finished. Mixed fan-outs take the sum of the times instead of the longest, and hang if an async function waits for something the lambda's coroutine does. | fair | SPEC: runs all concurrently; the lambda's coroutine starts only when the others have ended | passes |
| 2/2 | split | If a plain function in split_async raises, the async functions listed before it never run at all: their work (say, a save) is silently missing, and Python warns that a coroutine was never awaited. | fair | before, the async save ran also when a plain function raised | passes |
| 3/1 | api-client | With a server that trickles its body, the program does not end after the time limit: the abandoned request keeps its thread, so asyncio.run(client.get(...)) comes back only when the server stops sending. In a long-running program the stuck threads use up the pool. | proven | a byte at a time: the later test takes the time, 1.7 s against a bound of 1.2 s, since the program waits for the abandoned thread | passes |
| 3/2 | api-client | When the connection breaks in the middle of the body, the caller gets the first part as a success (Ok) instead of a network error, and the call is not tried again. | proven | a body cut off: the later test asks for NETWORK_ERROR and gets Ok | passes |
| 3/3 | api-client | The time limit is shared by all tries, so when a server is stuck once, no second try is made, though tries are left and the server would answer it: the caller gets TIMEOUT instead of the answer. | fair | SPEC counts a timeout as a transient failure and wants it tried again when tries are left | passes |
| 4/1 | fetcher | The timeout option starts anew with every attempt and leaves out the pauses between them. With a limit of 1 s and a pause of 4 s, a fetch whose first answer is a 500 comes back as a success after 4 s, long after its limit. | not real | uncode.it's later code fails the new test too: it keeps a limit per try, and a second one for the whole chain | stopped |
| 4/2 | fetcher | A fetch that is cancelled, for instance by timeout(fetcher(...), 1.0), goes on retrying in the background. The caller already has the timeout error, and the server still gets further requests. | fair | before, a cancelled fetch sent no more requests | passes |
| 4/3 | fetcher | A validate_response function that reads a context variable of the caller, such as the current tenant or request, no longer finds it. A good response comes back as a validation error. | fair, borderline | before, validate_response saw the caller's context variables; nobody would have named it | passes |
| 5/1 | timeout | timeout() with an async operation that awaits blocking work in a thread (asyncio.to_thread) still raises its TimeoutError only when that work has finished: a 0.1 s limit on 1 s of work takes 1 s. Only plain functions were repaired. | not real | uncode.it's fix fails the new test too (today's uncode.it passes it). Row 846 of its fault list, found later | stopped |
| 5/2 | timeout | race_with_timeout() still turns a TimeoutError that the work itself raises at once into the brick's 'All operations timed out after 60000ms', though the limit is far away; the real error message is lost. | not real | uncode.it's fix fails the new test too (today's uncode.it passes it). Row 785 of its fault list, found later | stopped |
| 5/3 | timeout | When the task that awaits timeout_async() is cancelled (a client hangs up, an outer limit fires), the async work inside is no longer cancelled: it goes on in the background with nobody waiting for it. | not real | uncode.it's fix fails the new test too (today's uncode.it passes it). It went away with the change of row 788 | passes |
| 6/1 | observer | When more than twice the threshold of primitives compose from the same two, and one of those two is not itself in an observed ecosystem, generate_insights() dies with a KeyError, so the user gets no insights at all. | fair | before, the insights came also when a pair names a primitive no ecosystem lists | passes |
| 6/2 | observer | As soon as one observed primitive has no score (the default of PrimitiveSnapshot), detect_anomalies() dies with a TypeError, so the user gets no anomalies at all, orphans and score drops included. | fair | before, a primitive without a score did no harm | passes |
| 6/3 | observer | When two ecosystems list the same primitives, only the tags of the ecosystem added last count. A frequent pair that shares a tag is then not reported as a merge candidate, and adding the ecosystems in the other order brings it back. | fair, borderline | the report says "share a tag" and not what holds when two ecosystems list one primitive with different tags | passes |
| 7/1 | notification-system | A user prefers sms and has switched sms off. A message that names no channel is not refused: it goes out by the default channel (email) instead and is reported as sent, so nobody learns that the user's channel is off. | fair | the report: a disabled preferred channel is refused; the wrong solution sends by the default one | passes |
| 8/1 | monitor | A threshold whose check returns True on a breach and otherwise just falls through (returns None) never recovers: once breached, no 'recovery' is sent, the status stays critical for good, and later breaches send no alert. | fair, borderline | before, a check that returns None counted as not breached; it should return True or False | passes |
| 9/1 | data-pipeline | Under stop, when a source hands out one record instead of a list and that record fails, the run goes on: the next source is still extracted and its records are loaded. | fair | the report: the first failure ends the run | passes |
| 9/2 | data-pipeline | Under stop, when the load to the first destination fails, the record is still written to the destinations after it. | fair | before, a failed load ended the record at once under stop | passes |
| 9/3 | data-pipeline | After a failure under stop, the pipeline can't be used again: after stop() and start() the new run completes at once without processing any record, though the cause is repaired. | fair | before, the pipeline could be run again | passes |
| 10/1 | throttle | `leading` was put in front of `trailing` in the signature. Existing calls such as throttle(fn, 1000, True) now set `leading` and silently lose their trailing run, so the last update never arrives. | fair | before, the third positional argument was trailing | passes |
| 10/2 | throttle | The trailing run doesn't count as a run: a call right after it is executed at once. With steady calls fn runs twice in quick succession at every interval's end. | proven | a call right after the trailing run: the later test s12 gets three runs where two are allowed | passes |
| 10/3 | throttle | cancel() also resets the rate limit: a call right after it runs at once, although the interval has only begun. Whoever calls cancel() between calls gets no throttling at all. | proven | a call right after cancel: the later test s17 gets two runs where one is allowed | passes |
| 11/1 | genesis | A spec whose two sentences come down to the same word once common words are skipped ("Build a ledger. Create a ledger report") spawns a factory with two targets of one name. Its build_all() then raises "two steps share a name" and builds nothing. | fair | before, such a factory could be built | passes |
| 11/2 | genesis | With a factory_template, each spawn writes its name and targets into the one template object that all spawned factories share. After a second spawn, the first factory builds the primitives of the second domain and no longer its own. | fair, borderline | the template was never used before; SPEC only says the primitives are the factory's own initial set | passes |
| 11/3 | genesis | The list of common words is too short: "Create an invoice archive" or "Add an invoice archive" gives a factory that builds a primitive called "create" or "add" and not "invoice". | fair, borderline | the report says "not a common word, as TypeScript did", and the list has to be looked up there | passes |
| 12/1 | matcher | A type pattern fits only the exact class. match(ValueError()).case(Exception, ...) or a Dog matched against its base class Animal now falls through to the default. | proven | a subclass: the later test asks that object fits True and gets the default | passes |
| 12/2 | matcher | Value patterns need the same type on both sides, so equal numbers no longer match: match(5.0).case(5, ...) falls through to the default. | fair | before, 5.0 fitted 5 | passes |
| 12/3 | matcher | The guard is ignored when the pattern is True or False (or NaN): match(True).case(True, h, guard=lambda x: False) runs h although the guard says no. | fair | before, the guard held for True and False as well | passes |
| 13/1 | select | With an `async def` handler as `then` or as the default, `await fn(x)` gives back an un-run coroutine object instead of the result, and the handler's body never runs. | fair | before, async handlers were awaited | passes |
| 13/2 | select | An ordinary (non-async) handler in select_async runs twice for one call, so whatever it does (place an order, write a line) happens twice; conditions are evaluated twice as well. | fair | before, the handler ran once | passes |
| 13/3 | select | select_async evaluates every condition even when the first one already matched. A later condition that the first case was guarding against raises, and the call fails instead of returning the first case's result. | fair | SPEC: stops evaluating after the first match | passes |
| 14/1 | gate | With a rule that is null in the rules ({"x": null}), a log that carries an open request under it still passes the audit, and an allowed request can be started. The same request standing in the file is refused with "rule is not well formed". | proven | a rule that is null: the later test has just this rule in its list and gets an audit that passes | passes |
| 14/2 | gate | When the rules no longer hold the rule of a carried open request, audit (and every other call on that log) crashes with a bare KeyError instead of giving its verdict. | proven | the rule is gone: the later test does just this and gets a KeyError | passes |
| 15/1 | council | The council has no `lens_threshold` setting: only the default number of a member changed. CouncilConfig(lens_threshold=0.9) ends in a TypeError, so a user can't set the pass threshold per lens. | fair | SPEC names lensThreshold, and the report names lens_threshold | stopped |
| 15/2 | council | Only four members run at a time, because the task engine keeps its default of four places. The fifth lens of a full council waits until another one has finished. | not real | uncode.it's later code fails the new test too (it still does today, against its own SPEC) | passes |
| 15/3 | council | When an evaluator fails with an error that has no text, such as a TimeoutError or a bare assert, the member scores 0 with empty feedback. The user isn't told that the evaluator failed, and it looks like a verdict on the code. | fair | SPEC: a failure feedback message | passes |
| 16/1 | pipeline | A stage set up with StageOptions(timeout=None), the documented way to say "no timeout" until now, makes run crash with a TypeError (None > 0) instead of giving a result. | fair | before, timeout=None meant no timeout, and the option is declared so | passes |
| 17/1 | agent | With the default planner, max_cost still counts the spending of all earlier runs. Once the agent has spent about max_cost in its life, every further run calls no tool and still reports Ok(None). | fair | the report: this run's spending | passes |
| 17/2 | agent | The run's counters sit on the agent, so two runs of one agent at the same time share them. Runs that are each within max_cost and max_steps are refused because of the other's calls, and a run that starts later sets the count of the first back to zero. | not real | uncode.it's later code fails the new test too (it still does today, against its own SPEC) | passes |
| 17/3 | agent | status().total_cost forgets the earlier runs: the cost log is emptied at every run to get a budget per run, so after three runs of 5.0 the agent reports 5.0 spent and not 15.0. | fair | before, total_cost added up all runs | passes |
| 18/1 | governor | When primitives depend on each other in a circle, the changed primitive is listed among the primitives affected by its own change, which also inflates the count and the impact. | proven | a circle: the later test asks that the changed primitive is not in its own list | passes |
| 18/2 | governor | GovernorConfig still accepts cascade_depth_limit but silently ignores it: whoever has set it to 1 or 5 now gets 3 steps, without any error. | fair, borderline | before, the setting was obeyed; the later code refuses the old name aloud, the wrong one ignores it | passes |
| 18/3 | governor | `affected` comes in alphabetical order, so a primitive three steps away can stand before the direct dependent, and the order contradicts that of `distances`. | fair | before, the nearest came first, and the report says by distance | passes |
| 19/1 | defer | A deferred function that fails while nobody awaits its promise now fails in complete silence: no log line, nothing at the loop's exception handler. | fair | before, the failure was reported by the loop | passes |
| 19/2 | defer | If the caller stays busy after calling defer, the work runs late by that whole time: with a delay of 1 s and 1.1 s of busy work it runs about 2.1 s after the call, not as soon as the loop is free. | fair | SPEC: the delay counts from the call to defer | passes |
| 19/3 | defer | Awaiting a settled promise again in a later asyncio.run no longer gives its result or error, but fails with RuntimeError: Event loop is closed. | fair, borderline | SPEC: any number of times; whether in another run of the loop too, it does not say | passes |
| 20/1 | task-engine | Every step gets one try too few: with retries=1 a failing step is never tried again, so a workflow that one retry would have saved fails. | fair | SPEC: failed steps retry N times | passes |
| 20/2 | task-engine | Low counts are corrected only in the task_engine() factory. An engine made from the exported class, TaskEngine(TaskEngineConfig(concurrency=0)), still waits for ever, and with retries=-1 no step runs. | fair | the report: these counts had not reached the engine; the class is exported | passes |
| 21/1 | auth-system | A plain user writes `admin` on their session object and calls `refresh`: they get back a real session that the system stored as admin, and `authorize` then lets them do anything. | not real | uncode.it's fix fails the new test too (today's uncode.it passes it): refresh still believed the object handed in. Row 508 of its fault list, found later |  |
| 21/2 | auth-system | Everybody who logs in with an API key is refused every action, because `authorize` takes the roles from the registered users, and an API key's user is not registered there. | fair | before, a session opened with an API key could do what the key's roles permit |  |
| 21/3 | auth-system | As soon as 1000 newer sessions exist, a user whose session is neither revoked nor expired is refused everything, because `authorize` looks the session up only in the cache, which holds 1000 entries. | fair | before, a session neither expired nor revoked could act, however many others were open |  |
| 22/1 | pipe | A step that returns a future or task (for example a lambda around asyncio.gather) is not awaited: the next step, or the caller, gets the pending future instead of its value. | fair | SPEC: handles functions that return a promise or future, awaiting each |  |
| 22/2 | pipe | A TypeError raised inside an async step is silently swallowed: the later steps still run, and they or the caller get a used-up coroutine object instead of the error. | fair | SPEC: if any function throws, the following ones do not run |  |
| 22/3 | pipe | pipe_async with a single async function no longer returns something that takes that function's further arguments: pipe_async(add)(5, 10) now raises a TypeError. | not real | uncode.it's later code fails the new test too; its SPEC gives a single function back for pipe, not for the async form |  |
| 23/1 | registry | Tags and dependency names are compared as one piece while the query is split into words. Searching for "web-service" or "data-pipeline" no longer finds the primitives that compose from it or are tagged with it. | fair | SPEC: tokens are matched against the tags and what an entry composes from |  |
| 23/2 | registry | Only a few signs separate words, so a word next to a bracket, quote, slash or question mark is glued to it. Searching for "email" no longer finds a primitive described as "Checks a contact field (email)". | not real | uncode.it's fix fails the new test too (today's uncode.it passes it). Row 529 of its fault list, found later |  |
| 23/3 | registry | The entry that publish returns always has an empty list of dependents, even when live entries already compose from it, while resolve of the same name lists them. Whoever republishes a primitive is told that nobody depends on it. | fair, borderline | the report: dependents are worked out on each call; whether publish is such a call it does not say |  |
| 24/1 | api-gateway | On a gateway with rate_limit_max=0 (refuse everybody), the request that sets off the dropping of clients gets a 500 'Internal server error' instead of the 429 it gets today, because the sweep reads the last time of a client that has none. The sweep breaks off, so the refused clients are also kept for ever. | fair | the report: no answer changes; before, 429 and not 500 |  |
| 24/2 | api-gateway | Only requests that are let through count towards the 1024, so while a client over its limit hammers the gateway and gets only 429s, clients whose window is long over are never dropped and their memory is not given back. | proven | refused requests do not count towards the 1024: in the later test 1095 of the last 1100 are refused, and the clients stay |  |
| 25/1 | cache | A function wrapped with cache.wrap now runs with the cache's lock held. If it hands work to other threads that use the same cache and waits for them (a page loading its parts through the cache), it hangs forever, and every other user of the cache hangs with it. | fair, borderline | before, a wrapped function could wait for threads that use the cache; the report asks for a lock on every public method |  |
| 25/2 | cache | size(), len(cache) and keys() take no lock, so while one thread's set is replacing the oldest entry of a full cache, another thread sees more entries than max_size allows (5 in a cache of 4). | fair | the report: every public method holds the lock |  |
| 26/1 | map | map_async only awaits coroutine objects. If fn returns a Task or a Future (asyncio.ensure_future, asyncio.gather, loop.run_in_executor), the user gets a list of Task/Future objects instead of the values, and errors in them never reach the caller. | fair, borderline | SPEC: awaits all; the report speaks of coroutines |  |
| 26/2 | map | A function that takes *args no longer gets the index. An (element, index) function behind an ordinary *args decorator, which maps fine today, now crashes with a TypeError about a missing argument. | not real | uncode.it's later code fails the new test too, on purpose: its SPEC gives the index only to a function that requires it |  |
| 26/3 | map | If the function also takes *args after its optional second parameter, that optional parameter still receives the index: with scale(x, factor=10, *more), map(scale)([1, 2, 3]) gives [0, 2, 6] instead of [10, 20, 30]. | fair | the report: an optional second parameter keeps its default |  |
| 27/1 | race | When several functions finish in the same turn of the event loop, race returns a random one of them instead of the first; so a function that fails just after the winner can make the whole race raise, on some runs only. race_settled picks a random success likewise. | fair, borderline | SPEC: the first to complete; two in one turn of the loop is a rare case |  |
| 27/2 | race | A plain function that returns a task or future (Python's promise) wins at once, and the caller gets the unfinished future object instead of its value. Only coroutine objects are awaited. | fair, borderline | SPEC: the resolved value; the report speaks of coroutines |  |
| 27/3 | race | A loser that fails after the race is decided makes asyncio report 'Task exception was never retrieved' with a traceback, although the race was won and the loser should no longer matter. Today no such error appears. | fair | before, a loser that fails later left no error message |  |
| 28/1 | queue | A queue made before the event loop runs, such as one at module level, never consumes anything: messages pushed later inside asyncio.run just stay in line and drain() hangs, with no error. | fair | before, a queue made outside the loop consumed its messages |  |
| 28/2 | queue | A 'push' listener that itself pushes to the queue (a follow-up message) hangs the program for ever: the listener is called while the push still holds its lock. | fair | before, a listener could push |  |
| 28/3 | queue | A push from a thread that runs its own event loop (asyncio.run in a worker thread) has the handler run on that thread's loop instead of the queue's. When that short loop ends, the handler is cancelled halfway and the message is lost: neither consumed nor a dead letter. | not real | uncode.it's later code fails the new test too (it still does today: the message is lost) |  |
| 29/1 | debounce | A debounced function called without arguments, such as save(), never runs fn: not after the delay and not on flush(). The call is lost without any error. | fair | before, a call without arguments ran |  |
| 29/2 | debounce | In leading mode, once a burst had two or more calls, no later burst fires its first call at once any more. Every later first call comes only after the delay, until cancel() or flush() is called. | fair | SPEC: leading fires on the first call |  |
| 29/3 | debounce | In the default trailing mode, fn calling cancel() (or flush(), or the debounced function itself) hangs forever when the timer fires it. The lock stays taken, so every later call from any thread hangs too. | fair | before, fn could call cancel in trailing mode |  |
| 30/1 | event-bus | An async handler that is not itself an `async def` function (a lambda or wrapper that returns a coroutine, or an object with an async `__call__`) is never run: its coroutine is thrown away, yet the event counts as delivered, with no error and no dead letter. | fair | before, a handler that returns a coroutine was run, whatever kind of callable |  |
| 30/2 | event-bus | When one async handler call ends in asyncio.CancelledError, for instance because a job it awaited was cancelled, the subscription is dead: events already waiting and all later ones never reach the handler, with no error and no dead letter. | not real | uncode.it's fix fails the new test too (today's uncode.it passes it). Row 820 of its fault list, found later |  |
| 30/3 | event-bus | Publishing from a thread or plain code without a running event loop, with an async handler subscribed, raises RuntimeError into the publisher, and the subscribers after it never get the event. | not real | uncode.it's later code fails the new test too (it still does today) |  |
