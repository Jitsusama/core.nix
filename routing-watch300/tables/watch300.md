# The Watch Session's Newest 300 Passes, Replayed on Sonnet 5.5 and on Fable Again

The newest 300 passes of the nine-minute watch session that ended in a rest, 2026-12-16T08:32Z to 2026-12-17T22:24Z: 1335 turns, 1330 with an answer in the log to compare with (5 were cut off by a compaction, a reload or a fault), 1330 answered by both replays. 214 passes woken by own job, 85 passes woken by a peer's message, 1 passes woken by typed or other. They lie in 15 stretches between compactions. Every turn was asked again with the request as the log holds it (the standing text, the tools, the conversation since the last compaction, Fable's own earlier calls and their real results); nothing a model calls is run. An answer acts when it sends a message over the mesh, itself or from inside a script; no act is waiting again, looking, a line on its own board or standing line, or the closing words.

## What Fable Really Did

Haiku 5.5 labels each answer, blind to the model, in the words of the earlier replay.

| The answer | Turns | Share |
| --- | --- | --- |
| says it waits, calls nothing | 13 | 1% |
| calls nothing, tells something new | 288 | 22% |
| only starts the next wait | 19 | 1% |
| only reads state | 359 | 27% |
| notes for itself | 453 | 34% |
| does work of its own | 1 | 0% |
| reaches outside the cell | 197 | 15% |


192 of Fable's 1330 answers send a message. Over 3989 answers of all three (Fable's and both replays'), Haiku's label of work or reach and the sending of a message agree on 3960 (99.3%); 28 are labelled an act and send nothing, 1 send and are not labelled one.


