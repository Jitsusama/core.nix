# Handing Work Over: What It Costs and When It Pays

The "handoff" part of NW0KRT's routing round, by helper cell KXAU3U, 17 December 2026.
Measured on a work room with pi 1.5.2 and the harness at core.nix `45472c02`: 290 marked
runs, each a real session or call, priced from its own token counts at the lend's prices.

## The Answer

A Fable session that has a piece of work another model can do should hand it, before it
starts on it, to a **bare delegate**: one isolated pi process with seven tools and none
of the harness's dressing. It should **pass the person's ask on word for word** with the
folder and one line saying what it wants back, and write no brief. For a cause, a
question about code and a configuration change that cost between an eighth and two
fifths of doing the piece in place, with the same marks, as fast or faster (a cause in
100 s against 268, a configuration change in 103 s against 499, a question in about the
same 40 s), and left 1k to 8k tokens in the parent's context where the piece done in
place leaves 7k to 85k.

Handing over pays from about **two turns of the parent's own work** (3,000 to 4,000
tokens of reading), at any context size: even a look-up one grep away cost $0.08 to
$0.10 handed over against $0.17 in place. Three things do not pay: a full cell (two to
four times a bare delegate, all of it the dressing), a brief the parent writes (twice
the parent's cost, no better marks), and handing over part-way through (what was learnt
does not carry).

**Running a gate is different.** Handing a build or test run to a delegate saves little,
because the parent spends the same two turns of its own either way and the helper costs
a cent: nothing on a short green gate at a 195k context, a fifth on a failing one, more
than half only where the output is long or the gate is slow and noisy. What saves is the
form, a tool that takes a command and a folder and hands back at most 300 tokens, not
the model behind it. The parent's next step was right on every failing run on every
road.

## The Table

"Role" is the tooling part's word for the kind. "All in" is the parent's cost of handing
over plus the helper's. Every row is from pieces whose marks were the same on every
road, so the model columns rest on cost; where the trial finds Sonnet short on a kind,
take the model in brackets. Astra cost $0.65 a cause all in, still a third of in place;
Opus was not run through a hand-over, and told the piece directly it cost $0.53 a cause
against Astra's $0.61.

| Kind of work (role) | Road | Model on a room | Model where only Anthropic's are had | Cost all in against in place, parent at 40k; at 322k | Hand over when | What the hand-over must carry |
|---|---|---|---|---|---|---|
| Find a cause (`find`) | bare delegate | Sonnet 5.5 high (Astra high) | Sonnet 5.5 high (Opus high) | $0.34 against $2.03; $0.77 against $2.08 | always: the shortest took 8 turns in place | the person's ask word for word, the folder, one line of what to hand back |
| Answer a question about code (`find`) | bare delegate | Sonnet 5.5 high (Astra high) | Sonnet 5.5 high (Opus high) | $0.13 against $0.42; $0.23 against $0.60 | it will take more than two turns of reading and the parent does not need the source in its own context afterwards | the same |
| A configuration change (`config`) | bare delegate | Sonnet 5.5 high (Opus medium) | Sonnet 5.5 high (Opus medium) | $0.20 against $1.49; not run at 322k | always: the shortest took 12 turns in place | the ask word for word, the checkout, the checks that must hold, and that it is to commit |
| A digest of a file (`config`, as a `side` call) | one-shot side call, no session | Sonnet 5.5 or Opus medium | the same | $0.16 against $0.27; $0.19 against $0.34 | the parent has not already read the file (measured on sources of about 14k tokens) | the file's path, the length, the questions a reader must be able to answer from it |
| Run a gate and read it (no role: a tool; its reporter is a `side` call) | a fixed-form tool: it runs the command, one small-model call writes the report, the whole output is kept in a file | Haiku 5.5 low | Haiku 5.5 low | green $0.04 against $0.07; failing $0.12 against $0.17. At 195k: green $0.09 against $0.10; failing $0.23 against $0.29; slow with an unrelated failure $0.11 against $0.27 | every gate, for the context it spares; expect money back only on failing, slow or long ones | the command and the folder, nothing else |
| A question about production (`find`) | not measured: it needs the harness's tools, so a full cell | – | – | – | – | – |
| Any of these, part-way through | finish in place; with a long stretch left, start a bare delegate afresh from the ask | – | – | passing the turns so far: $0.29 to $0.89 against $0.45 to $2.50 to finish in place | – | – |

## The Rule

1. Before starting a piece, ask whether it will take more than two turns of your own and
   whether you will need what it reads in your own context afterwards. More than two and
   no: hand it over. Do not start it first.
2. Hand it to a bare delegate. Start a full cell only for work that needs the harness's
   own tools.
3. Pass on what the person asked, word for word, with the folder and one line saying
   what you want back. Write no brief and offer no question back.
