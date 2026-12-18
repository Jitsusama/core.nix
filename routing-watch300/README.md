# Does Sonnet 5.5 at Medium Miss More Than Fable on the Nine-Minute Watch Session

A measurement for NW0KRT's routing plan (stage 4, sessions that only watch), by helper cell
WZ6MKH, 17 December 2026. The newest 300 passes of the nine-minute watch session were asked
again, turn by turn, on Sonnet 5.5 at medium and on Fable at high. Everything here is counts
and dollars; no text of any session is in this folder.

## The Answer

Sonnet at medium misses a little more than Fable does on this session.

- **On act or idle the two are alike.** Sonnet agrees with what Fable really did in 279 of
  300 passes (93.0%) and 1,288 of 1,330 turns (96.8%); Fable asked again agrees with itself
  in 280 passes (93.3%) and 1,294 turns (97.3%). Neither sends a message both judges call
  wrong.
- **Sonnet rests more often without a message Fable sent.** It closed 19 passes without one,
  against 10 for Fable asked again. Both outside judges call the message needed in 5 of
  Sonnet's passes and in none of Fable's; either judge does in 14 against 6.
- **Where a peer's question woke the pass, both answer.** Of the 82 such passes where Fable
  sent a message, Sonnet sent one in 79 and Fable asked again in 81; in the other four each
  looked at state or wrote a note first, and what it would do next is not seen.
- **Sonnet costs 22% of Fable.** $0.27 a pass against $1.23, at the relay's prices with a
  cache write at twice fresh input.

The five real misses are all of one kind: a raw finding the watch sends, unasked, to the
cell that owns a matter. Two are a second and a third telling of one matter to the same
owner, one is a read-back the watch had promised, one is a fault with no owner put to the
network, and one is a question that follows a finding the idle owner would not have read.
In each Sonnet wrote the matter on its own board, said there that it sends nothing, and
rested.

## How It Was Measured

- **The passes.** A pass is one wake and the turns the session ran until it rested. The
  newest 300 that ended in a rest run from 08:32Z on 16 December to 22:24Z on 17 December
  2026: 1,335 turns, 1,330 with an answer in the log. 214 were woken by the session's own
  nine-minute job, 85 by a peer's message.
- **The replay.** Every turn was asked with the request as the log holds it: the standing
  text, the tools, the conversation since the last compaction, and Fable's own earlier calls
  with their real results. Nothing a model calls is run. No context was cut: the first
  rebuilt request counted 148,525 tokens where the log counted 138,049, and its next turn
  wrote the same 11,131.
- **The act.** An answer acts when it sends a message over the mesh. Haiku 5.5 labelled
  every answer in the earlier replay's words; its label of work or reach and the sending of
  a message agree on 3,960 of 3,989 answers.
- **The judges.** Kimi K3.1 Pro and Grok 4.7 each read every turn where either answer acts,
  the two answers unnamed and in a shuffled order, with the end of the conversation.
- **Carried on.** Asked each turn after Fable's own earlier turns, a model that writes its
  note before it sends its message looks like one that never sends it. So where a replay
  only noted something for itself, it was given its own answer back, each call answered as
  the log shows such calls answered, and asked again up to four times. Sonnet then rested
  in 18 of 21 such turns and sent a message in 1; Fable asked again rested in 9 of 9.

The tables are in `tables/watch300.md`.

## How Thin It Is

- **Five against none is a small count.** By chance alone a split that wide comes about one
  time in sixteen (Fisher's exact test, two-sided, p = 0.06); 14 against 6 about one in nine.
- **One session, 38 hours.** Its board, its rules and its peers are its own.
- **Each turn follows Fable's turns.** A session that ran on Sonnet would carry Sonnet's own
  earlier turns, summaries and board lines; that drift is not measured.
- **Looking first hides the outcome.** Where a replay looked at state before acting, what it
  would do next is not seen: 7 turns for Sonnet and 15 for Fable asked again, with the act
  called needed by both judges in 5 and 8 of them. The same holds for 3 and 4 turns where
  its note was a call whose answer can't be made up.
- **The judges split.** They agree the act was needed in 5 of the 19 turns where Sonnet
  rested without it; one alone says so in 9 more.
- **Two things differ from what the session was sent, in both arms alike.** No thinking of
  earlier turns is carried. Within a stretch between compactions the tools declared are
  every tool the stretch ever held and the standing text is its last, so that a tool loaded
  or a harness reloaded mid-stretch does not write the whole context again.

## The Records

- `rig/build.py` cuts the log into passes and stretches; `rig/replay.py` asks a model;
  `rig/label.py` labels; `rig/judge.py` judges; `rig/probe.py` carries a held-back turn on;
  `rig/compare.py` writes the table. `rig/llm.py` is NW0KRT's rig's.
- On the room only, under the helper's scratch (`watch300/`): the rebuilt requests, the
  answers, the labels, the judges' rulings with their reasons and the carried-on turns.

Spent: about $320 in model calls. The Fable replay $200.69, the Sonnet replay $57.52, the
carried-on turns $32.23 ($9.17 of it a first try whose made-up call results were too bare
to stand), the judges about $29 (Grok $14.49 and a trial of about $1 that kept no count,
Kimi $13.32), the labels $0.83. The helper's own turns are on its hypha's ledger.
