# What Agents Serves

The seam between the agents daemon and the launcher's Agents place. The
daemon serves every row of the place ready: chosen, ordered, worded,
graphed and cut to a screen. The shell draws them and words only clocks.
[`places.json`](places.json) holds the rows of every place for one made-up
realm, and both sides are tested against that one file: a daemon case makes
the rows from the realm's records and a shell case draws them, so the two
cannot drift. A change to a row's shape changes the file and this page in
the same commit. [`realm.json`](realm.json) holds that realm's records as
the daemon's sources say them, by the kind of each, with the moment the
rows are made at as `now`. That moment is noon UTC, and what the realm
says happened today or on an earlier day is within a few hours of noon
UTC of its day, since a day is read in the machine's own zone: the cases
hold from Pacific time to Japan's.

Agents is the mycelium answering as one thing. It has four levels (the
whole, a network, a machine, a cell) and every level is one page of the
same seven parts, by the same names, in the same order, wherever they
apply: **Cells, Networks, Machines, AI Spend, Footprint, Health, Landed**. A
cell's page leads with two parts of its own, **Standing** and **Work**.
Every page ends with what names the thing, as rows that copy, and then its
acts. No place lists every cell.

## The Realm in the Fixture

Small enough to read, with every standing and every shape of network.

| Machine    | What                         | Cores | Busy | Holds |
| ---------- | ---------------------------- | ----- | ---- | ----- |
| harbour    | this machine, a laptop       | 16    | 19%  | 5     |
| heron      | made by a provider           | 96    | 100% | 3     |
| osprey     | made by a provider           | 96    | 45%  | 2     |
| tern       | a provider's, called petrel  | 96    | 4%   | 1     |
| lighthouse | made by a provider, idle     | 96    | 0%   | 0     |
| skiff      | out of reach since yesterday | 96    | none | 0     |
| dory       | out of reach for three hours | 96    | none | 1     |

spend-watch's `rent` lists three of them, sampled twelve minutes ago:
heron at $2.05 an hour, made three days ago for TIDE01; lighthouse at
the same rate, running and idle; and skiff, stopped, whose disks still
cost $0.04 an hour. The whole is $4.94 an hour, $0.80 of it for disks
no machine uses, with two notes of what its figures leave out.

tern's node calls it `petrel` (`declared.called`), so every row, side
and drawer says petrel, and tern stays what keys it and what finds it
(One Name for a Machine, below). The others say no such name.

| Cell              | Address | Standing  | Machine | Says                                     |
| ----------------- | ------- | --------- | ------- | ---------------------------------------- |
| Chart the Reef    | REEF01  | needs you | osprey  | asks "land the survey tonight, or wait"  |
| Keep the Lamp Lit | LAMP01  | needs you | harbour | asks "relight at dusk?", a yes           |
| The Void          | VOID01  | quiet     | harbour | a favourite; always first of them        |
| Tide Tables       | TIDE01  | moving    | heron   | thinking; a favourite                    |
| Reef Survey       | REEF02  | moving    | heron   | running a tool                           |
| Light the Beacon  | LAMP02  | moving    | osprey  | its job is second in line                |
| Mend the Nets     | NETS01  | stuck     | heron   | a question of its goes unanswered        |
| Sound the Channel | CHAN01  | paused    | harbour | Joel paused it                           |
| Skiff Repairs     | SKIF01  | quiet     | harbour | spoken with lately                       |
| Kelp Count        | KELP01  | quiet     | tern    | 84% full; its answer is unread           |
| Harbour Log       | HLOG01  | dormant   | harbour | parked three days                        |
| Haul the Dory     | DORY01  | unreachable | dory  | its machine went out of reach            |
| Winter Moorings   | MOOR01  | ended     | harbour | to reopen, from the last boot            |
| Old Charts        | OLDC01  | ended     | harbour | ended today                              |

| Network     | Shape            | Cells                                                |
| ----------- | ---------------- | ---------------------------------------------------- |
| Reef Survey | working together | Chart the Reef, Reef Survey, Mend the Nets, Tide Tables |
| kelp        | repository       | every cell on heron, osprey, tern and dory           |
| charts      | repository       | Skiff Repairs, Harbour Log, Sound the Channel        |
| Lamps       | quest            | Keep the Lamp Lit, Light the Beacon                  |
| watch       | group            | Harbour Log                                          |
| Tide Tables | orchestration    | Tide Tables, Reef Survey, Mend the Nets              |
| mail        | outside          | one receptor                                         |

## The Places

Each is a ready-rows place: records keyed `row:<place>:<id>`, a
`head:<place>` where the place has a headline, and drawers keyed by their
thing, `drawer:cell:<ADDRESS>`, `drawer:network:<name>` and
`drawer:machine:<name>`, served only when asked.

