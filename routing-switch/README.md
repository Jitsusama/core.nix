# What a Model or Effort Change Costs a Live Session

The routing round asks whether a pi session should ever change its
model or its effort partway through. This is the part that measured
it: real dressed pi 1.5.2 sessions, driven over RPC, switched in place,
with every call's token counts read off the wire and priced. Nothing
here is read by any module. It is a record for the round.

## The Answer

Changing effort costs nothing, at any size, on Fable, Opus and Astra.

Changing model partway makes the new model write the whole context to
its cache once, and that one write is most of what a switch costs. It
is worth paying only when the session moves to a cheaper model and has
enough calls left to earn it back, and there are two moments when it
costs almost nothing: right after a compaction and after the cache has
gone cold. "Never switch" is right for every move up, every move to
Astra and every planned round trip through Opus or Astra. It is wrong
for a move down that lasts.

Work stayed right across every hand-over tested: ten times, on six
tasks, one model began and another finished, and every one passed its
hidden tests and broke nothing else. Every model also solves these tasks alone, so the
test shows that a hand-over breaks nothing, not that the second model
is as good on harder work.

## The Table

Dollars at the round's prices, per million tokens fresh, out, cache
read and cache write: Fable 6.72, 33.60, 0.168, 8.40; Opus 3.36,
16.80, 0.168, 4.20; Sonnet 5.5 1.26, 6.30, 0.063, 1.575; Haiku 0.084,
0.42, 0.008, 0.105; Astra 6.56, 32.80, 0.328, 8.20.

The cost of a change is the first call after it with the new model's
cache empty, less the same call read warm. "Pays back" counts calls on
the new model until the cheaper calls have earned the write back, for
an ordinary call: the context read, 1,450 tokens written and 550 out,
which is the median warm call of seven days of this machine's real
sessions.

| Change | At 45k | At 161k | At 315k | Pays back after |
|---|---|---|---|---|
| Stay on Fable, five prompts (ten calls) | 0.18 | 0.37 | 0.63 | |
| Stay on Opus, five prompts (ten calls) | 0.13 | 0.33 | 0.59 | |
| Effort high to medium to high | 0 | 0 | 0 | at once |
| Fable to Opus | 0.18 | 0.65 | 1.27 | 12, 42, 83 calls |
| Fable to Sonnet 5.5 | 0.07 | 0.24 | 0.48 | 2, 6, 8 calls |
| Fable to Haiku | 0.00 | 0.02 | 0.03 | at once |
| Fable to Astra | 0.23 | 0.84 | compacted first, 0.38 | 88 calls, never, see below |
| Opus to Fable | 0.38 | 1.33 | 2.60 | never |
| Opus to Sonnet 5.5 | 0.07 | 0.24 | 0.48 | 5, 9, 11 calls |
| Opus to Haiku | 0.00 | 0.02 | 0.03 | at once |
| Opus to Astra | 0.24 | 0.84 | compacted first, 0.38 | never |
| Back after ten calls away or fewer | 0.03 to 0.06 | 0.02 to 0.09 | 0.03 | |
| Back after eleven calls away or more | the whole write again | 1.09 (Fable) | 1.17 (Opus) | |

The same change and the five prompts after it, beside staying:

| From | To | At 45k | At 161k | At 315k |
|---|---|---|---|---|
| Fable | (stay) | 0.18 | 0.37 | 0.63 |
| Fable | Opus | 0.31 | 0.97 | 1.86 |
| Fable | Sonnet 5.5 | 0.12 | 0.37 | 0.70 |
| Fable | Haiku | 0.01 | 0.03 | 0.05 |
| Fable | Astra | 0.39 | 1.25 | 0.54, compacted |
| Opus | (stay) | 0.13 | 0.33 | 0.59 |
| Opus | Fable | 0.55 | 1.70 | 3.23 |
| Opus | Sonnet 5.5 | 0.12 | 0.37 | 0.70 |
| Opus | Haiku | 0.01 | 0.03 | 0.06 |
| Opus | Astra | 0.39 | 1.25 | 0.54, compacted |

A round trip, five prompts away and five back, over staying for the
same ten prompts:

| Trip | At 45k | At 161k | At 315k |
|---|---|---|---|
| Fable, Opus, Fable | +0.19 | +0.67 | cut short |
| Fable, Sonnet 5.5, Fable | 0.00 | +0.06 | cut short |
| Fable, Haiku, Fable | -0.10 | -0.25 | cut short |
| Fable, Astra, Fable | +0.26 | +0.94 | compacted |
| Opus, Fable, Opus | +0.45 | +1.40 | +2.67 |
| Opus, Sonnet 5.5, Opus | +0.01 | +0.06 | +0.14 |
| Opus, Haiku, Opus | -0.08 | -0.27 | +0.60, the return missed |
| Opus, Astra, Opus | +0.28 | +0.95 | compacted |

"Cut short" rows are the three Fable runs at 315k in which the
harness's own compaction fired before the return was over (see What
Else Happens at 315k). Their switch costs stand. Their returns were
not rerun.

For any other size the write is linear. Per 100k tokens of context a
switch costs 0.40 to Opus, 0.82 to Fable, 0.15 to Sonnet 5.5, 0.01 to
Haiku and 0.52 to Astra, which counts the same text as about two
thirds as many tokens. The full tables, with the measured figure
beside the cold one, are in `tables/`.

### Two Price Bases

pi asks Anthropic for a one-hour cache, and Anthropic's list price for
a one-hour write is twice fresh input, not the 1.25 times the round's
prices carry. At that rate every Anthropic write above is 1.6 times
dearer: Fable to Opus at 161k costs 1.06 and pays back after 56 calls,
Opus to Fable costs 2.14. `tables/switch-hour.md` has the whole table
on that basis. Astra's prices do not change.

### Payback Is Sensitive to What a Call Is

Fable and Opus read the cache at the same price, so a move from Fable
to Opus saves only on what a call writes and outputs: 1.5 cents an
ordinary call, whatever the context. That is why its payback grows
with the context, 26 calls for every 100k tokens. With each model's
own real median call instead (Fable 5.9 cents and Opus 3.6 cents at
150k) it is 28 calls at 161k, not 42. Sonnet 5.5 and Haiku read
cheaper too, so their payback barely grows.

## The Rule

A session keeps its model and changes effort freely. It changes model
only when one of these holds:

1. **It has just compacted, or just started.** The context is then
   about 45k to 60k, and the switch costs 0.07 to 0.31 at most. From
   Fable at 161k compacted to 60k, the next ten calls cost 0.33
   staying, 0.22 to 0.40 on Opus and 0.08 to 0.15 on Sonnet 5.5.
2. **Its cache is already cold.** After an idle longer than the cache
   lives, staying pays the full write too, so a move down costs less
   than staying (see After an Idle).
3. **It is moving down for the rest of the work and has the calls
   left.** To Haiku at once. To Sonnet 5.5 after about ten calls at
   any size. To Opus after 26 calls for every 100k tokens of context:
   12 at 45k, 42 at 161k, 83 at 315k.

It never moves up to Fable or across to Astra to save money: neither
pays back. It never plans to come back from Opus or Astra: the trip
costs one full write at best (+0.67 at 161k) and two when the stay
away passes ten calls. It never moves to Astra with more than about
200k tokens in context, because pi compacts it on the spot.

One round trip does save: an errand of under ten calls on Haiku and
back costs 0.25 less than staying on Fable at 161k, if Haiku can do
the errand.

## The Moments

### After a Compaction

A compaction through the harness read the context back from the
session's own cache and cost 0.09 at 161k and 0.12 at 315k, about 30
seconds. What is left is the tools and system prompt (45k) and a few
thousand tokens of summary and tail.

| After compacting Fable at | Ten calls staying | On Opus | On Sonnet 5.5 | On Astra |
|---|---|---|---|---|
| 161k (to 60k) | 0.33 | 0.22 to 0.40 | 0.08 to 0.15 | 0.27 to 0.50 |
| 315k (to 48k) | 0.21 | 0.15 to 0.33 | 0.05 to 0.12 | 0.18 to 0.41 |

The low figure is measured, with the other model already holding the
tools and system prompt in its cache from a sibling session. The high
one prices that head as written too. A real session shares only the
tools with other sessions (17k of the 45k), so it sits near the high
figure on Anthropic and at it on Astra, whose cache is keyed to the
session.

The summary is written by whichever model the session is on when the
compaction falls. In one run the harness compacted while the session
was on Haiku, so Haiku wrote the summary Fable then worked from.

### After an Idle

Anthropic keeps a cache entry for an hour from its last read. The
harness reads an idle session's cache again at 54 minutes to keep it,
for the model the session is on. Five first calls on Fable sessions of
80k to 90k:

