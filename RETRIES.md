# Retries Toward a Room: One Page

On Joel's words of about 18:01Z Wed 9 Dec: «we need to protect aggainst
thundering herds, make sure reetries are carefully thought through.» Read
from source at mycelium main 4c8972bb and core main 6051b2e3 by the seat
named. Where the code holds a number or a name, it is named beside it.

## 1. Every Loop That Retries, and What a Try Costs

| Loop | Owner | Dials | Waits before this page | Jitter | Budget | A try costs the far end |
|---|---|---|---|---|---|---|
| Node's link, home to a room | 20JEF4 | a provider's program, one task a way | 2 s doubling to 60 s (600 s if never up); back to 2 s after standing 60 s | none | 4 programs at once, one per node (`Bringing`) | a login, a `mycelium link`, hello, then both ends say all they hold |
| Node's link over SSH (the Mac) | 20JEF4 | ssh | the same | none | NONE | the same |
| A room's link to a room beside | 20JEF4 (EBA482F1 read it) | plain ssh, the first-sorting name dials | 2 s doubling to 60 s | none | NONE | an sshd child through a public-key login, then a `mycelium link` standing up to 20 s where no node serves yet |
| «My address moved» hurry | 20JEF4 | wakes EVERY waiting way together | at once or 2 s | none | the 4 above | all of the above, together |
| A room's link home | 20JEF4 | nothing: it ends with its connection | none | n/a | n/a | nothing |
| A window's join | 3FF1KI | one ssh child a window | 1 s doubling to 30 s; back to 1 s after a 10 s try | none | NONE | TCP, sshd fork, key exchange, login shell, attach |
| A join waiting for a window | EBA482F1 | home's own node only | fixed 30 s | none | none | nothing far; N asks of home's node in one instant |
| A window opening (since the 968th) | EBA482F1 | one new ssh | no retry | n/a | NONE | one handshake |
| The portal | U30BT9 | nothing: one join child a window | none | n/a | n/a | nothing |
| Launcher Go To, Talk, Start | Y2YBTS | nothing itself: one join's words in a window; asks go to local sockets | none; nothing rejoins by itself, he presses | n/a | n/a | one join a press |
| Launcher «Reopen Them All» | Y2YBTS, 0AC8C136 | every session held on another machine joined AT ONCE | no pace (its own machine's are 2 s apart) | none | NONE | N joins in one instant |
| Receptors' reader, changes | J181AW | GitHub, never a room | fixed 60 s after a round ends | none | one timer a machine | one query a batch |
| Receptors' reader, Slack | J181AW | Slack, never a room | fixed 30 s | none | one daemon a machine | one round of counts |

9 Dec 17:49Z, guessed from the code and two times: the tunnel returning
moved home's address; the hurry woke all 55 waiting links in one 3 s look;
they went through four at a time (28 s); four windows on the same fixed
waits dialled inside 12 s of each other in the same half minute. A room's
sshd drops unauthenticated connections at random past ten at once.

The biggest herd was not home's. Of two rooms the name that sorts first
dials the other over plain ssh, on the same waits and under no budget, and
a way whose machine no link has said yet rests on nothing: a node that
started dialled every room beside it at once, and every room that had
dialled it, home and the Mac came back at it 2 s on, in step, then 4, 8 and
16. One room's restart, as every take of a build is, drew every room beside
it to its sshd inside about two seconds.

## 2. The Rule

1. ONE BUDGET, IN HOME'S NODE. `Bringing` widens from «four programs» to
   every new connection toward a far end, whoever asks: program links, SSH
   links, a window's join, a window opening, a join following its seat.
   Starting numbers, each a named constant with its reason in
   `src/link/budget.rs`, tuned by the red case: 4 in flight (`IN_FLIGHT`),
   2 starts a second in all (`STARTS_APART`, half a second), 1 a second to
   any one machine (`STARTS_APART_TO_ONE`).
2. BACK-OFF WITH FULL JITTER. Every wait is drawn evenly up to the doubled
   wait, under a cap (links 60 s, `REDIAL_MOST`; joins 30 s). A link draws
   from 2 s (`REDIAL_FIRST`) and not from nothing, since what its last dial
   started is always given that long to end; a link to a machine never
   reached, whose waits run past a minute to ten (`REDIAL_UNHEARD_MOST`),
   draws from half its wait, so a room that is gone is not dialled oftener
   for it. The wait after is doubled from the whole and never from the
   part drawn. No two loops share a fixed tick.
3. «THE NETWORK IS BACK» SPREADS, IT DOES NOT FIRE. The hurry marks the way
   as maybe back and each waiter is given a slot across a window sized by
   how many wait (count over the rate): each takes its turn from the
   budget, so the window is half a second a waiter. Machines a window
   watches go first, their link then their window: a machine is watched
   for ten minutes (`WATCHED_FOR`) after a window last asked its turn
   there.
4. A WINDOW ASKS THE NODE FOR ITS TURN. One read, `{"DialTurn":
   {"machine", "within"}}`, at the ask a join already makes after each
   drop (`Turn` was a session's turn to resume already): the node answers
   how long to wait, `{"DialTurn": {"In": {"millis"}}}`, counted against
   the budget no further than 30 s ahead (`COUNTED_AHEAD_MOST`). While the
   node's own link to that machine is down it answers «not yet»,
   `{"DialTurn": "NotYet"}`, and the join waits on the node's word that the
   link stands, not on a tick: the same read with `within` over nothing is
   held that many seconds, a minute at the most, and answered as the link
   stands. Where no node answers, the join falls back to rule 2 alone.
5. A FAR END THAT REFUSES OR IS SLOW WIDENS THE WAIT, never narrows it. A
   connection that stood ten seconds starts the waits over; a link's waits
   start over once it stood a minute (`REDIAL_MOST`), as before.
6. ONE LOOP A WINDOW. The join owns the retry while it lives. The portal
   and the launcher start a join again only after their child ended, and
   ask a turn first.
7. WHAT THE PERSON SEES: one line that stays and counts, redrawn no faster
   than once a second.
8. FLAPS. A way comes back in pieces. A second «address moved» or «back»
   inside a spread fires no waiter again and resets no wait to its least:
   the return is declared only once the address has stood still a short
   stated time, 4 s (`STOOD_STILL`: a look and a second over), and a
   waiter keeps its slot.
9. SLEEP AND RESTART ARE RETURNS TOO. A resume from suspend expires every
   timer in one instant, and a node starting brings every link at once:
   both get rule 3's spread, since every dial takes its turn from the
   budget whatever woke it.
10. THE FAR END'S SUM. The budget is per home; a room hears every home and
    the rooms beside it. The room's own bound is stated (its sshd's ten
    unauthenticated at once, and a sum of connects that ended before
    login, kept for each source) and the per-machine rates of every home
    together stay well under it: at most 5 new connections a second at any
    one room from all diallers together (`FAR_STARTS_A_SECOND`). No node
    speaks to another for it. A node that dials a machine other nodes dial
    too draws its wait after a drop across a window sized by how many
    nodes hold that machine, which the ways it holds count: a node of 55
    ways takes each machine to be dialled by 56, and draws across 11.2 s.
    A node of one way draws no window, and neither does a link to a
    machine a window watches, the person's own seat going ahead of the
    sum.
11. THE BUDGET AND THE JITTER LIVE IN EVERY NODE, a room's as home's. SSH
    ways take their turn from it like programs, and a node's own start is
    a return (rule 9): its outward dials go through its budget, not all at
    once.

## 3. How It Is Proved

Red first: N windows (4 and 20) and M links (55) dropped together for three
minutes, then the way returns, once whole and once in three pieces; and a
resume from suspend; and a node's start. A stand-in for ssh and for the
provider's program writes the second it was started. Shown: starts a second
at the far end never pass the budget; every watched window is back within
10 s of the return for eight windows or fewer, and within count over rate
plus 10 s beyond; a far end that refuses sees fewer tries each round. Waits
run on a paused clock with the random part handed in.

The links' half is `src/node/tests/one_budget.rs`: 55 ways of a node that
starts, of one whose network returns whole and in pieces, and of one whose
clock jumps three minutes are dialled two a second and each once; four are
in flight; a wait is the part handed in; a node of 55 ways draws its wait
after a drop across 11.2 s; and a turn asked at the node's socket is paced
with the rest and waits on its machine's link. The windows' half comes with
the join's.

## 4. A New Loop

A loop that dials a far end takes its turn from the budget and its waits
from rule 2, or says in its change why it need not, and adds its row to the
table.

## 5. Four Additions, Each With a Red Case

WCJQSG be9946b2, 18:11Z. Rules 8 to 10 of §2 are these, with what the code
holds.

1. FLAPS. A way comes back in pieces (9 Dec: wire 17:49:45Z, Wi-Fi three
   times to 17:51:10Z, the tunnel 17:52:48Z). A second «address moved» or
   «back» inside a spread fires no waiter again and resets no wait to its
   least: the return is declared only once the address has stood still a
   short stated time, and a waiter keeps its slot.
2. SLEEP AND RESTART ARE RETURNS TOO. A resume from suspend expires every
   timer in one instant, and a node starting brings every link at once:
   both get rule 3's spread.
3. THE FAR END'S SUM. The budget is per home; a room hears home, the Mac
   and the rooms beside it. State the room's own bound (its sshd drops
   unauthenticated connections past ten) and show the per-machine rates
   from every home together stay well under it. The rooms-beside loop is
   read BEFORE head 2 merges.
