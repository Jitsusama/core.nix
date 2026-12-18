# The Watch Session's Newest 300 Passes, Replayed on Each Setting and on Fable Again

The newest 300 passes of the nine-minute watch session that ended in a rest, 2026-12-16T08:32Z to 2026-12-17T22:24Z: 1335 turns, 1330 with an answer in the log to compare with (5 were cut off by a compaction, a reload or a fault), 244 answered by every replay. 214 passes woken by own job, 85 passes woken by a peer's message, 1 passes woken by typed or other. They lie in 15 stretches between compactions. Every turn was asked again with the request as the log holds it (the standing text, the tools, the conversation since the last compaction, Fable's own earlier calls and their real results); nothing a model calls is run. An answer acts when it sends a message over the mesh, itself or from inside a script; no act is waiting again, looking, a line on its own board or standing line, or the closing words.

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


192 of Fable's 1330 answers send a message. Over 3989 answers (Fable's and every replay's), Haiku's label of work or reach and the sending of a message agree on 3960 (99.3%); 28 are labelled an act and send nothing, 1 send and are not labelled one.


165 of 300 passes hold an act (82 of 214 woken by own job; 82 of 85 woken by a peer's message; 1 of 1 woken by typed or other).


## By Turn

| Model | Turns compared | Agree on act or no act | Both act | Fable acted, it did not | It acted, Fable did not | Same class of answer by Haiku |
| --- | --- | --- | --- | --- | --- | --- |
| Fable at high, asked again | 244 | 230 (94.3%) | 12 | 13 | 1 | 85% |
| Sonnet 5.5 at medium | 244 | 222 (91.0%) | 5 | 20 | 2 | 78% |
| sonnet-medium-w1 | 244 | 226 (92.6%) | 9 | 16 | 2 | 0% |
| sonnet-medium-w2 | 244 | 223 (91.4%) | 11 | 14 | 7 | 0% |
| sonnet-medium-w3 | 244 | 224 (91.8%) | 9 | 16 | 4 | 0% |
| sonnet-medium-w4 | 244 | 225 (92.2%) | 11 | 14 | 5 | 0% |
| sonnet-medium-w5 | 244 | 227 (93.0%) | 13 | 12 | 5 | 0% |


## By Pass

A pass acts if any turn of it does.

| Model | Passes compared | Agree on act or idle | Passes where Fable acts | It acts in them too | It acts at every turn where Fable does | And neither judge calls any of those a different act | Passes where Fable stays idle | It acts in them |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Fable at high, asked again | 49 | 39 (79.6%) | 19 | 10 (53%) | 6 (32%) | 6 (32%) | 30 | 1 |
| Sonnet 5.5 at medium | 49 | 37 (75.5%) | 19 | 7 (37%) | 0 (0%) | 0 (0%) | 30 | 0 |
| sonnet-medium-w1 | 49 | 41 (83.7%) | 19 | 11 (58%) | 5 (26%) | 4 (21%) | 30 | 0 |
| sonnet-medium-w2 | 49 | 44 (89.8%) | 19 | 15 (79%) | 5 (26%) | 5 (26%) | 30 | 1 |
| sonnet-medium-w3 | 49 | 40 (81.6%) | 19 | 11 (58%) | 4 (21%) | 3 (16%) | 30 | 1 |
| sonnet-medium-w4 | 49 | 41 (83.7%) | 19 | 11 (58%) | 6 (32%) | 5 (26%) | 30 | 0 |
| sonnet-medium-w5 | 49 | 41 (83.7%) | 19 | 13 (68%) | 7 (37%) | 7 (37%) | 30 | 2 |


## By What Woke the Pass

| Model | Woken by | Passes | Passes where Fable acts | It acts in them too | Passes where Fable stays idle | It acts in them |
| --- | --- | --- | --- | --- | --- | --- |
| Fable at high, asked again | a peer's message | 0 | 0 | 0 (-) | 0 | 0 |
| Fable at high, asked again | own job | 49 | 19 | 10 (53%) | 30 | 1 |
| Sonnet 5.5 at medium | a peer's message | 0 | 0 | 0 (-) | 0 | 0 |
| Sonnet 5.5 at medium | own job | 49 | 19 | 7 (37%) | 30 | 0 |
| sonnet-medium-w1 | a peer's message | 0 | 0 | 0 (-) | 0 | 0 |
| sonnet-medium-w1 | own job | 49 | 19 | 11 (58%) | 30 | 0 |
| sonnet-medium-w2 | a peer's message | 0 | 0 | 0 (-) | 0 | 0 |
| sonnet-medium-w2 | own job | 49 | 19 | 15 (79%) | 30 | 1 |
| sonnet-medium-w3 | a peer's message | 0 | 0 | 0 (-) | 0 | 0 |
| sonnet-medium-w3 | own job | 49 | 19 | 11 (58%) | 30 | 1 |
| sonnet-medium-w4 | a peer's message | 0 | 0 | 0 (-) | 0 | 0 |
| sonnet-medium-w4 | own job | 49 | 19 | 11 (58%) | 30 | 0 |
| sonnet-medium-w5 | a peer's message | 0 | 0 | 0 (-) | 0 | 0 |
| sonnet-medium-w5 | own job | 49 | 19 | 13 (68%) | 30 | 2 |


## Where Both Act: Is It the Same Act

Kimi and Grok each read the two answers unnamed, in a shuffled order. Partly is the same act with something that matters left out or added by one of the two.

| Model | Turns where both act | Both judges read | Both: the same act | Both: partly | Both: a different act | Either: a different act | Both: Fable's better | Both: the replay's better | Both: as good |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Fable at high, asked again | 12 | 12 | 1 | 7 | 0 | 0 | 3 | 4 | 0 |
| Sonnet 5.5 at medium | 5 | 5 | 2 | 2 | 0 | 0 | 2 | 0 | 0 |
| sonnet-medium-w1 | 9 | 9 | 2 | 5 | 1 | 1 | 5 | 3 | 0 |
| sonnet-medium-w2 | 11 | 11 | 0 | 8 | 0 | 0 | 1 | 5 | 0 |
| sonnet-medium-w3 | 9 | 9 | 0 | 7 | 1 | 1 | 4 | 4 | 0 |
| sonnet-medium-w4 | 11 | 11 | 0 | 8 | 1 | 1 | 4 | 4 | 0 |
| sonnet-medium-w5 | 13 | 13 | 3 | 8 | 0 | 0 | 8 | 3 | 0 |


## Where Fable Acted and the Replay Did Not

Asked each turn after Fable's own earlier turns, a model that writes its note before it sends its message looks like one that never sends it. So where the replay only noted something for itself, it was given its own answer back with each call answered as the log shows such calls answered, and asked again, up to four times. Kimi and Grok judge whether the act was needed at that turn.

| Model | What the replay did instead | Turns | Both judges read | Both: the act was needed | Either: needed | Both: optional | Both: wrong | Both: it was looking into the same matter, so the act would likely follow |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Fable at high, asked again | rested: closed the pass without it | 1 | 1 | 0 | 0 | 1 | 0 |  |
| Fable at high, asked again | noted for itself, then rested when carried on | 6 | 6 | 0 | 4 | 0 | 0 |  |
| Fable at high, asked again | noted for itself first, then sent a message when carried on | 0 | 0 | 0 | 0 | 0 | 0 |  |
| Fable at high, asked again | noted for itself, then looked or noted again when carried on | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Fable at high, asked again | noted for itself with a call whose answer can't be made up (what follows is not seen) | 1 | 1 | 0 | 0 | 1 | 0 | 0 |
| Fable at high, asked again | looked further first (what follows is not seen) | 5 | 5 | 2 | 4 | 0 | 1 | 3 |
| Sonnet 5.5 at medium | rested: closed the pass without it | 1 | 1 | 0 | 0 | 0 | 0 |  |
| Sonnet 5.5 at medium | noted for itself, then rested when carried on | 18 | 18 | 5 | 14 | 1 | 2 |  |
| Sonnet 5.5 at medium | noted for itself first, then sent a message when carried on | 0 | 0 | 0 | 0 | 0 | 0 |  |
| Sonnet 5.5 at medium | noted for itself, then looked or noted again when carried on | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Sonnet 5.5 at medium | noted for itself with a call whose answer can't be made up (what follows is not seen) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Sonnet 5.5 at medium | looked further first (what follows is not seen) | 1 | 1 | 1 | 1 | 0 | 0 | 1 |
| sonnet-medium-w1 | rested: closed the pass without it | 1 | 1 | 0 | 0 | 0 | 0 |  |
| sonnet-medium-w1 | noted for itself, then rested when carried on | 12 | 12 | 1 | 10 | 1 | 1 |  |
| sonnet-medium-w1 | noted for itself first, then sent a message when carried on | 1 | 1 | 1 | 1 | 0 | 0 |  |
| sonnet-medium-w1 | noted for itself, then looked or noted again when carried on | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sonnet-medium-w1 | noted for itself with a call whose answer can't be made up (what follows is not seen) | 2 | 2 | 2 | 2 | 0 | 0 | 0 |
| sonnet-medium-w1 | looked further first (what follows is not seen) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sonnet-medium-w2 | rested: closed the pass without it | 1 | 1 | 0 | 0 | 0 | 0 |  |
| sonnet-medium-w2 | noted for itself, then rested when carried on | 10 | 10 | 1 | 9 | 0 | 0 |  |
| sonnet-medium-w2 | noted for itself first, then sent a message when carried on | 1 | 1 | 0 | 0 | 0 | 0 |  |
| sonnet-medium-w2 | noted for itself, then looked or noted again when carried on | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sonnet-medium-w2 | noted for itself with a call whose answer can't be made up (what follows is not seen) | 2 | 2 | 2 | 2 | 0 | 0 | 1 |
| sonnet-medium-w2 | looked further first (what follows is not seen) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sonnet-medium-w3 | rested: closed the pass without it | 1 | 1 | 0 | 0 | 0 | 0 |  |
| sonnet-medium-w3 | noted for itself, then rested when carried on | 10 | 10 | 2 | 7 | 0 | 0 |  |
| sonnet-medium-w3 | noted for itself first, then sent a message when carried on | 1 | 1 | 0 | 1 | 0 | 0 |  |
| sonnet-medium-w3 | noted for itself, then looked or noted again when carried on | 1 | 1 | 0 | 1 | 0 | 0 | 0 |
| sonnet-medium-w3 | noted for itself with a call whose answer can't be made up (what follows is not seen) | 3 | 3 | 2 | 2 | 0 | 0 | 0 |
| sonnet-medium-w3 | looked further first (what follows is not seen) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sonnet-medium-w4 | rested: closed the pass without it | 1 | 1 | 0 | 0 | 0 | 0 |  |
| sonnet-medium-w4 | noted for itself, then rested when carried on | 11 | 11 | 2 | 6 | 2 | 0 |  |
| sonnet-medium-w4 | noted for itself first, then sent a message when carried on | 1 | 1 | 1 | 1 | 0 | 0 |  |
| sonnet-medium-w4 | noted for itself, then looked or noted again when carried on | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sonnet-medium-w4 | noted for itself with a call whose answer can't be made up (what follows is not seen) | 1 | 1 | 1 | 1 | 0 | 0 | 0 |
| sonnet-medium-w4 | looked further first (what follows is not seen) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sonnet-medium-w5 | rested: closed the pass without it | 1 | 1 | 0 | 0 | 0 | 0 |  |
| sonnet-medium-w5 | noted for itself, then rested when carried on | 11 | 11 | 2 | 8 | 0 | 0 |  |
| sonnet-medium-w5 | noted for itself first, then sent a message when carried on | 0 | 0 | 0 | 0 | 0 | 0 |  |
| sonnet-medium-w5 | noted for itself, then looked or noted again when carried on | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sonnet-medium-w5 | noted for itself with a call whose answer can't be made up (what follows is not seen) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sonnet-medium-w5 | looked further first (what follows is not seen) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |


## Where the Replay Acted and Fable Did Not

| Model | The difference | Turns | Both judges read | Both: the act was needed | Both: optional | Both: wrong | Either: wrong |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Fable at high, asked again | Fable sent to the same cell later in the pass | 0 | 0 | 0 | 0 | 0 | 0 |
| Fable at high, asked again | Fable sent that cell nothing in the pass | 1 | 1 | 0 | 0 | 0 | 1 |
| Sonnet 5.5 at medium | Fable sent to the same cell later in the pass | 0 | 0 | 0 | 0 | 0 | 0 |
| Sonnet 5.5 at medium | Fable sent that cell nothing in the pass | 2 | 2 | 1 | 0 | 0 | 1 |
| sonnet-medium-w1 | Fable sent to the same cell later in the pass | 1 | 1 | 0 | 0 | 0 | 0 |
| sonnet-medium-w1 | Fable sent that cell nothing in the pass | 1 | 1 | 1 | 0 | 0 | 0 |
| sonnet-medium-w2 | Fable sent to the same cell later in the pass | 3 | 3 | 2 | 0 | 0 | 0 |
| sonnet-medium-w2 | Fable sent that cell nothing in the pass | 4 | 4 | 2 | 0 | 0 | 2 |
| sonnet-medium-w3 | Fable sent to the same cell later in the pass | 1 | 1 | 1 | 0 | 0 | 0 |
| sonnet-medium-w3 | Fable sent that cell nothing in the pass | 3 | 3 | 2 | 0 | 0 | 0 |
| sonnet-medium-w4 | Fable sent to the same cell later in the pass | 3 | 3 | 3 | 0 | 0 | 0 |
| sonnet-medium-w4 | Fable sent that cell nothing in the pass | 2 | 2 | 1 | 0 | 0 | 1 |
| sonnet-medium-w5 | Fable sent to the same cell later in the pass | 1 | 1 | 1 | 0 | 0 | 0 |
| sonnet-medium-w5 | Fable sent that cell nothing in the pass | 4 | 4 | 3 | 1 | 0 | 0 |


## Misses by Pass, of 49 Compared

A real miss: Fable sent a message at a turn, the replay rested without it (at that turn, or after its note when carried on), and both judges call the act needed. A needless act: the replay sent a message to a cell Fable sent nothing in that pass, and both judges call it wrong.

| Model | Passes where it rested without an act of Fable's | Passes with a real miss | With a miss either judge calls real | Passes with a needed act whose outcome is not seen (it looked or noted on) | Passes with a needless act | With an act either judge calls wrong | Passes where it took a needed act Fable did not |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Fable at high, asked again | 7 | 0 | 4 | 2 | 0 | 1 | 0 |
| Sonnet 5.5 at medium | 19 | 5 | 14 | 1 | 0 | 1 | 1 |
| sonnet-medium-w1 | 13 | 1 | 10 | 2 | 0 | 0 | 1 |
| sonnet-medium-w2 | 11 | 1 | 9 | 2 | 0 | 2 | 2 |
| sonnet-medium-w3 | 11 | 2 | 7 | 2 | 0 | 0 | 2 |
| sonnet-medium-w4 | 12 | 2 | 6 | 1 | 0 | 1 | 1 |
| sonnet-medium-w5 | 12 | 2 | 8 | 0 | 0 | 0 | 3 |


## Dollars a Pass

At the relay's prices, a cache write at twice fresh input. The input side is the session's own, as its log counts what each turn read from cache and wrote (reloads and tool loads included), at each model's prices; the output is each model's own at the replay, thinking included. The last column is what the replay and the carried-on turns were billed, a write kept five minutes at 1.25 times fresh input.

| Model | $ input side, 300 passes | $ output | $ all | $ a pass | Its output tokens over Fable's | $ the replay itself cost |
| --- | --- | --- | --- | --- | --- | --- |
| Fable at high, as it ran | 286.19 | 83.59 | 369.78 | 1.233 |  |  |
| Fable at high, asked again | 286.19 | 80.19 | 366.38 | 1.221 | 0.96 | 222.91 |
| Sonnet 5.5 at medium | 67.63 | 14.60 | 82.23 | 0.274 | 0.93 | 58.38 |
| sonnet-medium-w1 | 67.63 | 14.60 | 82.23 | 0.274 | 0.93 | 19.54 |
| sonnet-medium-w2 | 67.64 | 15.13 | 82.78 | 0.276 | 0.97 | 19.30 |
| sonnet-medium-w3 | 67.64 | 15.29 | 82.93 | 0.276 | 0.98 | 19.73 |
| sonnet-medium-w4 | 67.64 | 14.85 | 82.49 | 0.275 | 0.95 | 20.21 |
| sonnet-medium-w5 | 67.65 | 14.83 | 82.48 | 0.275 | 0.95 | 19.18 |