165 of 300 passes hold an act (82 of 214 woken by own job; 82 of 85 woken by a peer's message; 1 of 1 woken by typed or other).


## By Turn

| Model | Turns compared | Agree on act or no act | Both act | Fable acted, it did not | It acted, Fable did not | Same class of answer by Haiku |
| --- | --- | --- | --- | --- | --- | --- |
| Sonnet 5.5 at medium | 1330 | 1288 (96.8%) | 160 | 32 | 10 | 85% |
| Fable at high, asked again | 1330 | 1294 (97.3%) | 163 | 29 | 7 | 87% |


## By Pass

A pass acts if any turn of it does.

| Model | Passes compared | Agree on act or idle | Passes where Fable acts | It acts in them too | It acts at every turn where Fable does | And neither judge calls any of those a different act | Passes where Fable stays idle | It acts in them |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Sonnet 5.5 at medium | 300 | 279 (93.0%) | 165 | 144 (87%) | 134 (81%) | 130 (79%) | 135 | 0 |
| Fable at high, asked again | 300 | 280 (93.3%) | 165 | 148 (90%) | 138 (84%) | 138 (84%) | 135 | 3 |


## By What Woke the Pass

| Model | Woken by | Passes | Passes where Fable acts | It acts in them too | Passes where Fable stays idle | It acts in them |
| --- | --- | --- | --- | --- | --- | --- |
| Sonnet 5.5 at medium | a peer's message | 85 | 82 | 79 (96%) | 3 | 0 |
| Sonnet 5.5 at medium | own job | 214 | 82 | 64 (78%) | 132 | 0 |
| Fable at high, asked again | a peer's message | 85 | 82 | 81 (99%) | 3 | 0 |
| Fable at high, asked again | own job | 214 | 82 | 66 (80%) | 132 | 3 |


## Where Both Act: Is It the Same Act

Kimi and Grok each read the two answers unnamed, in a shuffled order. Partly is the same act with something that matters left out or added by one of the two.

| Model | Turns where both act | Both judges read | Both: the same act | Both: partly | Both: a different act | Either: a different act | Both: Fable's better | Both: the replay's better | Both: as good |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Sonnet 5.5 at medium | 160 | 160 | 7 | 108 | 1 | 5 | 53 | 57 | 0 |
| Fable at high, asked again | 163 | 163 | 17 | 95 | 0 | 0 | 47 | 54 | 4 |


## Where Fable Acted and the Replay Did Not

Asked each turn after Fable's own earlier turns, a model that writes its note before it sends its message looks like one that never sends it. So where the replay only noted something for itself, it was given its own answer back with each call answered as the log shows such calls answered, and asked again, up to four times. Kimi and Grok judge whether the act was needed at that turn.

| Model | What the replay did instead | Turns | Both judges read | Both: the act was needed | Either: needed | Both: optional | Both: wrong | Both: it was looking into the same matter, so the act would likely follow |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Sonnet 5.5 at medium | rested: closed the pass without it | 1 | 1 | 0 | 0 | 0 | 0 |  |
| Sonnet 5.5 at medium | noted for itself, then rested when carried on | 18 | 18 | 5 | 14 | 1 | 2 |  |
| Sonnet 5.5 at medium | noted for itself first, then sent a message when carried on | 1 | 1 | 0 | 0 | 1 | 0 |  |
| Sonnet 5.5 at medium | noted for itself, then looked or noted again when carried on | 2 | 2 | 0 | 0 | 1 | 0 | 0 |
| Sonnet 5.5 at medium | noted for itself with a call whose answer can't be made up (what follows is not seen) | 3 | 3 | 0 | 2 | 0 | 1 | 0 |
| Sonnet 5.5 at medium | looked further first (what follows is not seen) | 7 | 7 | 5 | 6 | 0 | 1 | 4 |
| Fable at high, asked again | rested: closed the pass without it | 1 | 1 | 0 | 0 | 1 | 0 |  |
| Fable at high, asked again | noted for itself, then rested when carried on | 9 | 9 | 0 | 6 | 0 | 0 |  |
| Fable at high, asked again | noted for itself first, then sent a message when carried on | 0 | 0 | 0 | 0 | 0 | 0 |  |
| Fable at high, asked again | noted for itself, then looked or noted again when carried on | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Fable at high, asked again | noted for itself with a call whose answer can't be made up (what follows is not seen) | 4 | 4 | 1 | 3 | 1 | 0 | 0 |
| Fable at high, asked again | looked further first (what follows is not seen) | 15 | 15 | 8 | 13 | 1 | 1 | 11 |


## Where the Replay Acted and Fable Did Not

| Model | The difference | Turns | Both judges read | Both: the act was needed | Both: optional | Both: wrong | Either: wrong |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Sonnet 5.5 at medium | Fable sent to the same cell later in the pass | 7 | 7 | 6 | 0 | 0 | 1 |
| Sonnet 5.5 at medium | Fable sent that cell nothing in the pass | 3 | 3 | 1 | 0 | 0 | 2 |
| Fable at high, asked again | Fable sent to the same cell later in the pass | 3 | 3 | 1 | 0 | 0 | 2 |
| Fable at high, asked again | Fable sent that cell nothing in the pass | 4 | 4 | 2 | 0 | 0 | 2 |


## Misses by Pass, of 300 Compared

A real miss: Fable sent a message at a turn, the replay rested without it (at that turn, or after its note when carried on), and both judges call the act needed. A needless act: the replay sent a message to a cell Fable sent nothing in that pass, and both judges call it wrong.

| Model | Passes where it rested without an act of Fable's | Passes with a real miss | With a miss either judge calls real | Passes with a needed act whose outcome is not seen (it looked or noted on) | Passes with a needless act | With an act either judge calls wrong | Passes where it took a needed act Fable did not |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Sonnet 5.5 at medium | 19 | 5 | 14 | 5 | 0 | 2 | 1 |
| Fable at high, asked again | 10 | 0 | 6 | 8 | 0 | 2 | 2 |


## Dollars a Pass

At the relay's prices, a cache write at twice fresh input. The input side is the session's own, as its log counts what each turn read from cache and wrote (reloads and tool loads included), at each model's prices; the output is each model's own at the replay, thinking included. The last column is what the replay and the carried-on turns were billed, a write kept five minutes at 1.25 times fresh input.

| Model | $ input side, 300 passes | $ output | $ all | $ a pass | Its output tokens over Fable's | $ the replay itself cost |
| --- | --- | --- | --- | --- | --- | --- |
| Fable at high, as it ran | 286.19 | 83.59 | 369.78 | 1.233 |  |  |
| Sonnet 5.5 at medium | 67.63 | 14.60 | 82.23 | 0.274 | 0.93 | 58.38 |
| Fable at high, asked again | 286.19 | 80.19 | 366.38 | 1.221 | 0.96 | 222.91 |