4. THE PAGE LIVES in mycelium's tree, laid with head 2, the constants named
   where the code holds them.

For head 1: the counting line ticks the terminal no faster than once a
second.

## 6. The Rooms Beside

EBA482F1 1e5088d5, READ at f50dc0b4. Rule 11 of §2 is this.

No loop of its own: `linking` over plain ssh, 2 s doubling to 60 s, no
jitter, NO budget (an SSH way takes no turn). Of two rooms the name that
sorts first dials; the other looks every 1 s and dials once the claim is
free. A node that STARTS dials every sibling at once; every sibling that
dialled it, home and the Mac redial it 2 s on IN STEP, then 4, 8, 16. So
one room's restart (every take of a build) draws every room beside it to
its sshd inside about two seconds: up to 55 + home + the Mac + his windows
against ten unauthenticated at once. A node holds up to 256 ways.

So: THE BUDGET AND THE JITTER LIVE IN EVERY NODE, not home's alone
(`Bringing` is in every node already). And a node that dials a machine
other nodes dial too draws its first wait after a drop across a window
sized by how many nodes hold that machine (the ways it holds count them),
so the far end's sum stays under its bound with no node speaking to
another: at most 5 new connections a second at any one room from all of
them together.

## 7. The Far End's Penalty

K205V7 17557db9, RAW, 18:57Z; WCJQSG 042bdb04.

