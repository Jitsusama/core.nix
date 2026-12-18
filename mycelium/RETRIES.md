# Retries Toward a Worker Machine: One Page

On Joel's words of about 18:01Z Wed 9 Dec: «we need to protect aggainst
thundering herds, make sure reetries are carefully thought through.»
Read from source at mycelium main 4c8972bb and core main 6051b2e3 by the
cell named. Where the code holds a number or a name, it is named beside
it.

## 1. Every Loop That Retries, and What a Try Costs

Each loop is a row, and each row a file of its own under
[retries/](retries/README.md): the table's head, its rule and the one
row, so the folder's files read one after another are the one table.
Two heads that each add a row add two files, and neither moves a line
the other reads.

A row's file is named `KEEPER-WHAT.md`, all in lower case. KEEPER is
the address its Owner column names first, as `20jef4`; where the
column names a keeper by what it keeps and by no address, it is
`keeper-of-` and that, as `keeper-of-the-mover`. WHAT is a few words
of what waits or asks again, a hyphen between them, as
`20jef4-link-over-ssh.md`. The name is laid once: a row reworded keeps
its file, and a row that changes keepers is moved to its new keeper's
name. A new row is a new file, and no list names the rows line on
line.

The whole table on one page, its rows in their files' order:

```sh
awk 'FNR > 2 || NR < 3' retries/*-*.md
```

9 Dec 17:49Z, guessed from the code and two times: the tunnel returning
moved home's address; the hurry woke all 55 waiting links in one 3 s
look; they went through four at a time (28 s); four windows on the same
fixed waits dialled inside 12 s of each other in the same half minute. A
worker machine's sshd drops unauthenticated connections at random past
ten at once.

The biggest herd was not home's. Of two worker machines the name that
sorts first dials the other over plain ssh, on the same waits and under
no budget, and a way whose machine no link has said yet rests on
nothing: a node that started dialled every worker machine beside it at
once, and every worker machine that had dialled it, home and the Mac
came back at it 2 s on, in step, then 4, 8 and 16. One worker machine's
restart, as every take of a build is, drew every worker machine beside
it to its sshd inside about two seconds.

## 2. The Rule

1. ONE BUDGET, IN HOME'S NODE. `Bringing` widens from «four programs»
   to every new connection toward a far end, whoever asks: program
   links, SSH links, a window's join, a window opening, a join following
   its session. Starting numbers, each a named constant with its reason
   in `src/link/budget.rs`, tuned by the red case: 4 in flight
   (`IN_FLIGHT`), 2 starts a second in all (`STARTS_APART`, half a
   second), 1 a second to any one machine (`STARTS_APART_TO_ONE`), 32
   out unheard at the most (`ALIVE_MOST`, §8 item 9).
2. BACK-OFF WITH JITTER FROM HALF. Every wait is drawn evenly from half
   of the doubled wait up to the whole of it, under a cap (links 60 s,
   `REDIAL_MOST`; joins 30 s). A link draws from 2 s (`REDIAL_FIRST`)
   where that is more than half, since what its last dial started is
   always given that long to end. Drawn so, a machine that stays down is
   dialled a third oftener than its waits say, as a mean. The window a
   node of many ways draws across (rule 10) is laid on the 2 s and never
   on the half: for one change it lay on the half, and a node of 55 ways
   drew a wait of 8 s up to 15.2 s and one of 16 s up to 19.2 s (council
   000001). Laid on the 2 s it reaches 13.2 s, so a wait under that is
   still drawn past its whole, and one of 16 s or more is not. Head 2
   drew every wait up to a minute from 2 s, so a way at the cap was
   dialled every 31 s as a mean, about twice as often as its waits said
   (council 000041). The
   wait after is doubled from the whole and never from the part drawn.
   No two loops share a fixed tick. One exception: a way a links file
   names at a read after that file's first, as a machine just started is
   named to a node that runs, waits the 2 s whole and no more before
   each dial for its first minute (`NAMED_FOR`), or until its link
   stands where that is sooner, and its waits start doubling from the
   2 s only as that minute ends. An attempt that is out as the machine's
   sshd first listens reaches it, and one that falls in a wait does not:
   home's login came 12.3 s after sshd listened where a drawn wait of
   9.3 s lay across that moment. Four ways at the most wait so at one
   time (`NAMED_MOST`): four dialled each 2 s are the two starts a
   second a node makes in all, and the busiest minute of a day named
   three at home; a fifth waits as any way does. A way a file's first
   read names has no such minute, so a node's start hurries nobody. A
   way the node keeps anew as its machine's rest ends has such a minute
   too, but only where the file that names it named it afresh since
   the node started, by the note under its line changing or, where its
   line has none, by any change to the file's text: it is a machine
   being woken, and no other rest's
   end has one. A way no links file names has none, as the way to a
   machine the node made itself, and neither has a way named by the
   first read of a file that was not there as the node began, though the
   node ran by then: every read of that file after names as any does.
   A machine the node is told is started begins the same minute for
   each way to it, counted from that word and among the same four,
   whatever named the way: a machine stopped and started again is
   named by no change of a file, and its way waits ten minutes
   between dials by then. The word tells a way waiting out a drawn
   wait as an ask at a window does, whatever was dialled early for
   such an ask before.
3. «THE NETWORK IS BACK» SPREADS, IT DOES NOT FIRE. The hurry marks the
   way as maybe back and each waiter is given a slot across a window
   sized by how many wait (count over the rate): each takes its turn
   from the budget, so the window is half a second a waiter. Machines a
   window watches go first, their link then their window: a machine is
   watched for ten minutes (`WATCHED_FOR`) after a window last asked its
   turn there. An ask at a machine has its waiting way dialled 2 s after
   its wait began, once in ten minutes (§8), whatever was drawn, the
   stretch after a drop too (rule 10): head 2 left that stretch to run,
   up to 13.2 s for a node of 55 ways, with the person's window waiting
   on it.
4. A WINDOW ASKS THE NODE FOR ITS TURN. One read, `{"DialTurn":
   {"machine", "within"}}`, at the ask a join already makes after each
   drop (`Turn` was a session's turn to resume already): the node
   answers how long to wait, `{"DialTurn": {"In": {"millis"}}}`, counted
   against the budget no further than 30 s ahead (`COUNTED_AHEAD_MOST`).
   While the node's own link to that machine is down it answers «not
   yet», `{"DialTurn": "NotYet"}`, and the join waits on the node's word
   that the link stands, not on a tick: the same read with `within` over
   nothing is held that many seconds, a minute at the most, and answered
   as the link stands. Where no node answers, the join falls back to
   rule 2 alone.
5. A FAR END THAT REFUSES OR IS SLOW WIDENS THE WAIT, never narrows it.
   A connection that stood ten seconds starts the waits over; a link's
   waits start over once it stood a minute (`REDIAL_MOST`), as before.
6. ONE LOOP A WINDOW. The join owns the retry while it lives. The portal
   and the launcher start a join again only after their child ended, and
   ask a turn first.
7. WHAT THE PERSON SEES: one line that stays and counts, redrawn no
   faster than once a second.
8. FLAPS. A way comes back in pieces. A second «address moved» or «back»
   inside a spread fires no waiter again and resets no wait to its
   least: the return is declared only once the address has stood still a
   short stated time, 4 s (`STOOD_STILL`: a look and a second over), and
   a waiter keeps its slot. An address that leaves again before it has
   stood is no return: no way is dialled for it, and the next to come is
   waited on afresh. Head 2 acted four seconds after the count whatever
   the address had done since, dialled every way into no network, and
   the address back for good found those dials running and woke none.
9. SLEEP AND RESTART ARE RETURNS TOO. A resume from suspend expires
   every timer in one instant, and a node starting brings every link at
   once: both get rule 3's spread, since every dial takes its turn from
   the budget whatever woke it.
10. THE FAR END'S SUM. The budget is per home; a worker machine hears
    every home and the worker machines beside it. The worker machine's
    own bound is stated (its sshd's ten unauthenticated at once, and a
    sum of connects that ended before login, kept for each source) and
    the per-machine rates of every home together stay well under it:
    about 5 new connections a second at any one worker machine from all
    diallers together, as the mean of what each draws alone and not a
    most (`FAR_STARTS_A_SECOND`). No node speaks to another for it. A
    node that dials a machine other nodes dial too draws its wait after
    a drop across a window sized by how many nodes hold that machine,
    which the ways it holds count: a node of 55 ways takes each machine
    to be dialled by 56, and draws across 11.2 s. A node of one way
    draws no window, and neither does a link to a machine a window
    watches, the person's own session going ahead of the sum.
11. THE BUDGET AND THE JITTER LIVE IN EVERY NODE, a worker machine's as
    home's. SSH ways take their turn from it like programs, and a node's
    own start is a return (rule 9): its outward dials go through its
    budget, not all at once.

## 3. How It Is Proved

Red first: N windows (4 and 20) and M links (55) dropped together for
three minutes, then the way returns, once whole and once in three
pieces; and a resume from suspend; and a node's start. A stand-in for
ssh and for the provider's program writes the second it was started. To
be shown, the windows' part once the join's change is in: starts a
second at the far end never pass the budget; every watched window is
back within 10 s of the return for eight windows or fewer, and within
count over rate plus 10 s beyond; a far end that refuses sees fewer
tries each round. Waits run on a paused clock with the random part
handed in.

The links' half is `src/node/tests/one_budget.rs`: 55 ways of a node
that starts, of one whose network returns whole and in pieces, and of
one whose clock jumps three minutes are dialled two a second and each
once; four are in flight; a wait is the part handed in; a node of 55
ways draws its wait after a drop across 11.2 s; and a turn asked at the
node's socket is paced with the rest and waits on its machine's link.
The windows' half comes with the join's.

## 4. A New Loop

A loop that dials a far end takes its turn from the budget and its waits
from rule 2, or says in its change why it need not, and adds its row to
the table directly after the last row its owner has there, or directly
under the table's heading where it has none, never at the table's end: a
row every head lays at the end is a line each lays again when another
lands.

The table holds what asks again of a machine, a node or a person. A test
that runs itself again is none of those and gets no row.

## 5. Four Additions, Each With a Red Case

WCJQSG be9946b2, 18:11Z. Rules 8 to 10 of §2 are these, with what the
code holds.

1. FLAPS. A way comes back in pieces (9 Dec: wire 17:49:45Z, Wi-Fi three
   times to 17:51:10Z, the tunnel 17:52:48Z). A second «address moved»
   or «back» inside a spread fires no waiter again and resets no wait to
   its least: the return is declared only once the address has stood
   still a short stated time, and a waiter keeps its slot.
2. SLEEP AND RESTART ARE RETURNS TOO. A resume from suspend expires
   every timer in one instant, and a node starting brings every link at
   once: both get rule 3's spread.
3. THE FAR END'S SUM. The budget is per home; a worker machine hears
   home, the Mac and the worker machines beside it. State the worker
   machine's own bound (its sshd drops unauthenticated connections past
   ten) and show the per-machine rates from every home together stay
   well under it. The loop of the worker machines beside is read BEFORE
   head 2 merges.
