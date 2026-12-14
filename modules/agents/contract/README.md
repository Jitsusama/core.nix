# What Agents Serves

The seam between the agents daemon and the launcher's Agents place. The
daemon serves every row of the place ready: chosen, ordered, worded,
graphed and cut to a screen. The shell draws them and words only clocks.
[`places.json`](places.json) holds the rows of every place for one made-up
realm, and both sides are tested against that one file: a daemon case makes
the rows from the realm's records and a shell case draws them, so the two
cannot drift. A change to a row's shape changes the file and this page in
the same commit.

Agents is the mycelium answering as one thing. It has four levels (the
whole, a network, a machine, a cell) and every level is one page of the
same seven parts, by the same names, in the same order, wherever they
apply: **Cells, Networks, Machines, Spend, Footprint, Health, Landed**. A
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
| tern       | made by a provider           | 96    | 4%   | 1     |
| lighthouse | made by a provider, idle     | 96    | 0%   | 0     |
| skiff      | out of reach since yesterday | 96    | none | 0     |

| Cell              | Address | Standing  | Machine | Says                                     |
| ----------------- | ------- | --------- | ------- | ---------------------------------------- |
| Chart the Reef    | REEF01  | needs you | osprey  | asks "land the survey tonight, or wait"  |
| Keep the Lamp Lit | LAMP01  | needs you | harbour | asks "relight at dusk?", a yes           |
| The Void          | VOID01  | quiet     | harbour | pinned; always first of the pinned       |
| Tide Tables       | TIDE01  | moving    | heron   | thinking; pinned                         |
| Reef Survey       | REEF02  | moving    | heron   | running a tool                           |
| Light the Beacon  | LAMP02  | moving    | osprey  | its job is second in line                |
| Mend the Nets     | NETS01  | stuck     | heron   | waits on Tide Tables's answer            |
| Sound the Channel | CHAN01  | paused    | harbour | Joel paused it                           |
| Skiff Repairs     | SKIF01  | quiet     | harbour | spoken with lately                       |
| Kelp Count        | KELP01  | quiet     | tern    | its context is 84% full                  |
| Harbour Log       | HLOG01  | dormant   | harbour | parked three days                        |
| Winter Moorings   | MOOR01  | ended     | harbour | to reopen, from the last boot            |
| Old Charts        | OLDC01  | ended     | harbour | ended today                              |

| Network     | Shape            | Cells                                                |
| ----------- | ---------------- | ---------------------------------------------------- |
| Reef Survey | working together | Chart the Reef, Reef Survey, Mend the Nets, Tide Tables |
| kelp        | repository       | every cell on heron, osprey and tern                 |
| charts      | repository       | Skiff Repairs, Harbour Log, Sound the Channel        |
| Lamps       | quest            | Keep the Lamp Lit, Light the Beacon                  |
| watch       | group            | Harbour Log                                          |
| Tide Tables | orchestration    | Tide Tables, Reef Survey, Mend the Nets              |
| mail        | outside          | one receptor                                         |

## The Places

Each is a ready-rows place: records keyed `row:<place>:<id>`, a
`head:<place>` where the place has a headline, and drawers keyed
`drawer:<place>:<id>`, served only when asked.

| Place       | Holds                                                                  | Watched                       |
| ----------- | ---------------------------------------------------------------------- | ----------------------------- |
| `mycelium`  | the eight parts, in order, never more and never re-ordered             | while Agents shows            |
| `cells`     | needs you, pinned, lately, then five counts by standing; `search`      | while Cells shows             |
| `cell`      | one cell's page, asked by its address                                  | while that cell is stepped in |
| `lens`      | one list of cells for a holder and an order                            | while that list shows         |
| `networks`  | every network under its shape's heading                                | while Networks shows          |
| `network`   | one network's page, asked by its name                                  | while stepped in              |
| `machines`  | this machine, those holding cells, then Idle and Out of Reach          | while Machines shows          |
| `machine`   | one machine's page, asked by its name                                  | while stepped in              |
| `health`    | the ten checks, in order                                               | while Health shows            |
| `footprint` | the whole's footprint                                                  | while Footprint shows         |

The home row reads `summary:mycelium`: its side, its strip and the six
facts of its drawer. It is the one record watched while the launcher is
shut, paced at ten seconds.

Spend is spend-watch's AI Spend place and Landed is the daemon's `landed`
records, both as they are; the top's rows for them are served here and
step in to those places.

## Rules Every Place Keeps

- **Bounded.** No answer holds more than 50 rows. A list of cells shows at
  most 12, then one fold row, `At Rest`, that steps in to the rest 50 at a
  time. A count is served as a count, never as a list for the shell to
  measure.
- **One order for cells**, in every list: needs you by longest wait, stuck,
  paused, moving by newest turn, quiet, dormant, ended. A lens with a
  figure (costliest, heaviest) orders by the figure and says it after the
  standing.
- **One row for a thing.** A cell's row has the same `thing`,
  `cell:<ADDRESS>`, in every place, and likewise `network:<name>` and
  `machine:<name>`. A row of a thing found outside its own place is a
  door: its step goes to the thing's page in its own place.
- **Rows hold their place.** A part or a check with nothing to say reads
  "none", and one not yet read "…"; neither leaves.
- **Colour only where wrong.** `alert` for needs you and a bad check;
  `warning` for stuck, a context four-fifths full and a check worth a
  look; `muted` for paused, dormant and ended.