RAW: from home, by the join's own words and road (gcloud's tunnel), a
room's banner comes at 1.04 to 1.36 s and key exchange ends by 1.45 s, so
the 5 s connect bound has about 3.5 s to spare. After about twenty connects
to one room that ended before login, that room's sshd refused the next two:
«Not allowed at this time» at about 1.1 s. Under the bound each refusal
cost the whole five seconds and read as «Connection timed out during banner
exchange». READ (9R6RA6 db2f25f8): the rooms run OpenSSH 10.6p1 at its
defaults: a connect that ends before auth earns 1 s; a source is refused
once its sum reaches 15 s, for up to ten minutes; the source is one IPv4
address; a tunnelled connect shows an address of gcloud's tunnel in
35.235.240.0/20, shared by whoever leaves the tunnel there. So fifteen dead
dials from ANY program at home can shut one room to his window for minutes.
READ in sshd's source (3FF1KI d8c58508: sshd.c, srclimit.c, servconf.c): a
REFUSED try adds nothing (the listener drops it before any child is made);
what adds is each connect sshd LET IN that ended before login (noauth 1 s,
authfail 5 s, grace 10 s, crash 90 s) onto one expiry for the source,
refused while more than 15 s is left, capped at 600 s. So a loop inside a
penalty does get out when it expires; what must be bounded is the SUM of
let-in connects that die before login, from every window and every link's
dial together. A join's try cut by its connect bound after sshd let it in
is one of those. The join reads nothing ssh says (ssh writes to the window;
the refusal line shows only at debug level).

Rule 12, beside the ten-unauthenticated bound:

1. THE BUDGET COUNTS DIALS THAT END BEFORE LOGIN, per room, as well as
   dials in flight, and holds them under the penalty's threshold. If the
   tunnel is one source for every dial from home, the count is of home's
   node, his windows and every program together: one more reason the count
   lives in the node and a join asks `DialTurn`.
2. NO READING OF SSH'S WORDS IS NEEDED. A try that ends short of a held
   join widens the wait whatever the reason, and a try is judged held by
   more than its length. Joins stop pacing themselves alone and ask the
   node (`DialTurn`), so a room's joins and its link's dials are counted
   under the one budget; where a room's count is spent the node answers
   `NotYet` for that room until its 15 s window clears. Until that head is
   main the join's own doubling to 30 s is what stands.
3. A PROGRAM THAT ONLY MEASURES OR PROVES FINISHES ITS LOGIN, so it leaves
   no penalty behind for his window (the measure above earned one).
4. THE FAR END'S OWN CURE (WCJQSG 35b3c1b3, ruled): the room's sshd exempts
   the tunnel's range, `PerSourcePenaltyExemptList 35.235.240.0/20`,
   9R6RA6's, on the next image. It is the far end's half and no reason to
   dial harder: rooms on images 25 to 29 keep the default until their seats
   are carried, so rules 12.1 to 12.3 stand in the code whatever the image
   does.
5. THE NUMBERS, from the read: per room, from all of home together, at most
   7 dials ending before login in any 15 s (half the threshold):
   `UNHEARD_MOST` in any `UNHEARD_WITHIN`. The node counts a dial from its
   start until its link says hello, and a window's turn as one that died,
   since it can't see a window's dial end: of eight or more windows on one
   room the eighth waits out fifteen seconds from the first, until a join
   that held says so and is uncounted.

Red cases: twenty joins and a link to one room, all dying before login,
make no more than 7 connects there in any 15 s; a try that died short of a
held join never puts the wait back to its least.