4. THE PAGE LIVES in mycelium's tree, laid with head 2, the constants
   named where the code holds them.

For head 1: the counting line ticks the terminal no faster than once a
second.

## 6. The Worker Machines Beside

EBA482F1 1e5088d5, READ at f50dc0b4. Rule 11 of §2 is this.

No loop of its own: `linking` over plain ssh, 2 s doubling to 60 s, no
jitter, NO budget (an SSH way takes no turn). Of two worker machines the
name that sorts first dials; the other looks every 1 s and dials once
the claim is free. A node that STARTS dials every sibling at once; every
sibling that dialled it, home and the Mac redial it 2 s on IN STEP, then
4, 8, 16. So one worker machine's restart (every take of a build) draws
every worker machine beside it to its sshd inside about two seconds: up
to 55 + home + the Mac + his windows against ten unauthenticated at
once. A node holds up to 256 ways.

So: THE BUDGET AND THE JITTER LIVE IN EVERY NODE, not home's alone
(`Bringing` is in every node already). And a node that dials a machine
other nodes dial too draws its first wait after a drop across a window
sized by how many nodes hold that machine (the ways it holds count
them), so the far end's sum stays under its bound with no node speaking
to another: about 5 new connections a second at any one worker machine
from all of them together, as a mean.

## 7. The Far End's Penalty

K205V7 17557db9, RAW, 18:57Z; WCJQSG 042bdb04.

RAW: from home, by the join's own words and road (the provider's
tunnel), a worker machine's banner comes at 1.04 to 1.36 s and key
exchange ends by 1.45 s, so the 5 s connect bound has about 3.5 s to
spare. After about twenty connects to one worker machine that ended
before login, that machine's sshd refused the next two: «Not allowed at
this time» at about 1.1 s. Under the bound each refusal cost the whole
five seconds and read as «Connection timed out during banner
exchange». READ (9R6RA6 db2f25f8): the worker machines run an OpenSSH
that sums a source's penalties, at its defaults: a connect that ends
before auth earns 1 s; a source is refused once its sum reaches 15 s,
for up to ten minutes; the source is one IPv4 address; a tunnelled
connect shows an address in the tunnel's range, shared by whoever leaves
the tunnel there. So fifteen dead dials from ANY program at home can
shut one worker machine to his window for minutes. READ in sshd's source
(3FF1KI d8c58508: sshd.c, srclimit.c, servconf.c): a REFUSED try adds
nothing (the listener drops it before any child is made); what adds is
each connect sshd LET IN that ended before login (noauth 1 s, authfail
5 s, grace 10 s, crash 90 s) onto one expiry for the source, refused
while more than 15 s is left, capped at 600 s. So a loop inside a
penalty does get out when it expires; what must be bounded is the SUM of
let-in connects that die before login, from every window and every
link's dial together. A join's try cut by its connect bound after sshd
let it in is one of those. The join reads nothing ssh says (ssh writes
to the window; the refusal line shows only at debug level).

Rule 12, beside the ten-unauthenticated bound:

1. THE BUDGET COUNTS DIALS THAT END BEFORE LOGIN, per worker machine, as
   well as dials in flight, and holds them under the penalty's
   threshold. If the tunnel is one source for every dial from home, the
   count is of home's node, his windows and every program together: one
   more reason the count lives in the node and a join asks `DialTurn`.
2. NO READING OF SSH'S WORDS IS NEEDED. A try that ends short of a held
   join widens the wait whatever the reason, and a try is judged held by
   more than its length. Joins stop pacing themselves alone and ask the
   node (`DialTurn`), so a worker machine's joins and its link's dials
   are counted under the one budget; where a worker machine's count is
   spent the node answers `NotYet` for that machine until its 15 s
   window clears. Until that head is main the join's own doubling to
   30 s is what stands.
3. A PROGRAM THAT ONLY MEASURES OR PROVES FINISHES ITS LOGIN, so it
   leaves no penalty behind for his window (the measure above earned
   one).
4. THE FAR END'S OWN CURE (WCJQSG 35b3c1b3, ruled): the worker machine's
   sshd exempts the tunnel's range, `PerSourcePenaltyExemptList` with
   the range the worker machine's image holds, 9R6RA6's, on the next
   image. It is the far end's half and no reason to dial harder: worker
   machines on images older than the one that holds the exemption keep
   the default until their sessions are carried, so rules 12.1 to 12.3
   stand in the code whatever the image does.
5. THE NUMBERS, from the read: per worker machine, from all of home
   together, at most 7 dials ending before login in any 15 s (half the
   threshold): `UNHEARD_MOST` in any `UNHEARD_WITHIN`. The node counts a
   dial from its start until its link says hello, and a window's turn as
   one that died, since it can't see a window's dial end. Turns asked
   fill five of the seven and no more (`ASKED_MOST`, §8): of six or
   more windows on one worker machine the sixth waits out fifteen
   seconds from the first. A join that held saying so, to be uncounted,
   comes with the join's change: nothing lets one say it yet.

Red cases: twenty joins and a link to one worker machine, all dying
before login, make no more than 7 connects there in any 15 s; a try that
died short of a held join never puts the wait back to its least.

## 8. What Asks at the Socket May Cost

Any process that reaches a node's socket may ask `DialTurn`, and head 2
gave each ask a start of its own under whatever name it said: two asks a
second, by made-up names or real ones, kept every dial of the node's own
from starting for as long as they came; seven naming one worker machine
held that worker machine's own link off; each name was kept ten minutes;
each ask spent one of a way's three hurries (VTE40Q, HBZALA and KP0L6A,
read on 9 December at ec54b126). Nothing on main asked it then. The
cure, each with its red case, and none of it by knowing who asks:

1. EVERY OTHER START IS THE NODE'S. Where a dial of the node's own waits
   on the pace, the start before each turn asked is kept for it
   (`Paced::keeps_a_start`), so a loop halves the node's pace and never
   stops it. A dial that starts to wait behind turns given already waits
   them out, 30 s at the most (`COUNTED_AHEAD_MOST`).
2. ASKS FILL FIVE OF A WORKER MACHINE'S SEVEN (`ASKED_MOST`). The last
   two are the link's own; an ask past five is told `NotYet`, or held
   until the oldest clears. It costs an honest burst: the sixth and
   seventh window on one worker machine inside fifteen seconds wait
   where they went before.
3. A NAME THE NODE KEEPS NO WAY TO is counted with every other such as
   one machine (`NO_WAY`) and watched nowhere, so the budget keeps no
   name but those of the node's own ways, however long and however many
   are asked.
4. ONE HURRY IN TEN MINUTES FOR A MACHINE. An ask at a machine has its
   waiting way dialled early; one in the `WATCHED_FOR` after that keeps
   the machine watched and hurries nothing. An ask that found no way
   waiting, as one that comes while the link stands, hurried none and
   leaves the next its early dial.
5. THE LOG SAYS IT. A way that waited while ten starts or more went to
   turns asked (`ASKED_SAID_FROM`) says so as it is dialled, once in ten
   minutes for the node, so a stuck asker shows.
6. `NotYet` is documented as both: the link down, or the count spent.
7. A DIAL THAT HAS SAID NOTHING GIVES ITS TURN ON AFTER 3 S
   (`SILENT_WITHIN`), where it held it 30 s. The dial itself goes on
   waiting for its hello as it did; it only stops being one of the four.
   RAW (K205V7 7b875f91): on 9 December a home's path moved, 56 links
   failed, 29 were up again inside 39 s of the first to fail, and 27
   hung four minutes each. Held 30 s each, those 27 would have kept the
   29 waiting minutes behind them. The number: a living dial at home
   said hello 1.5 s after it started, and a connect is given 5 s; 3 s is
   twice the first and under the second. Its cost: where every dial
   hangs, four start each 3 s and each runs until it ends by itself, so
   what bounds the dials out at once is no count in flight but item 9's.
8. LOOKED AT AND COUNTED IN ONE TAKE. An ask's look at a machine's count
   and its own count are one take of the budget's lock
   (`Budget::counted`), so asks that come together are never each told
   there is room and all counted, past five. The cure took the lock
   twice (HBZALA, read on 9 December).
