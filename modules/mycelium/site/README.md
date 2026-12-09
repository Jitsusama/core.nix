# The Mycelium Map

The realm's map, served at `http://sites.localhost:8484/mycelium/` and drawn
live from the machine's mycelium node through the local sites'
`/feed/node`. It is built on the local sites' kit by [`site.nix`][site],
which leaves this note behind.

| File           | What it holds                                               |
| -------------- | ----------------------------------------------------------- |
| `site.ts`      | the page's watches, handing each reading to the drawing     |
| `model.ts`     | the node's records made into what the map draws             |
| `ties.ts`      | which ties each network of ties draws, read by cell         |
| `view.js`      | the drawing, as it was written by hand before the feed      |
| `layout.ts`    | where everything stands, kept in place while the page is up |
| `canvas.ts`    | what the ground layer paints, says, and a pointer touches   |
| `shape.ts`     | a reading's shape, which says when the map draws whole      |
| `keys.ts`      | what each key asks of the drawing, decided apart from it    |
| `outline.ts`   | the tree beside the map: what hangs from what, and its walk |
| `words.ts`     | what each cell, network and machine is, in words            |
| `labels.ts`    | each network's name and label, told apart where alike       |
| `names.ts`     | what each cell is called, and where one in no network goes  |
| `when.ts`      | each time, said against the reading's own                   |
| `health.ts`    | how each set of cells and each machine stands, and why      |
| `doing.ts`     | what each is doing, and how much of the talk asks something |
| `spend.ts`     | what each spent today, most first, as the drawer lists it   |
| `waits.ts`     | what waits on each cell and what holds stand, in words      |
| `reach.ts`     | whether the drawing reaches every cell, said when asked     |
| `lineage.ts`   | who started each cell, what it split from, and its branches |
| `weave.ts`     | which cell each stands by: its maker, else its most talk    |
| `found.ts`     | which cells a line joins to the one found asking for them   |
| `windows.ts`   | whether a terminal is joined to a cell, or the last left    |
| `balance.ts`   | the realm's balance, and each machine's share of the work   |
| `sprout.ts`    | new work handed to the Launcher: link, words, offer, Return |
| `acts.ts`      | what a cell's drawer offers, in order, and what it asks     |
| `lines.ts`     | how wide a line is drawn as the map steps in and out        |
| `strands.ts`   | which talk gathers into one strand between two grounds      |
| `motion.ts`    | how the map's motion is timed, the legend's samples' too    |
| `map-check.sh` | `mycelium-map-check`, asking the page this machine serves   |
| `index.html`   | the page, and `site.css` its styles                         |
| `index.md`     | its Markdown twin, with `llms.txt` for a model              |
| `favicon.svg`  | its icon, tinted by the theme as the page is built          |
| `tests/`       | the making of the map from the records, and the page, tried |

`view.js`, `index.html` and `site.css` are the drawing as it was written
by hand; the build writes the script and the sheet again without their
comments, as it does the TypeScript, their statements and rules as
written (site.sh). Then its seams: site.ts hands it each reading, layout.ts says where everything
stands, canvas.ts what the ground layer touches and says, shape.ts when
a reading draws the whole map again, keys.ts what each key it hears asks,
outline.ts which rows the tree shows and where its keys go, words.ts what
each thing is in words, labels.ts how networks named alike are told apart,
names.ts what each cell is called, what each kind of
network its cells share is called and found by, and where one in
no network gathers, when.ts how a time is said, health.ts how each
thing stands, doing.ts what each is doing, spend.ts what each spent,
waits.ts what waits and what holds, sprout.ts what new work hands the
Launcher, from where, and what Return on its line does, acts.ts what a
cell's drawer offers and asks, lines.ts how wide a line is drawn,
strands.ts which talk gathers between two grounds and how wide, and
motion.ts how the map's motion is timed, so
those decisions are typed and unit-tested while the drawing carries them out. They come under
the linters as the drawing is rewritten in TypeScript on the kit, and
until then `treefmt.nix` names them as kept out.

The map lays its cells out by two kinds of edge and nothing else
(weave.ts): which cell made which, as the node's book of starts says,
as a cell's start says of the cell that asked for it,
and as a cell says itself of what it split from, and which cells talk,
as its ties say. Who a cell's node found asking for it, read off that
node's own book (`asked_by`), lays out nothing: it is said in the cell's
drawer, and drawn as a thin line in short dashes where both are drawn
and the cell doesn't hang from that one on a made line, a split's among
them (found.ts). The line is faint until one of its two cells is chosen,
keeps the hypha's ink when it is, and neither opens anything nor keeps
a name off it. Whether anybody has a terminal on a cell is its holder's
count (`joined`, `unjoined_since`), read by windows.ts: a cell that had
one joined and has none now wears a small empty ring and is listed in
Now, and one whose record says no count is said as not known, never as
having none. A hold nobody has joined says its holder's start as when
the last left, so a session taken up again under a new holder and not
joined since reads as lost, whether or not it had a window before. A
cell stands
by the cell that made it, else by the one it talks with most where that
one carries more talk, else by none; a ring is drawn round a cell others
stand by, every making is one solid line, and a tie is an arc where a
cell stands by it, where it is the strongest of a cell that only talks,
or where it is among the 400 strongest still warm (`drawnOf`), the one
other line being a receptor's feeding while it lasts, and a cell that
made none, was made by none drawn and talks with none stands with the
others alone. A quest, an orchestration,
a repository and a machine place nothing: each is a word in a cell's
drawer. Where the node says only that a cell's orchestrator started it,
the map never takes that for a making, so Now says of how many cells the
node names a maker, and apart from those how many only name a cell as
having asked for them and how many only say what they split from. The layout by quest
that came before still answers at `?by=quests`, linked from nowhere, only
until the page's older tests are carried over to the layout by cells;
then it goes.

The `tests/` folder's `map-reads-live-test.py` reads the page as Nix builds
it in headless Chromium, through the real server beside a stand-in node holding
`node.json`'s small realm: live, moving, broken and stale, a key of each
kind keys.ts decides answering, and passing the web-design skill's page checks
(`mycelium-site-reads-live`). It also opens the map with `?reach`, on that
realm and on a twin of 10,000 cells, and holds it to missing none: no cell
of an orchestration or receptor drawn in no network, no network named only
by its address, none the map holds nowhere, no session named only by where
it runs, and none drawn in no network of the node's with only its machine's
cells, since one gathered by its repository is grouped by its work. Laid
out by its cells, where a cell stands alone because it is, the misses are
of the laying out instead: a cell the node says a cell drawn made that
stands elsewhere, and a cell alone that the node ties to a cell drawn.
Each miss names whom to tell (reach.ts's `ownerOf`): for a session named
only by where it runs or drawn with only its machine's cells, its starter,
else the lead of its orchestration, and nobody where that would be the
session itself; for any other cell, the lead of its orchestration, else
the cell itself, and nobody for a cell with no name in no orchestration.
`live-reach-test.py` asks it of the page this machine serves, for
`mycelium-map-check`, and of the layout by quest (`?by=quests`) until that
goes: the hour counts that layout's misses, and laid out by its cells the
map can't say two of them, a cell alone and one ungrouped, since a cell
stands alone there because it is. It still says a cell unreachable or a
session unnamed, beside the misses of its own laying out. The answer says
which layout judged it (`by`), and the test takes only the layout by
quest's for one.

[site]: ../../local-sites/site.nix