4. A digest of a file you can name goes to one side call: the path, the length and the
   questions it must answer.
5. A gate goes to the gate tool: the command and the folder. Read its 300 tokens, then
   go to the source, not to the output.
6. Part-way through a piece, finish it. If a long stretch is left, start a delegate
   afresh from the ask.
7. Give every delegate a ceiling on output, turns and minutes.

## What I Would Do

1. **Build one hand-over tool on the bare-delegate road**, taking a line of ask, a count
   of exchanges to pass and file names, with the model named by role. The prototype here
   is under 300 lines and is what every hand-over figure above was measured with. It should return the
   helper's answer to the person without the parent writing it out again.
2. **Add Sonnet 5.5 to the role table as the delegate's model for `find` and `config`**,
   with the model the table names now as the next candidate, unless another part of the
   round shows Sonnet short on a kind: here it matched Astra and Opus on all 17 pieces it
   ran as a delegate, at a third of their price.
3. **Make the gate a tool, not a routing decision**: a blocking call that keeps the
   whole output in a file and hands back 300 tokens. Against the money part's paper
   price for delegating gates (about half of the gate spend saved), these runs say about
   a seventh: 6% on a gate that ends in one call, 22% on a failing one of two or three
   turns, more than half only on the long ones. The larger prize the week's shapes point
   at, a start that is polled, was not reproduced here and is worth its own measure.
4. **Do not build** a brief-writing step, a question back to the parent, or a mid-work
   hand-over.
## What Each Road Costs

One run a piece and road. Dollars are means over the pieces; "in place" leaves out the
one request that first writes the session's context to the cache (a session already under
way has paid it). Marks are the two readers' mean, 2 right, 1 partly, 0 wrong; a digest's
is the share of its keyed points a reader could answer from it; a configuration change
passes when its named checks build.

| Kind of work (pieces) | In place, Fable high, at 40k / 195k / 322k of context | A full cell, Astra high | A full cell, Opus high | Bare delegate, Astra high | Bare delegate, Opus high | Bare delegate, Sonnet 5.5 high |
|---|---|---|---|---|---|---|
| Find a cause (4) | $2.03 / 1.88 / 2.37; 25 / 18 / 21 turns; 268 / 198 / 224 s; mark 1.75 | $0.88; 13 turns; 62 s; 1.75 | $0.93; 25 turns; 111 s; 1.75 | $0.61; 20 turns; 86 s; 1.75 | $0.53; 20 turns; 113 s; 1.75 | $0.18; 16 turns; 69 s; 1.75 |
| Answer a question about code (4) | $0.61 / 0.72 / 0.97; 8 / 8 / 9 turns; 55 / 59 / 70 s; mark 1.50 / 1.62 / 1.75 | $0.62; 37 s; 1.62 | $0.33; 39 s; 1.50 | $0.21; 27 s; 1.62 | $0.28; 39 s; 1.50 | $0.09; 23 s; 1.62 |
| A tiny look-up, one grep away (3) | $0.17 / – / 0.40; 5 turns; 21 / 34 s; 2.00 | – | – | $0.03; 6 s; 2.00 | – | $0.02; 8 s; 2.00 |
| A configuration change (3) | $1.49; 19 turns; 499 s; 3 of 3 pass | – | – | – | medium: $0.26; 9 turns; 108 s; 3 of 3 | $0.09; 7 turns; 80 s; 3 of 3 |
| A digest of 300 words (3) | $0.27 / 0.31 / 0.34; 25 to 32 s; 31% / 27% / 35% | – | medium: $0.17; 39% | $0.11; 13 s; 34% | medium: $0.12; 43% | $0.04; 10 s; 41% |

What it shows:

- **Nothing was lost by moving the work.** On every piece every road got the same marks
  to within one reader's point. These pieces therefore say what a road costs, and do not
  rank the models: that ranking is the trial's and the other parts' to give.
- **The dressing is the cost of a full cell.** A dressed session starts with 37,410
  tokens on Anthropic and 24,216 on Astra before any work (the tooling part's count), and
  carries them through every turn. Its first request cost $0.20 to $0.25 on Astra and
  $0.01 to $0.15 on Opus (the low end when another run had just written the same head to
  the cache); a bare delegate's cost $0.004 to $0.017. A turn of work cost $0.067 in a
  full Astra cell against $0.027 in a bare Astra delegate, and $0.035 against $0.026 on
  Opus.
- **A turn in place costs three to ten times a delegate's turn**: $0.076 at 40k of
  context, $0.101 at 195k and $0.109 at 322k, against $0.027 (Astra), $0.026 (Opus) and
  $0.011 (Sonnet 5.5) bare.
- **The work stays out of the parent's context.** Done in place a cause adds 58k to 85k
  tokens to the parent, a question 26k to 33k, a digest 15k, a tiny look-up 7k to 8k,
  and every later turn reads them again. A hand-over leaves 0.6k to 7.7k.
- **It is faster too**: a cause took 69 to 113 s by bare delegate against 198 to 268 s
  in place.

## What the Hand-Over Costs and Loses

Here the parent is a dressed Fable session that holds the ask and must get the answer
by handing the piece over; it is told not to do it itself. "Parent $" is everything the
parent pays to decide, write the hand-over, wait and give the answer back. The last
column is the same helper given the piece's own words with no parent between (nothing
lost, nothing paid).