9. NO MORE THAN 32 DIALS ARE OUT UNHEARD AT ONCE (`ALIVE_MOST`). The
   node counts each dial it began and has neither heard say hello nor
   seen end, whether or not it still holds a turn, and starts none past
   32 until one is heard or ends. A way's second dial, made while its
   link stands (the row of `src/link/successor.rs` above), is counted
   otherwise, as are those under «Its limits» below: until the link
   it makes stands as the way's or its making ends another way, as
   that row lists. So it is
   counted past its hello where the way is handed on to it, and no
   longer, though unheard yet, where the older link ends of itself
   first. RAW
   (K205V7 9f1f840b): a tunnel's program
   weighed 62 MiB at home on 9 December; with every dial silent, two
   starts a second for a dial's 30 s were sixty programs, 3.7 GiB. The
   number (KP0L6A f00e2740): the 27 that hung that day and 4 in flight
   fit, so the living ways are never made to wait behind the hung, and
   the worst is 2 GiB. A dozen, reasoned from memory alone, would have
   held 17 of the 29 that answered four minutes. WHERE THAT SHAPE STOPS
   (KP0L6A 6b0f76c7): once more ways hang at once than 32 less the 4 in
   flight, 28, fewer than four of the living are dialled at a time, and
   at 32 hung every way not yet dialled waits until one ends or is
   counted no longer, a living one among them, and a machine a window
   watches only goes first of those that wait. A home of sixty ways
   whose every dial hangs has 32 out and 28 waiting the four minutes a
   hung tunnel ran that day, and five minutes at the most (a dial is
   counted no longer). That day's 27 and the 4 in flight leave one to
   spare. WHAT THE COUNT DOES NOT BOUND: a dial that hangs past its five
   minutes is counted no longer and its program lives on, that of a
   way heard over in this run until its link gives it up at those same
   five minutes, but that of one not yet heard over until fifteen,
   whatever name the way holds (`UNHEARD_HELLO_WITHIN`;
   9R6RA6 34ab0aa0: past every honest run of its program, reasoned and
   not measured). So where every tunnel wedges for good on a node just
   started, the 28 that waited start as the fifth minute ends and all
   sixty are alive from the sixth minute on. That is a standing state
   and no window: each is ended at its fifteenth minute and dialled
   afresh 2 to 14 s later, so about sixty stay alive until the wedge
   itself ends. A redial rides the ssh master
   its tunnel already keeps only where that master carries one word
   through to the place within 6 s; one that does not is ended and
   dialled afresh, so a wedged master is not ridden again (9R6RA6
   911d974f: the provider's program's own bound). The way
   this node dials a machine it made by is named
   ahead, and has the fifteen all the same until its program is first
   heard over it in this run, and through the dial that first hears it,
   since a dial's bound is read as it begins: its program waits for the
   machine's key
   first, about eight minutes at the most on a slow boot.
   A `--via` or a vias
   line to the same machine is a way of its own, with the fifteen until
   it is heard over itself. The
   2 GiB is the worst
   where a hung dial ends inside five minutes. WHAT ENDS IT is a
   bound on the dial itself: a provider's program that gives up a tunnel
   bringing no greeting within 13 s (9R6RA6 9f73010b: twice the slowest
   of 59 dials measured with sixty redialling at once, 6.11 s) has a
   hung dial end in 13 s, so a way waits behind the hung for seconds. It
   bounds the wait for the greeting alone: a tunnel that greeted and
   then stalled ran 25 s. The number is WEIGHED AGAIN once that bound is
   live at home, down toward a dozen on a count read at home. Its
   limits: a way is counted until its hello or its end whether or not a
   link has said its machine's name yet, five minutes at the most; for
   one change it was counted so only once named, which on a node just
   started no way is but the one this node dials a machine it made by,
   so there the
   32 held no other (council 000001). A
   way that keeps no name, as a destination a node is started with, is
   counted 30 s, since the node can't see its link stand, and one of its
   links that stands is still counted those 30 s. A line of a file is
   counted until its link ends, which is 30 s on where it says no hello,
   so the five minutes bite for a provider's program alone.
   A turn asked at the socket is not counted, since the node can't see a
   window's program; ending a dial early is a rule of its own, not made.

An end of a link asks at its own machine's node's socket too, and on no
clock: who started the holds it says
(`src/link/presence/told/started.rs`) and how its held sessions
return after a boot and the holds
they stood in before (`src/link/presence/told/returns.rs`). Each
asks inside a pass something else woke, as a store's change, an answer
to the other ask, the pace's own due time or the minute's keep, with
one ask of each kind out at a time for a link, its answer given 5 s.
A hold named no starter
is due again no sooner than 30 s on; a held session is due again no
sooner than that whatever was said of it, and at once where another
hold keeps it; a node that can't answer is asked of the same ones no
sooner than that. The 30 s is a floor under passes other things wake
and never a timer, so a link with nothing to say and no keep due asks
nothing. An ask of returns names 1024 sessions at the most, those never
asked about first and then those asked about longest ago, and none the
link leaves untold, as a worker that tells another few does. It costs
the node one read of its rows; the far end then hears, at once, the
presence of each session a word of which moved, and nothing where none
did.

## 9. A Start Asked While a Worker Machine's Node Restarts

A take of a build restarts a worker machine's node, and for those
seconds no node is at its socket. The worker machine's end of a link
another machine dialled runs apart from its node and outlives the
restart. Until this rule a start that reached it then was refused at
once, though nothing of it had left the link, and its asker lost the
session to a restart it could not see (KP0L6A 82e4f99f, ruled ce94ba22;
PUR3W9 d9338c43 read it on a worker machine).

1. WHAT WAITS. A start the other end asks, where connecting to the
   node's socket finds no node: the socket is gone, or nothing listens
   at it (`NoNode`), and its asker waits long enough for a hold (item
   2). A start the node was asked is never held, whatever came of it,
   since it may have begun. Nothing else waits: an end, a steer, a
   carry and a take are answered as before.
2. HOW LONG. The end that asks a start says on its frame how many
   milliseconds more its asker waits for the answer (`within`), as
   the frame is written; an end another machine dialled is told it
   by its own node, with the ask. The start is held no later than 10 s
   before that (`BEFORE_ASKER`: what a node gives a holder to say it
   holds, `HOLDS_WITHIN`) and 25 s at the most (`NAMED_HELD`), to the
   handing: whatever is not handed to the node by then is refused,
   and a start whose asker waits 10 s or less is refused at once. So
   a start is handed on or refused while its asker still waits,
   whether it names itself or not, and its asker is not told of the
   hold. AN END FROM BEFORE `within` SAYS NO WAIT. Of its
   starts, one that names itself (`once`) is held 25 s: most askers
   wait 30 s at the least (`RELAYED_ANSWERED_LEAST`), but one that
   asks past every machine's room waits what is left of its start's
   time, down to a moment (`past_room_within`), so such a start CAN
   BEGIN AFTER ITS ASKER WAS TOLD IT FAILED, and is found by its
   name: the same start asked of that machine again joins it. One
   that names nothing and says no wait is not held (KP0L6A bfa76e77,
   on council 000007): nothing would find it again.
3. HOW MANY. Eight a link (`HELD_MOST`); a ninth is refused at once, in
   the words a start with no node always was. The eight are handed on
   250 ms apart (`HANDED_APART`), the last 2 s after the node came back,
   so a node seconds old is not handed all at once. The count is a
   link's: a worker machine of several links may be handed one from each
   in the same instant.
4. WHAT ENDS IT. A node answering this link's asking anew, whether it
   takes the link's asks or refuses them, since a start goes to the
   node over a connection of its own; the bound; or the link's end. The
   link asks every 500 ms while its node is away (`ASKED_AGAIN_AFTER`),
   but a link its node last refused asks only every 1 s to 30 s
   (`REFUSED_AGAIN_WITHIN`), so a start held for a node that refused
   the link and then went may run out its bound with the node back.
   HELD ONCE: a start handed on that finds no node again is refused in
   those same words. The hold dials nothing and asks the node nothing
   by itself.
5. WHERE IT DOES NOT HOLD. A link a node keeps in its own process holds
   nothing, since it ends with its node. An end built before this rule
   answers at once, as before. A node this link has found away for a
   minute (`AWAY_MOST`, 60 s) has nothing held for it: a node that
   restarts is back in seconds, one away a minute has stopped, and the
   refusal at once is what lets an asker pass the machine over rather
   than wait out each start's bound. A node away longer than the bound
   loses a start held for it, in the same words.
6. WHAT THE LOG SAYS. Each start that was held says one line as its
   hold ends: handed on, refused with the node away, or refused with
   the node back and its turn too late. Of starts refused with no hold
   (one that names nothing whose asker said no wait, one whose asker
   waits too little, a node away a minute, a ninth) the first
   says one line, and no more is said until a node answers the link
   again, since the far end sets how many of those there are.

Proved in `src/link/tests/node_away.rs`: a start asked with the node
three seconds away is started once it is back; it is refused at its
bound in the old words; of nine asked at once, one is refused and
eight are handed on, no two in the same quarter second; a node back a
second before the bound is handed only the starts whose turn comes by
it; a start that names nothing is refused at once and never handed
on; a node back that refuses the link's asks is handed a held start;
a node away a minute has none held; a start whose asker says it
waits 15 s is held 5 s; one whose asker waits 10 s or less is not
held; one that names nothing is held where its asker says its wait;
the asking end's frame says what is left of its asker's wait; a node
hands a dialled end that wait with the start, and the end says it on
the frame; and
the pins of what was already so (never held once asked, held once, a
socket left with nothing listening, a link that ends, a link begun
with no node, a place given back, 25 s at the most however long an
asker waits).

## 10. Asking After an Arrival

A node that carried a session on, and kept the carry as failed at its
answer step or its start step, asks the node of the machine the carry
went to whether the arrival began no session there (`Unbegun`), at its
own look at its carries: each minute, and as a session is seen to move;
and between two looks as items 8, 9 and 10 say. It dials
nothing, so it takes no turn of the budget (§4): the ask rides the link
that stands, under that link's own wait for an answer, and where no link
stands nothing is asked and nothing is dialled for it. The numbers are
in `src/node/unbegun.rs`.

1. ONE ASK A MACHINE A LOOK, AND FOUR CARRIES A LOOK (`ASKED_EACH`), of
   the newest carry of each session alone. A look whose asks are out
   still asks none beside them. An ask its link dropped unanswered is
   asked once more of a link that took over, as a read is (PROTOCOL.md,
   frame 27): one more at the most, under the same wait for an answer.
2. A CARRY NOT ANSWERED YES WAITS: 60 s (`AGAIN_AFTER`), doubled each
   time to 15 min (`AGAIN_MOST`), whatever came back: a no, a refusal, a
   node too old for the ask, no link, no answer. So one carry costs its
   far end seven asks in its first hour and four an hour after, and
   what item 9 adds. No jitter: no connection is opened, and each node
   asks at its own look's phase.
3. IT ENDS. A carry is asked after for a day from when it was ordered
   (`ASKED_FOR`), about a hundred asks at the most, and then rests
   closed until a person opens it. One answered yes is asked after no
   more, nor one whose session stands or is held here again, or is seen
   held where it went. A machine that refuses every ask, as one whose
   sessions run as its node's own account does, having no end it can
   prove, is asked those hundred for a carry and no more.
