# The Network Page

The home network's page, served at `http://sites.localhost:8484/network/`
and drawn live from net's daemon through the local sites' `/feed/net`. It
is built on the local sites' kit by [`site.nix`][site], which leaves this
note behind.

The page is the house as one outline, in the look accepted for Code: a
storey a row, then the line in, each row opened in place under itself.
Where the reader is, what they have open and each step they take are the
kit's walk (`walk.ts` and `outline.ts` there, and `pressed.ts` for a press
and the pointer on a row), as on Code and the home page, so they behave alike:
the page hands it its drawing, whether rows may be hidden and what the
address follows. What the kit has none of is the page's own, in `site.ts`
and `page.ts`: the outline written only where a drawing differs by more
than its ages, which are told again in place, so neither a minute passing
nor a round of net that read the same things again writes it; the list of
keys as one stop for Tab, and the find, whose rows the walk can't open or shut, so a press
on one goes to where it is and a step out lets go of the name.

It draws only what net tells. Every device in a storey is heard now and
none is drawn as at rest. The game consoles off the network, net's
`away`, are one quiet line under the storeys, no row of the walk's and
nothing worth a look. Any other device that goes off leaves the house, and an
address naming it says at the foot that no device has that name, for as
long as that is so, and never says the name back. A source that stops
answering is said where the reader is looking, with net's own reason:
eero's under the house it last read, or in the house's place where it has
told none, the modem's on the line in, and any other's at the foot, as
each is while the outline is the devices a find matched. A thing net
names as unanswered and tells no device for, as a switch silent an hour,
is worth a look on the line in, the one row that stands for the house's
wiring, rather than on no row. No figure is
said as now unless it was read now: not while eero is silent, net is
stopped or the sites' server is gone.

A thermostat or a TV net asks itself carries its own block in net's
record, and the page draws what it's doing as one mark against its band,
which stays so a reader hears it as for any device; a thermostat's
temperature is its figure, and its own facts come first when opened.
One that stopped answering is said in the page's quiet words, never
gold, since a device gone quiet asks nothing of the network.
The page only reads them; acting on them is the launcher's and `net`'s.

The house is what eero tells, so until it has told a Wi-Fi point the
house isn't known. net can tell a round without it: every kind empty as
it starts again, and the modem and the switch alone in a round where
eero's record isn't read, as the first after a login can be. Through
both, what is open, the cursor and an address not yet landed on wait for
the house, and the foot says nothing of a device an address names. The
cursor and the address wait no longer than the reader does: a key or a
press of theirs gives both up, and a pointer moved onto a row or a row an
address opens gives up the cursor, so the house, once told, moves nothing
under a reader who has moved on. A key held alone, or pressed with one the
desktop takes, as the key that switches windows is, is no act of theirs
and gives up nothing.

| File          | What it holds                                                   |
| ------------- | --------------------------------------------------------------- |
| `site.ts`     | the page: its watches, its walk, its presses, keys and find     |
| `page.ts`     | its parts: the outline written where it differs, the reader's acts |
| `arrival.ts`  | where an address lands, and what waits for the house            |
| `model.ts`    | net's records read back as the network they describe            |
| `storeys.ts`  | the house: a storey a Wi-Fi point, what it carries, the joins   |
| `worth.ts`    | what is worth a look, and the row each thing is said on         |
| `outline.ts`  | each row's few words and one figure, or what a device is doing  |
| `trace.ts`    | a device's way out as stops, and how each reaches the next      |
| `line.ts`     | the line in: the channels as bars, and the modem's page         |
| `facts.ts`    | the pairs of a label and a value, and the ways out, under a row |
| `draw.ts`     | the outline drawn, each row opened in place under itself        |
| `marks.ts`    | the marks: windows, a signal, a meter, a strip, what is doing   |
| `where.ts`    | how an address names a device, what landing opens or says       |
| `standing.ts` | the foot's line, a silent source's words, the empty place's     |
| `hearing.ts`  | what net's watches couldn't read, for the foot                  |
| `words.ts`    | how figures, times and names are said                           |
| `mycelium.ts` | the mycelium node's cells and machines, as `beside.ts` watches  |
| `index.html`  | the page, with `site.css` and `inside.css` its styles           |
| `marks.css`   | the marks, alike wherever they're drawn                         |
| `index.md`    | its Markdown twin, with `llms.txt` for a model                  |
| `favicon.svg` | its mark, a house with a signal in it                           |
| `tests/`      | each reading tried in Node, and the page tried live             |

The drawing it was built to has no map of every link at once, so the map,
its zoom and pan, the tree beside it and the panel are gone. What each
device's own page said in full (its maker, hardware address, firmware,
ports, the modem's channels as a table) is still `net devices NAME` at a
terminal.

[site]: ../../local-sites/site.nix