**A node away.** While the node doesn't answer, every row and every
headline's line and graph stay as they last stood, and a headline gains
a `side`, as a row's is: `[{"said": "<realm> not answering", "hue":
"warning", "keep": 2}, {"as": "lasted", "at": <since when>}]`, the
launcher's own words of a realm gone silent and the moment the watch
went away. The last figures are still what the place says, and the side
says they are old. `side` is absent while the node answers. No row
changes hue for it and no count is zeroed; only Health's checks of what
the node says, Cells, Machines, Links, Queue, Receptors, Starts and
Carried, read "…", since they judge now: a stop last heard is not a stop known,
so Starts has no step then and no row under it, and says the stop
again once the node answers. Every place's headline says it,
a lens's and a cell's page's too, and Home's row (`summary:mycelium`)
leads its `side` with the same two items, its line as it last stood.

| Place                   | Holds                                                           | Watched               |
| ----------------------- | --------------------------------------------------------------- | --------------------- |
| `mycelium`              | the eight parts, in order, never more and never re-ordered      | while Agents shows    |
| `cells`                 | needs you, favourites, lately, seven counts; `search`           | while Cells shows     |
| `cell/<ADDRESS>`        | one cell's page                                                 | while stepped in      |
| `cell/<ADDRESS>/networks` | every network holding it, past the twelve its page lists      | while stepped in      |
| `cell/<ADDRESS>/started` | every live cell it started, past the twelve its page lists     | while stepped in      |
| `cell/<ADDRESS>/turns`  | its session's model calls one by one, as the spend watch keeps them | while stepped in; the watch asked as it shows |
| `lens/<holder>`         | one list of cells, by what holds them                           | while that list shows |
| `lens/<holder>/rest`    | the cells a lens folded, at rest                                | while stepped in      |
| `networks`              | every network under its shape's heading                         | while Networks shows  |
| `networks/rest/<shape>` | a heading's networks with nothing moving                        | while stepped in      |
| `network/<name>`        | one network's page                                              | while stepped in      |
| `network/<name>/networks` | the networks it bridges to                                    | while stepped in      |
| `network/<name>/machines` | the machines it runs on                                       | while stepped in      |
| `machines`              | this machine, those holding cells, then Idle and Out of Reach   | while Machines shows  |
| `machines/idle`         | the machines holding no cell                                    | while stepped in      |
| `machines/away`         | the machines out of reach that hold no cell                     | while stepped in      |
| `machines/holding`      | the machines holding cells past the twelve Machines lists       | while stepped in      |
| `machine/<name>`        | one machine's page                                              | while stepped in      |
| `machine/<name>/networks` | the networks it feeds                                         | while stepped in      |
| `machine/<name>/machines` | the machines it links to                                      | while stepped in      |
| `health`                | the ten checks, in order                                        | while Health shows    |
| `footprint`             | the whole's footprint                                           | while Footprint shows |
| `footprint/machines`    | the footprint by machine                                        | while stepped in      |
| `footprint/disk`        | what holds disk                                                 | while stepped in      |
| `footprint/node`        | what the node itself takes, by machine                          | while stepped in      |

A lens's holder is `standing/<standing>`, `network/<name>`,
`machine/<name>`, `budget/<name>`, or a figure's name, as `heaviest`
and `costliest`.
`lens/budget/<name>` holds the live cells that draw on that budget, by
what spend-watch's `budgets.json` says of each session (`sessions`,
a session's id to its budget's name), in the order and with the amounts
of `lens/costliest`; an ended cell is in no such list, and while that
file is unread or holds no `sessions` there is no such place, never an
empty list. Its head says the tally every lens says.
`lens/costliest` holds every cell that hasn't ended, the one that spent
the most today first by spend-watch's `sessionsOver`, each saying that
after how long it has stood. A cell the watch says nothing of is
ordered by the floor its own harness counts of its own calls, among
the watch's figures, and says it as its page's Today does, "about
$6.42+": the "+" says it is a floor and "about" that it is at list
price. A floor is of its machine's own day, where the watch's figure is
of the day where Joel is, so a cell on a machine that keeps another
clock starts again from nothing at that machine's midnight and leaves
the ordered part until its harness counts a call. A cell only the
day's book names is ordered after a floor too, however small. One with
no such floor comes after those with an amount, in the
one order, and says no amount. It shows its first
twelve whatever they do, and says no amount while the screen is shared.
`lens/heaviest` is the same by what each cell uses of its machine: the
one keeping the most processors busy first, then by the memory it holds,
each saying both as its page's Footprint does ("600% of a core",
"3.00 GB"). A cell with no figure of both comes after: "…" where its
figure can't be said yet, and "not counted" or "counted with others"
where it has none (What a Cell Uses, below).

`lens/standing/ended` leads with the sessions there are to reopen, which
no record of the node's holds any more: each a row of kind `cell` keyed
`row:lens/standing/ended:reopen:<session>`, named as Sessions to Reopen
names it, its note the way it came, its side the folder it reopens in (in
`alert` where that's gone) and, where its window shut, when. Reopening
opens a window, which the daemon doesn't, so Reopen is the shell's to put
first, from `held.reopen`: the record `reopen:agents:<session>` holds
today, its `way` and its `session`. An ended cell the node still holds
says `held.folder` and `held.quest` for the same. What the daemon does is
served: Forget It (`verb:agents:to-reopen:forget`, asking `forget` of the
session) on each, with `"costly": false` on one whose folder is gone,
which can't be reopened anyway and so is forgotten without asking
first; and Not Now (`verb:agents:to-reopen:notNow`, asking
`put-off`) on those from the last boot, which it puts off together. The
first ended cell after them has `gap`. While any wait, the lens leads
with one row of kind `act`, `row:lens/standing/ended:act:reopen-all`,
named Reopen Them All, its side how many sessions wait, or where some
can't be reopened how many can and why not the rest, as today's says it
("1 of 2", then "1 folder gone" in `alert`). It serves no act,
since the daemon opens no window: it holds `held.act`, the act's id
(`verb:agents:to-reopen:all`), and `held.count`, and the shell reopens
from the `reopen:agents:*` records served beside, as it does today. With
an Ostiole installed that press opens no window on any of them: each
comes back held with none and is told to carry on, one ostiole is opened
or raised for them all as he presses, a session another machine holds is
said `joined` with no window on it, and the shell asks `put-off` as its
walk ends, since none it reached has a window to end its offer by. A
row's own Reopen still opens that session's window. The row is gone when
none wait, and the fold's own place never has it.

**A place's name says its thing.** A page or a list is asked by watching
its place, `{kind: row, place: "cell/TIDE01"}`, as one day of Landed is.
The daemon makes it when its watch begins and lets it go when the watch
ends, so two pages can be held at once and nothing stateful rides a
connection. A place's name holds no colon, since daemon-serve reads a
key's place as what stands between its first two colons: its parts join
by `/`, and each part is written with `%`, `:` and `/` as `%25`, `%3A`
and `%2F`, so a tree's network is `network/tree.kelp%3Ajitsusama%2Ftides`.
The thing itself keeps its colon: `cell:TIDE01`.

**A watch's first answer waits on no making but its own.** The thread
of the connection that asks makes the place the watch names, from what
the daemon's loop last weighed, read beside it, and answers with its
rows: one realm and the one place, 0.26 and 3.0 ms of a cell's page,
where a turn of the loop's makes every place watched, 27.9 ms with
eight pages held, and the old rows first where they are owed, 6.1 ms
(measured at 161 made-up cells, 2026-12-15). The loop is woken all the
same and makes the place again with the rest, telling the watch only
what reads otherwise. While the loop holds what it weighs to be
written the watch waits, a quarter of a second at the most, and is then
answered with what is held and told the rest as the loop makes it; a
record watched by its key is left to the loop too. KNOWN WRONG: every
place the shell keeps watched is still made again at every turn of the
loop's, 3.0 ms a cell's page, since nothing of a page is kept between
makings.

The home row reads `summary:mycelium`: its side, its strip and the six
facts of its drawer. It is the one record watched while the launcher is
shut, paced at ten seconds: the daemon makes it no oftener than its
watch is told, and at every making again once a watch of it is told at
once, as the open launcher's is.

AI Spend is spend-watch's place of that name and Landed is the daemon's `landed`
records, both as they are; the top's rows for them are served here and
step in to those places.

A `landed` record says `quiet: true` where its line asks, its kind keeps
it to Landed: its line asks him to try something, and its session said
the landing is of kind none, or said no kind after the daemon first
read that as none. Such a landing has no `try` record, so it never
waits in To Try; one that says no `quiet` and asks him to try waits
there once what runs here carries it. The shell reads `quiet` nowhere:
it says why a landing that asks is not in To Try, for whoever reads
the record.

## Rules Every Place Keeps

- **Bounded.** No list holds more than 50 rows, and a page holds its parts
  and figures, the same however large the realm. A list of cells shows at
  most 12, then one fold row, `At Rest`; where the fold holds cells that
  are not at rest, as a lens of thirty needing him does, it is named
  "{count} More" and wears the role of the worst it holds. A list of no
  cell says "none". A fold never holds its rows under
  it, where they would ride every answer: it steps in to a place of its
  own, which holds 50 at most and then one last row saying how many more
  and "type to find". A count is served as a count, never as a list for
  the shell to measure. A strip holds twenty readings at the most, which
  is what the graph's column draws: a longer list is read at even steps,
  the most urgent first, so it keeps its shape.
- **One order for cells**, in every list: needs you by longest wait, stuck,
  paused, moving by newest turn, quiet, dormant, out of reach, ended. A lens with a
  figure (costliest, heaviest) orders by the figure and says it after the
  standing, ahead of what the cell spent today.
- **One row for a thing.** A cell's row has the same `thing`,
  `cell:<ADDRESS>`, in every place, and likewise `network:<name>` and
  `machine:<name>`. A row of a thing found outside its own place is a
  door: its step goes to the thing's page in its own place.
- **One name for a machine.** A machine is said as its node calls it:
  the `called` of its record's `declared`, a name a person can say,
  where the node gives one, and its whole `name` where it gives none,
  as a cloud machine's whole name is its place at a provider. Every row
  that names a machine, every side that says one, a page's headline, a
  drawer's title, eyebrow and Machine fact, a note ("on petrel",
  "carried to petrel") and a line of Health or Footprint says that one
  name. The whole name stays what the machine is: its `thing`
  (`machine:<name>`), its place (`machine/<name>`), its drawer's key,
  what a row holds (`held`), what an ask names and what its page's
  Name copies, which its drawer folds under its identifiers. A machine's
  row said by another name than its whole one, and a figure of
  Footprint named for it, serves the whole one as `keywords`, which the
  shell's typing matches beside `name`, and a cell is found by either
  name of its machine. Two machines called alike, or one called as
  another is named, whatever the case of the letters, each say their
  whole name: a short name is said only where it names one machine, so
  no two rows read alike. Each of those serves what it is called as its
  `keywords`, so the word they share still finds them both and their
  cells. A machine called exactly its whole name has no second name
  and serves none. A name of more than 64 characters, of more than one
  line or of none, or holding a character that isn't drawn or a brace,
  is passed over. Where a list orders machines by name it orders them
  by the whole one. Two things say a whole name where a short one is
  known: words the node wrote itself, as why a carry waits ("carried
  to petrel by Tide Tables · tern has the room"), are passed on as it
  wrote them; and a machine the node lists no more, or says no name of
  while it doubts its make, is said as it was named, so a row of
  Recent or Landed may read whole after its machine is gone. A row
  made before its machine's name was heard says it as soon as the
  name is.
- **Rows hold their place.** A part or a check with nothing to say reads
  "none", and one not yet read "…"; neither leaves.
- **Colour only where wrong.** `alert` for needs you and a bad check;
  `warning` for stuck, a context four-fifths full, a model call whose
  cache had gone cold and a check worth a look; `muted` for paused,
  dormant and ended.
- **One judgement of standing**, `standing.rs`'s, for rows, counts, strips,
  lenses and For You alike.

## Rows

Every row has `key`, `place`, `kind`, `name`, `order`, `depth`, and where
it has them `thing`, `note`, `side`, `graph`, `glyph`, `hue`, `drawer`,
`acts`, `parent`, `held` and `keywords`, more words typing finds the
row by, which a machine said by a short name gives its whole one. `side` and `note` are lists of
`{said, hue?, keep?, path?}`, or a time as `{as, at}` for the shell to
word. An item whose words hold a folder may name it as `path`, letter
for letter as `said` holds it: a shell that reads the key folds that
folder from its middle on a row short of room and keeps the words
around it, where an item with none, or a shell that drops the key, is
cut from its right. The first act is Return's. A row with no act serves
`acts` as an empty list, never a row without the key: one shape for the
shell to read.

| `kind`    | Is                                           | Return                                    |
| --------- | -------------------------------------------- | ----------------------------------------- |
| `part`    | one of the parts of a page                   | steps in: to its rows, or to its place    |
| `cell`    | a cell                                       | its ask where it asks, else Go To         |
| `network` | a network                                    | steps in to its page                      |
| `machine` | a machine                                    | steps in to its page                      |
| `count`   | cells of one standing, as a count            | steps in to that lens                     |
| `fold`    | the rest of a list, at rest                  | steps in to them                          |
| `check`   | one of Health's checks                       | steps in to what it judges                |
| `figure`  | a value                                      | copies it                                 |
| `heading` | a group's name                               | none                                      |
| `act`     | something done to the page's thing           | does it                                   |

A step is `{"key": "verb:more", "step": "rows"}` for the rows under this
one by `parent`, or the same with `"to": "<place>"` for the rows of
another place, named as it is watched: `cells`, `cell/TIDE01`,
`lens/standing/moving`, `machines/idle`. Where that place is another
thing's own, the step is a door, which the shell follows as Ctrl+] does,
so Ctrl+O and Ctrl+T come back. A `to` may name a place the launcher
serves from elsewhere, which the shell follows to its own: `spend`,
`landed`, `start`, `queue`, `receptors`, `spec`, `asked`,
`quest/<id>`, `repository/<key>` and `budget/<name>`. A repository's key
is the harness's, as a cell's tree names it: `github:joel/kelp`, so the
place reads `repository/github%3Ajoel%2Fkelp`. It is the key Code keys
that repository's row by, less `row:code:`, only for a remote named
`origin` whose host is lower-case, has no `www.` and no port, and is
not `gitlab.com`; for any other, and for one with no remote (`local:`
and its folder's name), the door finds no row of Code's.

### A Cell's Row

- `name`: its short name, else its title with the terminal's wrapping off.
- `note`: what it asks while it asks; why it is stuck while it is (see
  The Standings); what it is doing while it moves; else what it last
  landed, else the line it tells its peers. A list of items, as a side
  is: words, and for a job past its time an instant after them.
- `note`, of a cell whose ask he put off: the ask still, as Needs You
  says it, while the cell stands as it would wanting nothing. A put-off
  has no undo, so typing the cell's name finds what it asks on its row.
  One stuck says why instead, and one out of reach what it last asked.
- `note`, of a cell he has written to about the want it leads with:
  one item, "written to {time} · waiting for its reply", `at` when his
  line came as its session said it and `as` `moment`. It is read by
  the one function For You's record of a want is made with: a question
  whose `writtenTo` is text that reads as a time, for as long as the
  presence says it. A cell that runs then stands as it would wanting
  nothing and is counted so, and its page's Standing row carries the
  same `note`, which stands only on a cell moving or quiet. A cell
  keeps needing him, and notes nothing of his line, where it can make
  no reply (parked or paused) or where another want of his stands
  beside the first and unwritten to (`wanting`: his, no act of the
  launcher's and no secret, another asking than the first). One whose
  ask he put off keeps the ask as its note; one stuck says why; one
  ended or out of reach says nothing of his line. Two readers still
  differ. The shell alone knows an answer of his put and not yet
  taken, so a cell he answered from the launcher counts as needing him
  until its session says his line came. And the session rows made
  before these places know nothing of `writtenTo`, so such a row
  still stands as needing him.
- `note`, of an ended cell: where it ran, its machine and its repository
  or folder, as Recent's row of it said.
- `side`, of a cell that needs him: how long it has asked is counted
  from when it first asked, where its want says it asks the same thing
  again (`firstSince`: a question's or an approval's, a time earlier
  than this asking's `since`), on every row of the cell and on its page's
  Standing row; else from this asking's `since`.
- `side`: its standing, then how long it has stood so as a time; of an
  ended cell when it ended (`{"as": "moment", "at": …}`), its record's
  `at` where it says one: when its machine last wrote of it, which is
  near when it closed for one closed cleanly. One whose job waits in
  the machine's queue says its place in line ("2nd in line") where
  another says "moving", as today's row of it does; `held.standing`
  is `moving` all the same. A waiting job that says no place gives
  none to say, on the row or the cell's page, whose Queue says
  "none"; where others of its waiting jobs say one, the nearest of
  them is said, however the jobs are listed. A
  cell at or past four-fifths of its context says how full first of
  all ("84% full", `keep` 4, `hue` `warning`; never past "100% full",
  whatever its usage says), whatever its standing,
  so the warning its row may wear can be read; one ended or out of
  reach says none. After it, a live cell holding an
  answer he hasn't read says "answered", wherever it is listed,
  until he reads it; else, while a talk of his to it is on its way, how
  far that has come, in Talks' words ("delivered", "reading",
  "replying"), so what he said is seen to have landed. An ended cell
  that went by a live one's address says neither. In a lens with a
  figure, the figure follows. Last of all, every cell's row says what
  it spent today, wherever it is listed or found, in spend-watch's
  own figure as its page's Today says it ("$7.88", `keep` 1, the
  first to give way): none where spend-watch says none of it or a
  day under a cent, none on an ended cell, and none while the screen
  is shared. A row keeps no place for money: it says an amount only
  where its page's Today says one, read by one function, and ends
  with nothing where that says "none" or "…", so a file with no cut
  by session, or a hold's, says no amount of the watch's on a row
  either. Where the watch says nothing of the cell and its page's
  Today says the floor its own harness counts (A Page, below),
  its row ends with that floor, "about $6.42+", and with nothing where
  its harness counts nothing today or says nothing to read. Its
  drawer's Spent Today is read by that function too: the amount its
  page's Today says, what went on its councils and fleets beside it
  where the watch said the amount, the floor alone where its harness
  did, since that counts no run, and no fact at all where that Today
  says no amount; an ended cell's drawer says it though its row
  doesn't. A session's row in Agents' own list is made knowing the
  same. In the costliest lens
  that figure is the lens's own, said once at `keep` 3, and a cell
  only the day's book names is listed after every cell with an
  amount. In the heaviest lens it follows what
  the cell holds at `keep` 0: the memory before it is at 1 and the
  shell gives way the earlier of two alike, so one under it keeps the
  money the first to go. A cell page's headline, being its
  row's words, ends with it too.
- No graph: a title is long and the graph's column would cut it.
- `held`: `address`, `session`, `machine`, `standing`, `favourite`.
- `acts`, as its standing allows, in the order every kind keeps: its ask
  (`verb:agent:answer`) where it asks; Go To (`verb:agent:switch`); Talk;
  Peek (`verb:details`); its page (`verb:more` with `to`); Favourite
  (`verb:agent:favourite`, with `wordState: "favourite"` on a cell already
  one); Map; Pause or Resume; Park (`verb:agent:park`); Wake; Carry Home;
  Stop; Close; and last Copy It
  (`verb:copy`), which copies what today's row of its session does: its
  hypha's id, or for a cell on no hypha its addresses. A session says
  its own hypha, so an id is one only in an id's shape (letters, digits
  and dashes, 64 at most); any other is no hypha here, on its row, on
  its page and in what an ended cell holds for its reopening. An ended cell's
  first act is Reopen, which the shell makes from what the row holds (see
  the lens of the ended, above). One out of reach has no act that must reach it:
  its Return is Peek. A cell standing at the top, as The Void does, leads
  the favourites always, so it has no Favourite to give or take, and its
  Talk is served ahead of its Go To, so Return on it talks. Park is
  offered only on a cell in reach that stands quiet and has no want
  open, whoever it is put to: one busy would park only once its turn
  ends, one paused or parked has no turn to end, and an open prompt
  holds a cell awake, so its Park would be refused. The node parks it by a steer, as it pauses and
  wakes one, and answers once the steer is left for the cell; the cell
  may still refuse it (where parking is off, or nothing would wake it)
  and says why in its own window alone, so the act's answer is that it
  was asked, never that the cell parked. One that
  parked while paused stands paused and is offered a parked one's acts:
  Wake leaves it paused, and then Resume is offered.
- Each act is served whole: beside its `key`, the `ask` the shell sends
  back as it is (`{"ask": "pause", "address": "TIDE01"}`), or for Map
  the link it opens as `open`. One word is the shell's alone to add as
  it sends a press (a session's act, a talk, an answer, Withdraw):
  `"keyed": true`, where a key of the person's made the press in the
  launcher, and never for an act a walk from outside or a terminal asked
  it for, nor for what the talk line says, which is no press in the
  launcher. No served `ask` bears it. The daemon tells the node the
  launcher pressed a steer only where the ask says so and the shell's
  main process sent it, and passes the word to no session. A portal says
  the word of one press alone, an answer a key of the person's made in
  its window, on this same socket: the daemon tells the node a portal
  pressed it only where the sender is shown to be a portal's program in
  a terminal window of the person's own, and any other press a portal
  says it of names no surface. Go To
  carries its ask too, which the shell reads the address from and never
  sends. Peek, a step and the ask it answers are the shell's to do and
  carry neither. Close says what stays as `leaves`, whom it names as
  `askedAs`, and whether it is `costly`.

Go To is one act wherever the cell runs, and the shell does it. It ends in
the cell's own window where one is open on this desk, raised; else in the
ostiole he used last, where one is open and takes the show asked of it at
the one address; else in a new ostiole on the cell, wherever it runs. With
an Ostiole installed no Go To opens a pi window of the cell's own, but for
a cell parked here that no holder keeps this boot, which is reopened in
one until Reopen ends in an ostiole too.

### The Standings

| Standing  | Said        | Reads from                                             | Hue     |
| --------- | ----------- | ------------------------------------------------------ | ------- |
| needs you | "needs you" | a want that is Joel's to answer now, not put off, not written to | alert |
| stuck     | "stuck"     | the node's `stuck`, else the two facts below           | warning |
| paused    | "paused"    | Joel's own pause                                       | muted   |
| moving    | "moving"    | in a turn, or its job in line                          | none    |
| quiet     | "quiet"     | idle                                                   | none    |
| dormant   | "dormant"   | parked                                                 | muted   |
| out of reach | "out of reach" | the node's `unreachable`, with since when          | muted   |
| ended     | "ended"     | no presence                                            | muted   |

A cell out of reach is kept and says what it last said. What it asked is
shown as what it last asked and never counts as needing him, since he
cannot answer it there; out of reach wins over dormant, and the node's
own word that a cell is out of reach is read ahead of any want. Its
`unreachable_since` may read up to a day ahead of the clock, so no span
is taken from it below nothing.

Stuck stands on three things today, read in this order, each with its
reason in the row's note:

1. **The node's word, else its session's**: a `stuck` object on the
   session's record, which its machine's node says (`by: "node"`), else
   on its presence, which its session says of itself (`by: "session"`):
   `{why, since, by, of?, weight?}`, `since` in milliseconds, `of` one
   line of what it is stuck on, `weight` the node's alone and not said
   here. It stands since its `since`, and the note is its `why` in
   Cells' own words, then its `of` after a dot where it says one ("a
   question of its goes unanswered · [4c1d09aa] to TIDE01"):

   | `why`            | By      | Said                                                     |
   | ---------------- | ------- | ----------------------------------------------------------- |
   | `gone`           | node    | "its process went without saying it ended"                  |
   | `carry-stuck`    | node    | "its carry neither arrived nor came back"                   |
   | `not-presenting` | node    | "its program still runs, but its session stopped answering" |
   | `turn-failed`    | session | "its turn ended on a failed call"                           |
   | `calls-refused`  | session | "its calls keep being refused"                              |
   | `call-held`      | session | "a call of its is held for you"                             |
   | `peer-silent`    | session | "a question of its goes unanswered"                         |
   | `job-late`       | session | "a job it waits on is past its time"                        |
   | `step-silent`    | session | "its step has gone silent"                                  |

   A `why` that is none of these is said as "why is said in a word that
   isn't read here", with its `of` after it, and its key is never drawn:
   the set grows with the nodes and harnesses that say it. The page's
   Waiting On and the drawer say the same sentence, whole. A `stuck`
   that says no `why` holds its cell stuck and is said as "it says it
   is stuck, and not why", with its `of` after it: a cell said stuck
   always says what holds it, in words. A node's three are read on the record
   alone: a session writes its own presence, so one saying there what
   only a node can know says nothing and holds no cell stuck. Where the
   word is `carry-stuck` and the carry is among those of the third
   rule, the note is that rule's and the cell stands since the carry
   was ordered, not the word's `since` (the node counts a carry stuck
   half an hour after its order), so the fact reads the same on the
   cell and on Carried's row; a machine whose node keeps no such carry
   says the word itself, since its `since`. Where the word is
   `job-late` and the job is past its time by the second rule, the
   note and the time are that rule's, so one late job reads one way
   whether or not its session says so itself.
2. **A job past its time**: a `waits` entry of the presence whose
   `until` is more than five minutes behind the clock, the longest past
   where several are. A wait with no `until` is never judged. The note
   is `[{"said": "past its time"}, {"as": "lasted", "at": <its until>}]`,
   the words Asked For's row says of a time gone by, and it stands since
   its `until`. The job's label is said on the page's Waiting On and in
   the drawer, never on the row, and "a job it waits on is past its
   time" where it has none.
3. **A carry that stands unfinished**: the session's newest `carry`
   record, by its session or an address it goes by, where that is
   `stuck`: on its way and never answered. The note is what Carried's
   own row notes ("carried to tern by Tide Tables · tern never
   answered"), and it stands since the carry was ordered. One carried
   again since is judged by that carry. A carry `refused` holds no cell
   stuck: the cell never left and may be working where it is, so the
   refusal is the carry's fault, ill in Health's Carried and on
   Carried's own row and nowhere on the cell.

What holds a stuck cell leads its page's Waiting On and its drawer's:
the sentence above, then after a dot the line its own strip says it
waits on (`presence.strip.waitingOn`), where that says something else.
A cell that isn't stuck says its strip's line alone, and "nothing"
where it says none.

Judged nowhere here, and read only as the first rule's word: a step
silent, a peer's question unanswered, a process gone, calls refused.
Needs you and out of reach are read ahead of stuck, and paused
after it. A pause is read from the presence alone (`state: paused`, or
`paused: true` beside `state: parked`), whatever the node calls its cell.

## Words and Marks

Every word a row says is the launcher's, read from its vocabulary
(`modules/quickshell/launcher/words/`) and never written in the daemon:
a name is a thing's `name`, by its id, and a saying one key of a thing's
`said`, filled. A word the glossary replaces is never said: a cell he
keeps first is a favourite, not pinned; heavy work waiting is the Queue;
what the agents cost is AI Spend.

| Words                                                | Kept in                                    |
| ---------------------------------------------------- | ------------------------------------------ |
| the standings, counts of cells, machines, networks   | `agents`, in `launcher.json`               |
| a count row's name                                   | `agents:standing:<standing>`               |
| Cells, its drawer's headings, its eyebrows           | `agents:cells` and the things in it        |
| Networks, its headings, a shape's word, At Rest      | `agents:networks` and the things beside it |
| Machines, Idle, Out of Reach                         | `agents:machines`, and `machines`' own     |
| AI Spend and its figures                             | `agents:spend` and the things in it        |
| Footprint, its parts and figures                     | `agents:footprint` and the things in it    |
| Health, each check and what it says when well        | `agents:health` and the things in it       |
| a page's other figures                               | things in `agents`, as `agents:mission`    |
| an act's name, verb and mark                         | its own thing, as `verb:agent:favourite`   |

A mark is one of the theme's (`modules/theme/glyphs.nix`) and a hue one
of its roles. Cells and what is the agents' wear `program`; a machine and
what is measured of one wear `machine`; an act wears `action`; `alert`,
`warning` and `muted` are worn only as the rules above say.

| Row                      | Mark                                                   |
| ------------------------ | ------------------------------------------------------ |
| Cells, a cell            | `agent`; `waitsOnJoel` while it needs him              |
| Networks, a network      | `networks`, or its shape's own mark                    |
| Machines, a machine      | `computer`                                             |
| AI Spend                 | `cost`                                                 |
| Footprint                | `processor`; its parts their own, as `memory`, `disk`  |
| Health, a check          | `fine` when well, else `caution`                       |
| Landed                   | `done`                                                 |
| Start New Work           | `agent`                                                |
| Standing, on a cell      | the cell's own mark                                    |
| Work                     | `document`                                             |
| an act                   | its act's own mark                                     |

## The Top

Eight rows of kind `part`, ids `cells`, `networks`, `machines`, `spend`,
`footprint`, `health`, `landed` and `start`, in that order always.

| Part           | Side, in the order said                                             | Graph                                   |
| -------------- | ------------------------------------------------------------------- | --------------------------------------- |
| Cells          | how many need him (alert; left out at none), moving, live           | strip: the cells by standing            |
| Networks       | how many have a cell moving, of how many                            | strip: networks by worst standing       |
| Machines       | how many hold cells, the busy share of the ready cores, their rent  | bar: the busy share                     |
| AI Spend       | today's sum of model calls, against the usual, a budget             | spark: the last twenty hours            |
| Footprint      | cores busy, disk held, traffic a day                                | spark: cores busy, twenty readings      |
| Health         | "all well", else the two worst checks and how many more             | strip: a reading a check, when not well |
| Landed         | how many today                                                      | spark: landings a day, twenty days      |
| Start New Work | nothing                                                             | none                                    |

The drawer of Cells is the answer to "what was I doing": up to three cells
that need him, each with what it asks, then the three he was with last.
Any other part's drawer holds the facts that part gives Home's row, and
is served only where it says more than the row: a part whose one fact is
named as the part, saying its side again, has no `drawer` and no Peek.
A part may give its own drawer facts Home's row doesn't say, after
the others, and detail folded away as `nerd`; either is more than its
row. In the fixture AI Spend has one (its week's cap), Machines has one
(Rent Today and Rent This Month, and under `nerd` each of spend-watch's
notes as `{"name": "Note", "said": ..., "words": true}`, which is the
only place a note is said), and Networks, Footprint, Health and Landed
have none.

A part whose figures nothing reads yet says "…" and keeps its row.

AI Spend is spend-watch's own figure for everything, not the cells'
alone: today's dollars as it says them; how the day stands against a
usual one in its word ("as usual" for its `usual`, else `quiet` or
`ahead` as it says them, since it gives no share over or under); then
the fullest cap by its own name and share, in warning from four fifths
and in alert once spent. It draws no graph yet: spend-watch serves no
sum by the hour. While the screen is shared it says no amount, here or
on Home's row.

Home's row (`summary:mycelium`) says how many answers he hasn't read
("1 answer", "2 answers"; left out at none), then how many are moving
and what the agents spent today: every pi session's together, as
spend-watch sums it (`agentsToday`), worded with its period, and never
the day's whole AI spend, which the row AI Spend says inside. It is left
out while the screen is shared and while spend-watch says none of it or
is unread; the whole never stands in for it and it never reads as zero.
Its drawer has no title of its own, so it is titled by its row,
and no eyebrow. Where the daemon was started with the realm's map the
summary serves `acts`, the one act Map (`verb:agent:map`) with the map's
address whole as `open`; with no map it serves no `acts`.

## Cells

Four groups, each after a gap:

1. **Needs you**: every such cell, the longest wait first.
2. **Favourites**: The Void, then each cell he starred, in the order
   starred. A cell says of itself that it stands at the top, so three
   such lead at the most and the rest of the ten are his own stars.
   Where more say so, the three are those on this machine, then by the
   name each stands as: the same three however each stands.
3. **Lately**: the cells holding an answer he hasn't read, the newest
   answer first by its session's own word of when; then the
   cells he spoke to, went to or answered, newest
   first, 20 at most and none older than seven days. Past twenty unread
   answers Home counts more than Lately lists; the rest come up as he
   reads. A cell in an
   earlier group is not said again.
4. **By standing**: seven rows of kind `count` that always stand: Stuck,
   Paused, Moving, Quiet, Dormant, Out of Reach, Ended, each stepping in
   to its lens. With the cells that need him they sum to every cell.
   Ended's side says how many wait to be reopened, then how many ended
   today. Each has the `thing` of its standing's own word
   (`agents:standing:moving`), so a word the launcher's words keep
   for it from before ("Working", "Listening", "Parked") still finds
   its row.

`search` matches the start of a word of the title or short name, then the
address, hypha, folder, machine and repository, then words of its mission
and of the line it tells its peers; ended cells too; 50 at most. A
closed orchestrator is found by it too, by its name and its title, as
today's rows find one: no cell, so its row is the one Networks rests
under Orchestrations (kind `closed-orchestrator`, `held.closed` whole,
no act of the daemon's), keyed `row:cells:closed:<ADDRESS>`, among the
cells by how well it is found and after a cell found as well. One
whose own cell the same words find, running, parked, out of reach or
ended, is listed as that cell and not again as closed; where the words
find the closed one alone, as when its ended cell goes by another
name, or find its cell past those the answer lists, it is listed
closed. Networks rests it either way, and its row
there holds what a reopening needs (`held.closed`).

The asks Cells answers, each on the daemon's socket:

- `{"ask": "search", "place": "cells", "words": "reef"}` is answered as
  the hyphae's search is: `keys`, the found in order; `rows`, each one's
  whole row by its key, since no watch serves a row for a cell that is
  not shown; `found`, how many in all; `grade`, 0, or 3 where nothing was
  found; and the `words` it answers. A `most` under fifty lists fewer,
  and `found` says the same whatever `most` is: the cells found and
  the closed orchestrators whose own cell the words do not find, so
  one listed closed because its cell fell past the cut is counted
  once. Of closed ones found as well as each other, the last live
  come first, then as the harness lists them.
  It is answered on the thread that asks it, from what the daemon's
  loop holds, read beside the loop while it makes: it waits for no
  making of the rows, not one already under way, only for the loop to
  take in what it has just heard. That makes none of the rows, but it
  reads and writes the daemon's own files and may ask git what a
  switch carried, so a search waits two seconds for it at the most,
  and as long for a daemon still starting to hold anything to find in;
  past either it is answered `{"error": {"code": "unanswered"}}`, and
  the daemon's journal says which. Typing changes no row, so a search
  wakes no loop. Fifty rows is the most a search makes: at 161 cells
  those cost 3.2 ms, where one making of the rows costs 6 to 8 (a
  release build, 2026-12-15). Each search makes a realm of its own, on
  its own thread, and nothing counts how many are asked at once.
  A found cell is in none of Cells' rows unless it needs him, is
  starred or was lately with him, so nothing the watch says would tell
  that such a cell reads otherwise now. Cells' headline therefore says
  `moved`: a whole number, the daemon's clock in milliseconds when
  something it heard last changed what the realm is made from. It is
  no word and is never drawn. The shell reads it only for whether it
  differs from the one it held, and asks a search that stands again
  when it does: never as more or less, since a daemon begun again may
  say an earlier one. It moves for all a found row says that was heard
  (how full, an answer unread, a talk's stage, a name, a standing the
  node or a session said) and as a star is given or taken, which the
  desk keeps and nothing heard tells. It moves for a thing heard that
  no found row says too, and for an ask of his that changed nothing,
  each of which costs one search answered as before. Each stamp is
  later than the last, whatever the clock says. A search moves none,
  waking no loop, or the shell's asking again would move it without end. A
  minute passing or the day turning with nothing heard does not move
  it, so it tells nothing of a standing that changes by the clock
  alone: an ask he put off needing him again, a job five minutes past
  its time, a machine's ride ending. Such a change moves a count of
  Cells, and the row of one that needs him, and the shell asks a
  standing search again when a row of the place moves, as it did before
  the stamp. It is said as often as the rows are made, once a second at
  the most but for what he asks, and only while Cells is watched.
  Absent before anything was heard, which reads as not moved. No other
  headline says it.
- `{"ask": "favourite", "address": "TIDE01"}` and `"unfavourite"` give
  and take a star, answered `{"favourite": "TIDE01"}`. A star is kept by
  address on this desk, through a restart. A desk file that cannot be
  read is set aside as `desk.json.unread` and said in the journal, never
  written over.
- `{"ask": "turns", "address": "TIDE01", "before": 1797244200000}` is
  Earlier pressed on a cell's turns (A Cell's Turns One by One, below),
  which that row serves whole as its act's `ask`: the cell's address
  and the moment of the last turn its page holds, as the whole number
  of milliseconds served. Answered `{"turns": "TIDE01"}` at once, the
  rows following by the place's watch; an `address` of no address's
  shape, or a `before` that is no whole number, is `not-an-ask` and
  asks nothing. The spend watch is asked only where that cell's turns
  are the place shown and `before` is its page's.
- `{"ask": "went", "address": "TIDE01"}` is the shell saying he went to
  that cell, which only it knows, since Go To is its own doing. The
  daemon keeps Lately from it, from each Talk and answer it sends and
  each line told from the field, from each cell an ostiole turns to, and
  from each line he writes in a cell on this machine: by the harness's
  record of his lines, and by `presence.spoken_at` where a presence says
  it. That record is a file any process of his may write, so it is read
  as one: only a plain file named for its day, a megabyte a look at the
  most, a line only where it names a cell's address and a moment not
  ahead of the clock.
- `{"ask": "shown", "place": "cells", "drawer": "drawer:cell:TIDE01"}`
  is the shell saying what the launcher shows, which only it knows,
  since it watches places ahead of the one on screen: the place shown,
  by the name its watch says, and the key of a drawer out on a row that
  place doesn't list. Whole each time, in place of what it said before,
  either left out where there is none and both while the launcher is
  shut; said as the pair changes and once on each new connection, never
  for a scroll. Answered `{"shown": {…}}`, the place and the drawer as
  taken, null where none; a place that reads as a key, or a drawer that
  reads as none, is `not-an-ask` and changes nothing. It
  makes no row and wakes no loop. The daemon tells its node the sessions
  it names (`shows`, in mycelium's daemon interface): those the shown
  place's rows hold as `held.session`, the cell of a `cell/…` page and
  the cell of a `drawer:cell:…` out, the place only while a watch still
  holds it and the drawer only beside such a place or while a watch
  holds its key, so a shell that hung up shows nothing. The
  node tells a session on another machine that no viewer shows home
  far more seldom. It takes 256 at once: past that, those on this
  machine are left out first, then those that ended, then the rows
  farthest from the one whose drawer is out, or from the top where the
  place lists no such row, and the journal says so once.

## A Page

The parts that apply, in the one order, each a `part` row whose figures
are rows under it by `parent`, each with a steady id; then the names as
`figure` rows; then the acts as `act` rows.

| Part      | A cell                                   | A network                    | A machine                         |
| --------- | ---------------------------------------- | ---------------------------- | --------------------------------- |
| Standing  | doing, this turn, context                | none                         | none                              |
| Work      | hypha, plan, trees, runs, the queue      | none                         | none                              |
| Cells     | talks with, started by, started          | its cells, a lens            | the cells it holds, a lens        |
| Networks  | the networks it is in                    | those it bridges to          | those it feeds                    |
| Machines  | its machine, named Machine               | those it runs on             | those it links to                 |
| AI Spend  | today, this hour, week, month            | its cells' sum               | its rent, and its cells' sum      |
| Footprint | its processor, memory, disk, processes   | its cells' sum               | cores, memory, disk, traffic      |
| Health    | none: Standing says it                   | stuck cells, machines away   | reach, pressures, version         |
| Landed    | its landings                             | its cells' landings          | its cells' landings               |

A figure with no source yet is served with the side "…", so its row holds
its place until the source lands. The mark never stands alone: its row
holds a `drawer` under its own name, `{"title", "facts": [{"name",
"said"}]}`, whose fact under the row's name says what the figure waits
on in words (which source, and how far it is read), and its act is the
peek that opens it, since a mark copies nothing. A part that says the
mark, alone or beside what it does say, holds the same drawer, the peek
after its own acts, and a row whose drawer lists its figures says the
cause ahead of them. One with nothing to say says "none".
A figure of a time is served as the time (`{"as": "lasted", "at": …}`)
and copies the same, which the shell words. A page's headline
(`head:cell/TIDE01`, `head:network/<name>`, `head:machine/<name>`) is
`{"name", "said"}`: its name, and on one line the words its row says
at its right wherever it is listed.

On a cell's page as the daemon makes it today:

- Work's side says what it works on and its runs. A session says only
  its plan's id, the number of its next open item and that item's first
  line, so Plan says that id with the next item as its note, and Item
  the number ("none" where the item has none). No record the daemon
  hears says how many items a plan has, how many are done or its stage:
  that is read through the Hypha door (`quest/<id>`), where the
  launcher's Hyphae place says it. Where its record says what it last
  chose, the newest line of its hypha's Journey, Plan has a drawer,
  `drawer:cell:<ADDRESS>:plan`, titled Plan, its one fact Journey with
  that line whole, and Peek is Plan's first act; a record that says
  none has no such drawer and no Peek. Runs, its jobs in the machine's
  queue, and Queue, its place in line, each step to the launcher's
  `queue` where they say anything; one that says "none" is a figure
  Return copies, since nothing of its stands there.
- Talks With lists the live cells of the networks of shape `ties` that
  hold it, twelve at the most; Started By is the cell the record's
  `started_by` names, the book of its machine's node; else who the record's
  `asked_by` says, that node's own reading of who asked: "you" where
  it is `"person"`, the cell where it is `{"cell": ADDRESS}`.
  Nothing else is read: the orchestrator a presence once named is its
  session's own writing and stands in for nothing. `asked_by` is each
  node's reading of the words of a hold's booked start, from its own
  book, and no proof: a start that brings a cell back or carries it
  says none, so a carried cell, like any the node says nothing of, is
  started by nobody said, "…". One worded so
  the node reads it as new work names whoever brought the cell back; and
  a node the start was neither asked of nor landed on says none, so the
  figure can differ by machine. An address the node wrote counts
  where it has the node's shape of one, letters and digits, thirty-two
  at the most, and is not the one the cell goes by; one it
  lists after its own is not its own, so listing an address there
  un-says nobody. One no cell goes by, though cells list it, is
  said in capitals: the node books a starter by the address it went by
  as it asked and follows it no further, so a starter that has since
  taken up another address is said as the old one. The cell itself
  asking is none, as sessions of one hypha share an address, and so is
  a `started_by` left out, null, empty or naming the cell itself: each
  is nothing said, and the page falls on. Any other `asked_by` the
  node says, and any other `started_by`, that nobody can be named
  from, whatever its shape (an address past thirty-two letters, a number, a
  record holding no address), never falls to the orchestrator: the
  node's own reader takes such a word as none, and here none would let
  the session's claim stand in for it. An unreadable `started_by`
  still gives way to what the node read of who asked. He is read from
  the node's word alone: `started_by` reads as him in no spelling, and
  `made_by` and a presence that name him name nobody. "…" where none
  is said, and where the node said a word nobody can be named from.
  After it, under the heading Started, come
  the live cells the node's book says it started, read as Started By
  reads it so the two can't disagree, which the part counts: each a cell's
  row and a door to that cell's page, in the one order of cells so the
  most urgent lead, keyed `row:cell/<ADDRESS>:started:<ITS ADDRESS>`
  since the same cell may stand above among those it talks with; twelve
  at the most, then one row of kind `fold`,
  `row:cell/<ADDRESS>:started:rest`, named "{count} More" in the role of
  the worst it folds, a step in to `cell/<ADDRESS>/started`, which lists
  every one as each list is bound and has no headline. One the book
  says started none has no heading and no such place. Where some live
  cell's record holds a word of who started it that nobody can be
  named from, that cell may be one more of any cell's: the part's
  count is then a floor ("started 2+"), and a cell with none known
  keeps the heading alone, its side the unread mark, as its part says
  "started …"; unknown is never said as none.
- Networks names the first network that holds it and how many more. The
  rows under it are the networks' own, each as Networks makes its row,
  in the order of Networks' headings: twelve at the most, then one row
  of kind `fold`, `row:cell/<ADDRESS>:networks:rest`, named
  "{count} More", a step in to `cell/<ADDRESS>/networks`, which lists
  every one as each list is bound and has no headline.
- Machine names its machine at its right, as its node calls it and as
  every part says its value, and steps in to it; it has no note, which is drawn on the chosen row
  alone. What the machine says beside it comes with the place Machines.
- AI Spend reads spend-watch's `sessionsOver` for the hour, day, week
  and month, and its book of today for Its Own, Its Runs and A Turn
  (Three Figures of the Day, below). Its
  amounts stand as a network's and a machine's do: while the screen is
  shared nothing is said, the row and each amount under it (Today, This
  Hour, This Week, This Month, Its Own, Its Runs) keeping its place with
  an empty side; of a day spend-watch didn't read, or one a watch on hold wrote,
  each says "…"; and of a day it read, a span it says in no words,
  under a cent, is "none". A cell it says nothing of at all stays "…":
  its spans name only sessions that spent, this month or in the last
  seven days, on the machines whose logs it is brought, so they can't
  tell a cell that spent none from one it never read. Where a machine's
  or a network's Month counts such a cell as nothing all the same (a
  network's page, below), each of its spans says "none" as that sum
  does, and Its Own and Its Runs with them. The row says what its Today
  does.
- Three Figures of the Day. Spend-watch's book of today
  (`sessionsToday`) keeps three figures of a session by pi's id for it,
  each in its own words (`said`), read by `day_figures.rs`: `own`, what
  its own calls cost, in every session's day; `runs`, what the runs it
  started cost, with each kind that spent under `kinds`, left out of a
  session of another machine; and `turn`, what its last answer cost at
  list price and when (`at`), left out where the watch's ledger holds
  none. One rule holds the three: "…" only of a figure that exists and
  can't be said, with its cause in its drawer; never "none" of one
  unknown; a floor where a part is known; and no figure in hand hidden
  behind the mark.
  - Its Own says the watch's words, "$6.02", and "none" under a cent.
    Where the watch forgot the session's log and hasn't read it again
    to its end (`floor`) it is a floor, "$4.00+", whose drawer says
    so.
  - Its Runs says what its runs cost together, "$9.50", and "none"
    where it started none that spent a cent. Its drawer (Peek after
    Copy) says each kind as the watch names it, costliest first
    ("fleets $7.00 · councils $2.50"), and then the known wrong: a run
    still going is in neither its runs nor its Today until its agents
    end. The cell's drawer says those kinds beside Spent Today too, in
    place of the watch's book of runs in words, which names the own
    turns of a session that is itself an agent as a run it started. A
    day that holds its own and no runs is a far cell's: the watch
    reads runs from its own machine's table alone, so Its Runs says
    "…", its runs being recorded on its own machine alone. Its book
    of runs in words (`helpers`) names none of them either: what it
    words of a far session is that session's own turns as an agent,
    which Its Own counts, so the cell's drawer says no kind beside
    Spent Today, as its page says none. A session carried to another
    machine and gone on there keeps the watch's machine's name in its
    books, so its runs are served and hold only those recorded on the
    watch's machine: of a cell the node says runs elsewhere a served
    figure is a floor, as TIDE01's is on heron ("$1.86+", each kind
    marked, "councils $1.86+", in both drawers), its drawer saying
    that the runs it started on the other machine are recorded there
    alone.
  - A Turn says the watch's words, "$0.16", with a drawer that says it
    is its last answer at list price as the watch's ledger holds it,
    and when it answered (`"… · {time}"`, `at`, `as` `moment`). The
    ledger holds what the watch's last pass read, so the figure can be
    a pass behind the cell's Last Turn, and more of a far cell, whose
    log is brought: the time says how old it is. Where the watch says
    none, the cell's own harness may (A Turn, below).
  - A figure the watch serves with no words at all says "…", its
    reading saying no such figure of the cell: one under a cent it
    says in empty words. A "+" the watch wrote is kept, a floor
    whatever else it says of the figure.
  - A day that holds none of the three was written by a watch older
    than them: Its Own and A Turn say "…", the spend watch being older
    than the figure, and Its Runs says that watch's book of runs in
    words as it stands ("councils $1.86"), "none" where it names none
    of the cell, and "…" with the same cause where the watch keeps no
    such book.
  - A session the book of today doesn't name, and a day nothing read,
    say what the cell's Today does. Its Own says "none" beside a Today
    that does, the floor its own harness counts where its Today is
    that floor, which is its own calls alone, the cause its Today
    waits on, and else that the watch's reading says no such figure
    of the cell; "…" too beside a Today that is a floor of nothing,
    which leaves out what an earlier id spent. Its Runs says what the
    book of runs in words does where that names the cell. Beside a
    Today of "none" it says "none" of a cell on the watch's own
    machine, whose Today counts its runs (the book of today names
    each session that spent a cent, so one it leaves out started no
    run that ended today), still saying that a run going is in
    neither; of a far cell, whose runs are in no figure of the
    watch's, it says "…", its runs being recorded on its own machine
    alone. Beside a floor of nothing it is that mark, and else "…"
    with why the watch says none: its harness counts no run.
- A cell is its address, and a session's id is not. Beside its book by
  session the watch keeps one by hypha (`questsOver`: a hypha's own
  spend over the four spans, whatever sessions spent it, by the hypha's
  whole id). A cell on its own hypha, one whose id ends in the cell's
  address, is read by that hypha wherever the book by hypha names it
  and a book by session names the cell's session, which says the watch
  reads that session's log: on its page, in its row in a list, its
  drawer's Spent Today, its figure among a machine's or a network's
  costliest and each sum over it. Sessions of one hypha share its
  address, and each says the hypha's figure, which a sum counts once
  and a page's costliest list once. A cell on another's hypha is read
  by its session's id, so a helper's spend is in its own figure and in
  that hypha's cell's too. What a session spent on another hypha or
  on none is in its id's figure and not in its own hypha's, so the
  hypha's book can hold less of a span than the cell's session spent
  over it. The cell then says its session's figure, a floor, "$12+",
  on its page, in its row and in its drawer's Spent Today, and the
  figure's drawer says that it is its session's and that the watch
  counts less on its own hypha; half a cent apart is one amount, and
  the hypha's. Without it a page said Today none over Its Own $3.98.
  A sum over the cell still counts its hypha's figure: what its
  session spent off its hypha may be another cell's hypha's, which the
  sum counts there, so a sum can count less for a cell than its page
  says. What earlier sessions of a hypha spent on a
  machine whose logs the watch isn't brought is in none. A cell whose
  session no book by session names is read by that id: it says none
  only where its session is trusted (a network's page, below) and,
  where the watch keeps a book by hypha and the cell is on its own,
  that book says `"questsOverNames": "month"` and leaves the hypha
  out; a hypha it names spent under some session, so the cell is
  unread. Its Own, Its Runs, A Turn, Context Rebuilt and the
  day's graph are the watch's by session id alone. The contract's
  realm holds no `questsOver`, as a watch from before it; cases lay
  one.
- Read by its id, under a watch that keeps no book by hypha or of a
  hypha that book leaves out, a cell's spans are its session's alone.
  Where an earlier id held the cell's address, each span its
  id began inside says a floor, "$16+", and "…" where the id spent
  under a cent, with a drawer of its own (Peek, `verb:details`, after
  Copy) whose one fact says that what a cell spent before its session
  began isn't counted; its row in a list, its drawer's Spent Today and
  its figure among a machine's or a network's costliest say the same
  floor. Its Own and Its Runs, read by the id always, are floors of an
  id that began today after an earlier one ("$9.50+"), each kind in
  Its Runs' drawer a floor too ("councils $2.50+"), and "…" where the
  watch says none of them, the drawer saying the same cause; what the
  cell's drawer says went on its councils and fleets beside Spent
  Today is a floor with them ("councils $4.00+"). A span that
  began after the id did says the amount. An earlier id is known only
  so: the cell is on a hypha whose id ends in its address, pi's id
  opens with the instant it was made (a UUID of version 7), and the
  day in the hypha's id is before that instant's day, in UTC and where
  Joel is alike. It is an inference, wrong three ways: an id begun on
  the hypha's own day is taken as the address's first, so a second
  begun that day says whole what is short; a hypha whose id holds no
  day, as one a presence names bare, is never read so; and a hypha
  filed a day before its cell's first id began says a floor of what
  is the whole. The spans are the watch's, weighed at the daemon's
  moment: today, the week from Monday and the month, each where Joel
  is, and its last hour from the start of the clock hour before this
  one, since it sums by the clock hour.
- Among its identifying facts the hypha's id is named Hypha Id
  (`quest-id`), so no page says Hypha twice.
- Standing's bar, and Context's, is the share of its context that is
  full, from nothing to one, and warns from four fifths, whatever the
  cell's standing wears.
- A page and its drawer are made only by the cell's own address as it
  writes it, which is what their keys are made of.
- Footprint says what the cell uses of its machine, as its machine's
  node counts it (What a Cell Uses, below): the processor it keeps busy
  and the memory it holds on the part, then Processor, Memory, Disk and
  Processes under it, then Its Trees and Its Log, which say what its
  node says they hold, and Traffic, which says what its session sent
  and received across its machine's edge and since when (A Cell's
  Traffic, below).
- Context Rebuilt says what spend-watch says rebuilding the cell's
  context cost today ("$1.20"), read by one function for the page and
  the cell's drawer. It is "none" where the watch's book of today
  names the cell and says it in no words, under a cent, and the drawer
  then holds no such fact. It is "…" of a day the watch didn't read
  and of a cell its book of today doesn't name: that book holds only
  cells that spent a cent today, so one running on a plan, or on a
  machine whose logs weren't brought, may have rebuilt unseen. It
  says nothing while the screen is shared.
- Since says the moment the cell came to stand as it does
  (`{"as": "moment", "at": ms}`), the one its row's and its Standing
  row's lasted count from: when it asked, when it stuck, when its turn
  began, when it went out of reach, else when it last went from a turn
  to none or back. It is "not said" where its record holds no such
  time, and "…" where it writes one that can't be read.
- A Turn says what the cell's last answer cost: the watch's figure
  where its ledger holds one (Three Figures of the Day, above), which
  then alone speaks, and else what its own harness counts
  (`presence.usage`'s `pi.cost.usd.last`), "about $0.16", with a
  drawer that says why the watch says none and then that it is at list
  price and counts no side call; nothing on a shared screen. It says
  "…" where neither says one, its drawer saying the watch's cause (its
  ledger holds no turn of the cell, it is older than the figure, its
  reading says no such figure of the cell, or it has no reading now)
  and then its harness's: it counts cost and has said no answer's yet,
  or counts no cost at all, being older than the figure. A cell that
  says no usage says the watch's cause alone. Its first act, Return's,
  is a step in to `cell/<ADDRESS>/turns`, whatever the row says and on
  a shared screen too; its copy and its peek follow.
- A span the watch says no figure of the cell over says what the
  cell's own harness counts (`own_cost.rs`): its own calls at list
  price by its machine's clock, no run or side call among them, so a
  floor, "about $194+", while the span still runs. Its usage says
  today as a number that its `until` ends, and the hour, week and
  month each as `{since, until, cost}`, as the harness writes them
  (`harness/lib/mesh/usage.ts`); a harness from before `until` says
  today only while its `day`, its machine's own, is now's date in
  UTC. The figure's drawer says why the watch says none and then what
  the figure is, and the part's does where its Today is so said. A
  span holds the spans inside it, so no floor of it is said below
  one of theirs: Today says the greater of its own count and This
  Hour's, Week the greater of its own and Today's, and Month the
  greater of its own and Week's, or of its own and Today's where the
  week began before the month did (a week is seven days to its end,
  a month as many as its last day's number) or the month its
  harness counts has ended, which says nothing of when this one
  began. A span its harness
  counts nothing over or has no word of says the floor inside it
  too, where there is one. A floor so taken is still one, "about
  $104+", and its drawer says last whose count it is: "its harness
  counts no more this week than today, which is inside it and whose
  count this is". Every sum and the costliest lens read the same
  floor. Where the watch says today in words and no figure of the
  week or the month, the cell's page weighs that too: a span its
  harness says no floor of, or a lesser one, says the watch's today
  as a floor, "$7.88+", its drawer ending "this is what the spend
  watch says of today, which is inside it; no more is known of this
  week". A sum weighs each cell's harness alone, so it counts the
  harness's floor of such a cell. A
  span with no floor inside it that its harness counts nothing over,
  under a cent so far or ended
  with nothing said since, says "…" and never none, since what the
  cell's runs cost is unknown: its drawer says the watch's cause and
  what is known, "its own calls cost nothing this hour, as its harness
  counts them; its runs and side calls aren't counted". So
  does a span the usage has no word of, its drawer saying that its
  harness is older than the figure, and one whose `until` is further
  off than a span is long, which says the watch's cause alone. Where
  the watch says anything of the cell over the span, the day's book's
  words among it, it alone speaks, on the cell's page, in every sum
  and among a page's costliest alike. A floor stands on a watched
  page until the page is next made, which the end of its span alone
  doesn't bring. A cell's row in a list, its drawer's Spent Today and
  the costliest lens say today's floor too, in the page's words, and
  nothing, as they keep no place for a mark, where its Today says
  "…".
- Delivered, the last figure but one under AI Spend (`spend:delivered`), says
  what the cell's own hypha delivered as the harness's daily measure
  last wrote it: "2 live · 1 merged, not live · 1 open", the merged
  and the open only where there are any, and "none live" where
  nothing is. The measure writes one file a UTC day in the folder
  `missions` of the harness's state; the newest of today's and
  yesterday's is read, of its second version alone (`v` is 2 and each
  `at` is milliseconds), as a cell's page is made and again only once
  its written time or its length has changed. Only a plain file of 32
  MiB at the most is read, never a link or a pipe; one refused is
  journalled with why, once a write, and the other day's stands. A
  hypha's row there lists its changes under `live`, `merged` and
  `unknown`, each with a `ref`, an `at` and, where its host gave
  one, a `title`, and counts those `open` and `unread`. The
  counts are said only where the row says `whole` as true, says each
  list and each count, and lists nothing unknown and counts nothing
  unread. Short of that the figure says those known live as a floor,
  "2+ live", since a figure in hand is never hidden behind the mark,
  with nothing of those merged or open and no copy; with none known
  live it says "…". Its drawer names twelve
  changes at the most, the newest first, each by its state (Live;
  Merged, Not Live; Merged, Not Known), then how many it didn't name, those open, what isn't known,
  that it was read in part where its row doesn't say `whole` or leaves
  a list or a count out, what a landing costs
  and the days counted ("the last seven days, as of 2026-12-14", the
  day where Joel is). A change's ref is held to forty-eight letters. A
  title is a host's words: it is held to one line and to eighty
  letters. The figure stands on every cell's page. With no file of
  those two days it says "…", as a count that exists and wasn't read;
  of a cell on another's hypha or none, and of a hypha the file leaves
  out, no count exists and it says "not counted". Either way its
  drawer says which. The figure says no amount, so it stands while the
  screen is shared.
- Under It, the last figure under AI Spend (`spend:under-it`), says
  the same of the hyphae under the cell's own hypha, so a lead whose
  work was built on hyphae of their own doesn't read as having landed
  nothing. The measure says it in the hypha's row, as `under`: how
  many hyphae are beneath it at every depth (`quests`), their changes
  counted `live`, `merged`, `unknown`, `open` and `unread`, the
  dollars they took in the same seven days in the measuring machine's
  logs (`here`) and as sessions on other machines said them (`said`),
  and `whole`, false where a hypha beneath was read in part or the row
  sits in a loop of hyphae each under the next. The hypha's own are
  left out of it. A row says `parent`, the hypha it is under, which
  nothing here reads. A row with nothing beneath says no `under`, and
  the file's top says `unplaced`, a count, only once the measure
  counts what is under each: so a file with no `unplaced` is older
  than the figure, which then says "…" whatever the row says, its
  drawer "the daily measure is older than this figure". With
  `unplaced` there, a row with no `under`, or one read whole whose
  `quests` is 0, says "none", its drawer "no hypha was started for
  this one". An `under` is read whole as a hypha's row is: it says
  `whole` as true, each count and both amounts, and counts nothing
  unknown or unread. Read whole it says its counts as Delivered does
  ("4 live · 1 merged, not live · 2 open") and copies them; short of
  that it says the floor of those live, or "…" with none known live. Its
  drawer says Hyphae Under It where it counts any, those live (the
  same floor where it is short of whole), merged and open, what
  isn't known, Read in Part where `under` doesn't say `whole` or
  leaves a count or an amount out, Spent Under It ("about $138", the
  two amounts together, said as the harness's own count is) and the
  days counted. With no file, a hypha the file leaves out or a cell
  on no hypha of its own, it says what Delivered does, with the same
  why.
- Delivered's drawer says Spent a Landing ("about $30"): what the
  hypha and the hyphae under it spent, over the changes of both that
  are live. What the hypha spent is its own row's `here` and `said`,
  the dollars its sessions took in the measuring machine's logs and
  as sessions on other machines said them; a row that says either as
  no amount leaves the line out. It is said only where the hypha and
  its `under` were both read whole, a row with no `under` in a file that says `unplaced`
  counting as nothing under it, and one or more change is live; else
  the line is left out, with no mark and no nought, as it is of a
  file older than `under` and of an amount under half a cent. Neither
  amount is said while the screen is shared: the two figures stand,
  and their drawers leave Spent Under It and Spent a Landing out.
- The cell's drawer (`drawer:cell:TIDE01`) is its session's drawer as
  today's rows make it, each fact as `name` and `said`. Its eyebrow is
  its address, then its machine as its node calls it ("TIDE01 · heron",
  "KELP01 · petrel"), and the address alone where no machine is
  known; both are names from the world, so
  the drawer says `eyebrowNames` and the shell sets them as written,
  not in capitals. Where the cell
  answered his newest talk to it the drawer leads with You Asked and Its
  Answer, read or not, and names no talk to read: no stay on the drawer
  reads it, only a key of his, his Go To the cell or his Talk showing
  the answer, said by the ask the shell sends today
  (`{"ask": "heard", "address": "KELP01"}`). The contract writes that
  one as `drawer:cell:KELP01`. While a talk of his is still on its way
  it leads with You Asked and How It Went instead, the stage in Talks'
  words. Where its presence says
  when he last wrote in it (`spoken_at`, a time as text), the drawer
  says Last Spoke, a moment the shell words: among its facts, ahead of
  the first of what it waits on, landed, spent, holds of its context
  and its machine, and last where none of those stands. A drawer of
  one asking him at length (prose that isn't `whole`) says it in the
  fold (`nerd`) instead, by the same rule, so what it needs him for
  stands alone over its ask. A presence that says no such key has no
  such fact: a harness of before the key and a cell he never wrote in
  can't be told apart, so neither is said to be never. Nor has one
  that says a bare count, words that are no time, a time at or before
  1970 began, or one more than a minute ahead of the daemon's clock;
  up to a minute ahead is another machine's clock running fast, and
  is said as written. Where its want says parts apart from its line
  (`parts`: `ledTo`, `options`, `recommended`, `holdsUp`), the drawer
  says each that is said as a fact of its own words (`words`), named
  Led to It, Options, Its Choice and Holds Up in that order, straight
  after Needs You For, and first where the drawer says no such fact. A
  part the want doesn't say has no fact, never the unread mark, and an
  ask for a secret says none. Each is held to one line and its length
  as For You's record holds it. On the drawer of a cell asking at
  length only Options and Its Choice stay in the glance, what he
  chooses between; Led to It and Holds Up lead its fold (`nerd`),
  ahead of what else gave way.

A part whose rows could be many steps in to a place of its own rather
than holding them under it: a page's Cells to its lens, its Networks and
Machines to `<page>/networks` and `<page>/machines`. A part with a few
figures holds them under it by `parent`. A part with nothing under it has
no act: Traffic, Landed on a network's and a machine's page, and a
network's Health.

A network's page: AI Spend says what its cells spent today, by the
rule of a sum below, with its five costliest cells under
it, each a figure `spend:cell:<ADDRESS>`, none where spend-watch has
read every one of them and none spent or the network has no cell, "…" where its
collection wasn't read at all or is the one a spend-watch on hold
writes, as the top's AI Spend says it, or holds no `sessionsOver` that
is an object, the cut by session a cell's figure is read from,
whatever total such a file holds for the top, and nothing while the screen is
shared, whatever was read, where the row keeps its place with an empty
side and its drawer leaves the fact out. Under it, ahead of those
cells, stand This Hour, Week and Month (`spend:hour`, `spend:week`,
`spend:month`), each the sum of what spend-watch's `sessionsOver` says
of that span for the cells the page holds now, said by the rule its
today is: a cell that ended or left since the span began is in no sum.

A sum never says what is unknown as nothing. A cell is read where the
watch says a figure of it over the span, one under nothing being no
figure, or names it in neither of its
books and is trusted to have left it out for having spent nothing. A
sum over cells all read says the amount, or none. One over some read
and some not says what those read spent as a floor, "$95+", and "…"
where that is under half a cent, since a floor of nothing says
nothing. One over no cell read says "…": so does every span of a
machine whose logs the watch isn't brought. A span that is "…" or a
floor has a drawer of its own (Peek, `verb:details`, beside Copy)
whose one fact says how many of the cells the watch has read; then,
where a cell it names in neither book is unread on its own machine
and its book earns no trust, which cause holds, the first of: nothing
says it still runs, its book doesn't say it names the month's
spenders, it says no read of every log yet, that read isn't of the
last 15 minutes; then, where such a cell is unread on another machine,
that it vouches only for cells on its own. A cell it names with no
figure over the span is counted and has no cause to say. A cell the
watch says no figure of adds what its own harness says its own calls
cost over the span (`own_cost.rs`), and no figure where its harness
counts nothing over it: the sum stays short of it, so a floor, about,
and its fact says how many of the rest say so ("2 of the rest say
what their own calls cost at list price, each by its machine's clock,
counted here as a floor"), then how many say theirs cost nothing, in
the sentence their own pages say ("1 of the rest say their own calls
cost nothing this hour; their runs and side calls aren't counted").
A page's own AI Spend says
the same fact where its today is a floor or "…", and lists such a
cell among its costliest by that floor, "about $194+", never on a
shared screen. A sum over a
cell whose span is a floor on its own page, an earlier id having held
its address, is a floor too, and its fact ends by saying that what a
cell spent before its session began isn't counted; where every cell is
read that is all it says. With no
collection read, or one that read no day, each sum says "…" whatever
figures the file holds, and the fact says the spend watch has no
reading now; where a cell says what its own calls cost the sum is
that floor, the fact saying both. A page of no cells says none over
every span all the same.

A cell the watch leaves out is so trusted only where the watch's log of it was surely
read: the collection says `"sessionsOverNames": "month"` (the value,
not the key; a watch from before 15 December named only the last seven
days' spenders and says none), a heartbeat vouches for the watch now,
the watch says when its last read that passed over no log began
(`logsReadAt`, as text, in its status alone: a collection that says it
too, as a watch of 15 December did, is not read for it) and that is within
the last fifteen minutes, the cell runs on the watch's own machine, and it began before
that read did. A watch that says no such moment is trusted of nothing.
The stamp says a cell had spent nothing by then, and a later pass names
what it has spent since only if it reads that cell's log, so "none" can
run as much as fifteen minutes behind a cell's spending. Both moments
are weighed on the wall's clock, so a step back of it while no read is
whole can count a cell begun since the read as begun before it.
A conversation held in pi's host began when
the host opened it (`hosted.openedAt`), any other when its own process
did (`owner.startedAt`); one that says neither is trusted of nothing.
A session carried in brings its file, so the watch reads its month
from the start. A cell elsewhere that the watch doesn't name is
unread: the watch names the machines whose logs it looks
at (`machinesRead`) but not that a brought log had arrived, and a sum
short of a cell is never the whole. A cell's own page reads the same rule: a cell a sum
counts as nothing says "none" of each span there, and one a sum is
short of says "…". The trust is kept by
pi's id, which is what the book names a session by, so an id two cells
say is trusted only where both earn it. A cell the watch names that
has since been carried to a machine whose logs it isn't brought keeps
the figures the watch last read of it, in a sum and on its own page.
Footprint sums what its cells
hold, as figures `footprint:processor` and `footprint:memory`, and
says "…" while one of them is unread; Health says how many of its cells are stuck and how
many of its machines are out of reach, and "…" with neither to say
where the node has said no machine, or the network names any cell and
the node's watch of its sessions has yet to answer or is away beside a
node that answers, as Health's Cells reads that list, or the node is
away and that list was no reading as its watch went; its names are Name, Shape and
Last Changed; its one act is Map.

A machine's page: AI Spend says its rent by the hour and today, as
spend-watch's `rent` says them, then its cells' sum today by the rule
of a sum above ("its cells $14", "its cells $14+", and "its cells …"
beside rent that is said, one mark alone saying the part unread
beside no rent or rent unread); a machine lent
that rent doesn't list, or while rent is no reading of now, says "…",
as does one rent lists, or last listed, with no figure to say, whatever
the node's record says of it, and any machine while rent says nothing
of which are rented, the one rule Idle's amount reads its fold by,
and one of Joel's own none, or "…" too where spend-watch's collection
wasn't read at all, is the one a spend-watch on hold writes or holds
no `sessionsOver` that is an object: none is
a figure, said only of a day that was read. While the screen is shared
it says nothing, whatever was read, the row keeping its
place with an empty side and its drawer leaving the fact out, since
none is an amount and a false one there. Under it stand rent's figures first, each
only where rent says it: Rent (`spend:rent`, the rate an hour), a Note
(`spend:rent-note`) under it only where spend-watch marks that rate
short and it isn't withheld, so under a floor or under "…" for one too
small to say, saying some of it has no rate, Rent Today (`spend:rent-today`), Rent
This Month (`spend:rent-month`), each as rent sums it, so
short by what the rate leaves out where the Note stands, and a floor
("about $41+") unless spend-watch's `rent.uncounted` says under a
minute of that span went uncounted, a key left out or no count being a
floor too, as the part's own today is,
Rented Since (`spend:rented-since`, the cloud's making time as a
moment) and Made For (`spend:made-for`); then This Hour, Week and
Month, as a network's page says them of its cells; then its costliest
cells.
Made For is a door: its side is the cell's name, its `thing` is
`cell:<ADDRESS>`, and its acts are a step to that cell's page, then a
copy of its address. Rent knows only a word cut from the machine's
name, so the row is made only where the realm holds a cell going by
that word. Footprint holds Processor, Memory, Disk, the three
pressures (`footprint:pressure:cpu`, `:memory`, `:io`, each a whole
percent), Agents' Slice, Traffic, Queue, What Holds Disk, The Node
Itself (`footprint:node`: the side and drawer its row in
`footprint/node` has, under the part's name, or "…" of a machine that
says no `node` or is out of reach) and Up Since
(`footprint:up-since`, when the node's `booted` says it booted, as a
moment; "…" of a machine that says no boot, is out of reach, or says
a boot after its own measure). Traffic
is what its network carried a day since it booted ("42.0 GB a day"):
the bytes the node's `booted` says it received and sent, over the
time from that boot to the record's own measure. It is the mean of
every day since the boot, and each count is its interface's own: one
made again since, or a way out the machine took up since, counts from
nought, so the figure falls short by what went before. It says "…" of
a machine that says no boot (a Mac, an older node), one out of reach,
and one up under a day, which has had no day to say. Agents' Slice
says the cores the agents' slice keeps busy and the memory it holds:
of this machine as the daemon reads it, and of another as its node's
record says it (`agents_slice`: `at`, `cpu_usec`, `memory_bytes`). A
rate takes two readings no more than five minutes apart, so the first
says "… · 14.2 GB" and its drawer says why. A reading its record's own
measure has left more than five minutes behind is of then and isn't
said. A machine whose node says no slice of now says "…", and its
drawer says its node is older than the figure, its machine keeps no
such slice, or what it says is old or in a shape that isn't read here. What Holds Disk says the
parts its node says hold it (`disk_uses`: `at`, `whole`, `parts` of
`name` and `bytes`), the largest first and the rest last ("work trees
369 GB · the store 134 GB · session logs 56.0 GB · the rest 12.0
GB"). Where the measure was cut short (`whole` false) each part but
the rest wears a plus and the drawer says a part may hold more than is
said and the rest less. `disk_uses` in a shape that isn't read here
says "…", and its drawer says that. A machine whose node says none says "…", and its
drawer says its node is older than the figure. Health says
its reach or what it is short of and, under it, when it was last
measured, its last step with when, and the commits it runs.
Its names are Name and System. Its acts are Start a Session Here and
Update It, only while the node reaches it, and Copy the Name last.

A network's and a machine's drawer (`drawer:network:<name>`,
`drawer:machine:<name>`), what Details opens on its row anywhere, is its
page at a glance: a fact for each part, saying on one line what the
part's row says in the worst hue any of it wears, and what names the
thing as `nerd`, behind the fold. A network's eyebrow is what its shape
is called and a machine's the realm it is of. The agents' slice is read
while a page or a drawer that shows a hold is watched, and for no list.

**What a cell uses.** A cell's footprint is what its own machine's node
says its hold uses (`uses` on its record in the reply to `Sessions`:
processor time, memory now and at its peak, bytes read and written,
processes, each counted since the hold began). The daemon asks its node
each five seconds while a place that shows one is watched: a cell's page,
its drawer, the heaviest lens, and the pages that sum their cells. Three
places say it, through one function, so none says other than another:

- The page's Footprint part says the processor then the memory
  ("200% of a core", "2.00 GB", the processor kept longer), and under it
  Processor ("200% of a core", a share of one core), Memory ("2.00 GB",
  "3.50 GB at its peak"), Disk ("12.0 MB read a minute", "3.00 MB
  written a minute") and Processes ("19"), each copied as one line.
  Its Trees says what the work trees its session holds take on disk
  (`uses.trees`: "3.20 GB"), and "3.20+ GB" where its machine's
  measure of them was cut short (`whole` false), a floor its drawer
  says is one.
  Its Log says the size of its session's log (`uses.log_bytes`: "12.4
  MB"). A node that says neither is older than both figures, and one
  that says the log and no trees says no measure of them that is read
  here: each says
  "…" and its drawer says which. `trees` or `log_bytes` in a shape that
  isn't read here costs that figure alone. An ended cell's trees and
  its log say "not counted": its node says nothing of a cell that has
  ended, and what it left is counted in its machine's work trees and
  session logs. The
  part's drawer (Peek) says why a figure isn't said, where one isn't, and
  Measured Over ("the last 5 seconds"), and folds away Processes and
  Counted Since, the moment its counts began. A part with none of these
  has no drawer and no Peek.
- Its row in `lens/heaviest` says the part's side, after how long it has
  stood and ahead of what it spent.
- The cell's own drawer folds away Footprint, the part's side on one
  line or why it says no figure, and Processes where they're counted.

A rate is made of two readings and the time between them by the node's
own clock, where both are of one hold (`since`), the later read no more
than a minute after the earlier, and the earlier still a reading of now
when the later was heard. A reading the node says again is no newer for
it, and one read at an earlier time than the one held takes its place
and makes no rate, so a clock set back never holds old figures as
current. A reading is one of now for seventeen seconds after the node
first said it. One rule holds every figure:

- One that exists and can't be said yet is "…", never nought: a rate of
  one reading (its counts are said from the first), and one whose count
  fell and began again; a cell on another machine, whose node is asked
  only while the launcher shows it, and one whose node refused that
  ask; a cell its node hasn't answered of, or hasn't listed
  yet, as one begun since its last answer; one whose `uses` is in a
  shape that isn't read here; and one its node lists with no `uses`
  while it says no session's, as a node from before it counted them
  does. The part and the row say "…" alone, and the drawers say which.
  Why the node gave no list is said in the journal, once each time it
  changes.
- One that doesn't exist says so in words: "counted with others" of a
  cell a pi host runs, whose process holds every session of that host
  (the drawer says with how many more, where the realm says), and "not
  counted" of a cell no hold keeps, of one its node lists with no `uses` while it
  says another's, whose hold runs in no group of its own (every hold on
  a Mac), and of a count the kernel says none of. An ended cell says
  "none".
- A network's Footprint sums its cells from the same readings, and is
  "…" while one of them says no processor and memory, as it was.

**A cell's traffic.** The kernel counts nothing of a hold's network, so
a cell's Traffic is what its machine's firewall counted of its session,
as its node says it beside the rest (`uses.traffic`: `since`, `sent`,
`received`, `sent_here`, `received_here`, whole bytes that run from a
`since` of their own, the session's first packet the firewall counted).
It is read with what the cell uses, and for a cell on another machine
rides with the answer brought from its node. The page alone says it: no
list is ordered by it and no page sums it.

- With counts, the row says what crossed its machine's edge, sent then
  received, and since when: `[{"said": "1.20 GB out"}, {"said": "340 MB
  in"}, {"said": "since {time}", "as": "moment", "at": ms}]`. Return
  copies the two counts as one line, and Peek opens its drawer: Left Its
  Machine (`sent`), Came From Outside (`received`), Stayed On Its
  Machine (`sent_here` and `received_here` as one figure, "2.10 GB ·
  mostly its model calls, through its machine's relay", and the bare
  "0 B" where nothing stayed), Counted Since (the `since`, a moment)
  and, once an hour is counted between `since` and the reading's `at`,
  A Day At This Rate ("10.3 GB out · 2.91 GB in", the two counts over
  that time, as a day's: the session's average since its counts began,
  not what it carries now). A count the node says is 0 is said, "0 B
  out".
- Without, the node says why in one word (`uses.traffic_unsaid`) and
  the row says words where no figure exists and "…" where one exists
  that can't be said, with why in its drawer under its own name:

  | The node says     | Row            | Its drawer                                                                     |
  | ----------------- | -------------- | ------------------------------------------------------------------------------ |
  | `uncounted`       | "not counted"  | its machine's firewall counts no traffic                                       |
  | `unseen`          | "none counted" | its machine's firewall had counted nothing of it when it last wrote its counts |
  | `unread`          | "…"            | its machine's counts are in a shape this can't read                            |
  | `stale`           | "…"            | its machine stopped writing its counts                                         |
  | neither key       | "…"            | its machine's node is older than this figure                                   |
  | a shape not known | "…"            | its machine's node says it in a shape that isn't read here                     |

  `unseen` is said of a session that has carried nothing yet and of
  one whose counts a firewall reload took away, until its next packet
  is written: the node's word doesn't tell them apart, so the words say
  that nothing is counted and never that nothing was carried. A shape
  not known is a `traffic` that isn't those five, a `since` that is no
  time in text, or a word that is none of the four: it costs the
  reading that figure alone. A `traffic` beside a `traffic_unsaid` is
  the count.
- A cell with no reading says "…" with what the rest of its Footprint
  waits on, where a reading exists and isn't in hand; "not counted"
  where none exists, since nothing on its machine counts one cell's
  traffic apart (a cell a pi host runs, whose other figures say
  "counted with others", one no hold keeps, one whose hold runs in no
  scope of its own); and "not counted" of an ended cell, which its node
  says nothing of.

`realm.json` says the readings as `uses`: the node's answers in turn,
the earlier first, each by session id, with null by one the node listed
and said nothing of. It says them of cells on other
machines too, as an answer brought from there does; DORY01 has none,
and says "…".

What a cell on another machine uses is asked of that machine's node
through this machine's (`UsesOn`, in mycelium's daemon interface), and
only while the launcher shows it: the cell of a `cell/…` page, and
every cell that hasn't ended while `lens/heaviest` or its fold is
shown, which orders them all by it, as the shell's `shown` says the
place and while a watch still holds it. A place only watched, a drawer
out on a row elsewhere and a launcher shut ask nothing, since each ask
crosses a link and has that machine read its holds. A page asks its
cell's machine every five seconds; the lens, which asks every machine,
asks each every thirty, two asks a minute of each. A machine is asked
at once as it comes to be shown and no oftener than that after, though
what shows it went and came back, of the sessions there in a hold of
their own, one ask out to it at a time and of 64 machines at most. A
reading asked for each thirty seconds is one of now for forty-two.
Which sessions are asked of is kept too: a cell says its node hasn't
answered only while that node is asked of it, and one nothing asks of
says so whatever its machine's
node says of another. Its answer is heard as this machine's is. A
session it leaves out has no figure there and says "not counted". A
refusal is said in the drawers in the node's own words, held to one
line, which open with the machine's name, and the part and the row say
"…"; a reading of now stands through it.

**Numbers.** A measure keeps three significant digits with its zeros
and a decimal unit: "71.0 GB of 384 GB", "1.40 TB held", "14.0 cores".
A count and a percent are whole: "96 cores", "37%". Dollars are as
spend-watch says them.

**Acts.** Only a step is served bare. Map carries `open`, the map's
address then `#network=<name>`, the name written as a browser's
`encodeURIComponent` writes it; Copy the Name carries `copy`; Start a
Session Here and Update It carry `{"ask": {"ask": "start" | "update",
"machine": "<name>"}}`, which the shell does itself as Machines does
today, Update It with `sure`, since it asks first; Pause All Agents
carries the ask the safe word's daemon takes,
`{"ask": {"ask": "pause", "scope": "all"}}`. A figure of a time copies
the time itself, `{"as", "at"}`.

### A Cell's Turns One by One

`cell/<ADDRESS>/turns` lists what the spend watch keeps of the cell's
session call by call: its ask `turns` (spend-watch's contract, A
Session's Turns), which this daemon puts to the watch's local socket on
its own machine (`--spend-socket`) by pi's id for the session the
place was last made of, so what is asked for and what the place reads
are one session's: a session that takes the address while its turns
are shown is asked for as the place is made of it. What the watch calls a turn is a model call
(the glossary), and the rows say so. The place has no headline.

- **Asked as it is shown, never by a clock.** The watch prices every
  kept turn of the session for each answer. So it is asked once as the
  shell's `shown` says the launcher shows this place, a watch holding
  it, and once for each Earlier pressed; a place only watched, as the
  one the selection's row steps to is, asks nothing, and neither does a
  making. Stepped out of and in to again, the newest page is asked
  again. One cell's page is held, in memory alone, and let go as the
  launcher shuts: nothing of a turn is written to any file.
- `row:cell/<ADDRESS>/turns:over`, a `figure` named "Model Calls", says
  what the turns are over: "212 since {time}", the count the watch
  keeps and the moment of the oldest (`{"as": "moment", "at": ms}`),
  then "about $0.08 · about $0.61 at the 95th", the median and the
  95th in a hundred, which the watch leaves out under five turns and
  the row with it. Its drawer says each apart, and that each is
  estimated from that call alone, so they don't add up to what the
  cell spent. A session it keeps no turn of says "none".
- `row:cell/<ADDRESS>/turns:turn:<at>`, a `figure` a turn, newest
  first, `<at>` its moment as the watch gave it; a further turn of the
  same millisecond is `…:turn:<at>:2`, and so on. It is named for what
  it was: "Answer" (`agent`), "Rebuild" (`compaction`, by the
  glossary's word for it), "Side Call" (`side:…`), and "Call" for a
  kind the watch may come to say. Its `side` leads with
  when (`{"as": "moment", "at": ms}`, which the shell words), then
  about what, "about $0.08", then its model in few words, "opus-4-7",
  without its maker's name and the day it was cut. Its drawer says When,
  Amount, Model whole, Budget as he calls it, Kind as its log says it,
  and the tokens In, Out, Read From Cache and Written To Cache.
- **An amount is never nothing.** A turn that drew on a plan, which the
  watch says as `0.0` and not estimated, says the plan by his name for
  it, "Your plan"; one under half a cent says "under a cent". The watch
  says a turn on a key whose list price is nothing the same way, so a
  turn said so on a budget whose `kind` in spend-watch's budgets is
  another than `plan` is "under a cent", and one whose budget says no
  kind says the budget. Every other is "about", being an estimate from
  that turn alone. No two are summed, and no sum of them is set beside
  what the session spent. Where the 95th is nothing, nearly every turn
  having drawn on a plan, `over` says the count alone.
- **A cache gone cold.** A turn that read nothing from the cache and
  wrote to it says "cache cold" in its `side`, in `warning`, and in its
  drawer under Cache how many tokens it wrote again. The first turn
  the watch keeps on a model had no cache to read and is not marked: a
  turn of a page with none older (`more` false) that no older turn of
  the page shares its model with, so a side call on another model
  logged ahead of a session's first answer leaves that answer
  unmarked.
- `row:cell/<ADDRESS>/turns:earlier`, an `act` named "Earlier"
  (`verb:agent:earlier`), last, only where the watch keeps older turns
  (`more`). Its act carries `{"ask": {"ask": "turns", "address",
  "before"}}`, `before` the last turn's `at`. The page before takes the
  place of the one shown, so the place holds fifty rows at the most:
  what they are over, the 48 turns a page asks for, and Earlier. The
  watch never splits the turns of one millisecond, so a page may run
  past that by them. While its ask is out, and where it wasn't
  answered, the row says "…" with why in its drawer, the page standing;
  pressed again it asks again.
- **Where turns exist and can't be said**, the one row `over` says "…"
  with why in its drawer: the watch is being asked; it can't be reached
  on this machine, or no socket was named; it took the ask and didn't
  answer in ten seconds; it has priced no pass yet (`not-answering`);
  it couldn't read its history (`not-done`); it is older than the ask
  (`unknown-ask`); it refused by another code; its answer couldn't be
  read, any field of it missing or of another shape, or holding more
  than 256 turns or a model, kind or budget past 256 bytes. A page in
  hand stands while the newest is asked for and gives way to any of
  these: it may be an earlier page, and would read as the newest. Each
  but the first says why in the journal too, with the watch's own
  refusal. The place is asked again only as it is stepped in to again.
- **Where none exists**, a session the watch holds no log of
  (`no-session`) or a cell whose presence says no session id, which is
  asked for nothing, the row says "not counted" and its drawer that the
  spend watch holds no log of this cell, naming the cell's machine
  where that is another: the watch here answers of the logs it was
  brought, and the one there isn't asked from here. Never "…", and
  never nothing as a number.
- **On a shared screen no amount is said**: not a turn's, not the
  median or the 95th, in no `side`, drawer or copy. The watch's ask has
  no quiet form, so the daemon leaves each out. When, which model, how
  many tokens and the cache gone cold stay.

`realm.json` says what the watch answered as `turns`: the cell's
`address`, pi's id for its `session`, and the watch's `answer` whole,
as held once the launcher has shown the place. No case asks the
watch's own `serve`, which refuses this ask (`not-answering`): the
cases of the asking stand on a stand-in socket that answers this shape
(`cell_turns/asked_tests.rs`).

## Networks

Each network is a row of kind `network` under its shape's `heading`, the
headings in this order always and only where a network has the shape:
Working Together, Repositories, Hyphae, Trees, Files, Groups,
Orchestrations, Outside. The machines' own network is not listed. Under
a heading: those with a cell that needs him, then those with one stuck,
then by how many are moving, then by when last heard. Every network with
no cell needing him, stuck or moving folds into one `fold` row at the
heading's end, At Rest, stepping in to `networks/rest/<shape>`. The
answer's fifty rows are dealt a network a heading in turn, the most
urgent first; a network left without one goes to its heading's fold
ahead of those at rest, and that fold is then named "{count} More".

A network is named by its `title`; cells working together with none by
their lead cell's name; else by its `short` and then its `name`. A
title the node reckoned rather than was given (`title_by` says from
what; absent or "given", it was given) names only cells working
together, ahead of their lead's name: any other shape goes by its
`short`, else its `name`, as if it had none. Its
note says how many cells and machines; its side is the one a list of
cells says everywhere; its strip is its cells by standing. Its acts are
stepping in, Peek and Map. An orchestration's row keeps after them every
act its lead cell's row has, but the lead's own Map and its steps; a
lead that is no cell of the network lends it none. A shape the node
says no network of has no heading. The closed orchestrators rest under
Orchestrations' fold, which is headed for them alone where none is
open, theirs being the only row one is reopened from: each a row of
kind `closed-orchestrator`,
muted, saying that it is closed (`keep` 4) and what its hyphae spent
today (`keep` 3), with no act of the daemon's and its record as
`held.closed`, which the shell reopens it from. Where the folder its
session ran in is gone (`held.closed.gone`) its side leads with that,
in the words of Start Afresh and the folders said from home: "~/x is
gone · starts in ~/y", or "~/x is gone" where its hypha's start folder
is gone too. Those words wear `hue` `text`, plain ink, so they read on
a muted row, the row's own mark staying muted since one at rest needs
nothing of him; they keep their place longest (`keep` 4), that it is
closed giving way before them (`keep` 3) and the spend before both
(`keep` 2). The item names the folder the session ran in as its `path`,
for a shell that reads it to fold on a row short of room. One
with nowhere to start, which the shell gives no act of its own, names
only the folder it ran in on its row. Where its hypha named a start
folder, another than that one, and it is gone too, the row serves a
`drawer` of its own, in the row and with no act of the daemon's for
it: titled as the row is named, its two facts Folder and Starts In
(`agents:folder`, `agents:starts-in`), each saying its folder gone
from home ("~/x is gone"), so which to put back is read where the
cursor rests. One folder written with and without its last stroke is
one. Any other closed row has no drawer, which would say the row over
again.
The shell still lists what he said to it a step in, as it does for any
closed one, and names those under the drawer's facts as it names any
row's acts. The row a search finds by name is the same row.

A network's `held` is the `name` the node calls it by and its `shape`,
and for a repository's network `repository` too: the key its cells'
trees say (`github:owner/name`), which for GitHub as it is commonly
cloned is the key Code keys that repository's row by, so a row of Code
finds how its cells stand without a rule of its own. It is read from the
trees the network's cells work in, the one key they name whose name the
mesh spells as the network is named. Where no cell of it holds a tree
of the repository, or two repositories spelled alike both have trees
there, the row says none, in Networks and in its heading's fold alike.
None is not known, never no cells. The key says what the trees in view
agree on: where a fork and its upstream share a name and only one has a
tree in view, the row says that one's key though cells of both stand in
the network, and it comes and goes with the cells that hold trees. It
is a cell's own word, to be matched against Code's keys and never built
from. The harness and Code key by two rules. They give one key where
the repository's `origin` names a host written in lower case with no
`www.` and no port that is not `gitlab.com`: `github.com` as it is
commonly cloned, or a plain host of one's own. They part where the
host is `gitlab.com`, which Code says `gitlab`; where it is written
with capitals, `www.` or a port, which Code drops and the harness
keeps; where there is no `origin`, since Code then keys by the first
remote and the harness by none; and where there is no remote, or it is
a path on the machine, which Code says `local:` and the folder from
home and the harness otherwise, `local:` and the folder's name where
there is none. A key the rules part on is served all the same and
matches no row of Code's.

A list of networks elsewhere (a cell's, those a network bridges to,
those a machine feeds) holds the same rows in the same order, by shape
and then by urgency, without the headings.

`head:networks` says how many networks have a cell moving, of how many,
with a strip of one stroke a network by the worst any of its cells
stands.

**A network by its name.** Something outside may name a network (`qs
ipc call launcher network <name>`), and the shell holds no list of every
network to know one by. It asks `{"ask": "named", "network": "<name>"}`
on the daemon's socket, answered `{"network": "<name>", "place":
"network/<name>"}` where the node says a network of that name, letter
for letter, and `{"network": null}` where none does; the shell walks to
the place or says there is none. It is answered on the thread that
asks it, on the road a search takes, so it waits for no making; one
the daemon can't answer in two seconds, still starting or still taking
in what it heard, is answered `{"network": "<name>", "error": {"code":
"unanswered"}}`. Until this machine's node has answered the
daemon's watch of its networks, as just after the daemon starts, the
answer is `{"network": "<name>", "error": {"code": "unread"}}`: it
can't be told yet, which is not that there is none. A node that never
answers that watch, as one that refuses the kind, is answered `unread`
for as long as the daemon runs, so an asker bounds its own asking
again. A node that answered with no network, and a machine that runs no node, have none
by any name and answer `{"network": null}`. An ask whose `network` is no text, or empty, is answered
`{"network": null}` at once.

## Machines

Rows of kind `machine`: this machine first, which is the one the node
says is `here`; then the machines holding cells, one with a cell that
needs him first, then one out of reach, in alert, then the busiest;
past twelve of them one fold to `machines/holding`; then two fold rows,
Idle and Out of Reach, each stepping in to its own place and saying how
many it holds. A machine's note says what it is and how many cells it
holds; its side says what it is short of first, then how busy its
processors are, with a bar that warns from 95%. One out of reach is
muted and says since when, as a time.

A machine's row is named as its node calls it, and one said by another
name than its whole one serves the whole one as `keywords`, so typing
either finds it (One Name for a Machine, above).

The `held` of a machine's row here, and in a fold of this place, is the
whole `name` the node keys it by, whether it is `here`, `cells`, how many
living cells it holds as a number, and for one out of reach its
`state`. The count is there so a door to this machine's cells elsewhere
in the launcher is drawn only where it is above none, with no row's
words read. A row of kind `machine` in another place (a cell's page)
says no `cells`, and so does a daemon from before the count: none said
is not known, never no cells, and a realm whose rows hold no machine
that is `here` has not said which this one is.

`head:machines` says how many machines hold cells and the busy share of
the reached machines' processors, which is "…" with no bar while one of
them says no measure of it.

### Rent

What the rented machines cost is spend-watch's `rent`, in the
collection the daemon already reads; nothing here prices anything.
`head:machines`, and Machines on the top, say the whole's rate last, in
spend-watch's own words (`said.rate`, "about $153 an hour"): the rate
of what the cloud lists, which a lent machine rent doesn't list is no
part of, and no sum over Machines' rows. Where rent is held and is no
reading of now, its last sample over an hour old, that rate exists and
can't be said: the headline says "…" in its place, and nothing only
where no rent is held at all. A
machine's row says its own rate last, where rent lists a machine of its
name, one out of reach or stopped too, whose disks are paid for either
way. One rent says no figure of that may still be rented says "…"
there, as its page and Idle's sum do: a lent machine rent doesn't
list, and any machine that is lent or that rent last listed once rent
is no reading of now. One rent never listed that isn't lent says
nothing. A rate is said only of a machine the node and rent agree on: one
rent last saw stopped that the node reaches has started since, its
listed rate its disks' alone, so its row and its page's Rent say "…"
for the rate until spend-watch's next sample, as Idle's sum does over
it, for as long as rent says stopped; and one the node says is stopped
or released that rent saw running in a sample taken before the daemon
first heard of the stop says "…" the same, its listed rate a running
machine's. Once rent has sampled since and still sees it running, its
rate is said again as rent's word: a machine that goes on costing
after it was let go is what Machines is there to show. The node's
record carries no moment its state changed, so the moment is the
daemon's own first hearing, kept in memory: one started since the stop
counts it from its start. Of one
out of reach the node says neither, and rent's word stands. What it
cost today and this month stay as rent says them, and on its page the
withheld mark gives way first where the row is short of room beside a
day that is said, and is kept where it stands alone. Where
spend-watch marks a rate as leaving out something its table has no
rate for (`rent.unpriced` true for the whole, a machine's own
`unpriced` for its row), the figure is a floor and wears a plus,
"about $153+ an hour", never the bare figure: the headline's, built
then from `rent.rate`, a machine's on its row, its page and its Rent,
and Footprint's loose disks under the whole's mark. A key left out
changes nothing said, since a build from before the keys writes none.
Idle's fold says, after how many it holds and their cores, the sum
of the rates of those rent says still run: the most that stopping
them could save. Where a lent machine in the fold is one rent doesn't
list, or any machine there is one rent lists as stopped, with a rate
that doesn't read, with one marked `unpriced` or running at one too
small to say (under half a cent an hour, which its own row and page
say as "…" too), the sum would be short of it and is not said, and
"…" stands in the amount's place, so a sum withheld is not taken for
none to say; it does too where rent is held and is no reading of now
and a lent machine, or one that rent last listed, is in the fold, or
rent then says nothing of which machines are rented: written unread
or with no hour and listing none, as a watch on hold writes it; saying
no moment it was sampled, as a watch yet to sample writes it, or one
whose last sample is ahead of the clock; or left out by a hold that
doesn't say it rents nothing. Which of the fold is
rented is not known there. Rent that summed its hours and listed no
machine is a list of none however old, and rules out his own. That mark gives way first when the
row is short of room (`keep` 0, the count's 2 and the cores' 1), since
alone it would read as the fold unread. Where no rent is held, or none
there is lent or was listed while rent is unread, or the sum comes to
nothing,
nothing stands there. No
machine in the fold is one the node
says is out of reach, stopped or released, so of one the last sample
found stopped the two disagree, and which is the older word is not
known. A rate gives way
first when a row is short of room (`keep` 0), but for Idle's sum,
which is kept longest (`keep` 2).

Rent is a reading of now only while its last sample (`seen`) is within
an hour of the daemon's clock, or up to five minutes ahead of it: the
file bears no stamp of spend-watch's pass, and a watch whose samples
stopped leaves its last rate standing; nor is any rent of a watch that
has itself stopped, as its status tells (Health, below). Rent spend-watch marks `unread`, as it
does on hold or with hours it couldn't sum, is no reading of now
either, nor is rent whose `hours` hold none, which is how a
spend-watch built after unread rent was first written and before the
mark wrote it. Where rent is no reading of
now, no
figure of it is said anywhere, and never a zero: Machines on the top
then gives the fact Rent saying "…", to its drawer and to Home's, and
folds spend-watch's notes under it in its own drawer as `nerd`; they
say why while spend-watch still runs.
Where the collection holds no rent, no word of rent is said at all, and
a lent machine's AI Spend still opens on "…", what it costs being
unread. Where the screen is shared, whatever rent the collection holds,
no word of rent is said either, and that row's side says nothing. A
spend-watch on hold says so by `hold` at its collection's top, or, in a
build from before that key, by its one finding keyed `held`; the
daemon reads either. One whose config rents nothing writes no rent and
says `rents` false, and reads as renting nothing. Any other hold that
writes no rent doesn't say whether there is rent to read: a build from
before unread rent was written wrote none on hold whatever it rented,
one from before the keys wrote none where it rented nothing, the two
alike to a reader, and one that says `rents` true owes rent it left
out. So Machines gives the fact Rent saying "…" with no note under it,
the side chosen over nothing as of an account that rents none: a
machine that rents nothing and comes up beside such a file reads so
until the new watch writes. The oldest build wrote none either on a pass
whose hours it couldn't sum, which nothing in its collection tells, so
that one still reads as renting nothing. The two daemons are built and
switched as one, yet the file that older build left stands until the
new watch's first pass or hold writes it again.
AI Spend's own day holds none of rent: spend-watch sums rent beside the
bill, and it joins no budget.
Every amount is said as about, to the cent under ten dollars, and one
under half a cent is not said, but for the rate of a machine rent
lists as running or marks `unpriced`, which says "…" (below).

A machine is matched to rent by its name, letter for letter, which is
the cloud's name for it. Three things are known wrong in every figure
and are spend-watch's to mend: a spot machine is priced as a standard
one; the rates are the billing account's on-demand ones; and stopping a
machine saves cash only above what the region has committed to, and
never its disks' part, so Idle's sum is more than a stop would save.
Two more follow from reading a sample: a machine made since the last
one says no rate until the next, up to an hour where the sampler is
late, and one the node says is stopped since says "…" until then
(above), where one it only calls out of reach says its old rate; and a
running machine whose shape the table
doesn't price is said at its disks' rate alone, as a floor where
spend-watch marks it and bare where an older build wrote the
collection, which only a note in
Machines' drawer tells then. Rent Today and Rent This Month are
spend-watch's sums as of its last pass, so for the two minutes a
stopped watch's rent still stands, past midnight they are yesterday's
and last month's. When spend-watch itself stops, Rent is unread over
its last notes, which say nothing of that; Health's Budgets goes
unread then too.

## Footprint

Ten rows of kind `part`: Processors, Memory and Disk, each with the
three machines that take the most of it under it; Traffic; Queue; Idle
Machines; By Machine, to `footprint/machines`; By Cell, to the lens
`lens/heaviest`; What Holds Disk, to `footprint/disk`; and The Node
Itself, to `footprint/node` (below). Every sum is
over the machines the node reaches now. Processors, Memory and Disk say
"…" while one of those machines says no measure of it, or the node
reaches none: a sum short of a machine is never said as the whole, and
Processors then draws no line of readings from before. Queue sums the
queues the node has read and says "…" where it has read none: a machine
that keeps no queue's record says nothing of one for good, so the sum is
of the queues there are. Traffic sums the same way what each machine
that says any carries a day, as a machine's page says it, and "…"
where none does, so it falls for a day when a machine boots; the
top's Footprint row says it third, only where a machine says any.
In `footprint/disk` each machine says last the part that holds the
most of its disk, the rest among them, as its node last said it
("work trees 369 GB"), and "…" where its node says none.
Disk says last what the disks
no machine uses cost an hour ("loose disks about $0.80 an hour"),
where rent says they cost anything; rent counts no such disks, so no
number of them is said.

### The Node Itself

What the mycelium node itself takes of each machine, from the key
`node` of the machine's record: `processor` (a share of one core),
`read` and `written` (bytes a minute at storage), `read_calls` and
`read_calls_bytes` (a minute), `memory` (bytes resident), `sent` (bytes
its links sent in the last hour, with `received` beside it once a node
counts that), `disk` (bytes its state holds),
`seconds` (what the rates span), `busy_sessions` and `bar` (the most
the node may take of `processor`, `read` and `written`). A key the
record leaves out wasn't read and says "…", never nought; a key this
doesn't name is passed over. A figure is held to its bar as the record
says it, whatever `busy_sessions` says: the node raises its own bar for
each session busy, so no reader works that out. A figure at its bar
isn't over it, and a bar of nought, or one left out, holds a figure to
nothing. A share below nought, or a count of
bytes that isn't whole, is read as left out. What its links sent is a
least by the node's own word, so it wears a plus by its number wherever
it is said ("3.20+ MB sent in the last hour").

The part `row:footprint:node` sums processor, memory, sent and disk,
each over the reached machines whose `node` says it ("0.326+ cores ·
247+ MB memory · 45.7+ MB sent in the last hour · 43.4+ MB on disk").
A sum that fewer machines say than the node reaches is a floor and
wears the plus ("0.326+ cores"); one no machine says is "…"; and while
some reached say no `node` the side ends with how many do ("4 of 5
machines read"). Where any node is over its bar the side leads, in
`warning`, with how many ("2 over the bar"), and where more than one
is over and those are more than half of the nodes that say a bar, with
how many of those ("35 of 36 over their bar"): the one warning said of
them, since each row's own then tells him nothing. A node that says no
bar yet can't be over its bar, so it is in neither number; one that
says its bar and no rate yet isn't over and is counted. The
three furthest
over are figures under the part, `row:footprint:node:machine:<name>`,
each saying what is furthest over ("10.7 MB written a minute, over its
bar of 1.00 MB"). The part steps to `footprint/node`. Where no reached
machine says `node` its side is "…" and its `acts` are empty. It
raises nothing in Health or For You, and the top's Footprint row says
nothing of it.

`footprint/node` is one row of kind `machine` for each reached machine
that says `node`, fifty at most as every list: those that say a bar
and a figure it holds first, the furthest over or nearest it leading,
then the rest, by name. A row's side is its processor ("1.20% of a core"),
memory, sent and disk, led by what is furthest over its bar where one
is: in `warning` while half the nodes that say a bar or fewer are over
theirs, or one alone is, and in no hue where more than half are, which the
part alone then warns of. A machine's page says its own node's row the
same way. Its acts are a step to the machine's page and
`verb:details`, and its `drawer` holds every figure: Processor, Memory,
Read, Written, Read Calls, Sent, Received (a least as Sent is, and "…"
of a node that doesn't count it), Disk, Busy Sessions, Measured Over
and Bar.

`head:footprint` says the processors busy and the disk held, with a
spark of the busy share over the last twenty readings, each at least
five seconds after the one before.

The node's machines are followed for the fields a row shows. While a
place is on screen what it tells is made from a second apart, as the
old rows are; while none is, the launcher's summary is made from it ten
seconds apart. The loop wakes when either rest is up, so a telling held
back is made then though nothing more is heard.

## Health

Ten rows of kind `check`, in this order always: Cells, Machines, Links,
Queue, Receptors, Starts, Carried, Budgets, Spec, Asked For, each by the name
of the place it opens. Each has `held.health`, one of `good`, `watch` or
`bad`, by the judgement of the program that already judges it and never
a second rule, and steps in to the place that holds what it judges.
Starts has no such place: it steps in to the row under it, and has no
act while none stands there, which is whenever agents may start or the
node hasn't said: `"acts": []`, as every part with no act serves. The
launcher leaves a step whose row offers nothing now, so starts let
start from inside Starts land him back on Health. A machine
out of reach that holds no cell is not ill health; one that holds a cell
is bad, and stays in Machines' list rather than its fold. One stopped is
said as one out of reach wherever a machine is said, so it is judged as
one. Well, Machines says "all in reach" only where none is out of
reach: with some that hold no cell it keeps its tick and says how many,
"2 out of reach hold no cell", so the check and Machines' own row never
say two things of them. That well is the cells' list's to say: before
its watch has answered, none in it is not none held, and Machines
reads "…" over machines out of reach; an ill is said all the same.

Links reads the node's own word of its link with each other machine,
`link` on that machine's record: `dropped_last_day`, how many links
with it dropped in the last day, and `refused`, where a refusal stands
under its name: the node's own, of an end that said that name and was
turned away. It says "all up" or how many are down ("2 down"), a link
being down where its machine is out of reach, and not where the
machine was stopped on purpose or released, whose link is meant to be
down; then how many of the machines down the node refused ("1
refused"); then how many links dropped in the day ("3 dropped today"),
each left out at none. A link down is a machine out of reach, which
Machines judges, so Links is `watch` only where a machine out of reach
has a refusal standing: it tried and the node turned it away. A
refusal on a machine in reach weighs nothing, since any end can say a
name, and drops alone are said and are no ill. The headline says of
Links its refusals alone ("Links 1 refused"). It steps in to
`machines`, or, where the node refused one machine, to that machine's
page, which says when. A node from before the word says `link` of no
machine, as does one whose realm is this machine alone, and Links is
unread there, as it is while the node is away; unread it holds "all
well" back from nothing, since such a node would never say it, and
wears Machines' mark. A machine's page says the same two
facts under its Health, of every machine but the node's own: Link
Drops ("2 today", "none", or "…" where its record says no `link`) and
Link Refused, the moment the refusal was kept, a row there only while
one stands, and "…" where no moment was kept of it.

A check whose source is silent, too old to be a reading of now, or not
on this machine has `held.health` `unread`, says "…" in `muted`, and is
no ill. Unread it wears neither the tick nor caution, since a well not
known isn't said, but the mark of the place it judges as the words mark
that place: Cells `agents:cells`, Machines `agents:machines`, Queue the
launcher's Queue (`jobs`), Receptors `receptors`, Starts
`agents:start-new-work`, since it judges whether new work may start
and that is the place the top's Start opens, Carried the
agents' own, since what is carried is a cell, and Budgets, Spec and
Asked For their places' (`agents:budgets`, `agents:spec`,
`agents:asked-for`). Machines is judged by `system status`'s own
code over the node's machines. It and Queue are unread while the
node's watch of its machines is away, or has said no machine yet, and
Queue while no machine's queue is read. Cells and Carried are each
read by the watch its own list comes from, the node's of its sessions
and of its carries: unread until that watch has answered with its
records, while it is away, and while the machines' watch is. What a
node last said is no reading of now, and neither is the empty list of
a watch yet to answer, which would say none stuck and none today. An
answer whose records don't each say a string `key` is outside the
interface and leaves its list unread, one read before too, until that
watch says its records again; the receptors' list is held to the same,
and the journal says each refusal once, by its list's name, until a
reading between. Records that are no list say nothing of one, as the
watch itself takes them. The rule is held of those three lists'
records alone: a machine's record that says no key is dropped and the
machines' list still reads, and so is a change with no key, said after
a list that read.
Starts is asked of the node five seconds after each answer, or after
five seconds' wait for one: what it last said, to that poll or to Let
Them Start, is held through one ask it fails and is no reading after a
second in a row, ten to twenty seconds after its last answer. So a
node that is up and not answering leaves Starts unread, with
no step and no row under it, though its watches still stand, until
its first answer after says it anew.
Cells is worth a look while a cell is stuck. Queue sums the heavy work
the reached machines have in hand and is worth a look while work waits
on a machine short of memory. Starts is worth a look while Joel has
them stopped. Carried is bad while a carry
was refused or is stuck, and worth a look while one has been on its way
over ten minutes. Its list is the carries this machine's node kept, and
a machine that node made tells it of none of its own, so a cell carried
between two such machines is in no list read here: a good row says its
count as "3 from here today" or "none from here today", and whenever
the list is read its drawer says in one fact that carries kept by
another machine's node are not counted yet. Both go once the node serves
them.

While starts are stopped, and only then, one row more stands straight
after Starts and under it: `row:health:starts:stopped`, of kind
`starts-stopped`, with `parent` `row:health:starts`, named Starts
Stopped in `warning`. Its side says what the stop means, its note how
many starts were refused lately where any were, and its acts are
`verb:details` (`"step": "drawer"`) and then `verb:agents:starts:let`
with the ask `let-them-start`, in that order. The launcher takes no
step into a drawer today, so it holds the second act alone: Return on
Starts steps in and lifts nothing, and Return on Starts Stopped lets
them start, as the row it replaces did, its drawer drawn beside it
while the cursor rests there. The look stays served first for a shell
that one day steps into a drawer. A start refused was refused and not
kept, so lifting lets none through late, and stopping again undoes it.
Let Them Start refused answers `error` with a `code`, a `message`
and `said`: its cause in Starts Stopped's words
(`agents:starts-stopped`), for the launcher's foot, which says
"couldn't" only of an answer with none. The `message` is the reason
as the journal has it, or `said`'s words again where the daemon has
no other to give (`outside`, `unanswered`). The causes are that this
machine runs no node (`noNode`); that the ask wasn't the launcher's
(`outside`, the long line that says who may lift a stop); that who
asked couldn't be told, when it may have been the launcher (`untold`);
that the node answered nothing, in time or by hanging up, and may
have let them start (`unanswered`, coded `unanswered`); that it
couldn't be reached (`unreached`); that it refused; and that its
answer couldn't be read, when it may have let them start too
(`unread`, coded `unread`). Every other is coded `unstarted`, which
says the stop stands. A node's refusal is its own sentence, read
by how the node words it: one that ends as every refusal of what only
his own login does, or that says who asks couldn't be told, is
`notYours`; one that says the stop couldn't be changed is `unchanged`;
any other is `refused`. A cause the launcher's words hold nothing for
serves no `said`.
Its drawer is `drawer:health:starts-stopped`, watched by key: how many
were refused, who asked last and when. It is the one row that lifts a
stop, so Starts' step lands on the thing he can do about what Starts
says. The fixture stops no starts, so no record of
`places.json` is this row's; a case of the daemon's holds it.

Receptors is read from the node's `receptor` records, followed for
their `state` alone, which is the whole of the node's judgement: bad
while one is `failing`, worth a look while one is `off`, saying how many
are not taking in, and well while each is `reading` or `quiet`. It is
unread while the node or its watch of them is away, before that watch
answers, while nothing is ill and one stands in a way this doesn't
know, and while the node says no receptor at all, which it says alike
of a machine with none and of a folder of them it couldn't read.

Budgets is read from spend-watch's `budgets.json`, by the two lines its
own rows of an allowance are coloured by: bad while an allowance is
refused or its share (`nearest`) has reached the whole, worth a look
while one's share is at its `warn` or beyond. It judges the worst
allowance of any budget, the first of those as the file lists them,
says it in the file's own words, its budget's `label`, how it stands
(`standing`) and what its feed says (`said.state`), and steps in to
that budget (`budget/<name>`). While the screen is shared it says no
`standing`, since that may be an amount, and keeps the label, as
spend-watch's own rows do. How a budget's feed reads (`health`) is not
judged: spend-watch judges that as a finding of its own, once it has
stood a quarter of an hour, which the file doesn't say.

Budgets is unread while the file is absent, of a version other than 1,
or stamped (`at`) over eleven minutes ago or ahead of the clock, and
while no allowance is ill and one that has a limit has no share read:
an ill known is said, a well not known isn't. A cap in dollars that
says only what was spent limits nothing, so it has no share and holds
nothing back; any other with no share does, one of a unit the daemon
doesn't know among them. Eleven minutes
is the age `spend-watch budgets` holds its file to; that command asks
too that its daemon still listens, which the agents' doesn't, so a
spend-watch that stops is read as now for up to eleven minutes. A file
with no allowance declared reads well, saying "none".

Spend-watch's collection bears no stamp of its pass, so what says it
is today's is the status written beside it (`status.json`), whose
`heartbeat` moves at each write: as a pass begins, as each of its steps
ends half a minute after the last beat, and every half minute between
passes. The watch runs while a status with another heartbeat
has landed within two minutes, counted on the machine's running time
from the read that heard it: a sleep stops that clock as it stops the
watch, and a step of the wall's clock moves nothing. The shell's piece
weighs every stamp against the wall's clock instead, so the two can
say otherwise after a step of that clock, until the next heartbeat. The daemon
weighs the stamp against its clock only while it holds no heartbeat
and no look of its own has found the status absent, since such a
status may have lain there before it started: over two minutes old or
over five ahead, the watch is not known to run until it writes again.
One that lands after a look found none was written since and counts
from its read. Nothing beats inside a step of a pass, so one step of
over two minutes reads as a stop until it ends, and so does a watch
starting, until its first status. A watch whose passes fail, or whose
pass is still at work eleven minutes after the last that worked, beats
no more; its last collection is vouched for as long as it beats. The
journal says each judgement, stopped and running again, once.

Once the watch has stopped, the collection is as one not written to
every reader of spend: AI Spend and each cell's spend say "…". Rent
is said as rent that is no reading of now: "…" over the notes the
watch left, on Machines and on a machine's page, and Idle's sum is
withheld over a machine it listed; a collection that held no rent
says nothing of rent, as before. All of it is said again as a status
lands. It is judged as either file lands and at each wake of the
daemon, a minute apart at most. A collection beside which the daemon
has never read a status is read as before: a running watch writes
both, and a case that lays one by hand lays no status. A status gone
after it was read is a watch stopped.

Spec and Asked For are read from the counts cadence's own headlines
say as data, never from their words: `out` on `head:spec`, how many of
his readings are out of spec, and `off` on `head:asked`, how many of
what he asked for have no one on them, under whatever owner a session
filed them, as Asked For's own row counts them. Each is worth a look
while its count is over none, and never bad. A headline is read only
where it says `unread` is false: cadence says true on one it couldn't
read, one it kept over a read that failed, and one nobody watched as
its rows went stale. Spec says all in spec only where cadence read
each of his readings that has a source (`read` equal to `of`, where it
says them): one whose source failed has no figure and would drop out
of `out` unsaid. Where each was read, none is out and cadence says
some readings are counted by nothing yet (`uncounted` above 0; it
writes 0 too, and one that is no count leaves Spec unread), Spec
says "3 not counted yet" and no more: uncoloured,
under cadence's own mark `pending` in `muted` and never the tick,
which would vouch for what nothing counted, and still `good` in
`held.health`, so it is no worry on the top. It is then the one check
with a drawer, served in its row, its one fact Spec saying the
headline's own phrase whole ("all counted in spec, 3 not counted
yet"), and Peek its second act. What is out is said first, and one
that couldn't be read leaves Spec unread, as cadence's headline has
them.

A check short of a source for good is no dead end. Past the wait for
cadence, Spec while unread, and Asked For while unread or said as a
floor, serve a drawer and Peek whose facts say which source is short,
one fact for each, named by the source. Cadence says "not answering"
where no headline of that place is in hand, and "not read yet" where
cadence answers and doesn't say the place read (`unread` false, as
its check reads it) or its reading ran out,
with cadence's own `why` after a dot where it gives one ("not read
yet · failed") and, once a reading's last second has passed, a fact
Since with that second as `{"as": "moment", "at": ms}`, kept for as
long as the place has no reading that stands. Where cadence read the
place, that reading stands and it is still no count to say, one of
his readings' sources having failed, the fact says cadence's own
phrase of it ("4 of 5 read, none out") and no time. Cadence's words
are held to one line, as any from outside are. Open Work,
where its count was once heard on this machine and is no reading
now, says "record stopped coming" where its pass says so, "count
stopped coming" where its file went or its pass last ran over forty
minutes ago, with Since and that pass's time, and "not read yet" for
any other. No cause is said within the wait, of a source that isn't
on this machine, or of a check read whole, which then has no drawer.
When cadence stopped answering is not known to the daemon, so that
fact has no Since; the journal says each cause as it happens.

The two headlines are watched on cadence-spec's socket, on one watch
of both, only while Health or Agents' top is on screen, since a watch
there has cadence read each place again as its rows go stale. The
watch opens as either place is made, and is let go some seconds after
neither is; the whole's summary, made while the launcher is shut,
never opens it. A headline that came with the second its reading
stands until is kept through that second though the watch is let go,
so Agents opened again inside it says what was last read. Past it both
checks say "…" as Agents opens, until cadence answers the new watch,
and the journal says how long that took, once a watch ("cadence
answered its watch in 3 ms"). They say it too while cadence isn't on
this machine, and where the daemon follows no node.

Cadence is on this machine where its socket's file was there as the
daemon started, or it has ever served a headline; elsewhere Health
waits for nothing of it, and the journal says so as the daemon starts.
While it is here and its two headlines aren't both read for no fault
of cadence's, the two are awaited: nothing watches them, the launcher
shut, or their watch was asked under ten seconds ago. A headline
served unread and one taken back end no wait, since cadence answers a
new watch at once with what it holds and reads after. An ill of theirs
is then not ruled out, so Health with no ill read says "…", never "all
well": on its own head, on the top's row, which wears Health's own
mark in `muted`, and in the fact the summary gives Home's drawer. An
ill that is read is said and leads all the same. Past those ten
seconds a headline not in hand is unread for a cause of cadence's, and
Health still says "…" with no ill read, since a cadence on this
machine may yet say one: a read slower than the wait would else show
"all well" between "…" and its count. What Asked For says then is
below.

A headline bears no time, so the watch names a second kind, `read`:
cadence-spec's record of when each headline was read (`read:<place>`),
whose `until` is the last second, by the clock on the wall, that
cadence itself lets that reading stand. A headline is a reading of now
only where it says `unread` is false, its `read:<place>` came with it
and the daemon's own clock is at or after that record's `made` and at
or before its `until`, judged each time a place is made; otherwise it
is no reading, so Spec says "…" and Asked For does too. So one a hung
cadence-spec stopped renewing, its socket still open, or one from
before the machine slept, turns unread once its `until` has passed:
minutes, the span cadence gives a reading with its deadlines and a
few seconds of slack, taken as cadence-spec writes it and worked out
nowhere here. A cadence-spec from before it served that kind refuses a watch
that names it; its headlines alone are then watched, and each is read
as it stands for as long as the watch is held, which the journal is
told once. A clock set back past a reading's making leaves both
seconds ahead, so the headline is unread until cadence-spec reads
again, which it does of a watched place at its next look, half a
minute on at most, or the clock reaches that second; set back by
less, the reading stands that much longer than cadence meant. A
place whose reading the daemon has found past
its last second, which it judges each five seconds too while the
watch is held, has no reading until cadence-spec serves it another
that stands, or one it served ahead of the clock comes to stand, so
a clock that then comes back into the old one's span brings no old
count back; one served ahead that the clock then passes whole ran out
too, though no pace fell inside its span, once a pace finds the clock
past it, which the journal is told with its two seconds. A reading that
ran out while no
watch was held is judged by its span alone.

Why the watch isn't read is said in the daemon's journal, once for
each cause and once as it answers again: cadence not there, its
refusal in its own words, or a cadence-spec that took the watch and
hasn't answered it two waits on. A place cadence-spec says it has
read whose reading ran out on a watch that is answered, or came
with none, is said there too, once, with the two seconds, and once
as it has a reading again, whether cadence-spec read it again or the
clock reached one served ahead. Its socket and open work's file are
found where systemd puts them for the units that write them, the
runtime folder's `daemons/cadence-spec.sock` and the state folder's
`open-work-page/count.json`, read from the daemon's environment; one
that names no whole path of either folder is said in the journal as
the daemon starts.

Open work joins Asked For: `active` in the Open Work page's
`count.json`, how many open items of hyphae marked driving or active
have no live session on them. Only that figure is ever judged, never
all that is open. It is heard as the file lands, and is unread where
the file is absent, says its record `stopped` coming, was written over
forty minutes ago or ahead of the clock, or has no such count, each as
Open Work's own row holds its figure. Asked For says the two in the
one count, "{count} with no one on it", and all with someone on them
where both say none. A source that isn't on this machine counts for
nothing, and the other's count is the whole: cadence as above, open
work until its count is first heard. With one here and unread, one
count alone is never said as the sum, short of the other. While
cadence is awaited Asked For says "…". Past that, a count over none
is said as the floor it is, with a plus, "19+ with no one on it", in
its hue and leading Health as any ill does, since an ill known and
unsaid is an ill hidden; a count of none beside one unread, or no
count at all with a source here and unread, is "…", and Health with no
ill read then says "…" too, never "all well": knowing less never reads
better than knowing one count is none. Open work's own count is still
said on its own row.

The last row is the act Pause All Agents, after a gap, which asks first.
`head:health` says "all well", else the two worst checks and how many
more, with a strip of a stroke a check where not all is well. While
Machines is unread, the node away or yet to say a machine, or Cells or
Carried is, its own watch yet to answer, or Starts is, the node not
saying how they stand, or the node's watch of its receptors has yet
to answer, or a
cadence on this machine hasn't said both its headlines, or a source of
Asked For is here and unread, and no check is ill, it says "…":
nothing ill is then not all well, and the top's row wears Health's
mark in `muted`.
Another check unread holds nothing back, since its source may not be
on this machine at all. The top's row, this head and the summary's
fact are made by the one rule from the one reading, and say the same.

## Carried

The place `carried` is every carry the node keeps, a day of them: the
sessions an orchestrator or Joel carried to another machine. Health's
Carried steps in to it, and typing finds among the rows it shows. It
is made only while watched, from the `carry` records the daemon
already hears.

Rows of kind `carry`, keyed `row:carried:<session>:<at>`, with `thing`
`carry:<session>:<at>`, at depth 0 under nothing. A carry that is
`stuck` or `refused` leads, its row in `alert`; then one `ordered` or
`carrying` for over ten minutes, in `warning`, by the one rule Health's
Carried calls worth a look by; the rest come newest first. Fifty rows at
the most: past that, forty-nine carries and a last row of kind
`heading`, `row:carried:heading:more`, saying how many more ("24
More") with no act, since nothing searches the carries. It is muted,
or wears `alert` or `warning` where one it stands for does. The
headline still counts every one. Each is named as its cell's row is where the realm
holds the cell, else by its hypha's title, else "A Session on Its Way"
or "A Session That Ended". Its side is how it stands and when it was
ordered (`as: came`); its note who carried it where and why, or the
node's reason where it went wrong; `held` is the carry's `address`,
`state`, `from`, `to`, `quest`, `at` and `by`.

Its acts: Carry Back (`verb:carry:back`, its ask whole) where it
arrived, then a step to `cell/<ADDRESS>` where the realm holds that
cell. That step is a door, another thing's own place, so Ctrl+O comes
back to Carried.

`head:carried` is named Carried and says how many stand each way, the
ill first ("1 refused · 1 on its way · 2 arrived"), or "none" on a
day of none, when the place holds its headline alone. It says "…"
of an empty list until the node's watch of its carries has answered,
and while that watch or its watch of its machines is away, as Health's
Carried does: that is then no day of none. A list
last heard keeps its counts. Carries in a
state these words don't know are listed, and counted last as so many
more ("1 arrived · 1 more"); where a day holds only such the headline
says how many ("1 today").

## What the Shell Does

The shell draws what is served and words only clocks. Whatever it would
have to choose, order, count or word is the daemon's to serve; a shell that
finds itself doing one of those asks for the row instead.

- **One place watched a step.** `mycelium` is watched while Agents is in
  reach; each place stepped in to is watched as it opens and let go as it
  is left. One more is watched ahead of its step: the place the selected
  row steps to, by Return or by l where its Return is an act, once the
  launcher says the selection has rested on that row (its one rest, kept
  for every place), so the step finds its rows held. It is the watch the
  step would ask, made sooner, of its rows and head and no drawer's key;
  nothing is drawn or told of it until the step is taken, and the one
  rested on before is let go, with all the shell holds of it, as the next
  rests, as the steps change, as he leaves Agents for home and as the
  launcher shuts, unless a step holds it or held it before. Only while a step
  holds Agents, so a row found by typing at home begins none, and only of
  a place none of whose records the shell holds: one kept from a step
  before is drawn from what is kept and watched as it is stepped into.
  So the shell keeps the rows of no place he never stepped into, and a
  share begins with none unwatched. A drawer is read from the thing's own
  record, never from a second watch.
- **A step follows `to`.** A `to` this page lists under The Places opens
  under the row. Where the row is another thing's own (a cell in a
  network's list, a machine on a cell's page) it is followed as Ctrl+] is,
  so Ctrl+O and Ctrl+T come back to where it was pressed. A `to` the
  launcher serves itself goes to that place of the launcher's: `spend`,
  `landed`, `start`, `queue`, `receptors`, `spec`, `asked`,
  `quest/<id>`, `repository/<key>` and `budget/<name>`.
- **Return on a cell** is the first act served. That is its ask where it
  asks, drawn and answered by For You's own machinery; else Go To; else,
  for a cell out of reach, Peek. The Void's Return opens the talk line.
- **Go To** ends in the first of three windows that holds. (1) The cell's
  own window, where one is open on this desk, is raised. (2) Else the
  ostiole he used last shows the cell and is raised, by the road a row's
  Reopen takes: the open ones are those the one address lists
  (modules/portal/contract, The One Address); the one whose window the desk
  says was used last is asked there to show the cell, by its window's name,
  and one already on the cell is asked the same ahead of it, never raised
  unasked. It is raised only where no key or pointer of his came since the
  press. Where one came while the show was out, or the ostiole is on the
  cell already, it is left where it is, and the foot says it is up; where
  one came before the show was asked of an ostiole on another cell, that
  ostiole is not turned under him, and (3) opens one without the focus.
  (3) Else a new ostiole opens on the cell, wherever it runs (`ostiole --
  ADDRESS`), which the next Go To raises, never a second; a list or a show
  that is refused, unanswered or answered by nothing at the address comes
  here, as does a cell whose only open ostiole began before the update
  that brought its socket, which the address does not list.
  With no Ostiole installed a cell this desk holds opens its own window
  (its hold here, or a pi host's viewer) and one on another machine its
  bare join. A cell its holder keeps parked here is woken by the press, and
  once the node says it took the wake a new ostiole opens on it, as (3),
  and waits for the cell to run; its wake opens no window of its own, and a
  wake refused opens none. Where the focus moved since the press, or the
  node answered after thirty seconds, the ostiole opens without the focus,
  and one already on the cell isn't raised. One no holder
  keeps this boot is reopened where it left off, in a pi window of its own.
  An ostiole is asked only for a cell (3) has a way to open: one with no
  hold here, or no words to view or join it by, is refused as it's pressed.
  A press the ostiole is asked for went; what (3) then can't open all the
  same is told as it comes.
- **An act is sent as served.** The shell sends the act's `ask` whole, or
  opens its `open`, and adds nothing. An act that confirms does so by the
  launcher's own Y and N, read from the act's words.
- **Each part answers alone from home.** Typing a part's name at home
  answers that part, "mycelium" answers the top, and a cell is found from
  home by the `cells` place's search, fifty at the most.
- **The Catalogue.** Cells is a whole; each lens is a list; the deepest
  step is not raised; a cell's row is in the check that every row has a
  Return.
- **Clocks.** A time served as an instant is worded by the shell as the
  launcher words every clock, and re-worded as it ages; nothing else on a
  row changes without the daemon saying so.
- **A node away is said where he stands.** A place's headline is watched
  beside its rows, and while it has a `side` the launcher's field says it
  in its ask's place, words only: "tide not answering · 12 min". Agents'
  own top says `head:mycelium`'s the same way. A headline with no `side`
  leaves the field as it was, and nothing else of a headline is drawn.
  Shut, the launcher watches `summary:mycelium` alone, so the daemon is
  never kept at its on-screen pace by a launcher nobody sees.
- **One older place is still read**, beside these and not in their
  stead: `agents`, a record for each session: its standing, what it
  wants of him, its talks, its landings and the starts that stopped.
  Now's and For You's rows are made of it, an ask is answered through
  it, and Talk, Go To and a carry read their session from it. It stays.
  A want's record there says `unanswered: true`, on itself or on a
  thing it says beside it (`also`), only where the want is the mark a
  session leaves once its approval's panel went unanswered and was
  taken back: an approval that says so and says no ask. The daemon
  judges that record's `rings` by it, false where the asks kept show
  the panel reached here before the mark (`wants/unanswered.rs`). The
  shell reads the field nowhere yet.
  What a rehearsal asks is served there too and is none of his: a
  record of kind `rehearsal-want`, keyed `rehearsal-want:agents:ADDRESS`,
  with every field a want's record bears and `rehearsal: true` beside
  its kind. A rehearsal is a session its node's row says was started
  as one (`rehearsal: true` beside its presence), each thing it asks
  him saying so too and being a question or a run that ended blocked.
  No watch of the shell's names that kind, so no list, count or bell
  of his holds such a record, and no record of kind `want` ever bears
  the field: where the two words disagree, all its session asks is
  served as wants are. An `answer` to one is taken only from a program
  that is no surface of his, and refused (`refused`) from the shell,
  the sites' server and a portal. Sessions of one hypha share an
  address, so an `answer` is a rehearsal's only where it can be none
  of his: one that names a `want` goes by that id, his wherever an ask
  of his under that address bears it and the rehearsal's only where
  its ask alone does, and one that names none is his wherever an ask
  of his is served under that address, but from a program that is no
  surface of his while a rehearsal's ask stands there too: that one
  is refused (`refused`) and sent to neither, since nothing it says
  tells whose it is. The drawer of a rehearsal's
  session says nothing of what it asks. What rehearsals ask is kept in
  `wants-rehearsed.json`, beside the file of his asks and never in it
  (`wants/rehearsed.rs`).
  The older top level, `agents-top`, and its summary, `summary:agents`,
  are served no longer: Carried is a place of its own, a name a
  `mycelium:` link gives is asked by `named`, the stop on starts is
  lifted under Health's Starts, and `summary:mycelium` says how the
  cells stand together.

## Where Today's Acts Go

Nothing Joel can do today is lost. A check walks this table: for each act
on the left, a test presses it from its new home.

| Today | After |
| --- | --- |
| Agents at home: counts, spend, step in | the same row, the waiting mark where one needs him, and Map |
| An orchestration at the top, its tree | Networks › Orchestrations; its members are its Cells part |
| A root session's row at the top | Cells (needs you, favourites, lately, the counts) and by typing |
| A session's ten acts | the cell's row, the same acts, Park and Favourite; Return is its ask or Go To |
| A session's step in | the cell's page, Standing and Work first, whom it talks with at its end |
| A session's drawer | the cell's drawer; what it folded stays behind the fold |
| An answer unread: Home's count, the row's word, the drawer | the same three, and Lately leads with its cell |
| The Void's Talk on Return | unchanged; The Void is the first favourite |
| Starts Stopped, Let Them Start | reached under Health › Starts |
| Closed, and its Reopen or Start Afresh | Cells › Ended, and Networks › Orchestrations › At Rest |
| Recent, Reopen | Cells › Ended |
| Sessions to Reopen and its four acts | Cells › Ended, leading it; its For You row unchanged |
| Networks, a network, Peek, its short name | Networks, the second part |
| Carried, Carry Back | Health › Carried, and by typing |
| Landed, a landing and its four acts | Landed, the seventh part, unchanged |
| Start a Session | Start New Work › On a Hypha |
| Start New Work | the eighth row, unchanged |
| Hyphae and a hypha's acts | by typing, and from a cell's Work |
| Queue | Health › Queue, Footprint › Queue, and by typing |
| Runs | AI Spend › Runs, a cell's Work, and by typing |
| AI Spend | the fourth part; Super+U unchanged |
| Budgets | AI Spend, and Health › Budgets |
| Spec | Health › Spec, and by typing |
| Machines | the third part, still held by Machine |
| Receptors, Asked For, Open Work | Health, and by typing |
| Pause All Agents | Health's act, and by typing |
| Windows › Agents, the talk line, the foot, notices | unchanged, apart from the standing's words |
| Ask's "talk it over" row | names whom it names today; once sent it lands on that cell's page |

A session's ten acts are Go To, Talk, Peek, Map, Pause, Resume, Wake, Carry
Home, Stop and Close.