4. WHAT AN ASK COSTS THE FAR END: one listing of its holds and a look at
   its presences and its records of sessions, off its loop. It answers
   only the end of its link with the machine that asks, so no session
   there or here can make it read. An ask that names more than 128
   bytes of session or 64 of hold is refused at the link's end, and
   what either says in its log of the asks is paced: the end once a
   reason while its link stands, the node once in ten minutes for an
   arrival and an answer.
5. THE WAITS ARE KEPT WHILE THE NODE RUNS. A node started again asks at
   its first look as at any other: up to four such carries, one a
   machine, and the rest at the looks after. So a take of every worker
   machine at once has each worker machine ask after what it left, four
   asks at the most.
6. A CARRY STILL WAITING ASKS TOO, EACH TEN SECONDS OF ITS WAIT AND
   AS IT RUNS OUT. A carry the node carries on, in its five minutes to
   see its starts run, asks the same node the same thing of each start
   unseen whose pi hasn't ended there, by the session and the hold its
   start was answered with: no sooner than 10 s (`ASKED_EVERY`, in
   `src/carry/answer.rs`) after the wait began or the last such ask
   was answered, and once more as the wait runs out. A yes ends the
   wait at once and fails the carry, its line saying the failure arose
   where it went (item 10): an arrival that refuses what it was
   handed ends within seconds, and its session runs on neither
   machine until its carry fails. Where, as the wait runs out, that
   node answers no because a hold of its own that runs is that
   arrival's or names the session, the arrival still runs, and the
   five minutes begin again; any other answer then, a parked hold, a
   refusal, a node too old for the ask, no link or no answer, leaves
   the carry to fail as it does, and while the wait goes on each of
   those changes nothing. So a start unseen costs its far end 30 asks
   in five minutes and 1,440 in the four hours the wait may last (§1,
   the row of a carry waiting to see its sessions run). A FAR END
   THAT IS SLOW WIDENS IT: the ten seconds are counted from its
   answer, so one that takes the link's whole wait to answer is asked
   no oftener than each 40 s. No jitter: nothing is dialled, and each
   carry counts from when its own wait began. A node that has stopped
   asks none, and a command's own carry, which has no link to ask by,
   asks none.
7. A CARRY THAT ENDS AN ARRIVAL ASKS ONE END A RUN-OUT. Where the
   machine it went to is asked each start first and has not said it
   holds a start's done file, the carry of item 6 asks that machine,
   as its wait runs out with that start's arrival still running, to
   end the hold (`End`, as the start's relayer), after one more
   `Sessions` ask of its own node: one end for each such start, under
   an end's own wait for an answer (10 s of grace and the link's
   wait). An end that machine refuses, or that no link carries, is
   asked again only as the next wait runs out, five minutes on, so 48
   in the four hours at the most; one that ends its hold is the
   carry's last ask. No jitter: nothing is dialled.
8. A CARRY FAILED AT ITS START WAITS OUT THAT START FIRST: 90 s
   (`START_ANSWERED_WITHIN`, in `src/link/starts.rs`) from when the
   node kept the failure, which is no earlier than the start was
   asked. Inside it the end of a link may still hold that start for a
   node that is away and hand it on (§9), and a yes then could be
   followed by the session beginning there. A look inside it asks
   nothing of that carry, and the asking is woken for that carry as
   it ends, by one sleep to the soonest such end and no poll. A node
   started again counts from the time kept, so it waits out what is
   left and no more. A failure whose line says no time is asked
   after by none. The asked node says no while a start of the
   session is in hand there, for as long as it holds one so: 11
   minutes at the most. WHERE IT DOES NOT HOLD: an asked node from
   before a start in hand was read answers by its holds and
   records alone, so where it took such a start and no hold stood
   of it 65 s on (the 90 s less the 25 s an end of a link holds a
   start at the most) it may say none began, and the session then
   runs on both machines. No start's time in hand is measured.
9. A CARRY NO LINK REACHED IS ASKED AFTER AS A LINK TAKES ITS
   MACHINE'S ASKS, by no look and no dial. An ask that found no link
   said nothing to that machine and cost it nothing, so the wait it
   left (item 2) is cut short once, its length kept for the ask
   after. Woken so, or as item 8 says, the asking asks after the
   carries it was woken for and no other, one of a machine and four
   at the most (item 1): a link that comes back costs its far end
   one ask, and another carry that went there waits for its look.
10. A CARRY WHOSE OWN WAIT HEARD A YES IS ASKED AFTER AS ITS FAILURE
    IS KEPT, by no look and no dial. What a carry hears starts
    nothing: its failed line says the failure arose where it went,
    and the node asks that machine itself, once, as it keeps that
    line, where the looks would ask a minute on at the most. The
    asking is woken for the carries kept so and no other, one of a
    machine and four at the most (item 1), and where a look's asks
    are out still they are asked after as those come in. Not
    answered yes, the carry waits as any does (item 2). So such a
    carry costs its far end one ask sooner, and none more.

Red cases, in `src/node/tests/unbegun.rs`: a carry answered no is asked
after by no look right after, nor short of its minute, nor then short of
its two; a carry failed at its start step inside that start's wait,
one whose session a hold here names and an end that doesn't say it
carries the ask are each asked nothing; three asks answered alike are
said in the log once. In `src/node/tests/unbegun/failed_start.rs`: a
carry failed at its start is asked after once its start's wait is
over, at a look, as that wait ends and as a link takes its machine's
asks, by a node started again too; its session runs here again on
the far node's yes and is started by none on its no; woken, the
asking asks after one carry of a machine and four at the most; and
a machine says no of an arrival whose start is in hand there. In
`src/carry/tests/arrival_runs.rs`: a start whose arrival still runs is
waited for afresh each time its wait runs out, and asked after by the
hold its start was answered with; one that runs past four hours fails
its carry; a start whose pi ended there, and a carry whose node
stopped, ask after none; a start unseen is asked after each ten
seconds of its wait, and one whose arrival is said to have begun no
session fails its carry then, as arisen where it went, though another
still arrives; an ask as the wait goes on that isn't answered yes
changes nothing. In `src/node/tests/unbegun/still_arriving.rs`: a
carry whose failure arose where it went is asked after as it is
kept, by no look. In `src/carry/tests/arrival_ended.rs`: an
arrival with no done file to begin from is ended once as its wait runs
out, and its carry fails saying so; one that wasn't ended is waited
for afresh; one whose done file is held, of which what is held can't
be told, or that the last look sees run or can't read, is ended by
none.

## 11. The Watch of the Here Mark

A node told the file that says whether the person is at its machine
(`mycelium node --here-mark FILE`) watches that file's folder, and a
change that names the file wakes the end of each of its links (item
3), which says its machine anew. Until then a link said the
word as it began and at each keep, so a worker machine learnt it up to a
minute late. It dials nothing and asks nothing far. The numbers are in
`src/link/here_watch.rs` and `src/facts.rs`.

1. ONE WAKE A SECOND (`WAKES_APART`), however often the file changes. A
   change heard inside that second is kept, one at the most, and wakes
   the links at its end, so the word the file comes to hold is always
   said. No jitter: nothing is dialled, and each link writes one frame
   on a connection that stands.
2. ONE FRAME A LINK A WAKE, AND OFTEN NONE. The node reads the file
   once a wake, away from its own loop, and wakes each end with the
   word it holds. An end that said that word last, or would have to
   a far end that takes no facts, measures nothing;
   another measures its machine and says it only where its node
   answered and the word is another than that end said last. A file
   written again with the word it held costs no measure and says
   nothing, so nothing of the machine is rewritten where it is heard;
   the next keep says when it was last heard.
3. IT WAKES NO LINK THAT ISN'T THERE. A link at rest has no end, and
   hears the word as it is dialled again for another reason. The end
   of a link another machine dialled runs apart from the node, which
   writes it one line over the connection that carries its asks, where
   the link said it reads one (section 16, item 3): it weighs the word
   as an end the node keeps does. One from before that line says the
   word at its next keep, as before.
4. THE KEEP IS THE FLOOR. Where the folder can't be watched the node
   says so once and each link says the word a minute apart, as before.
5. NO MARK IS SAID ONLY WHERE THERE IS NONE. A file met empty within
   100 ms of its writing is read once more that long after
   (`EMPTY_AGAIN`), on the thread that reads it, never the node's own
   loop for the watch's read, before it is said to hold no word. An
   end whose node did not answer it says its machine
   with no mark, and the end that hears that keeps the mark it held,
   with when it heard it: only a word the node answered takes a mark
   back. A worker machine that kept none would read the person as there.

Red cases: in `src/node/tests/here_mark.rs`, a change of the file is
said on a link inside ten seconds, either way, and five writes inside a
quarter of a second are said in three words of the machine at the most,
the last of them the word the file came to hold; in
`src/link/tests/here_mark.rs`, a word its maker's node did not answer
takes back no mark, a mark said again unchanged moves only when it
was heard, and a file written again with the word it held costs a link
no measure, one whose far end takes no facts too; in `src/facts.rs`,
a file met empty as it is written is read once more. Pinned: a file
written again with the word it held says nothing on a link, and a
pipe laid at the file is no mark and holds nobody.

## 12. A Stop's Record Asked of a Worker Machine

A stop the person said is kept on a worker machine by one ask of home's
node for each worker machine (`Stops`, `mycelium stops`). MYCELIUM
RETRIES NONE OF IT: no node and no link asks a stop again, holds one to
ask later, or dials for one. The tool that hears the person's stops
holds each stop and asks again, and this section is what that tool may
count on and what a try of its costs.

1. WHAT A TRY COSTS. Home's node: one judging of who asks, and one line
   handed to the link that is up. The link: one line of at most 32 KiB
   (`Record::MOST_BYTES`), and no dial. The worker machine: its end's
   three checks, one ask of its own node, one judging there, and then
   one file written with two syncs, or one file read and removed with
   one sync, off its loop. A try that reaches no link costs home's node
   the judging alone, and is answered at once.
2. IT DIALS NOTHING. A worker machine whose link the node lets rest
   stays at rest, and is answered `unreached` as a worker machine no
   link reaches is. A stop said for sixty worker machines is sixty asks
   of home's node and no dial, where every other ask that names a
   machine dials it first (§2).