| Case | Read | Wrote | Cost | With nothing shared |
|---|---|---|---|---|
| On Haiku 50 minutes, back to Fable | 86,286 | 3,697 | 0.05 | |
| On Haiku 70 minutes, back to Fable | 44,981 | 44,458 | 0.41 | 0.78 |
| Session gone 71 minutes, resumed on Fable | 44,981 | 35,900 | 0.33 | 0.70 |
| Session gone 71 minutes, resumed on Opus | 44,981 | 35,904 | 0.16 | 0.35 |
| Session gone 71 minutes, resumed on Astra | 0 | 52,702 of its tokens | 0.43 | 0.43 |

The 44,981 read in the cold rows is the tools and system prompt, warm
only because the rig's other sessions were sending the same ones. The
last column prices them as written, which is nearer what a real
session pays.

So once the cache is cold, staying on Fable pays the whole write, 0.87
for every 100k of context, and a move pays the new model's write in
its place: half as much on Opus, 0.13 on Sonnet 5.5 and under a cent
on Haiku by price, and 0.43 on Astra. This is the one moment a move to
Opus or Astra costs less than staying.

Cold comes sooner for a model the session has left. The warm follows
the model the session is on, so while the session sat on Haiku nothing
kept Fable's entry, and the return after 70 minutes wrote the
conversation again.

One run did not measure what it was meant to. A live session left idle
for 70 minutes was warmed at 54 minutes (the warm read 86,377 tokens
for 0.015), and its next call still wrote 41,968 (0.39). The head of
the request had changed across the idle: 27 tools in place of 26, and
the system prompt sent at the top of the request, 400 bytes shorter,
in place of inside the conversation. The warmed entry no longer
matched. Why the head changed is not traced.

### Coming Back

The old model's earlier turns are sent back to it byte for byte, so
its old cache entry still matches. Whether it is found depends on how
far back the provider looks. Anthropic checks about 20 content blocks
back from a cache marker, and the markers pi and the harness place
both sit at the end of the conversation.

| Stay away | Blocks added | Return read | Return wrote |
|---|---|---|---|
| 10 calls, Fable at 161k | 22 | 161,251 | 7,906 |
| 10 calls, Opus at 315k | 22 | 315,726 | 8,048 |
| 11 calls on Haiku, Opus at 315k | 25 | 44,981 | 279,150 |
| 16 calls on Haiku, Fable at 161k | 35 | 44,981 | 128,945 |
| 16 calls on Opus, Fable at 161k | 34 | 44,981 | 128,699 |

So a return is nearly free after ten calls away or fewer and costs the
whole context again after eleven or more: 1.09 for Fable at 161k, 1.17
for Opus at 315k. Time alone did not matter inside the hour: a return
after 50 minutes away read everything.

A marker on the end of the returning model's own last turn would make
every return within the cache's life read the old entry. The harness
already carries a spare marker for the end of the last answered
request. It follows the other model's requests while away.

### What Else Happens at 315k

Two things overtake a switch at this size.

Astra's window is 272k tokens in pi's catalogue, and pi compacts once
the context passes the window less the 64k this machine reserves. A
Claude session above about 208k therefore does not move to Astra: pi
compacts it first, on the spot, before Astra's first call. In both
runs 315k became 35k. The harness's cached summariser does not speak
that API, so pi's own wrote the summary from a clipped copy of the
conversation (14k tokens in, 1.3k out, 0.14, a 24 second wait). The
row is a forced compaction with a thin summary, not a switch.

The harness compacts on cost, not on the window: once the rent of the
context a compaction would drop has added up to what compacting costs.
It adds the rent up across models and prices the compaction at the
model the session is on (`extensions/compaction-workflow/index.ts`),
so a move down brings the compaction forward. The Fable session at
315k went 21 calls without one when it stayed. Moved to Haiku it was
compacted after 5 calls, to Sonnet 5.5 after 12 and to Opus after 14.
That is the dear order: the new model writes 315k and the harness
then drops most of it. Compacting first and switching after costs
0.12 and 0.19 for Opus in place of 1.27, and loses the same context
the harness was about to drop.

## What pi Does on a Switch

Read from pi 1.5.2's source and checked against the requests on the
wire.

- `AgentSession.setModel` (`dist/core/agent-session.js`) swaps the
  model on the agent, appends a `model_change` entry to the session
  file, which is never sent, re-applies the thinking level clamped to
  what the new model allows, and emits `model_select`. The system
  prompt and the tools are byte for byte the same before and after
  (79,006 bytes and 27 tools, 45k tokens together).
