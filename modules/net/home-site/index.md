# Your Home, Now

Each device in the house that net asks itself, a thermostat, a TV, a box
net drives as a TV, a printer or a door lock, as itself: what it's doing
now, its controls where they stand, and the line that changes each; and
each game console, on or away. The page watches net's device and lock
records live over the sites' server, and redraws the moment net has read a
device again. The one line at its foot says whether it's live and since
when, and whether a press sets a value or copies its line.

## How to Read It

- **The house is the outline.** Each device is a row: its drawing, its
  name, a phrase of what it's doing, and how long ago it was read, at the
  page's far edge. The locks come last.
- **A thermostat is a dial.** Its ring is the span a set point may take,
  5 °C to 35 °C; the dot is where the house is now, and a tick marks each
  set point, one while it heats or cools to it and two while it keeps a
  range. While it heats or cools, the arc from the house to where it heads
  is lit, warm or cool.
- **A TV is a screen**, aglow while it's on, dark with its standby light
  while it waits. **A box net drives as a TV** is a screen too,
  neither aglow nor dark, since its power is never read; its row says so.
- **A printer is a printer**, its row saying what it's doing and which ink
  runs low; opened, each cartridge, the low one marked, its pages printed
  and its model.
- **A lock is a padlock**, its shackle shut while locked and lifted open,
  lit, while unlocked. Its row says the bolt and a battery running low;
  opened, its battery, mode, keypad beeps, how long before it locks itself
  and its Bluetooth address, read from the lock itself.
- **A game console is a pad**, lit while it's on the network. It holds no
  control yet, and its row says only on or away, with how old eero's word
  of one on is, as nothing else asks it; opened, one on gives its model,
  address and that eero read it, and one away when it was last on.
- **A device drawn in dashes stopped answering**, or is a console away.
  What it says is what it last said, and its row says so first; a lock
  says why it didn't answer.
- **A device opens in place** to its controls, each a mark, a name, where
  it stands now and what it takes; then its facts; then its entry on the
  network, which a lock, read over Bluetooth, has none of.
- **A control opens to its values.** Each says the line that sets it, as
  you'd type it, the device named by the word that finds it again: its name
  where that's safe, else its address or id. The value it stands at is
  marked and says so instead.

## Pressing a Value

Where the page may act, a press on a value asks net to set it, as the
launcher does, and the foot says what it asked and then what net said:
done, or net's own words for why not. The page may act once this browser
is proven yours: on its first visit it asks to open a link that proves it,
and says whether it did. An unlock is asked only at a second press of the
same value within five seconds; the first says what the second would do.
Each unlock also asks this browser proven within the last minute, once:
where it isn't, the page opens the proving link again and says to press
twice more once the tab says proven.
Where the page may not act, a press copies the value's line, to run in a
terminal.

## Its Controls

| Device     | Control | Its lines                                          |
| ---------- | ------- | -------------------------------------------------- |
| Thermostat | Mode    | `home devices NAME mode off`, `heat`, `cool`, `auto` |
| Thermostat | Heat To | `home devices NAME heat 21.5`, on the half degree   |
| Thermostat | Cool To | `home devices NAME cool 24`, on the half degree     |
| TV         | Power   | `home devices NAME wake`, `home devices NAME press power` |
| TV         | Apps    | `home devices NAME apps open APP`, or `close` the one on screen |
| TV         | Remote  | `home devices NAME press volume-up`, and the rest   |
| Box        | Power   | `home devices NAME power on`, `standby`             |
| Box        | Remote  | `home devices NAME press volume-up`, `volume-down`, `play`, `pause` |
| Lock       | Bolt    | `home devices NAME lock`, `unlock`                  |

A TV's apps and keys are offered only while it says it's on, since net
refuses them in standby, and so is its power key, since the key turns it
either way. A TV's mute key copies its line wherever the page acts,
since net's daemon doesn't press it. A value no line is sure to reach
says so in its line's place, and an app whose id net won't take says net
can't name it.

## Keys

| Key        | Does                                         |
| ---------- | -------------------------------------------- |
| `j`, `k`   | Step down or up a row                        |
| `g`, `G`   | First row, last row                          |
| Return     | Open the row or shut it; on a value, set it or copy its line |
| `-`        | Step out, then up to Your Sites              |
| `n`        | Open the device's entry on the network page  |
| `?`        | Show or hide the keys                        |

## The Data

net's device records, as its daemon serves them (net.device/1): a
thermostat's own block under `thermostat`, a TV's under `television`, a
box by the AirPlay it answered (`detail.airplay`), a printer by its role,
`printer`, and what it said under `printer`, a game console by its role,
`game-console`; its records of the consoles off the network, each with
when it was last on (`since`); and its lock records, a lock whole under
`lock:<id>`. The same house in a terminal is `home`, and
`home devices --json` says it as net.home/1, each device's controls
declared with where they stand.