3. HOW LONG A TRY WAITS. 30 s for the worker machine's answer
   (`ANSWERED_WITHIN`), then `unknown`. A link that dropped with the ask
   on it is `unknown` at once. Nothing is asked of a link that took
   over.
4. WHAT THE ASKER DOES WITH EACH ENDING. `unreached` and `unknown`: ask
   again, a minute apart a worker machine, for as long as the stop
   stands, since a worker machine that links later holds nothing until
   it is asked. `unknown` is safe asked again: a record kept twice is
   the same bytes, and one dropped twice is as gone. `refused`: the
   worker machine answered, so it is in reach; say why and ask no more
   of that machine for that copy; a keep refused for a record there sent
   later is one the asker has overtaken, and the newest copy is what it
   asks. `unasked`, status 64: refused on the asker's own machine with
   no link tried, so it says nothing of the worker machine's reach and
   no wait is cut by it; asked again the same way it ends the same.
   `not-its-maker`, `no-folder`, `too-old`, and status 64 with no word
   from a client before the act: nothing on this road will keep it
   however often it is asked. On each of those, `unasked` among them, go
   on by the road from before it, a command run on the worker machine as
   the person's. Status 1 with no word is the command's own failure, as
   where this machine's node couldn't be asked: ask again at the next
   look, with no backing off, since that node is back in seconds.
5. WHAT BOUNDS IT. From 256 records a worker machine (`MAKES_ROOM_AT`) a
   keep of an id not there takes the place of the resumed record sent
   longest ago, so an asker that resumes by keeping and never drops
   leaves no worker machine's disk or sessions paying for the resumed. A
   stop that stands is never taken away, and is kept however many stand,
   up to 4096 (`MOST_RECORDS`), the one guard of the worker machine's
   disk; past 256 standing, each keep of a new id reads every record
   there once. The node keeps no count of asks and paces none: an asker
   is the person's own tool, judged the person at home's node, and any
   other is ended `unasked` there with nothing handed on.

Red cases, in `src/node/tests/stops.rs`, `src/link/tests/stops_kept.rs`
and `tests/stops.rs`: a stop asked of a machine at rest dials it not and
waits no time; one asked where no link reaches is `unreached` and says
no line of a dial; one put to a link that drops is `unknown`; an end
that doesn't say `stops` is asked none and a steer after it is the next
frame it hears; and each ending has a word and a status of its own.

## 13. A Hold's End a Machine Outlives

A node keeps a line for each hold a session stands in, where a boot
can't take it (`src/node/comes_back.rs`; PROTOCOL.md, A Held Session).
It dials nothing, asks nothing far and tries nothing again: this
section is here for its two waits.

1. TWO MINUTES (`OUTLIVED`). A line whose hold ended with no end asked
   and no carry is kept, the end's time beside it, and taken away at
   the first look two minutes or more after that end. A shutdown ends
   every program on the machine, and a node still looking would read
   each as a session that ended by itself; two minutes is longer than
   a machine takes to go down once it has begun. An end asked, and a
   session carried from here, take the line away at once.
2. WHAT IT COSTS. A look reads the folder of lines and the folder of
   holds, each a listing and a small file a hold, once a minute, and
   writes a line only where it changed. A judgement that finds a
   session standing where the one before didn't, in a hold or in
   none, or a hold lying here that lay at none before, reads them
   once more and writes a line only of a session no other line
   names, as the store's change brings it and on no clock
   (`src/node/line_kept.rs`); one that finds nothing anew reads
   neither. No timer is kept: the wait is
   judged by the times the lines hold, so a node started again inside
   the two minutes judges it the same. The look that begins sessions
   again lays the line of a hold that resumes a kept session before
   it lets the old line go. Where that line can't be written the old
   one stands and the next look tries again, once a minute as the
   look itself comes and on no timer of its own, for as long as the
   hold has no line; the log says it once.
3. WHERE IT ERRS. A session that ended by itself inside the two
   minutes before its machine went down is kept, and is one of those
   the machine is said to have held. One that ended and was outlived
   is never kept.
4. A DAY (`ASIDE_FOR`, `src/node/comes_back/past.rs`). A line taken
   away as outlived is laid aside beside the lines, where no boot
   and no look reads it, for a regrow asked within the day
   (PROTOCOL.md, The Socket, `"Regrow"`). It is judged by the end
   the line says, at each minute's look and on no timer, so a node
   started again judges it the same and a regrow that took it back
   and was refused lengthens nothing. At most 256 are kept, the
   newest ended, and a look lists the folder once more for them.

Red cases, in `src/node/tests/comes_back.rs`: a hold ended a minute
ago by a signal nobody asked keeps its line with the end's time; one
ended three minutes ago is taken away; one gone with nothing kept of
how is counted from the look that found it gone; an asked end and a
carried session go at once. And in `src/node/tests/line_kept.rs`: a
session first found in a hold, and a hold first found naming a
session no hold seats, each have a line with no look run; a session
an older line names, found in another hold, keeps that line alone
until the look; a session that ends writes none; a line let go as a
hold resumes its session is laid as that hold's line first; and two
lines of one session where one took the other over begin it once.
And in `src/node/tests/regrown.rs`: a line outlived is laid aside
and read by no look, a regrow takes it back, and one a day old, one
whose session a line names, one unread and the oldest past 256 go.

## 14. Sessions Begun Again After a Boot

A node begins again the sessions the boot before this one ended, from
the lines it kept of their holds (`src/node/begins_again.rs`;
PROTOCOL.md, A Held Session). It dials nothing and asks nothing far:
each start is one ask of this machine's own node. This section is
here for its pace, since a machine that held eighteen sessions comes
up owing eighteen starts at once.

A NODE STARTED TO BEGIN NONE ASKS NOTHING HERE. With
`--boot-begins-none` (or `MYCELIUM_BOOT_BEGINS_NONE` in its unit) no
look of this section begins, marks or reads anything: the lines are kept
and told, each row waits saying so, and a hand begins each session, at
whatever pace that hand keeps, which nothing here bounds. It is for a
person's machine whose shell brings his sessions back itself, and comes
off when that shell's press reaches a session the node began; no worker
machine takes it. WHEN IT COMES OFF, THE HERD IS EVERY BOOT'S: under the
word no line an earlier boot left is let go but one whose session stands
in a newer hold, so the first look of a node started without it owes a
start for each line of every earlier boot that still waits, one after
another under items 1 and 2, and nothing bounds how many boots' lines
those are. They are read by `mycelium holds kept` and judged by a hand
before the word comes off. The items below are of a node started without
it.

1. EVERY ONE AT A LOOK, ONE AFTER ANOTHER, EACH ONCE THE ONE BEFORE IS
   HERE, and a look a minute, the first as the node starts: a machine
   that held twenty-eight is asked for twenty-eight starts at its first
   look. Each is answered once its holder holds. The look then waits,
   before it asks for the next, until the session it just began says it
   is here (a presence of it on this machine saying it runs) or 8
   seconds have passed (`HERE_WITHIN`, `src/node/begun_paced.rs`),
   whichever comes first. THE EVENT LEADS: the node is told as its
   sessions move and reads them then, on no clock; the seconds only cap
   the wait, so a pi that never says a presence holds no other back for
   longer. THE WAIT FALLS AFTER the holder's answer and after the line
   is marked as asked, so it lengthens no start's own going: a second
   start of that session is refused as being reopened only until its
   hold is listed, as before. A line refused or let go costs no wait,
   and the look waits on nothing after the last one it begins. THE
   NUMBERS: measured, a pi a worker machine's node began after
   a boot said its first presence 24 seconds after its begin. At that
   cost three are starting at once at the most, and twenty-six are all
   asked for some 200 seconds after the first (25 waits of 8), the last
   of them here 24 seconds on; where each is here inside the 8 seconds
   one starts at a time, and the look takes as long as they take. No two
   looks begin at once: a look that finds the one before still beginning
   begins nothing, so a look that waits holds the minute's looks back
   until it ends, and a line that comes due meanwhile is asked at the
   first look after it. The minute's keeping of the lines goes on beside
   such a look, so each line is read again from its folder once the wait
   before it is over and asked only where it is still kept and still
   due. WHAT BOUNDS IT: the one at a time; that wait; item 2's read of
   memory before each; and the most sessions the machine says it holds,
   past which a start is refused and waits (item 5). NOTHING ELSE: no
   count a look. WHAT IT DOESN'T BOUND: a node started again while a
   look waits asks for its next line at its own first look, whatever was
   begun a moment before, so one more is starting at once for each such
   start of the node; a session that says it is here may still be
   reading a long log; and nothing here counts what a starting pi asks
   of anything but this machine. A pi takes
   its memory after its holder answers, so the read before the next
   start doesn't yet see it, and item 2 allows for it: a machine with
   room for what it held before the boot begins every one, and one whose
   sessions were parked to make room begins what it has room for.
2. MEMORY IS READ BEFORE EACH START, WITH WHAT THE LOOK BEGAN
   ALLOWED FOR. Where under a fifth of the machine's memory is free
   (`MemAvailable` against `MemTotal`) no more is begun at that
   look, which the log says once until a look finds enough, and the
   rest wait for a look that finds more free. A session begun takes
   its memory only as its pi reads its log, so each one the look
   began that isn't here yet (no presence of it on this machine
   says it runs) is allowed 512 MiB off what the kernel says is
   free (`ALLOWED_KIB`, `src/node/begun_memory.rs`), and the look
   stops where what it began would leave under a fifth. NO COUNT,
   AND NO WAIT BUT ITEM 1'S: a machine with memory for every session
   begins every one at one look; one that parked sessions to make room
   begins what it has room for and the rest at the next look, a
   minute on, when those begun have taken theirs where the kernel
   reads it. THE NUMBER: measured, the twenty-six
   sessions a laptop held, an hour after they began and at rest,
   took 357 MiB each at the median and 478 at the most, a pi with
   its children; a worker machine's pi six hours into its work took 623.
   WHAT IT DOESN'T BOUND: a session that says it is here is allowed
   nothing more, though it may still be reading a long log; a look
   allows nothing for what the look before it began; a session at
   work grows past the number. Where memory can't be read, as on a
   Mac, nothing is read or allowed, it never holds a start back,
   and a look is paced by each start's answer alone.