- `transformMessages` (pi-ai, `api/transform-messages`) rewrites the
  history for a model that did not write it. Assistant messages from
  another model lose their thinking blocks whole, signed and encrypted
  ones too, and their text signatures. Tool call ids are normalised.
  Errored and aborted assistant messages are left out, and a tool call
  with no result gets a synthetic one. A model's own earlier messages
  are untouched.
- To Anthropic, pi marks the last tool, the system prompt and the last
  user message for the cache, with a one-hour life. The request's
  effort is fixed at low and the real level travels as empty system
  markers inside the conversation, so an effort change appends a
  marker and rewrites nothing.
- To Astra, pi sends the session id as the cache key, a 30 minute
  cache life and the effort as an update item beside a fixed medium.
  Its cache is therefore never shared between sessions.
- Provider caches are kept per model. Nothing one model cached is read
  by another, which is the whole cost of a switch.
- The harness, on `model_select`, updates the status line and the
  budget, and stops idle cache warming until the next run settles.

## Does the Work Stay Right

Ten hand-overs: a task from the round's own set, begun by one model,
stopped after a set number of calls, the model changed in the live
session, and the second model told to carry on. Two controls stop
Haiku and Sonnet 5.5 the same way and let the same model carry on,
since the round has no solo runs of them. Scored by the round's
hidden tests.

| Task | First model, calls | Second model, calls | Context at the switch | Hidden tests | Cost before and after | The task on one model |
|---|---|---|---|---|---|---|
| h1 | Fable, 6 | Opus, 5 | 78k | 4 of 4 | 0.60 + 0.37 | Opus 15 calls, 0.68 |
| h2 | Fable, 8 | Astra, 26 | 75k | 3 of 3 | 0.82 + 1.42 | Astra 33 calls, 2.26 |
| h2 | Fable, 14 | Sonnet 5.5, 20 | 83k | 3 of 3 | 1.22 + 0.48 | |
| h3 | Fable, 8 | Haiku, 24 | 82k | 2 of 2 | 0.72 + 0.05 | Haiku 40 calls, 0.07 (control) |
| h4 | Fable, 8 | Sonnet 5.5, 17 | 86k | 15 of 15 | 0.75 + 0.45 | Sonnet 5.5 18 calls, 0.26 (control) |
| h4 | Fable, 16 | Opus, 8 | 102k | 15 of 15 | 1.42 + 0.90 | Opus 26 calls, 1.12 |
| x1 | Opus, 8 | Astra, 65 | 93k | 21 of 21 | 0.41 + 4.04 | Astra 41 calls, 3.15. Opus 88 calls, 4.40 |
| x1 | Fable, 39 | Opus, 18 | 201k | 21 of 21 | 4.03 + 1.76 | Opus 88 calls, 4.40. Fable 82 calls, 9.29 |
| x2 | Fable, 30 | Sonnet 5.5, 32 | 152k | 39 of 39 | 3.13 + 0.88 | Fable 57 calls, 6.52 |
| x2 | Astra, 8 | Fable, 22 | 107k | 39 of 39 | 0.74 + 4.02 | Astra 35 calls, 2.61. Fable 57 calls, 6.52 |

The context is what the second model's first call read and wrote, in
Claude's tokens. `tables/continuations.md` has the first call after
each switch, the tool errors and the files touched again.

What the table shows:

- Every hand-over solved its task and broke no other test, at context
  sizes from 75k to 201k at the switch.
- No provider refused a history another model wrote. Across the cost
  runs too, 277 calls made straight after a switch had one failure, a
  gateway time-out.
- The second model did not start over. Its first call was an edit or a
  short look at the tree, and it touched again few of the files the
  first had: one to four in every run but Haiku's, which touched six
  of eleven.
- A hand-over costs more than starting on the cheaper model and less
  than staying on the dearer one where both are known: the long task
  cost 5.79 handed from Fable to Opus at call 39, 4.40 on Opus alone
  and 9.29 on Fable alone. The other long task cost 4.01 handed from
  Fable to Sonnet 5.5 at call 30 and 6.52 on Fable alone. Handed up
  from Astra to Fable at call 8 it cost 4.76, against 2.61 on Astra
  alone.
- The one hand-over that cost more than either model alone was Opus
  to Astra: 4.45, against 3.15 and 4.40.
