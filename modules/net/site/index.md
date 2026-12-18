# Your Home Network, Now

Every device in the house, on the floor whose Wi-Fi point it hangs from.
The page watches net's records live over the sites' server, and redraws
the moment net has read the network again (about once a minute). The one
line at its foot says whether it's live, since when, and which of net's
sources it was read from. Nothing on it changes the network or any device
on it.

## How to Read It

- **The house is the outline.** Each storey is a row, named for its Wi-Fi
  point, top floor first: the roof is on the top one and the ground lies
  at the top of a basement. Under the storeys is the line in, the modem
  and the provider. Every device drawn in a storey is heard now, so one
  that goes off leaves the house. A game console that's off stays, in one
  quiet line under the storeys: its mark with nothing lit, its name and
  when it was last on. Off is no fault, so nothing marks it.
- **A window is a device heard on that floor now**: lit, brighter when it
  carries 5 Mb/s or more, and hollow in gold when it is faintly heard.
- **A gold diamond means something there is worth a look**, and the row
  says what in gold words: a radio busy half the time or more, a device
  heard at −70 dBm or weaker, a slow cable, a device filling the line, a
  modem channel losing far more data than the others. What counts is
  net's to say; the page only says where.
- **Each row ends in one figure** at the page's far edge: what the floor's
  devices carry now, both ways together, or what the house does. On most
  of its reads eero counts no speed: the rows then say no figure, and the
  line in says "not counted", once.
- **The join between storeys is how one Wi-Fi point reaches the next**:
  whole for a wire, dashed for Wi-Fi.
- **A floor opens in place.** First what is worth a look there, a busy
  radio with a meter of how busy; then its devices, each a signal mark
  (a plug on a wire), a name, its band and one figure; then what the
  point reaches and how, and its address. A thermostat or a TV net asks
  itself says what it's doing by one mark in its band's place: a flame or
  a snowflake, lit while it heats or cools and unlit at rest, with the
  temperature as its figure; a screen, aglow while on, dark with its
  standby light. One that stopped answering says so quietly, and for how
  long.
- **A thermostat opens to its target** (the one temperature in heat
  or cool, both bounds in auto), the humidity and each room's sensor,
  ahead of its address; once quiet, to what it last read and when. A TV
  opens to its power and, while it answers, the app on its screen.
- **A device opens inside its floor to its trace**: a line of stops, the
  device, its Wi-Fi point, each storey after it, the modem, the provider.
  How each stop reaches the next is above the link, Wi-Fi dashed and a
  wire whole, and how fast below it, where net measured a rate. The same
  way lights through the house's joins. A device net gave no way out has
  no trace, and says so first. Under the trace are its signal, address,
  channel, when it was heard and when it joined, and for a machine
  mycelium runs on, its cells and the way to the mycelium map.
- **The line in opens** to the channel losing data, if one is; down and up
  as a strip of the channels the modem is using, a bar each by how clear
  it is down and how strong up, a wide channel's bar twice as wide, the
  one losing data whole and gold and one with no reading hollow; when the
  line was last tested and what it measured; and the modem's address, how
  the router reaches it and when it was read.
- **A source that stopped answering is said once, where you are looking.**
  While eero doesn't answer, net keeps the devices it last told: a quiet
  line under the house says it is as eero last read it, how long ago and
  why, and no figure is said as now. Before eero has been read at all, as
  in the first minute after a login, the house's place says so and why,
  over the line in. While the modem's pages don't answer, the line in
  says so, and opened, for how long and why. Any other source is named
  at the foot with net's reason, and so is each of them while the outline
  is the devices a find matched. A switch that has gone an hour without
  answering is worth a look as well, and net draws no device for it then:
  the line in says in gold that it hasn't answered and for how long, and
  opened, gives it a row with that span as its figure.
- **Now means read now.** While net is stopped or the sites' server can't
  be reached, the house stays as it last stood, the foot says since when,
  and no figure is said as now.
- **Find** in the head turns into what is typed, and the outline becomes
  the devices that match by name, address or maker, wherever they are.
- **Where the reader is:** the row's name in the page's colour and a sprig
  in the margin. Once something is open, everything off the way to it
  steps back: its words go quiet and its drawing faint.

Opening a device puts its name after the address's #, so the address
opens the page on it, its floor opened and the device inside it:
`#device=kitchen-printer` opens the printer. Where two devices share a
name, it takes net's id instead, and a link by id opens the device too,
as the launcher's do. An address naming a device that isn't there now,
as one that is off isn't, or a name two devices share, says so at the
foot for as long as it is so, and opens nothing later unasked. In the
minute before eero has been read, no device is known to be there or not:
the foot says nothing of the address, which waits for the house, or is
let go at the reader's first key or press, so nothing opens under them
later.

## Keys

| Key            | Does                                                    |
| -------------- | ------------------------------------------------------- |
| j, k, arrows   | Step to the next or the last row                        |
| g, G           | Go to the first or the last                             |
| Return         | Open the row in place, or shut it                       |
| Right arrow    | Open the row                                            |
| -, left arrow  | Step out: shut what is open deepest                     |
| /              | Find a device by name, address or maker                 |
| Escape         | Step out, or let go of what was found                   |
| c              | Open a thermostat's or TV's controls on the home page   |
| m              | Open a machine on the mycelium map                      |
| o              | Open the modem's own page                               |
| ? or F1        | List every key                                          |

## What the Data Holds

The page watches net's daemon at /feed/net, one kind of record at a
time: each source and whether it answered, every device with its roles,
addresses, radios and speed and its path to the modem, every link between
two devices with its medium, speed and signal, the internet's provider
and speeds, and the concerns worth a look, each with its rank, worst
first. At a terminal, `net status` shows the same record, and `net devices
NAME` one device in full: its maker, its hardware address, its ports and
the modem's channels as a table, which this page leaves there.