3. ONCE A BOOT, ONLY FOR WHAT ANOTHER ASK WOULDN'T MEND. What a
   start came to is kept on its line with the boot it was asked in.
   One that began, or was refused for its line (one that names no
   fence the node can tell) or because the machine has no folder its
   line names, is asked nothing more until the machine next boots,
   and is said in the log once with why. Every other refusal is
   item 5's. The folder is judged by the one refusal: a folder on a
   disk that comes later in the boot is still given up on.
4. HELD BACK, NOT ASKED, WHILE THE MACHINE COULD RUN NONE. A return is
   no new session, so its start tolerates the marks this machine
   declares to keep new work off itself. Before each start the node
   reads the machine as placement does, and where the machine's own
   record says a session there would lack a thing, or a condition of the
   machine refuses every start, it asks for none at that look and marks
   no line; the log says so once for a cause. A record that doesn't say
   holds them back the same way: where the node is told of a record
   and it isn't there (a boot empties its folder, and nothing orders its
   first write ahead of the node's first look), can't be read, or wasn't
   kept within two minutes of now, none is asked, and the log says which
   of the three once. The cost is a machine whose record's keeper never
   writes: it begins no return until the record says, and the log's line
   is where that is read. THE EVENT that ends it is the record saying
   nothing is lacked. The node watches no file for it: it reads that
   record at each minute's look, so the returns begin at the first look
   after the record clears, a minute after at the most, every one at
   that look.
5. ASKED AGAIN WHILE THE BOOT LASTS, FOR ALL ELSE. A start refused
   for anything but its line or its folder keeps on its line how
   many times it was so refused, and one word made of what the
   machine declares and what its own record says a session there
   would lack: no machine takes it now
   (placement's `nowhere`, as on a machine that holds as many
   sessions as it may), the hour's limits on agents' starts hold it,
   a start of it is still going, the node couldn't start what holds
   it, and any cause this page doesn't name. It is asked
   again at the first look that finds that word changed, and else
   after a wait of 1 minute that doubles with each refusal to 16
   minutes (`WAITS_MOST`) and stays there. Sixteen, since room
   freed is then taken within a quarter of an hour, and a line
   refused a whole day costs ninety asks of this machine's own node
   and nothing far. WHAT STOPS IT: the line begun; the line let go,
   as one whose session runs, left or is resumed by a hold here; a
   refusal for its line or its folder (item 3); and the boot's end,
   after which the next boot asks it afresh. No count ends it while
   the boot lasts: a count would make a cause that passes late a
   lasting one. Asks go the fewest times refused first, every line
   that is due at a look, one after another, so thirty such lines
   cost thirty asks at one look and, from their fifth refusal,
   thirty asks in sixteen minutes.
   There is no jitter, since nothing is dialled and no two machines
   share a look. The log says it once for a session and a cause, and
   the line keeps the refusal's first 240 characters and a count of
   the rest. A node started again in the same boot reads the pace
   from the line; where the line can't be written the pace is kept
   in the node's memory, and a node started again asks it afresh.
   A REFUSAL THAT NEVER PASSES, other than a folder that is gone, is
   so asked each 16 minutes for the whole boot: the node can't tell
   it from one that passes late. WHAT BOUNDS IT is the boot alone.
   WHAT IT COSTS is one start judged by this machine's own node and
   one refused line in the book of starts an ask, ninety a day a
   line, and none of the hour's limits on agents' starts, which a
   refused start spends nothing of. IT ASKS NOTHING FAR, from
   main's 1235th: a return this machine doesn't take is answered by
   this node's own placement alone. Until then each such ask also
   ran every provider's program for what it offers, up to 30
   seconds each, and made nothing. A SESSION THAT RAN IN A FENCE is
   begun as an agent's start, so while the person's stop of agents'
   starts stands, or can't be read, its line is passed over: asked
   nothing and marked in nothing, which the log says once until a
   look finds the stop lifted. The look after the person resumes
   them asks every such line, however long it waited.
6. WHAT A TRY COSTS. The folder of lines is read whole as a look
   begins, after each wait of item 1, for each due line whose
   session a hold here already resumes, and as the look ends; for
   each line asked, one reading of this machine's sessions, one
   start judged and held by this node, the line written once, and
   where the start is refused one line in the book of starts. For
   each line the look comes to start, a reading of the machine's
   declaration and its own record, and one more a look where a line
   keeps a wait, whichever boot marked it; for a line whose session
   ran in a fence, one read of the person's stop a look.
7. A TREE THAT WASN'T ENTERED IS ASKED AGAIN, ON ITEM 5's WAIT. A
   session that ran in a tree its machine cut is begun again within
   that cut, and its start is answered once its holder holds: where
   the cut then fails nothing runs, and the line reads as begun
   (`src/node/tree_again.rs`). The first look ten minutes or more
   after that start marks the line as item 5 marks a refusal, with
   one wait more than it was so marked before, only on word that
   the session never ran: this machine's presence of it was last
   written before the start, it doesn't run here, and no hold here
   resumes it. NO NEW CLOCK: the mark is made by the minute's look
   that keeps the lines and the ask by item 1's look, so ONE SESSION
   COSTS ONE ASK each 11, 12, 14, 18 and then 26 minutes or more:
   the ten minutes, then item 5's wait. WHAT ONE MORE ASK COSTS: one
   start judged and held by this node, one run of the machine's cut
   program by the kept name, and ten minutes on one reading of the
   holds. THE HERD: such lines are begun by item 1's look with every
   other, one after another, none while memory is short or the
   person's stop holds; a line is marked only once no hold resumes
   its session, so it has one cut in flight at the most, and the
   lines whose cut keeps failing come round again each 26 minutes
   or more. NOTHING OF THE NODE'S BOUNDS HOW LONG ONE CUT RUNS: that
   is the declared program's own, as is what a failed cut leaves
   behind; the node's words write nothing. WHAT ENDS IT: the
   session running here; a presence of it written since a begin,
   which says it ran; a hold here that resumes it, while it lies; a
   refusal for its line or its folder (item 3); and the boot's end.
   No count ends it. Where no presence of the session is here the
   look can't tell, says so once and asks nothing.
8. A HOLD THAT ENDED BEFORE ITS SESSION WAS HERE IS ASKED AGAIN, ON
   ITEM 5's WAIT. A start is answered once its holder holds, so a
   session begun again whose program then exits reads as begun
   (`src/node/begun_died.rs`). The minute's look that keeps the
   lines marks such a line as item 5 marks a refusal, with one wait
   more than it was so marked before, only on word that the session
   never said it was here: the hold kept how it ended and that is a
   failure, the session doesn't run here, no hold here resumes it,
   and no presence of it here was written since the begin. Where
   the hold kept no end, a line with no tree is marked ten minutes
   after the begin, on the word item 7 takes. NO NEW CLOCK: the
   mark is the minute's look's and the ask item 1's look's. WHAT
   BOUNDS IT: ONE SESSION COSTS ONE START each time item 5's wait
   is over after a mark: 1, 2, 4, 8 and then 16 minutes after each
   mark, and a mark comes at the first minute's look after the
   hold's end, so never two starts of one session inside a minute
   and, once doubled out, one each 17 minutes or so. WHAT ONE MORE
   ASK COSTS: one start judged and held by this node, one login
   shell, and whatever the program does before it ends; and at each
   minute's look, for each line begun and not here, one listing of
   the ends kept on this machine, 512 read at the most. THE HERD:
   such lines are begun by item 1's look with every other, one
   after another, none while memory is short or the person's stop
   holds. NOTHING ENDS IT FOR GOOD while the boot lasts but the
   session running here, a presence of it written since a begin, a
   hold here that resumes it while it lies, its line let go, or a
   refusal for its line or its folder (item 3). No count ends it: a
   program that fails at every start is begun again each 17 minutes
   or so until the machine boots, and the log says why once each
   time. A HOLD ENDED AS ASKED, or whose program ended well, is
   asked nothing.
9. THE FIRST LOOK'S END WAITS ON ONE JUDGEMENT, ASKED AGAIN A
   MINUTE ON. Once a boot's first look ends, or at once on a node
   started to begin none, the node asks one judgement of its own
   sessions and waits for it, 60 seconds at the most
   (`JUDGED_WITHIN`), before its machine's record says
   `first_look_over` (`src/node/first_look.rs`; PROTOCOL.md, The
   Daemon Interface). Where none ends in that time nothing is said,
   and the look after, a minute on, asks again: ONE JUDGEMENT A
   MINUTE, of this machine's own sessions, asked of nothing far, and
   one such wait at a time. WHAT IT COSTS: that judgement, which
   reads this machine's presences and holds once; and until the word
   is said, on a node that begins sessions, one read at each look of
   a file of 256 bytes at the most beside the kept lines. WHAT ENDS
   IT: the first judgement that ends inside its 60 seconds, after
   which nothing more is asked for as long as the node runs. NO
   COUNT ENDS IT: a node whose judgements never end asks one a
   minute until it is stopped, its record says `false` for as long,
   and a reader that waits on the word waits with it.

Red cases, in `src/node/tests/begins_again.rs`: three lines make
three starts, in order, and none at the next look; a start that
fails is
kept on its line and not asked at the next look; and a machine short
of memory begins none at two looks, says so once, and begins them
when it is not. In `src/node/tests/begun_later.rs`: a return is
begun on a machine marked to take no new session; one held back for
what its machine's own record says a session there would lack marks
no line and is begun at the look after that record names no lack;
thirty held back are all begun at that look;
and one
no machine takes now is asked again at the pace its line keeps, and
at once when what the machine declares changes. In
`src/node/tests/begun_whole.rs`: five lines are all begun at one
look; four refused for good cost a fifth no turn; a machine that
declares its agent by a path in the store, or by another name than
`pi`, has each session begun by that program with the words a
machine declaring `pi` gives its holder; a model that is no plain
name is refused for its model; a line not asked yet is told
with what it waits on; five on a machine with memory for three are
begun three at one look, which says why it stops, and two at a
later one; and five that each say they are here before the next is
asked are all begun at one look. In
`src/node/tests/tree_again.rs`: a session whose tree wasn't entered
is left as begun while a hold here resumes it, marked once none
does, told as waiting and asked again at the look that finds its
wait over; and one whose presence was written since its begin is
neither marked nor said. In `src/node/tests/begun_died.rs`: a
session begun again whose hold kept a failing end is marked at the
next look with the hold, the program it was begun as and how it
ended, told as waiting, its last line said once, and asked again at
the look that finds its wait over; and one with no tree whose hold
kept no end is left as begun for ten minutes and marked after. A
pin there: one whose hold was ended as asked, and one whose
presence was written since its begin, are not marked.