- Astra picking up Opus's work took 65 calls where Astra alone took
  41. Picking up Fable's on another task it took 26 against 33. One
  run each.

Haiku is the model that wandered. In a dressed session it took the
scripted prompt as outside the session's mission and tried to pass it
on, twice in 81 calls, and before the rig blocked outward tools it
started two real cells on another machine that way.

## How Thin This Is

- One run per cell of the table. The token counts are exact and repeat
  to within a few hundred tokens between sibling runs, so the costs are
  firm. The payback counts rest on what an ordinary call is.
- The contexts are synthetic: file heads read in turn until the size
  was reached, then five scripted prompts of one read each. Real turns
  write more unevenly.
- The 20 block lookback is seen at three sizes and five runs, with the
  edge between 22 and 25 blocks by this rig's count.
- One continuation per pairing, on tasks every model solves alone.
  Nothing here says the cheaper model is good enough for the rest of
  a given piece of work. That is the other parts' question.
- Effort on Astra was measured at one size (107k of its tokens).
- Sonnet 5.5 and Haiku have no solo runs in the round's set beyond the
  two controls here.
- Cost runs were started with machine load up to 60, since they build
  and test nothing. The continuations waited for load under 40.

## The Rig

Everything drives the real `pi` in RPC mode with the whole harness
loaded, on a private agent folder, session folder and state folder.

| File | What it does |
|---|---|
| `rig/pi-dressed.sh` | Starts pi as a session on this machine is started, apart from where it keeps its state |
| `rig/drive.py` | Runs one session through a script of steps: prompt, set model, set effort, compact, wait, copy |
| `rig/payload-log.ts` | Records the shape of every request: model, marks, hashes of the system prompt and tools |
| `rig/no-reach.ts` | Refuses tool calls that reach outside the run |
| `rig/arms.py`, `rig/arm.sh` | The script for each kind of run, from a trunk session of a given size |
| `rig/queue.py` | Runs a list of arms a few at once, holding on machine load |
| `rig/timing.sh` | The waits: back within the hour, back after it, idle with the session alive and gone |
| `rig/cont.py`, `rig/conts.sh` | One continuation: a task, two models, the call to stop at, then the round's scorer |
| `rig/final.py` | The switch table from the runs (`--hour` for the other price basis) |
| `rig/extras.py` | Effort, compaction and timing runs |
| `rig/contshow.py` | The continuation table |
| `rig/realturns.py` | What an ordinary call is, from this machine's session logs |
| `rig/spent.py` | What the measurement cost |

To run an arm again: `bash rig/arm.sh <name> <trunk.jsonl> <kind>
<model> [<other model>]`, then `python3 rig/final.py`. The paths at
the top of each script name this machine's scratch folder.

## Found Along the Way

- `mesh_sprout` reaches the node though the mesh is switched off for a
  run. Any rig that runs Haiku dressed needs a guard on outward tools.
- The round's prices carry cache writes at 1.25 times fresh input. pi
  asks for the one-hour cache, which lists at twice.
- The harness's spare cache marker does not help a return after a
  model change (see Coming Back).
- pi's catalogue has Astra's window at 272k. Moving a larger Claude
  session to it compacts with pi's clipped summariser, since the
  cached one declines that API.
- The harness's cost-based compaction can fire in the middle of a
  measurement near 320k. `PI_COMPACTION_FLOOR_TOKENS` would hold it
  off.
- That compaction adds rent up across models and prices itself at the
  model the session is on, so it fires soon after a move down, when
  the new model has just written the context. The summary is written
  by whichever model the session is on.
- The idle warm keeps warm only the model the session is on.
- A live session's request head changed across a 70 minute idle, so
  the warm the harness had paid for was lost (see After an Idle).
- `set_model` to Astra as the first command of a resumed session
  answered "Model not found". The same step 25 seconds after the
  start worked.
- The round's `model-dressed.sh` passes no `PI_CACHE_RETENTION`, so
  its runs had the five-minute cache, and it leaves kept requests in
  the machine's own compaction state folder.

## What It Cost

The rig made 1,623 model calls in 80 runs: 78.83 at the round's
prices, 99.91 with one-hour writes at twice fresh input and 123.33 as
pi's own catalogue counts them. The harness's compaction summaries in
those runs are not in that count, about a dozen calls of 0.09 to 0.14
each. The session that ran the work cost a further 30.32 by the
machine's spend ledger.