- **One judgement of standing**, `standing.rs`'s, for rows, counts, strips,
  lenses and For You alike.

## Rows

Every row has `key`, `place`, `kind`, `name`, `order`, `depth`, and where
it has them `thing`, `note`, `side`, `graph`, `glyph`, `hue`, `drawer`,
`acts`, `parent` and `held`. `side` and `note` are lists of
`{said, hue?, keep?}`, or a time as `{as, at}` for the shell to word. The
first act is Return's.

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
one, or the same with `"to": "<thing>"` for a door, which the shell
follows as Ctrl+] does, so Ctrl+O and Ctrl+T come back.

### A Cell's Row

- `name`: its short name, else its title with the terminal's wrapping off.
- `note`: what it asks while it asks; what it is doing while it moves;
  else what it last landed, else the line it tells its peers.
- `side`: its standing, then how long it has stood so as a time. In a lens
  with a figure, the figure follows.
- No graph: a title is long and the graph's column would cut it.
- `held`: `address`, `session`, `machine`, `standing`, `pinned`.
- `acts`, as its standing allows, in the order every kind keeps: its ask
  (`verb:agent:answer`) where it asks; Go To (`verb:agent:switch`); Talk;
  Peek (`verb:details`); its page (`verb:more` with `to`); Pin or Unpin;
  Open the Map; Pause or Resume; Carry Home; Stop; Close.

Go To is one act wherever the cell runs. The shell does it: the cell's own
window where it has one on this desk; else the ostiole last focused shows
it (`ostiole show ADDRESS --to PID`); else a new ostiole opens on it.

### The Standings

| Standing  | Said        | Reads from                                             | Hue     |
| --------- | ----------- | ------------------------------------------------------ | ------- |
| needs you | "needs you" | a want that is Joel's to answer now, and not put off   | alert   |
| stuck     | "stuck"     | the node's `stuck`, with its reason in the note        | warning |
| paused    | "paused"    | Joel's own pause                                       | muted   |
| moving    | "moving"    | in a turn, or its job in line                          | none    |
| quiet     | "quiet"     | idle                                                   | none    |
| dormant   | "dormant"   | parked                                                 | muted   |
| ended     | "ended"     | no presence                                            | muted   |

## The Top

Eight rows of kind `part`, ids `cells`, `networks`, `machines`, `spend`,
`footprint`, `health`, `landed` and `start`, in that order always.

| Part           | Side, in the order said                                             | Graph                                   |
| -------------- | ------------------------------------------------------------------- | --------------------------------------- |
| Cells          | how many need him (alert; left out at none), moving, live           | strip: the cells by standing            |
| Networks       | how many have a cell moving, of how many                            | strip: networks by worst standing       |
| Machines       | how many hold cells, the busy share of the ready cores              | bar: the busy share                     |
| Spend          | today's sum of model calls and rent, against the usual, a budget    | spark: the last twenty hours            |
| Footprint      | cores busy, disk held, traffic a day                                | spark: cores busy, twenty readings      |
| Health         | "all well", else the two worst checks and how many more             | strip: a reading a check, when not well |
| Landed         | how many today                                                      | spark: landings a day, twenty days      |
| Start New Work | nothing                                                             | none                                    |

The drawer of Cells is the answer to "what was I doing": up to three cells
that need him, each with what it asks, then the three he was with last.

## Cells

Four groups, each after a gap:

1. **Needs you**: every such cell, the longest wait first.
2. **Pinned**: The Void, then each pinned cell in the order pinned.
3. **Lately**: the cells he spoke to, went to or answered, newest first, 20
   at most and none older than seven days. A cell in an earlier group is
   not said again.
4. **By standing**: five rows of kind `count` that always stand: Stuck,
   Moving, Quiet, Dormant, Ended. Ended's side says how many wait to be
   reopened, then how many ended today.

`search` matches the start of a word of the title or short name, then the
address, quest, folder, machine and repository, then words of its mission
and of the line it tells its peers; ended cells too; 50 at most.

## A Page

The parts that apply, in the one order, each a `part` row whose figures
are rows under it by `parent`, each with a steady id; then the names as
`figure` rows; then the acts as `act` rows.

| Part      | A cell                                   | A network                    | A machine                         |
| --------- | ---------------------------------------- | ---------------------------- | --------------------------------- |
| Standing  | doing, this turn, context                | none                         | none                              |
| Work      | quest, plan, trees, runs, heavy work     | none                         | none                              |
| Cells     | talks with, started by, started          | its cells, a lens            | the cells it holds, a lens        |
| Networks  | the networks it is in                    | those it bridges to          | those it feeds                    |
| Machines  | its machine, named Machine               | those it runs on             | those it links to                 |
| Spend     | today, this hour, week, month            | its cells' sum               | its rent, and its cells' sum      |
| Footprint | its hold's processor, memory, disk       | its cells' sum               | cores, memory, disk, traffic      |
| Health    | none: Standing says it                   | stuck cells, machines away   | reach, pressures, version         |
| Landed    | its landings                             | its cells' landings          | its cells' landings               |

A figure with no source yet is served with the side "…", so its row holds
its place until the source lands.

## Health

Ten rows of kind `check`, in this order always: Cells, Machines, Links,
Heavy Work, Receptors, Starts, Carries, Budgets, Spec, Asked For. Each has
`held.health`, one of `good`, `watch` or `bad`, by `system status`'s
judgement, and steps in to the place that holds what it judges. A machine
out of reach that holds no cell is not ill health.
