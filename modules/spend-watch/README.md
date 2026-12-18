# The Spend Watch, Explained

What explains how parts of the spend watch work and what its socket says of
them, for a session whose work needs it. What a session must hold to is in
`AGENTS.md`, beside this.

## The Top of AI Spend

Where the collection says `rent` and a pass made it, the shown list's top is
three rows of today's, in this order, where today's one row stood
(`src/split.rs`). Rent stood beside AI Spend and never in it, so the place's
top said a day's cost that left the machines out.

| Key                      | Name        | Says                                 |
| ------------------------ | ----------- | ------------------------------------ |
| `row:spend:period:today` | Model Calls | what the day's model calls cost      |
| `row:spend:rent`         | Machines    | what the rented machines cost        |
| `row:spend:all-told`     | All Told    | the two summed                       |

**Model Calls** is today's own row, served with its key, note, drawer and the
cuts behind it as they were. Its side is the collection's `today` ("about $960
today · ahead"), since its name no longer says the day, and it says
`keywords: ["today"]`, so typing the word still finds it. What it copies opens
"Model Calls today:" and its drawer is headed Model Calls, so neither reads as
the day's whole beside All Told.

**Machines** and **All Told** come straight after what's behind Model Calls,
at the top level, each with `kind` its own (`rent`, `all-told`) and
`held.marked` as today's row bears it, so the three read as one group.