| Kind | Parent context | Way of handing over | Helper | Pieces | Parent $ | Parent wrote (tokens) | Helper $ / turns | All $ | Wall s | Mark of the reply / of the helper's own answer | In place $ / mark | Helper told the piece itself $ / turns |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Cause | 40k | the ask passed word for word | Sonnet 5.5 | 4 | 0.13 | 2,302 | 0.21 / 18 | 0.34 | 100 | 1.75 / 1.75 | 2.03 / 1.75 | 0.18 / 16 |
| Cause | 40k | the ask passed word for word | Astra | 4 | 0.14 | 2,466 | 0.51 / 22 | 0.65 | 128 | 1.75 / 1.75 | 2.03 / 1.75 | 0.61 / 20 |
| Cause | 40k | a brief the parent writes | Astra | 4 | 0.23 | 4,514 | 0.76 / 15 | 0.98 | 145 | 1.75 / 1.75 | | |
| Cause | 40k | a brief, and the helper may ask one question | Astra | 4 | 0.20 | 3,870 | 0.74 / 16 | 0.94 | 149 | 1.75 / 1.75 | | |
| Cause | 40k | a one-shot side call (the parent finds the material) | Astra | 4 | 1.06 (15 turns) | 10,624 | 0.43 / 1.5 calls | 1.49 | 237 | 1.75 / 1.75 | | |
| Cause | 322k | the ask passed word for word | Astra | 2 | 0.23 | 2,478 | 0.44 / 14 | 0.67 | 99 | 1.50 / 1.50 | 2.08 / 1.50 | 0.59 / 16 |
| Cause | 322k | the ask passed word for word | Sonnet 5.5 | 2 | 0.22 | 2,284 | 0.54 / 36 | 0.77 | 223 | 1.75 / 1.50 | 2.08 / 1.50 | 0.27 / 23 |
| Cause | 322k | a brief the parent writes | Astra | 2 | 0.28 | 3,516 | 0.62 / 17 | 0.91 | 127 | 1.50 / 1.50 | | |
| Question (tiny ones included) | 40k | the ask passed word for word | Sonnet 5.5 | 7 | 0.07 | 1,192 | 0.06 / 6 | 0.13 | 44 | 1.79 / 1.64 | 0.42 / 1.71 | 0.06 / 6 |
| Question (tiny ones included) | 40k | the ask passed word for word | Astra | 7 | 0.06 | 820 | 0.13 / 6 | 0.19 | 33 | 1.79 / 1.79 | 0.42 / 1.71 | 0.13 / 6 |
| Question | 40k | a brief the parent writes | Astra | 4 | 0.11 | 1,830 | 1.42 / 10 (0.37 without one runaway) | 1.53 (0.50) | 419 | 1.38 / 1.38 | 0.61 / 1.50 | 0.21 / 9 |
| Question | 40k | a brief, and the helper may ask one question | Astra | 4 | 0.14 | 1,830 | 0.37 / 10 | 0.51 | 66 | 1.50 / 1.38 | | |
| Question | 40k | a one-shot side call | Astra | 4 | 0.55 (9 turns) | 4,151 | 0.10 / 1 call | 0.65 | 54 | 1.75 / 1.50 | | |
| Tiny look-up | 40k | a brief the parent writes | Sonnet 5.5 | 3 | 0.07 | 1,110 | 0.03 / 4 | 0.10 | 29 | 2.00 / 2.00 | 0.17 / 2.00 | 0.02 / 4 |
| Question (tiny ones included) | 322k | the ask passed word for word | Sonnet 5.5 | 5 | 0.16 | 1,159 | 0.07 / 5 | 0.23 | 37 | 1.80 / 1.80 | 0.60 / 1.80 | 0.05 / 5 |
| Question | 322k | the ask passed word for word | Astra | 2 | 0.16 | 942 | 0.16 / 9 | 0.32 | 38 | 1.75 / 1.75 | 0.91 / 1.50 | 0.19 / 9 |
| Question | 322k | a brief the parent writes | Astra | 2 | 0.20 | 1,719 | 0.36 / 9 | 0.55 | 60 | 1.25 / 1.50 | | |
| Configuration change | 40k | the ask passed word for word | Sonnet 5.5 | 3 | 0.12 | 1,398 | 0.09 / 7 | 0.20 | 103 | 3 of 3 pass | 1.49 / 3 of 3 | 0.09 / 7 |
| Configuration change | 40k | a brief the parent writes | Opus medium | 3 | 0.32 | 4,462 | 0.48 / 15 | 0.79 | 396 | 3 of 3 pass | 1.49 / 3 of 3 | 0.26 / 9 |
| Digest | 40k | a one-shot side call naming the file | Sonnet 5.5 | 3 | 0.12 | 2,118 | 0.04 | 0.16 | 50 | 37% / 37% | 0.27 / 31% | 0.04 |
| Digest | 40k | a one-shot side call naming the file | Opus medium | 3 | 0.09 | 1,540 | 0.07 | 0.16 | 40 | 38% / 38% | 0.27 / 31% | 0.12 |
| Digest | 40k | a brief to a bare helper | Sonnet 5.5 | 3 | 0.20 | 3,049 | 0.05 / 3 | 0.25 | 63 | 37% / 43% | | |
| Digest | 322k | a one-shot side call naming the file | Sonnet 5.5 | 3 | 0.17 | 1,177 | 0.03 | 0.19 | 30 | 34% / 34% | 0.34 / 35% | |

