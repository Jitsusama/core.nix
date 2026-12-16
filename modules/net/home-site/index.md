# Your Home, Now

Each device in the house that net asks itself, a thermostat or a TV, as
itself: what it's doing now, its controls where they stand, and the line
that changes each; and each game console, on or away. The page watches
net's device records live over the sites' server, and redraws the moment
net has read a device again. The one line at its foot says whether it's
live and since when. Nothing on it changes any device: what it gives is
the line, shown whole, for you to copy and run.

## How to Read It

- **The house is the outline.** Each device is a row: its drawing, its
  name, a phrase of what it's doing, and how long ago it was read, at the
  page's far edge.
- **A thermostat is a dial.** Its ring is the span a set point may take,
  5 °C to 35 °C; the dot is where the house is now, and a tick marks each
  set point, one while it heats or cools to it and two while it keeps a
  range. While it heats or cools, the arc from the house to where it heads
  is lit, warm or cool.
- **A TV is a screen**, aglow while it's on, dark with its standby light
  while it waits.
- **A game console is a pad**, lit while it's on the network. It holds no
  control yet, and its row says only on or away, with how old eero's word
  of one on is, as nothing else asks it; opened, one on gives its model,
  address and that eero read it, and one away when it was last on.
- **A device drawn in dashes stopped answering**, or is a console away.
  What it says is what it last said, and its row says so first.
- **A device opens in place** to its controls, each a mark, a name, where
  it stands now and what it takes; then its facts (humidity and each room
  sensor for a thermostat, its address, and who read it when); then its
  entry on the network.
- **A control opens to its values.** Each says the line that sets it, as
  you'd type it, the device named by the word that finds it again: its name
  where that's safe, else its address or id. The value it stands at is
  marked and says so instead.

## Its Controls

| Device     | Control | Its lines                                          |
| ---------- | ------- | -------------------------------------------------- |
| Thermostat | Mode    | `home devices NAME mode off`, `heat`, `cool`, `auto` |
| Thermostat | Heat To | `home devices NAME heat 21.5`, on the half degree   |
| Thermostat | Cool To | `home devices NAME cool 24`, on the half degree     |
| TV         | Power   | `home devices NAME wake`, `home devices NAME press power` |
| TV         | Apps    | `home devices NAME apps open APP`, or `close` the one on screen |
| TV         | Remote  | `home devices NAME press volume-up`, and the rest   |

A TV's apps and keys are offered only while it says it's on, since net
refuses them in standby, and so is its power key, since the key turns it
either way. A value no line is sure to reach says so in its line's place,
and an app whose id net won't take says net can't name it.

## Keys

| Key        | Does                                         |
| ---------- | -------------------------------------------- |
| `j`, `k`   | Step down or up a row                        |
| `g`, `G`   | First row, last row                          |
| Return     | Open the row or shut it; on a value, copy its line |
| `-`        | Step out, then up to Your Sites              |
| `n`        | Open the device's entry on the network page  |
| `?`        | Show or hide the keys                        |

## The Data

net's device records, as its daemon serves them (net.device/1): a
thermostat's own block under `thermostat`, a TV's under `television`, a
game console by its role, `game-console`; and its records of the consoles
off the network, each with when it was last on (`since`). The
same house in a terminal is `home`, and `home devices --json` says it as
net.home/1, each device's controls declared with where they stand.