## 15. A Session's Entries Asked of Another Machine

The person's own login asks a node for a session's entries, and a
session the record shows on another machine is asked of that machine
over the link that reaches it, whichever of the two dialled it
(`src/node/entries.rs`; `Asks::entries` in `src/link/starts.rs`;
PROTOCOL.md, where a session's entries are said as data). Nothing
here loops and nothing is asked again. This section is here for
what one ask may hold, and for how long.

1. ONE ASK, NEVER AGAIN. The node puts the ask to the link once. An
   ask the link's end doesn't take within 30 s (`ANSWERED_WITHIN`),
   one whose link dropped first, and one that an end or a link too
   old for it can't be handed are each refused to the asker, saying
   which. The node asks no machine again: the person's program asks
   again by its own hand.
2. ONE OF FOUR TURNS, 385 SECONDS AT THE MOST. The ask takes one
   of the 4 turns the person's login has for sessions here
   (`HERE_AT_ONCE`) before it is put, and keeps it until its answer
   is let go: up to 25 s for a link let rest to be dialled again
   first (`DIALLED_WITHIN`), up to 30 s to be taken, then 330 s
   (`LONGEST` and `LAST_WITHIN`) until the node hangs up on an
   answer that hasn't ended. An ask past the four, far or near, is
   refused at once in the busy words and never waits. ITS COST:
   four far asks that are taken and never answered refuse the
   entries of a session HERE for that long. While the link is
   awaited and the ask is being put, neither its asker's hang-up
   nor that clock is watched.
3. TWO OVER ONE LINK, AND EIGHT THAT FOLLOW. The other machine's
   end answers 2 at once over one link (`AT_ONCE` in
   `src/link/entries.rs`) and, apart from them, 8 that follow
   (`FOLLOWS_AT_ONCE`, which is its node's 8); its node answers 4
   made over links in all (`AFAR_AT_ONCE`) and 8 that follow
   (`FOLLOWS_AFAR_AT_ONCE`); one past any of them is refused
   there, which the asker hears as the answer's end, after it was
   told which machine is asked. Asks by sessions are counted apart
   at both: 2 and 8 over one link, and at the node 4 and 8
   (`AS_SESSIONS_AT_ONCE`, `FOLLOWS_AS_SESSIONS_AT_ONCE` in
   `src/node/entries/turns.rs`), so agents that all ask at once
   refuse one another and never the person, and the person's asks
   refuse no agent's.
4. NO MORE THAN EIGHT AHEAD. The other end says no more than eight
   pieces ahead of those this end handed its asker (`RUN_WINDOW`;
   over a link that machine dialled, `RUN_AHEAD` between this node
   and the link's process too), so a reader that writes faster than
   the asker reads waits there. This machine's end of the link
   counts none of them: an end over there that keeps to no window
   is held by nothing here but the answer's clock. The node does
   count what a link that machine dialled writes it, and lets go
   the ask of one that writes more than eight ahead.
5. THE FAR READER ENDS WITH ITS ASKER. An asker that hangs up, and
   the node's own hang-up at its clock, let the ask go over the
   link, which ends that machine's reader, as the link's own end
   does; that machine's node ends it at bounds of its own besides.
6. A FOLLOW IS ASKED AGAIN BY ITS ASKER, NEVER BY A NODE. An ask
   that says `follow`, of a session here or on another machine, is
   answered as entries are written, under the bounds any ask has:
   300 s (`LONGEST`), but where it is asked on the session's own
   machine (item 8), and the most bytes (`SAID_MOST`), at either of
   which the node that runs the reader ends it with a `Cut`. That
   node says `Quiet` each 15 s (`QUIET_EVERY`) in which it sent
   nothing, so an asker need not guess by a clock of its own
   whether a quiet answer has died. WHO ASKS AGAIN, AND ON WHAT:
   the asker alone, on a `Cut` (after the entry it names, the
   whole where it names none) and on a link lost or a node that
   hung up (after the last entry it read whole). No node asks
   again, here or over a link, and no node keeps a follow across
   its own restart. WHAT AN ASK AGAIN COSTS: one reader run on the
   session's machine, handed `after`, and one turn; over a link,
   one of the 8 follows its far end answers at once besides (item
   3). A
   session followed for an hour has a reader run for it twelve
   times at the least, but one followed on its own machine, which
   has the one (item 8). WHAT BOUNDS THE HERD: follows take turns of
   their own, 8 here (`FOLLOWS_HERE_AT_ONCE`) and 8 made over
   links (`FOLLOWS_AFAR_AT_ONCE`), beside the 4 and 4 of the rest;
   a ninth is refused at once, never held, in words that tell its
   asker to ask without following and to follow again only once
   one has ended. A node that starts again under any count of open
   pages so runs 8 followed readers for the person's login at the
   most and 8 for links, and 4 and 4 more for askers that fall
   back to a read. ITS COST: the node paces no asker, so one that
   asks to follow again at once after each refusal is refused as
   often as it asks, each a line written and no reader run; and 8
   pages that follow refuse a ninth its follow for as long as they
   stay open, though never a read for want of a turn a follow
   holds, of a session here or on another machine: over a link a
   follow takes none of the 2 turns a read has (item 3). An end
   from before that count answers 2 of both kinds together, so of
   a machine on such a build two pages that follow have every
   further ask for its entries fail for as long as they stay open.
7. THE COMMAND THAT FOLLOWS ASKS AGAIN AT A `Cut` AND NOWHERE
   ELSE. `mycelium entries --follow` is such an asker. WHAT ASKS
   AGAIN, AND ON WHAT: the command, at once, on a connection of
   its own, each time by something the node said. (a) After the
   entry a `Cut` names, where
   that isn't the one the command asked after and that answer
   held a whole line, which the command printed: a node names an
   entry having sent it whole, so each such ask has read
   something new, and a log of any size is read in asks that each
   end; such an ask says no `last`, whatever the first said
   (`--last`), so all that follows the entry is said and a count
   of the last leaves out nothing written since. (b) The same
   again (its `last` with it, whether that answer held a whole
   line or none: a reader only slower than the node's quiet is
   asked for its page again and never for the whole log, and the
   count leaves out only what the log gained past it while no
   answer read it),
   where the node said `Quiet` in that
   answer, no line was cut short, and the answer ended no sooner
   than 15 s after its ask: a node says `Quiet` only having sent
   a follow nothing for 15 s (`QUIET_EVERY`), and the command
   holds the answer to that time by the one clock it reads, so
   each such ask cost a wait of the node's own, whatever the node
   said, and where the session wrote nothing it is one ask each
   300 s (`LONGEST`) over a link and none on the session's own
   machine (item 8), but the one a session carried to another
   machine costs: a node cuts the follow of such a session only
   after a `Quiet` said in the same answer (item 8), so the
   command asks again there whatever that answer held, and its
   ask is put over the link. Until the change after 11 December
   2026 it
   took the node's `Quiet` for the wait, and one saying `Quiet`
   and `Cut` at once was asked again at once, without end. WHAT IS
   NEVER ASKED AGAIN: a `Cut` that is neither, which says nothing
   of what asking again would read or cost, ends the command 75;
   a refusal, a reader that failed, a node that hung up and a
   link lost each fail it. So a node that starts again, a node
   answering its 8, and a node or reader that cuts at once,
   having sent no whole line, whether or not it said `Quiet`, are
   asked by no command left running. WHO OWNS ASKING AGAIN THEN:
   whoever ran the command, at a pace of its own; at 75 after the
   last entry it read whole, giving up where 75 comes again with
   no entry between. The command ends, asking nothing again, once
   what it prints to has closed, which it learns as it prints,
   and by a look each time the node says `Quiet` where the system
   says a closed pipe to a look, as Linux does: so a follower
   whose reader has gone leaves a quiet session's turn at the
   node's next `Quiet`, where it held it for as long as the
   session wrote nothing.
   ITS COST: a node frees an answer's turn once it has written
   the `Cut`, a moment after the command can read it, so where
   the node's other turns are taken the ask again may come before
   that turn is free, or after another asker took it, and the
   command then ends refused; each ask again prints again what
   its reader says
   before its first entry; an answer that ran its 300 s sending
   lines that are no entry, never 15 s apart, ends the command 75
   though asking again might have read on.
8. A FOLLOW ASKED ON THE SESSION'S OWN MACHINE STANDS: NO CLOCK
   ENDS IT, AND ITS ASKER TAKES EACH LINE WITHIN 30 SECONDS. A
   follow that the person's
   login asks of the node whose own reader reads the session
   (`Begun::stands` in `src/node/entries.rs`) is not cut at 300 s.
   Its reader, the one it began with, stands until it has said the
   most bytes (`SAID_MOST`, a `Cut`), it ends, its session is
   carried to another machine (below), or its asker hangs
   up or is hung up on. Every ask made over a link, a follow among
   them, keeps its 300 s and its 330 s as they were (items 2 and
   6). THE NEW BOUND: a line the node has written such an asker
   that is not taken within 30 s (`LAST_WITHIN`) has the node hang
   up on it, within that line and with no last line, and say so
   once in its log, naming the asker by the session's id and the
   entry it asked after and by nothing else. WHO ASKS AGAIN, AND ON
   WHAT: the asker alone, after the last entry it took whole, as
   after any hang-up (item 6); no node asks again. WHAT ENDS IT
   ONCE ITS SESSION IS CARRIED: the node that answers it. Whether
   a follow stands is judged once, as its ask begins, by the
   record showing the session on no other machine, and a session
   carried since writes its log where it went, so this machine's
   reader has no more to say of it. Each time the node has said
   `Quiet` (each 15 s it sent nothing) it asks its record again
   (`Carried` in `src/node/entries/carried.rs`), and where the
   record shows the session on another machine it ends the
   reader and ends the follow with a `Cut`
   after the last entry it said whole, or the entry the ask
   named, as
   `that session runs on MACHINE now: ask again after this entry`,
   and with no entry where neither was, as
   `that session runs on MACHINE now: ask again`.
   Its asker asks again as the `Cut` says, and that ask is put to
   MACHINE over the link that reaches it, under the bounds any
   ask made so has (items 1 to 6). The `Quiet` is said first and
   the `Cut` after it, in the one answer, so the command that
   follows asks again at that `Cut` by its own rule (item 7),
   whatever the answer held: until the change after 13 December
   2026 the `Cut` was said in the `Quiet`'s place, and a follow
   that had passed no entry, its session carried before the
   answer's first beat, ended that command 75. A READER THAT
   ENDED BADLY FAILS ITS ASK WITHIN 1 SECOND: its `Failed` ends
   with the last line that holds anything of what the reader
   wrote on its error stream, that line's last 256 bytes, after
   `...` where the line was longer, and the node's log says how
   the reader ended and none of those words, which may name a
   session or quote an entry and are its asker's alone. What the
   reader started may hold that stream open for good, or write on
   it for good, so the node waits for the stream's end 1 s past
   the reader's own at the most (`WHY_WITHIN` in
   `src/node/entries/last_word.rs`), looking at the time before
   it looks at the stream, and then says the `Failed` with what
   the stream held, of any ask for entries, here or over a link.
   The reader has ended, so what it wrote is in the stream
   already, and at that time the node still takes what the stream
   holds, 65536 bytes at the most (`LEFT_MOST`) and waiting for
   none: the second loses none of the reader's own words, however
   loaded the machine, and a stream written on without end holds
   a turn no longer than the second. WHAT STANDS IN
   THE CLOCK'S PLACE: the follows' own turns. 8 follows asked of a
   node by its own machine's login are answered at once
   (`FOLLOWS_HERE_AT_ONCE`), those of sessions on another machine
   among them, which run no reader here: so 8 readers stand on one
   machine at the most, each for as long as its asker stays and
   takes its lines. Beside them run the readers of the 8 follows
   made over links (`FOLLOWS_AFAR_AT_ONCE`), each cut at 300 s,
   which one link may carry all of (item 3): 16 readers follow on
   one machine at the most. A ninth of either is refused at once
   and never held: here as
   `8 asks to follow a session's entries are being answered here
   already, the most at once: ask without following, and follow
   again once one has ended`,
   and over a link the same with `made over links` after
   `entries` and before `are`. A ninth over a link that already
   carries 8 is refused by that link's end before the node is
   asked, in the end's own words (`protocol/a-link.md`, frame
   33). An asker whose own node keeps to its 8 is so refused only
   where it asks a follow as it lets another go and the ask
   crosses the link ahead of the word that lets go, which nothing
   orders. ITS COST: 8 pages left open on
   sessions of their own machine hold its 8 turns for as long as
   they stay open, with no moment each 300 s in which another
   could take one, and a ninth follow there is refused for that
   long, though never a read. A node knows a line untaken only by
   its own write waiting, and a write waits only once the
   connection holds no more: of a session at rest the node writes
   8 bytes each 15 s (`Quiet`), so an asker that stays and reads
   nothing keeps its turn until its connection holds no more. The
   node asks its end of a connection a follow stands on, and of
   no other, to hold 256 bytes unsent at the most (`SO_SNDBUF`,
   `HOLDS_MOST` in `src/node/entries/untaken.rs`). Linux gives
   such an ask its least, 4608 bytes, which takes 6 such lines:
   the 7th waits, 105 s after the asker read last, and the asker
   is hung up on 30 s after that, 135 s in all (measured),
   where the connection as it comes took 278
   lines, about 70 minutes (measured), and the
   clock freed that turn at 330 s. Each line of a follow that
   stands is so written 4608 bytes at a time at the most, as its
   asker takes them. A Mac gives the 256 bytes asked, and a
   connection there takes 28 lines of an asker that reads nothing,
   the answer's first among them (measured). By
   those 28 lines and a `Quiet` each 15 s, the 28th `Quiet` is the
   line that waits there, 420 s after the answer's first, and the
   asker is hung up on 30 s after that, about 450 s in all: a time
   reckoned, not measured, since none was measured there. A
   reader that has ended while something it
   started holds its output open is waited on as one that stands,
   for as long as its asker stays, where the clock ended that wait
   at 300 s. A reader that hangs under a follow that stands is run
   anew by nothing, where the clock ran one anew each 300 s. The
   record is asked where a session runs only as the node says
   `Quiet`: a follow whose reader says something each 15 s is
   not cut for a session carried while it does.
9. SESSIONS ASK ONCE, AND FEW AT ONCE. A session's ask is put
   once: the first wait is none, the tries are one, and the node
   asks nothing again, here or over a link. One session has 2
   answered at once and 4 that follow (`ONES_AT_ONCE`,
   `ONES_FOLLOWS_AT_ONCE` in `src/node/entries/turns.rs`), here
   and over links together; all sessions have 4 and 8 answered by
   this machine's reader (`SESSIONS_HERE_AT_ONCE`,
   `FOLLOWS_SESSIONS_HERE_AT_ONCE`), apart from the person's 4 and
   8. An ask past any of them is refused at once in words that
   name the count and never waits, so agents that all ask at once
   refuse one another and take no turn of the person's. An ask
   over a link holds its session's turn up to 385 s as item 2
   says, and none of the node's. A session that asks at the worker
   socket (`src/node/worker/entries.rs`) is counted as the session
   its hold is proved for and takes these same turns; the node's
   log says a line of each ask begun there about once a minute
   (`TOLD_AGAIN` in `src/node/worker/reads.rs`). Of the asks
   refused there it says one line of a hold and then none of that
   hold for 60 s (`SAID_AGAIN` in `src/node/entries/refused.rs`),
   and 16 lines within any 60 s over all holds (`LINES_MOST`); the
   asks past either are counted and said beside a later line. It
   remembers 64 holds (`REMEMBERED_MOST`), each by an id of 64
   bytes at the most, which `hold::is_an_id` bounds: an ask in a
   hold of any other id is counted by nothing. That is 8,192 bytes
   at the most in all. It keeps no clock: a count stands unsaid
   until the next ask is refused. An ask made as a session over a
   link that the book of starts refuses as another's has the
   node's record of carries
   read once, whole, on the node's thread, to judge whether the
   node carried the asker to the machine that asks (`carried_to`
   in `src/node/entries/as_session.rs`): as often as such an ask
   comes, from its maker or not, which nothing bounds but the
   asker, since the start is judged before the ask is held to
   its maker. What one read costs is measured in the row of a
   node's look reading that record, where its trim is owed, and
   nothing is asked again. `mycelium entries` asks there for
   a session that has no node socket, once, and with `--follow`
   again as item 7 says and nowhere else. ITS COST: four asks by
   sessions that a machine's reader took and never answered refuse every
   other session's read of that machine for up to 330 s, and never
   the person's. NOTHING ASKS AGAIN BUT `mycelium entries --follow`,
   as item 7 says: no harness tool asks a node for a session's
   entries as a session today. The head that brings one brings its
   first wait, its spread, its most tries and what ends them to
   this item, in numbers, before its gate.