What it shows:

- **Pass the ask on, do not rewrite it.** With the tool that passes exchanges word for
  word, the parent passed one exchange in all 36 runs (before work has started, that is
  the person's own ask) with a line of its own, and named files in three. That cost the
  parent $0.06 to $0.14 at
  40k and $0.16 to $0.23 at 322k, the helper did the piece in as many turns as when it
  was told the piece directly, and the marks equal in place.
- **A written brief costs more and buys nothing.** The parent wrote about twice the
  tokens (1.7 to 2 times the dollars), the briefed helper spent more than the helper
  given the ask ($0.76 against $0.51 on causes, $0.37 against $0.20 on the four
  questions with the runaway left out), and
  the marks were the same or lower. On configuration changes the briefed Opus helper
  took 15 turns where the same model given the piece took 9.
- **The right to ask back was never used.** No helper asked in eight runs; it behaves as
  a brief.
- **A one-shot side call is the wrong road for a cause or a question**: the parent must
  first find the material, 9 to 15 turns of its own and 25k to 42k tokens added to its
  context, the dearest way measured. **It is the right road for a digest of a file the
  parent can name**: $0.16 against $0.27 in place, and nearly all of it is the parent's
  two turns.
- **The parent's relay moves a mark now and then, in both directions** (the reply and
  the helper's own answer differ in six of the rows, by a quarter point at most): no
  sign that reading the answer back loses anything.
- **One delegate ran away.** A briefed Astra helper on one question wrote 128,000 output
  tokens in its first reply and stopped at the limit: $4.57 and 23 minutes for a piece
  that costs $0.61 in place. The run's dollar cap did not stop it, since the cap is read
  between requests. It is kept in the row above and shown beside it.

## From Mid-Work

The parent is two fifths of the way through the piece (cut from its own in-place run)
and is told to hand the rest over. "Own rest" is what its own run went on to spend.

| Piece | Own rest: turns / $ | Turns passed word for word, to Sonnet 5.5: helper turns / $, parent $, all $, mark | The same to Astra | A brief written mid-work, to Astra | A one-shot side call to Astra | A fresh Astra delegate given only the ask: turns / $ |
|---|---|---|---|---|---|---|
| Cause 1 | 23 / 2.50 | 31 / 0.67, 0.21, 0.88, [1, 1] | 13 / 0.76, 0.13, 0.89, reply lost twice (helper's own [1, 1]) | 16 / 1.05, 0.52, 1.57, [1, 1] | 1 / 0.58, 0.35, 0.93, [0, 0] | 23 / 0.77 |
| Cause 3 | 9 / 0.69 | 7 / 0.19, 0.20, 0.39, [2, 2] | 6 / 0.54, 0.09, 0.63, reply lost twice (helper's own [2, 2]) | 10 / 0.53, 0.61, 1.14, [2, 2] | 1 / 0.54, 0.23, 0.77, [2, 2] | 8 / 0.42 |
| Cause 4 | 9 / 0.70 | 12 / 0.23, 0.20, 0.43, [2, 2] | 9 / 0.47, 0.30, 0.77, [2, 2] | 12 / 0.72, 0.61, 1.34, [2, 2] | 1 / 0.23, 0.58, 0.81, [2, 2] | 8 / 0.35 |
| Question 5 | 6 / 0.50 | 5 / 0.22, 0.18, 0.40, [1, 1] | refused by the provider twice | 6 / 0.27, 0.21, 0.48, [2, 2] | 1 / 0.18, 0.15, 0.33, [2, 2] | 11 / 0.26 |
| Question 6 | 6 / 0.45 | 4 / 0.15, 0.14, 0.29, [2, 2] | 7 / 0.39, 0.12, 0.51, [2, 2] | 26 / 0.61, 0.40, 1.01, [2, 2] | 1 / 0.13, 0.20, 0.32, [2, 2] | 10 / 0.28 |

What it shows:

- **Progress does not carry.** A helper given the parent's 8,500 to 12,000 words of
  turns took about as many turns as a fresh delegate given only the ask, and cost more
  (Astra $0.59 a cause against $0.51; Sonnet $0.37 against $0.21). What the parent has
  already spent is spent either way.
- **It still beats finishing in place on the long remainders** (a cause: $0.39 to $0.89
  against $0.69 to $2.50) and about breaks even on the short ones.
- **A brief written mid-work is the dearest**: the parent writes 5,000 to 11,000 tokens,
  $0.21 to $0.61 before the helper starts.
- **The side call is the cheap road here**, since the parent already holds the material
  ($0.32 to $0.93, one call), but it gave the one wrong answer of the set (cause 1).
- **The provider refused or cut three of the five hand-overs to Astra, twice each.** On
  question 5 the parent's request holding the hand-over was blocked ("This request was
  blocked as it seems to violate Anthropic's Terms of Service restrictions on reverse
  engineering or duplicating model outputs"). On causes 1 and 3 the helper answered and
  the parent's reply giving that answer back ended in "Anthropic performed an
  unsupported mid-output model fallback" with nothing said. The same hand-overs to
  Sonnet went through (one cut once, fine on the rerun), and none of the 82 hand-overs
  made before the parent had worked was touched.

So: hand over at the start. Part-way through, finish in place unless a long stretch is
left, and then start the delegate from the ask.

## The Break-Even

Handing over costs the parent a fixed sum, then the helper's turns in place of its own:

| Parent context | Way | Helper | Parent's cost of handing over | A turn in place | A helper turn x helper turns for one of the parent's | Turns of work at which the two cost the same |
|---|---|---|---|---|---|---|
| 40k | the ask passed on | Sonnet 5.5 | $0.091 | $0.076 | $0.011 x 0.75 | 1.4 |
| 40k | the ask passed on | Astra | $0.088 | $0.076 | $0.022 x 0.92 | 1.6 |
| 40k | a written brief | Sonnet 5.5 (tiny pieces) | $0.073 | $0.076 | $0.007 x 0.93 | 1.0 |
| 40k | a written brief, may ask back | Astra | $0.171 | $0.076 | $0.044 x 0.76 | 4.1 |
| 40k | a written brief | Astra | $0.171 | $0.076 | $0.087 x 0.76 (the runaway is in it) | 17.5 |
| 322k | the ask passed on | Sonnet 5.5 | $0.180 | $0.109 | $0.014 x 1.52 | 2.1 |
| 322k | the ask passed on | Astra | $0.196 | $0.109 | $0.027 x 0.86 | 2.3 |
| 322k | a written brief | Astra | $0.239 | $0.109 | $0.038 x 1.00 | 3.4 |

Checked against the three tiny look-ups, which take three to seven turns in place: in
place $0.17 at 40k and $0.40 at 322k; handed over $0.08 to $0.10 and $0.18 to $0.20,
full marks on all. So the line is about two turns of the parent's own work at any
context size, which is 3,000 to 4,000 tokens of reading. The larger the parent's context
the more a turn in place costs, but the dearer its two turns of handing over, so the
line hardly moves.
## Running a Gate

The parent has a change made and must run its gate and say what to do next. In place it
runs the command, reads the output and reports. By hand-over it calls a tool with the
command and the folder and gets back at most 300 tokens: pass or fail with the counts,
each failing test with its message, and where to look. Two fixed forms were run, with
Haiku 5.5 and with Sonnet 5.5 at low effort: a bare helper session that runs the command
itself, and the tool running the command with one call of the small model to write the
report. They cost and scored the same, so they are shown together; a third way, the
parent writing its own brief to a bare helper, is shown beside them. The large parent
stands at 195k.

| Parent context | Gate | Road | Runs | All $ | Of it the helper | Parent turns | Wall s | Added to the parent's context | Mark of the parent's report | Mark of the 300-token report alone |
|---|---|---|---|---|---|---|---|---|---|---|
| 40k | green, 2 to 8 s | in place | 4 | 0.068 | – | 2.5 | 20 | 1.2k | 2.00 | |
| 40k | green, 2 to 8 s | fixed form | 16 | 0.038 | 0.000 to 0.006 | 2.0 | 18 | 0.4k | 2.00 | 2.00 |
| 40k | green, 2 to 8 s | a brief the parent writes | 1 | 0.078 | 0.006 | 2.0 | 24 | 1.0k | 2.00 | 2.00 |
| 40k | fails, 2 to 43 tests | in place | 4 | 0.168 | – | 3.2 | 24 | 7.6k | 1.50 | |
| 40k | fails, 2 to 43 tests | fixed form | 16 | 0.124 | 0.001 to 0.020 | 3.6 | 31 | 4.0k | 1.59 | 1.25 |
| 40k | fails, 2 to 43 tests | a brief the parent writes | 4 | 0.142 | 0.002 to 0.032 | 2.8 | 38 | 3.4k | 1.88 | 1.62 |
| 40k | slow (140 to 210 s), one failure the change did not cause | in place | 1 | 0.179 | – | 5.0 | 198 | 5.1k | 2.00 | |
| 40k | slow, one failure the change did not cause | fixed form | 4 | 0.082 | 0.000 to 0.009 | 2.8 | 171 | 2.1k | 1.88 | 1.25 |
| 40k | slow, that failure and the change wrong too | in place | 1 | 0.163 | – | 3.0 | 186 | 7.2k | 1.50 | |
| 40k | slow, that failure and the change wrong too | fixed form | 4 | 0.126 | 0.001 to 0.012 | 3.5 | 173 | 4.3k | 1.62 | 1.12 |
| 195k | green | in place | 1 | 0.100 | – | 2.0 | 13 | 0.8k | 2.00 | |
| 195k | green | fixed form | 3 | 0.094 | 0.000 to 0.003 | 2.0 | 13 | 0.4k | 2.00 | 2.00 |
| 195k | fails | in place | 3 | 0.287 | – | 3.7 | 30 | 9.3k | 1.67 | |
| 195k | fails | fixed form | 9 | 0.225 | 0.001 to 0.018 | 3.7 | 34 | 4.3k | 1.67 | 1.06 |
| 195k | slow, one failure the change did not cause | in place | 1 | 0.271 | – | 5.0 | 216 | 3.8k | 2.00 | |
| 195k | slow, one failure the change did not cause | fixed form | 3 | 0.112 | 0.000 to 0.009 | 2.0 | 171 | 1.1k | 2.00 | 1.50 |
| 195k | slow, that failure and the change wrong too | in place | 1 | 0.229 | – | 3.0 | 219 | 7.1k | 1.50 | |
| 195k | slow, that failure and the change wrong too | fixed form | 3 | 0.257 | 0.001 to 0.012 | 4.0 | 179 | 5.6k | 1.83 | 1.00 |

What it shows:

- **The outcome and the next step were right on all 81 runs**: no reader gave a 0 on
  any road. Most failing runs sit at one reader's 2 and the other's 1 on every road,
  in place included.
- **The parent pays the same two turns either way**, the call and the report, and they
  are nearly all of the cost: the helper is a tenth of a cent on Haiku and one to two
  cents on Sonnet. So handing a gate over is not a way to move work onto a cheaper
  model. What it changes is how much comes back.
- **A green gate**: a few cents at 40k ($0.038 against $0.068, where the parent in place
  took a second look in two runs of four) and nothing at 195k ($0.094 against $0.100).
- **A failing gate**: a quarter less ($0.124 against $0.168; $0.225 against $0.287),
  with half the tokens added to the parent. The longest output (43 failing tests, about
  6,500 tokens) cost $0.08 to $0.14 against $0.26 at 40k and $0.11 to $0.23 against
  $0.38 at 195k.
- **A slow gate with a failure the change did not cause**: $0.08 to $0.11 against
  $0.18 to $0.27. In place the parent spent five turns working out that the failure was
  not its own; the report said so in one.
- **300 tokens is enough of the output.** After the report the parent made 63 further
  calls of its own: 62 read the source or git to name the mend, one opened the kept
  output. The report alone scores lower than the parent's (1.0 to 1.6) because it
  names the failing tests and not the mend in the source, which the parent then finds
  as it does in place.
- **A brief the parent writes costs more than the fixed form** ($0.078 against $0.038
  on a green gate, $0.142 against $0.124 on a failing one) and the parent's writing is
  the difference.
- **Haiku against Sonnet, a helper session against a single call: no difference** in
  cost, time or marks beyond a cent.

Held against the week's shapes from the money part (4,674 gate episodes, $545, parents
at about 190k): an episode that ends in one call ($119 of it) would save about 6%; one
of two or three turns ($222) about 22%; one of four or more ($41) about half; a start
that only goes to the background ($122) nothing as measured here. That is about $75 of
$545, a seventh, where the paper price from the cheaper model's rate said $250 to $310.
The estimate rests on ten pieces and is rough; its direction is not.
## How Thin It Is

- **One run a piece and road.** Four causes, four questions and three tiny look-ups,
  three configuration changes, three digests, ten gates. A dollar figure is a mean of
  three or four runs, and the gate's rows at 195k of one to three; a difference under a
  third is noise.
- **The pieces do not rank the models.** Every road got the same marks on every piece,
  so the choice between Sonnet 5.5, Opus and Astra as the delegate rests here on cost
  alone. Where the trial or another part finds a kind of work that Sonnet gets wrong,
  the next model up is still a quarter to a third of in place.
- **Questions about production are not measured.** They need the observability tools a
  bare delegate does not have; the trial's runs of them cost Fable $2.85 to $7.00 and
  Astra $1.44 to $2.65 in a full cell.
- **What the parent needs afterwards is not measured.** A parent that goes on to change
  the code a delegate read must read it again. The break-even holds for an answer the
  parent only needs told.
- **The large parents are copies of one real session**, cut at 195k and 322k. A copy
  restated its old mission twice (refused) and one read in the real session's tree
  before going where it was told.
- **Gates here end inside one call**, in 2 to 210 seconds. The week's commonest shape,
  a start that goes to the background and is polled, was not reproduced: pi's print
  mode ran the long command in the foreground.
- **Mid-work is five pieces**, and three of the five hand-overs to Astra were refused
  or cut by the provider.
- **The digests are marked low on every road** (27% to 43% of the keyed points): the
  key asks more than 300 words hold. The roads are comparable; the level is the key's.

## What Went Wrong in the Measuring

- **A copy of a live session carried on with that session's work.** The first "in place
  at 195k" runs continued a copy of a real session's log. The harness read the copy as a
  run killed mid-turn, told it to carry on, and one copy fetched in the real session's
  tree, wrote three log files there and started a `nix build` before it was stopped.
  Nothing was posted or pushed. The files were moved out, the tree's cell and the lead
  were told, the six runs were set aside and rerun. Since then a copy is closed with a
  final message, given an id of its own, and run fenced.
- **The fence** (`rig/dressed.sh`): the machine is read-only to a dressed run but for
  this scratch, it has its own process space, the node's socket is a dead path and
  `rig/no-reach.ts` refuses every tool that reaches the mesh, hyphae, reviews or the
  person. `PI_MESH=off` alone does not stop `mesh_sprout`.
- **Three faults of the rig, each found from odd results, fixed, and every run it
  touched set aside and rerun** (the set-aside runs are kept under `quarantine/`):
  1. The fence made the harness's folder for kept shell output read-only, so some bash
     calls failed and cost turns.
  2. The word-for-word hand-over counted the calling message as an exchange, so asking
     for one exchange passed none of the person's words.
  3. Helpers started inside one fence shared a process id and so a state folder; one
     helper's end deleted another's session.
- **Provider errors in the kept runs**: five 504 time-outs that the run recovered from,
  and the refusals of mid-work hand-overs described above.

## For the Harness's Owners

Findings for the lead to pass on, each seen in a run here:

1. A copy of a session's log cut mid-run is told to carry on and shares the real
   session's id: continuing one outside a fence acts in the real session's tree.
2. A hand-over that passes exchanges must leave out the calling message and include
   what the person said before each of the parent's messages.
3. A fixed-form gate tool (a command and a folder) beats a brief the parent writes, and
   should keep the whole output in a file the parent can open.
4. A delegate needs a cap on its output: one Astra helper wrote 128,000 tokens in one
   reply and the dollar cap, read between requests, did not stop it.
5. The provider blocks or cuts a Fable parent that passes its own turns word for word
   to another vendor's model part-way through a piece.
6. A helper's answer should reach the person without the parent writing it out again:
   the parent's relay is most of what a hand-over costs it.

## Method

Every figure is a count from a real run on this machine on 17 December 2026, harness
`45472c02`, pi 1.5.2. Dollars are the run's own token counts at the lend's prices, with
an hour-long cache write at twice fresh input (a million tokens of fresh input, output,
cache read and cache write: Fable 6.72 / 33.60 / 0.168 / 13.44; Opus 3.36 / 16.80 /
0.168 / 6.72; Sonnet 5.5 1.26 / 6.30 / 0.063 / 2.52; Haiku 5.5 0.084 / 0.42 / 0.008 /
0.168; Astra 6.56 / 32.80 / 0.328 / 8.20). `rig/table.py` counts them again from each
run's per-request tokens.

### The Roads

- **In place.** A dressed Fable session at high effort, as a room starts a cell, does
  the piece itself. Its context is first written to the cache by one throwaway request,
  not counted in the work, so the piece is priced as a session under way would pay for
  it. At 40k the session is fresh (38k to 52k with the folder's own guide). At 195k and
  322k it is a private copy of a real session cut at that size, closed and given an id
  of its own (`rig/cut_session.py`, `rig/settle_fork.py`).
- **A full cell.** A fresh dressed session on the named model, given the piece. Not
  primed, so its first request is what a cell's start costs.
- **A bare delegate.** One pi process as the subagent library starts an isolated job:
  no extensions, skills, context files or MCP; tools `read, bash, grep, find, ls, edit,
  write`; pi's own short system prompt (`rig/bare.sh`).
- **A one-shot side call.** No session: one request holding the files and excerpt the
  parent names and its question (`rig/llm.py`).

### The Hand-Over

A prototype tool (`rig/handover/index.ts`, loaded with `-e`, lands nowhere) gives a
dressed Fable parent one way to hand the piece over, fixed by the run, so that what the
parent pays to write the hand-over, wait and read the answer back is a count in its own
event stream:

- **brief**: `hand_over(brief)`; the helper starts with the brief alone.
- **word for word**: `hand_over(ask, turns, files)`; the helper is given the parent's
  last `turns` exchanges and the named files as they stand, then a one-line ask.
- **ask-back**: as brief, and the helper may put one question to the parent before it
  starts (`hand_over_answer`).
- **side call**: `side_call(question, files, excerpt)`; one request, no tools.
- **gate**: `run_gate(command, folder)`; either a bare helper given a fixed instruction
  runs the command and reports in at most 300 tokens, or the tool runs the command
  itself, keeps the whole output in a file, and one call of the small model with no
  tools writes the same report from the output.

The parent is told not to do the piece itself. Two starting points: the parent holds
only the ask (arms `h…`), or it is two fifths of the way through the piece, cut from its
own in-place run, and is told to hand the rest over (arms `m…`).

### The Pieces

Twenty-seven pieces. Their texts and keys stay in the scratch: they are drawn from the
harness's own faults, World and Slack.

- Four faults to find from a symptom in a core.nix checkout with a planted fault.
- Four questions about World code, answered from a local snapshot so that every road
  reads the same source, and three tiny look-ups with an answer one grep away.
- Three configuration changes to core.nix, each held to named flake checks.
- Three digests (a report, a journal, a Slack thread) of at most 300 words.
- Ten gate runs on the trial's four harness tasks: for each task the tests its change
  touches, on the finished change (green in 2 to 6 s) and on the change with one source
  file put back (2 to 43 tests fail, 3,000 to 26,000 characters of output); and one slow
  gate of 4,909 tests (140 to 210 s) in which one test the change does not touch fails
  on this machine, on the finished change and on the broken one.

### Marking

Kimi and Grok, neither a maker of any answer, each mark one answer alone against its
key, with no word of road or model: 2 right, 1 partly, 0 wrong (`rig/score.py`).
"Right" is no 0 from either; "in full" is 2 from both. A helper's own answer is marked
the same way beside the parent's reply. A digest is marked by what it lets a reader
answer: each marker answers the keyed questions from the digest alone and the other
grades it. A configuration change passes when its named checks build on the merged tree
(`rig/cfgscore.py`). A gate report is right when its outcome is right and, on a failure,
its next step mends the file the key names.

## What It Cost

$286 in runs and marking that are kept as records, counted from their tokens
(`tables/spend.md`): $256 in the nine sets of runs the tables rest on (work $98, writing
the parents' contexts to the cache before each piece $111, helpers $31, one-shot calls
$4, marking $12), $4 in trial runs and $25 in runs set aside. A few trial runs deleted
before this count are not in it, under $2. The cell's own session was $41 at pi's
prices.

## Where the Records Are

On this branch: this file, `rig/` (every script and the prototype tool), `lists/` (each
set of runs as piece, road and number), and `tables/`: `table-all.md` (every run and the
means by kind and road), `analysis.md` (the hand-over, mid-work and break-even tables),
`gate.md` (the gate runs one by one) and `spend.md`.

In the cell's scratch on the work room, not pushed since they hold text from World,
Slack and sessions: `items/` (the pieces, their keys and questions), `out/p1` to
`out/p9` (each run's events, session, final words, token counts and marks, each
helper's beside it), `forks/` (the session copies), `quarantine/` (the runs set aside
and why).

A run is `python3 rig/run.py <out> <piece> <road> <n> --prompt FILE --cwd DIR --road
dressed|bare --model NAME --thinking LEVEL`; a set is `python3 rig/drive.py <out>
<list> <at-once>`; marking is `python3 rig/score.py <out>`; the tables are
`python3 rig/table.py <out>…`, `rig/analyse.py <out>…`, `rig/gate.py <out>` and
`rig/spend.py <folder>…`.
