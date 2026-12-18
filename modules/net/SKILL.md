---
name: home
description: >
  Read and work every device in the house through net: the thermostat, TVs
  and boxes paired with them, door locks, printers and game consoles, each
  with its own controls, what it says now and when it was read. Use when
  asked about a home device or the house: the temperature, heating or
  cooling, a TV's power, keys or apps, whether a door is locked, ink or
  pages left, whether a console is on, or to change any of them; and for
  the home network's devices and links, which net reads too.
---

# Home

`net home devices` is the house: every device in it, what it is, what it
says now, what it's set to and when it was read. Every place the person
reaches the house, the launcher's Home, the home page and this, reads the
same record from net's daemon, so what a session says matches what they
see. Ask net; never a device, its maker's app or a cloud of its own.

## Reading It

```sh
net home devices               # a line for each device: is, now, set to, read
net home devices --json        # net.home/1, every device with its controls
net home devices NAME          # one in full: its controls, then what it says
net home devices NAME --json   # net.home-device/1
net home devices NAME read     # a thermostat, lock or Apple TV asked this second
net home devices NAME read history  # a lock's own log: when, what, how, who
```

An Apple TV's `read` says whether it's awake and what it plays: the
title, episode, genre, app, and how far through, playing or paused
(`net.now-playing/1`); an app that says nothing of it reads as nothing
playing. Its screen doesn't change.

A lock's history is its own log, newest first and by its own clock: each
lock or unlock asked, by code, fingerprint or Bluetooth and by whom, and
each turn by hand or by itself (`net.lock-history/1`). It answers who
opened the door and when, even while nothing of net's listened.

A NAME is the device's name in any case, one of its addresses, or its id.
A name nobody has is refused with how many devices are on now.

Each device in net.home/1 has `device` (its id), `name`, `kind`
(thermostat, television, lock, printer, game-console), `answering`,
`away` and `last_on`, `read_at`, `network` (the line that reads it as a
device of the network), `controls` and `figures`:

- **Controls** are what may be set, each with its `name`, its `kind` and
  where it stands `now`: a `choice` lists its `choices`, a `number` gives
  `least`, `most`, `step` and `unit`, `keys` lists the keys it presses and
  `apps` the apps it opens. A device offers only what it can take.
- **Figures** are what it says: a thermostat's `temperature_c`,
  `humidity`, `mode`, `running`, `target_c`, `heat_below_c` and
  `cool_above_c`; a lock's `bolt`, `battery`, `mode`, `muted` and
  `auto_lock_s`; a printer's `state`, `ink` (each colour's `left_percent`)
  and `pages`; a TV's `power` and whether it answers; a console's `model`.

Read the record for anything that has been read in the last minutes; ask
a device with `read` only when the question is about this second, since a
lock's read wakes its radio and costs its battery.

## Acting on It

```sh
net home devices NAME mode heat         # a thermostat: off, heat, cool or auto
net home devices NAME heat 21.5         # heats to, or below in auto, 5 to 35
net home devices NAME cool 24           # cools to, or above in auto
net home devices NAME power on          # a TV or a paired box: on or standby
net home devices NAME wake              # a TV from standby, about 15 s
net home devices NAME press volume-up   # a key on its remote
net home devices NAME apps              # a TV's apps, the one on screen first
net home devices NAME apps open Netflix # one comes on screen
net home devices NAME lock              # a door lock's bolt thrown
net home devices NAME set auto-lock 30  # it locks by itself after 30 s, or off
net home devices NAME set beeps off     # its beeps, on or off
```

Every act answers with what the device says after it, and `--json` says
it as the schema each command's help names. A refusal exits non-zero
with why and what to try; read it rather than trying another road.

What a session does and doesn't do here:

- **Tell the person first** before any act they would see or hear: a
  TV's power, a key, an app, a thermostat's change, a lock's settings. Say
  what you'll do and why, then do it. Reading changes nothing and needs
  no telling.
- **Locking is safe**, the direction that keeps the house shut, and may
  be done when asked or when a door is found open and the person wants it
  shut. Say after that it was done.
- **Unlocking is the person's alone.** `unlock` from a session's command
  is refused (exit 77) on the command line and on net's socket, by who
  asked, however it is phrased; only their own launcher press or a
  command they type themselves opens the door. Never look for a way round
  it, and never offer to.
- **Pairing, forgetting and a lock's code** need the person at the
  device: a code shown on a screen or label, or the lock's owner code,
  which they type themselves. Ask them for it only when they asked to
  pair; never ask for a lock's code.

## Privacy

The house is the person's alone. A device's name, maker, model, address
or account, and anything that maps the home, stays in the reply to them
on their own machine: never in a mesh message, a title, a commit, a
change description, a public file or a status line. To another cell, say
only that a kind of home device moved.

## In a Fenced Session

A fenced session can't open the keys net keeps sealed or reach the
system's Bluetooth, so its typed acts go to net's daemon on its socket,
as a launcher row's do, and answer `net.asked/1` (the device, the ask and
`done`). The daemon takes a thermostat's settings, a TV's power and its
remote's keys but power, a TV's app opened or closed, and a lock's bolt,
whose unlock it refuses a session's command as the command line does,
and refuses any asker inside a sandbox, whatever it carries.
A live `read`, a lock's history or settings, a pairing, forgetting one,
a lock's code and a TV's apps listed are refused there with why; `home devices NAME` still says the
last reading.

This works only where the machine lets net's socket and record through
its fence. Where it doesn't, the record can't be read or the daemon
asked: say so plainly to the person rather than working round the fence.

## The Network Too

net reads the whole home network as well as the house: `net status` says
whether each source answers and what's worth a look, `net devices` lists
every device on the network and where it's reached, `net devices NAME`
gives one in full from each of its sources, and `net uplink` says who
filled this machine's uplink over the last five seconds. The router's own
reads are `eero`'s.
