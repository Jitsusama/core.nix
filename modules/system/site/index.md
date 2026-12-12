# Your Machines, Now

Every machine Joel has, as one outline: what each carries and what room
it has left. A machine at hand is a row of its own; the cloud's
machines, the ones lent or paid for, are three rows between
them; and the mycelium, the network, the code and the builders are the
last row, across them. Each row opens in place, under itself. The page
watches the system daemon's records live over the sites' server, and
redraws the moment an owner's answer moves. Nothing on it changes
anything; what can be done goes through the launcher.

## How to Read It

- **A machine at hand:** its drawing is a screen with three bars, how
  busy its processor is and how full its memory and its disk are; then
  its name, that it is this machine or what it is, how it is powered,
  and at the far edge the cells it carries. The machine the page is read
  on is always at hand, and so is any machine its node's entry doesn't
  say is lent: one the node reached as a worker, or one that declares a
  cost or a time it leaves, is the cloud's, as the launcher and cadence
  read it. Opened, it has a line for its processor, memory, disk and
  battery, each a meter with what is free at the far edge; its cells as
  dots, filled for busy and hollow for idle; where it meets the network;
  its code; then its model, system and last update, and its ways out.
  One out of reach keeps its row, saying when it was last heard and
  what it still carries, a low battery or a disk nearly full.
- **More at hand:** eight machines at hand are drawn whole, this one
  and then those in reach; the rest are folded into one row, a square a
  machine. Opened, each in reach and each out of reach that asks is a
  row, and the rest are counted. Against a system daemon that doesn't
  tell the cloud's machines apart yet, every machine is at hand until
  it does, and the row says so.
- **At work in the cloud:** the cloud's machines holding cells, drawn as
  a heap of squares, a square a machine, brighter when its processor is
  busy. Opened, each is a row under one line of heads: its processor,
  memory and disk in three columns on one scale, and its cells at the
  far edge. A cloud machine goes by the last six digits of its name;
  the part every name shares, and the cores, memory and disk they all
  have, are said once under the rows. A machine opens inside the row to
  the same readings, its whole name, and the ways into the launcher and
  the map.
- **Idle in the cloud:** those ready and holding nothing. Opened, nine
  are named, in the same three columns, and the rest counted.
- **Out of reach:** the cloud's machines the mycelium can't reach,
  drawn hollow. Opened, only those that still hold cells or carry a
  look of their own are named, each with when it was last heard; then
  when all of them were last heard, a bar a day, how many hold nothing,
  said only of those whose cells were read, and the one longest
  unheard. The map has every one.
- **Stopped:** the machines the mycelium says were stopped on purpose,
  named in one quiet line, nine at most and then how many more, which
  opens to the way to the map. Being stopped is nothing wrong, so they
  have no row and are never out of reach; what one of them still
  carries is said on the line and, opened, by its name.
- **Not read:** nothing is said of what wasn't read but that it wasn't.
  Cells the mycelium's health didn't give are said not read, never as
  none held, and a part whose record hasn't come is said not read yet.
- **Across them:** the mycelium, the network, the code and the builders
  the machines send Nix builds to, each a mark, what it says, one
  figure, and a way to its own page.
- **What is worth a look is said on the row it belongs to,** behind a
  diamond: in gold for what is worth a look, and in the alert's colour
  for what is in trouble. The tab counts each, and never one the page
  doesn't say. A square, a bar or a meter takes the same
  colour where a look names its reading. A reading that wasn't read is
  drawn hollow and said not read, never drawn as none in use.
- **One line at the foot:** whether what the page shows is live and
  since when, then where and when it was read. When the daemon or the
  sites' server can't be reached, it says since when and why, and keeps
  showing how things stood then.
- **How each is judged:**
  - A machine out of reach or with a nearly or critically full disk is
    bad; one on battery at 20% or less is worth a look. Being short of
    memory, processor or disk time is said but never judged, since
    agents' builds hold the processor nearly all day, and nor is a
    filling disk, which the disk guard takes room back from by itself.
  - Mycelium: a link that isn't up is bad. Presences left behind by
    sessions that ended are agents' leftovers, said in what it holds.
  - Network: a source that isn't answering is bad; anything else the
    network names as a concern, other than its ceiling, is worth a look.
  - Code: good whenever its owner answers. Trees git still lists whose
    folders are gone are agents' leftovers, said in what it holds.
  - A part whose owner can't be asked is not read, with why, unless the
    owner answered in the last ten minutes. Then that answer stands, and
    the part and each machine's tie read from it say when it was read and
    why the newest read missed; the part keeps the health it was read
    with, so a slow read raises no warning.

## Keys

| Key          | Does                                              |
| ------------ | ------------------------------------------------- |
| j, k         | Step to the next or the last row                  |
| g, G         | Go to the first or the last                       |
| Return       | Open the row in place, or shut it                 |
| -            | Step out: shut what is open deepest               |
| l            | Take the machine open up in the launcher          |
| m            | Open it, or the row's machines, on the map        |
| n            | Open where it meets the network                   |
| c            | Open your code                                    |
| d            | Open this machine's disk                          |
| b            | Open the builders on the map                      |
| ?, F1        | The list of keys                                  |

The page is each machine's home, so every other site links a machine
here. Its address for one is `#machine=` and its name, as in
`system/#machine=osprey`: opened there, the machine's row is open with
the cursor on it, a cloud machine's inside its part of the cloud. A
machine that is only counted, out of reach and holding nothing, or one
stopped, lands on the row that counts or names it, saying so, and a
name the page doesn't have is said. What a landing has to say stands
under the row the cursor is on, and stays through a scroll until your
next key or press. While a machine's record may still be coming, the
page waits for it up to five seconds, or until you move. The address
follows what is open, so a reload opens it again, and it never names a
machine that isn't open.

## What the Data Holds

The system daemon holds four kinds of record. The `summary` has
`machine`, `read_at` (RFC 3339, UTC), `health` (good, watch, bad or
not read), `side` (every part's, in order) and `parts`, the part names
in order. Each `part:<name>` has `part` (machines, mycelium, network or
code), `health`, `says`, `side` (what is worth a look, an item each),
`holds` (what it holds, or null when it wasn't read), `things` (the
keys of its things) and `deeper`: `command`, `site` (from the sites'
root) and `launcher` (its path there). Each `machine:<name>` has
`name`, `health`, `says`, `side`, where its home publishes one,
`address`, and `ties`: its cells, network, code, figures and acts, as
the system skill says them. Among its figures, `lent` is true for a
machine its node's entry says is lent or paid for, which the page draws
in the cloud.
A tie that is null wasn't read. Each
`builder:<name>`, a builder the machines send Nix builds to, is in
the machines part after them and has `name`, `health`, `says` and
`side`; it has no ties, since no cell runs on it. It is worth a look
only when it should take builds and can't: it isn't answering, or
nix-offload has left it out.
`system status --json` says the same as one record.

The system asks each owner rather than reading their sources:
`mycelium machines`, `mycelium health`, `net --json` and `repos --json`,
at once, each given twenty seconds. `mycelium machines` says the
builders on a line after its machines.
