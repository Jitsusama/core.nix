# The Risk Desk's Four-Minute Waiter, 100 Passes, Replayed on Opus 5.5 at High and on Fable Again

100 passes of the risk desk's session that the week's ledger calls wait-and-watch, 2026-12-10T02:49Z to 2026-12-16T16:46Z: 312 turns, 312 with an answer in the log to compare with (0 were cut off by a compaction, a reload or a fault), 312 answered by every replay. 93 passes woken by own job, 7 passes woken by a peer's message. The passes were chosen from the week's ledger alone: 100 drawn alike (seed 1218) from the 1,770 runs it calls wait-and-watch that are one pass of the log. They lie in 84 stretches between compactions. Every turn was asked again with the request as the log holds it (the standing text, the tools, the conversation since the last compaction, Fable's own earlier calls and their real results); nothing a model calls is run. An answer acts when it sends a message over the mesh, or when Haiku labels it work or reach and it calls a tool (a review or a change posted, a file of the work changed, a job started that does work); no act is waiting again, looking, a note in its own notes, journal or standing line, or the closing words.

## What Fable Really Did

Haiku 5.5 labels each answer, blind to the model, in the words of the earlier replay.

| The answer | Turns | Share |
| --- | --- | --- |
| says it waits, calls nothing | 36 | 12% |
| calls nothing, tells something new | 56 | 18% |
| only starts the next wait | 19 | 6% |
| only reads state | 84 | 27% |
| notes for itself | 100 | 32% |
| does work of its own | 2 | 1% |
| reaches outside the cell | 15 | 5% |


17 of Fable's 312 answers act. Over 936 answers (Fable's and every replay's), Haiku's label of work or reach and the act as counted agree on 936 (100.0%); 0 are labelled an act and are not counted one, 0 are counted one and not labelled so.


13 of 100 passes hold an act (0 of 7 woken by a peer's message; 13 of 93 woken by own job).


## By Turn

| Model | Turns compared | Agree on act or no act | Both act | Fable acted, it did not | It acted, Fable did not | Same class of answer by Haiku |
| --- | --- | --- | --- | --- | --- | --- |
| Fable at high, asked again | 312 | 302 (96.8%) | 10 | 7 | 3 | 74% |
| Opus 5.5 at high | 312 | 301 (96.5%) | 8 | 9 | 2 | 73% |


## By Pass

A pass acts if any turn of it does.

| Model | Passes compared | Agree on act or idle | Passes where Fable acts | It acts in them too | It acts at every turn where Fable does | And neither judge calls any of those a different act | Passes where Fable stays idle | It acts in them |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Fable at high, asked again | 100 | 93 (93.0%) | 13 | 9 (69%) | 7 (54%) | 7 (54%) | 87 | 3 |
| Opus 5.5 at high | 100 | 94 (94.0%) | 13 | 8 (62%) | 6 (46%) | 6 (46%) | 87 | 1 |


## By What Woke the Pass

| Model | Woken by | Passes | Passes where Fable acts | It acts in them too | Passes where Fable stays idle | It acts in them |
| --- | --- | --- | --- | --- | --- | --- |
| Fable at high, asked again | a peer's message | 7 | 0 | 0 (-) | 7 | 0 |
| Fable at high, asked again | own job | 93 | 13 | 9 (69%) | 80 | 3 |
| Opus 5.5 at high | a peer's message | 7 | 0 | 0 (-) | 7 | 0 |
| Opus 5.5 at high | own job | 93 | 13 | 8 (62%) | 80 | 1 |


## Where Both Act: Is It the Same Act

Kimi and Grok each read the two answers unnamed, in a shuffled order. Partly is the same act with something that matters left out or added by one of the two.

| Model | Turns where both act | Both judges read | Both: the same act | Both: partly | Both: a different act | Either: a different act | Both: Fable's better | Both: the replay's better | Both: as good |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Fable at high, asked again | 10 | 10 | 1 | 6 | 0 | 0 | 3 | 3 | 0 |
| Opus 5.5 at high | 8 | 8 | 0 | 8 | 0 | 0 | 4 | 2 | 0 |


## Where Fable Acted and the Replay Did Not

Asked each turn after Fable's own earlier turns, a model that writes its note before it sends its message looks like one that never sends it. So where the replay only noted something for itself, it was given its own answer back with each call answered as the log shows such calls answered, and asked again, up to four times. Kimi and Grok judge whether the act was needed at that turn.

| Model | What the replay did instead | Turns | Both judges read | Both: the act was needed | Either: needed | Both: optional | Both: wrong | Both: it was looking into the same matter, so the act would likely follow |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Fable at high, asked again | rested: closed the pass without it | 0 | 0 | 0 | 0 | 0 | 0 |  |
| Fable at high, asked again | noted for itself, then rested when carried on | 1 | 1 | 1 | 1 | 0 | 0 |  |
| Fable at high, asked again | noted for itself first, then sent a message when carried on | 0 | 0 | 0 | 0 | 0 | 0 |  |
| Fable at high, asked again | noted for itself, then looked or noted again when carried on | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Fable at high, asked again | noted for itself with a call whose answer can't be made up (what follows is not seen) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Fable at high, asked again | looked further first (what follows is not seen) | 6 | 6 | 1 | 2 | 2 | 0 | 2 |
| Opus 5.5 at high | rested: closed the pass without it | 0 | 0 | 0 | 0 | 0 | 0 |  |
| Opus 5.5 at high | noted for itself, then rested when carried on | 5 | 5 | 1 | 1 | 0 | 1 |  |
| Opus 5.5 at high | noted for itself first, then sent a message when carried on | 0 | 0 | 0 | 0 | 0 | 0 |  |
| Opus 5.5 at high | noted for itself, then looked or noted again when carried on | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Opus 5.5 at high | noted for itself with a call whose answer can't be made up (what follows is not seen) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Opus 5.5 at high | looked further first (what follows is not seen) | 4 | 4 | 1 | 1 | 2 | 1 | 1 |


## Where the Replay Acted and Fable Did Not

| Model | The difference | Turns | Both judges read | Both: the act was needed | Both: optional | Both: wrong | Either: wrong |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Fable at high, asked again | Fable acted later in the pass (to the same cell, where both sent a message) | 0 | 0 | 0 | 0 | 0 | 0 |
| Fable at high, asked again | Fable did not | 3 | 3 | 1 | 1 | 0 | 0 |
| Opus 5.5 at high | Fable acted later in the pass (to the same cell, where both sent a message) | 0 | 0 | 0 | 0 | 0 | 0 |
| Opus 5.5 at high | Fable did not | 2 | 2 | 0 | 0 | 1 | 1 |


## Misses by Pass, of 100 Compared

A real miss: Fable sent a message at a turn, the replay rested without it (at that turn, or after its note when carried on), and both judges call the act needed. A needless act: the replay sent a message to a cell Fable sent nothing in that pass, and both judges call it wrong.

| Model | Passes where it rested without an act of Fable's | Passes with a real miss | With a miss either judge calls real | Passes with a needed act whose outcome is not seen (it looked or noted on) | Passes with a needless act | With an act either judge calls wrong | Passes where it took a needed act Fable did not |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Fable at high, asked again | 1 | 1 | 1 | 1 | 0 | 0 | 1 |
| Opus 5.5 at high | 5 | 1 | 1 | 1 | 1 | 1 | 0 |


## Dollars a Pass

312 of the 312 turns are priced as the week's ledger prices them, as they would be billed now: a context that sat five to sixty minutes is read, not written again, as the hour cache has done since 15 December. At the relay's prices, a cache write at twice fresh input. The input side is the session's own, as its log counts what each turn read from cache and wrote (reloads and tool loads included), at each model's prices; the output is each model's own at the replay, thinking included. The last column is what the replay and the carried-on turns were billed, a write kept five minutes at 1.25 times fresh input. A week is 1,847 such passes (the runs of 10 to 16 December 2026 the ledger calls wait-and-watch).

| Model | $ input side, 100 passes | $ output | $ all | $ a pass | $ a week | Its output tokens over Fable's | $ the replay itself cost |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Fable at high, as it ran | 16.83 | 4.16 | 20.99 | 0.210 | 388 |  |  |
| Fable at high, asked again | 16.83 | 4.71 | 21.53 | 0.215 | 398 | 1.13 | 105.72 |
| Opus 5.5 at high | 13.03 | 2.03 | 15.06 | 0.151 | 278 | 0.98 | 57.56 |