Machines' side is two items, rent's `said.today` and `said.month` as the
watch words them: "about $38+ today" and "about $1,204+ this month", a floor
wherever rent says the span short. A span that counted under half a cent is
said "$0.00", with the `+` unless a list within the hour speaks of now and
`uncounted` says nought of it. Its note is rent's rate and its one act copies
it. Its drawer names each machine rent lists that cost half a cent or more
today with its day, largest first, twelve at most, then one fact that counts
the rest ("3 more") and sums their day; a machine's day is a floor where
rent's is or its row says `unpriced`. The row bears `held.place:
"agents:machines"`, a door to the agents daemon's Machines, and says no idle
figure: what idles is that daemon's one reading, and two places would say
different things of it.

Rent unread, by its mark or by saying no hour, says the unread mark "…" for a
side, rent's first note for a note, and no figure and no drawer. It never says
nought.

All Told's side is the day's model calls and rent's `today` summed, "about
$998+ today": about wherever rent holds half a cent of it or the calls are
estimated, a floor where rent's day is one, and the model calls alone as a
floor where rent is unread, its note saying which. It sums numbers, so the
collection says the day's model calls as one, `todaySpent`:

```json
{ "todaySpent": { "dollars": 960.0, "estimated": true, "said": "about $960" } }
```

That is the figure `today` and today's row say in words. It moves only when
the day's spend does, so it has the file written no oftener. A watch on hold
leaves it out, and so did every watch before 18 December 2026: over a
collection without it All Told is left out and the other two stand.

The three are made from the collection as it is written, so `spend-watch
serve` over a fixture's file serves them, where that file says `rent` and,
for All Told, `todaySpent`. Where they don't stand:

- An account that rents nothing keeps its one row of today, named Today.
- A watch on hold keeps its one row of the hold.
- The list shown while the screen is shared has none of the three, each
  being an amount.
- The summary that answers "spend" is as it was: its words are the model
  calls'.

## A Session's Turns

The socket's ask `turns` answers one session's kept turns one by one
(`src/turns_asked.rs`), for a reader that drills from a session's figure into
what made it.

```json
{ "id": 7, "ask": "turns", "session": "01a1271f-aaaa", "limit": 50, "before": 1791988200000 }
```

`session` is the session's whole id. `limit` is fifty unless it says a whole
number, two hundred at most, and nought for no turn at all, which still
answers `more` and `over`. `before` is a turn's `at`, to page older: a whole
number, or left out or null for the newest page.

```json
{
  "id": 7,
  "turns": [
    {
      "at": 1791988140000,
      "model": "claude-opus-4-7",
      "kind": "agent",
      "budget": "work-proxy",
      "dollars": 0.42,
      "estimated": true,
      "tokens": { "input": 12, "output": 880, "cache_read": 0, "cache_write": 41200 }
    }
  ],
  "more": true,
  "over": { "since": 1791400000000, "count": 311, "median": 0.08, "p95": 0.61 }
}
```

The turns are newest first. `at` is in milliseconds since 1970. `kind` is as
the log says it: `agent`, `compaction` or `side:<extension>`. `budget` is the
plan or key the turn drew on, said on every turn. The tokens are as its log
counts them, the cache's read and written apart, so a reader can tell a cache
gone cold: nothing read and something written. `more` says whether an older
turn is kept. Turns of one millisecond are never split between two pages, so
a page may hold more than its limit by them.

`over` is of every turn the history keeps of the session, whichever page is
asked: `since`, its oldest kept turn's `at`; `count`; and `median` and `p95`
in dollars, both left out under five turns. With no turn kept `count` is 0
and `since` is eight days before now, the days a turn is kept.

A session known only by its header answers `turns: []`. A run's agents are
sessions of their own, asked for by their own ids, and none of their
starter's turns.

What it refuses, each as `error.code` with why in `error.message`:

| Code            | When                                                          |
| --------------- | ------------------------------------------------------------- |
| `no-session`    | no id, or one the history holds no header and no turn of      |
| `bad-ask`       | a `before` that is no whole number, as a fraction or a text   |
| `not-answering` | before a first pass, and under `spend-watch serve`            |
| `not-done`      | the history can't be opened or read                           |

An unknown session is refused rather than answered empty, since an empty
list would read as a session that spent nothing. A `before` that doesn't read
is refused rather than passed over, since a reader paging by it would be told
the newest page for ever.

### How a Turn Is Priced

A turn is priced when asked, from its own row:

1. On a plan it says nought, not estimated, and its list price is said
   nowhere. Its `budget` names the plan, so the nought reads as a true one.
2. Else, once anything has billed, it says its list price times its model's
   ratio of bill to list as the last pass learned it, `estimated: true`,
   since no bill names a turn. A model with no ratio of its own takes the
   ratio of everything together, as the hours do.
3. Else it says its list price, `estimated: false`: nothing ever billed, or
   no ratio is learned at all, its model's or everything's.

The budget is worked out as the cuts work it out: its provider's, else its
log's, else the default (`Budgets::of_turn`). One difference stands: a run's
agent whose log names none is on the default here, where a cut puts it on the
budget its starter drew on at that hour.

### What Is Known Wrong

The hours price an hour over every session in it (`src/series.rs`), which is
too much to read for one ask. So over an hour the bill has settled or the
meter read, a session's turns sum to the estimate and not to its share of the
bill. A reader that sets a session's turns beside that session's figure in
the collection will find the two apart there. A metered plan's turn still
says nought.

### What It May Not Cost or Tell

It is the local socket's alone. Nothing of it is written to `collection.json`
or `budgets.json`, which go on to other machines; no record holds it and no
watch is told it, so a session's turns never leave the machine.

It has no quiet form. The watch never learns whether the screen is shared:
the shell picks the place it shows, and the quiet one holds no amount. So a
reader of this ask must itself show no turn's dollars while the screen is
shared, since the watch can't withhold them.

It adds no reading to a pass. The history is opened as the ask comes, as the
Expect act opens it, and read off the hub's lock by the index that begins
with the session (`turns_once`): that session's kept turns and no other's.
The one thing a pass does for it is hand the hub the ratios it learned and
whether anything ever billed, a map of a few models.

## A Window's Run-Out on Its Rows

Where a plan's window runs out before it resets, `budgets.json` says so
beside the window (`runsOut`), and three things Joel reads say it in the one
wording, `brief`: "runs out about 14:58" (`src/share_out.rs`). On 18 December
the file said it and nothing he reads did.

The window's row and its budget's say `brief` after their share, as a second
item of the side (a line's `out`: `said`, `role`; served as `{said, hue}`):
in the warning's hue an hour or hours off and the alert's once out or minutes
off, as the tokens warning's levels go. A budget's row says the run-out that
presses most, of two alike the sooner, and names the window where it isn't
the one the row stands by: "Week runs out about 16:40 tomorrow". Where a row
has no room for both items the launcher lets the share go whole and keeps
what warns. Their drawers say it as a fact, Runs Out or Ran Out, in the same
hue. Health's Budgets in Agents reads `brief` from the file.

The words hold still between passes: a run-out is where the window's own
readings lead, so passes with no new reading say the same of it. They turn
with the clock only as its level crosses from the warning's to the alert's,
as the moment passes with nothing read since ("ran out about 15:50", in the
alert's hue, still about, since no reading said it is out), as a day turns
("tomorrow"), and to nothing once the last reading is over two and a half
hours old. A window its feed says is refusing ran out when it was first read
so since it last answered otherwise, to the minute, never at its latest
reading, which is a later one at each pass.

## A Samples File Read Again

How rent's samples file is read again from its start, what keeps a span from
being counted twice and what the journal says of it (`src/rent_kept.rs`,
`src/rent_kept/place.rs`); the guide's Rent holds the rest.

A file not known is read again from its
start, and what keeps it from counting twice is the last sample
counted, which every sample no later than is passed over: under no
last sample that reads, one kept that is no sample or none kept
though hours are, what was counted before is counted again. The
pass that forgets where a reading stopped says so in the journal,
with what of the last sample stands: of a file begun again, of one
emptied and of one gone. It says it once the forgetting is kept:
while the history can't be written the place stays kept, and each
pass says the line again above its own failing. That line claims
no count, whatever became of the file: the pass that says it may
take nothing, as of a file emptied, gone or holding no whole line
yet, so a second count is said as what comes if the file read from
its start holds what was counted, and under a last sample stamped
ahead of the clock, as what a reading from the file's start passes
over: every line the file has held whole since that reading began,
which a file met shorter part-way lessens, while the stamp stays
ahead, and every sample at or before it once it no longer is. The
count itself is said by the pass that makes it: the one that takes
a first sample with no last sample in hand, where none is kept
that reads or where one stamped ahead was let go for a line past
the length the file had as its reading began. It says how many
bytes in it took that sample and that the span up to it isn't
counted, once, as it takes it, and again only while the history
can't be written; a pass that takes no sample says nothing of a
count. What it says comes after turns on where the sample lies,
which the byte alone doesn't tell, since a reading from the start
goes on over passes. Within the bytes the file has held since that
reading began, which the line numbers, any span after it that was
counted before is counted again. That length is the least the
file was met holding since: a pass that meets it shorter inside
such a reading lowers it and says so, from what it was last held
to (`is met holding`), with what comes of it by what of the last
sample stands: under one that stands no sample at or before it is
counted again, so the line asks nothing of its reader; under one
stamped ahead the stamp is let go for the first line that ends
past the lowered length; under none kept that reads a span
counted before is counted again if the file holds it past where
its reading stopped; and where nothing was ever counted none is
counted again. The lowered length is kept before the line
is said, so a pass that can't keep it says nothing and fails, and
a watch stopped between the two says it never. Past it, as at a clock put
right over a file only added to, the line says what follows was
written since, and that it is counted again only if the writer
wrote again what was counted before, which the watch can't know:
a file written anew with what it held and met whole at a line's
end, or one cut and grown again inside the reading, is said so
while a span is counted twice. What tells such a past line from a
healthy one is a line of that file before it in the journal: its
place forgotten (`is read again from its start`, `is empty`, `is
gone`) or the file met short (`is met holding`). No line says how
far back to look: the last sample counted is kept without a word,
and under none that reads there is none, so the only bound is the
history's own beginning. The watch's start is no
bound: the place and the length are kept in the history and stand
through a restart, so the line may lie before one. With none
before it in a journal that reaches back to that beginning, as at
a clock put right, nothing was counted twice, unless a watch was
stopped between keeping a lowered length and saying it, which no
line shows; a journal that doesn't reach that far, as
one read from the last boot or one trimmed since, proves
nothing. No command sums the
samples, and the file may have been cut since. A span counted
twice stands in the month until the month turns: nothing takes
it out, and the hours go only after sixty-two days.
Where the history keeps no such length, as one a
build of another shape left, the line can't say which and speaks
of counting again. Every line of this kind is found by
`has a sample taken`. Under a stamp ahead the pass that passes a
file's samples over says nothing in the journal; the notes say it,
bounded as the journal's line is. Each such line opens `the machines'
samples file`, where a pass that failed says `taking in the
machines' samples:` after it, neither holding the other. What of
the last sample stands only words these lines, so asking it fails
no pass: hours that can't be asked are taken for kept, and a file
gone has its place forgotten under them. A file there under such
hours that holds a whole line to take fails its taking in at each
pass, as it goes to write the hours, after the line of a first
sample where it took one; a file that gained no whole line fails
no taking. The summing that follows fails on such hours either
way and says why. Nothing is said where the
place kept was no number and a last sample reads, as only other
hands leave it, so a quiet journal isn't proof of that history.
The file's writer only adds lines, so a line of a place forgotten
is rare.