## 16. The Watch of What a Machine Lacks

A node told of a queue's record another account keeps, or that looks
for one in its data home, as a worker machine's does, watches that
record's folder. A change that names the record has the node read it,
and where what it says a session started there would lack is another
than the node read last, wakes the end of each of its links, which
says its machine anew. Until then a link said it as it began and at
each keep. So a machine started from stopped, given the token it
lacked as its first link came up, was read by every other node as
lacking it for up to a minute more, each ask of it refused
meanwhile. It dials nothing
and asks nothing far. The numbers are in `src/link/lacks_watch.rs`
and `src/link/here_watch.rs`.

1. ONE READ A SECOND (`WAKES_APART`), however often the record
   changes: 64 KiB at the most, away from the node's own loop. A
   change heard inside that second is kept, one at the most, and read
   at its end, so what the record comes to say is always read. Its
   keeper writes it again each few seconds with what it held, which
   is read and wakes nothing.
2. ONE FRAME A LINK A MOVE, AND OFTEN NONE. The node sums what the
   record says is lacked, once a read, and wakes each end with the
   sum only where it is another than it read last; its first reading
   wakes each end too, once the watch is made. An end that last said a
   machine of that sum measures nothing; another measures its machine
   and says it only where its node answered and the machine says
   another than that end said last. An end measures once for each
   reading: a machine that says no `room`, as one within another
   does, never sums to what its node read, so each move costs it one
   measure and no frame. The links of one node share that measure.
3. A LINK ANOTHER MACHINE DIALLED IS WRITTEN ONE LINE A MOVE, over
   the connection that carries its node's asks, where it said as it
   connected that it reads one (`"Carry"`'s `machine_moved`), and the
   last move as it connects. Its end weighs the line as an end the
   node keeps weighs a wake, and asks its node what the machine is,
   once, only where the line says another than it said last. To a
   link from before that word the node writes none.
4. THE KEEP IS THE FLOOR. Where the folder can't be watched the node
   says so once and each link says its machine a minute apart, as
   before. A record nobody kept within two minutes is no change of
   the file, and a move at which its node did not answer an end is
   not weighed by that end again: each is said at the next keep.

Red cases, in `src/link/tests/lacks_moved.rs`: a link its node keeps
says its machine inside half a minute of the record moving; an end
woken with the sum it said last measures nothing, and one woken with
another measures once and says one machine; where the folder can't be
watched the log says so once and the record's word is said at the
keep; the end of a link another machine dialled says its machine as
its node writes the line, and asks its node nothing where the line
says the sum it said last; and no two readings sum alike. In
`src/link/carried/tests/machine_moved.rs`: a node writes each move to
a link that said it reads the line, the last as one connects, and no
such line to a link that never said so.
