---
name: system
description: >
  How the whole system stands at once: every machine on the mycelium, the
  mycelium itself, the home network and the code, each judged by its own
  owner, with the way deeper into each. Use when asked how everything is,
  whether anything is wrong, what's worth a look, how the computer, the
  machines, the network or the repositories are doing, or where to look
  first.
---

# The System

The system is four parts read at once, each from the command that owns it,
never from its sources:

- **Machines**, every machine of the realm, from `mycelium machines`.
- **Mycelium**, its links and sessions, from `mycelium health`.
- **Network**, the home network, from `net status --json`.
- **Code**, the repositories and their trees, from `repos --json`.

`system status` asks all four together, each given twenty seconds, and judges each
part good, watch (worth a look) or bad; a part whose owner couldn't be
asked is unread, with why. The whole takes the worst part that was read.
It keeps each owner's last good answer, so an owner that misses a read but
answered in the last ten minutes stands on that answer. The part says "as
read at 11:54" and why the newest read missed, in its side, and so does
each machine's tie read from it, in `system machine NAME` and on the
page. Such a part keeps the health it was read with, so a slow read
raises no warning, and its owner is said not answering. Otherwise its
answer is now; a run takes under a second when the machine isn't loaded.

## Reading It

```sh
system status --json   # system.view/1, one JSON object
system status          # a line for each part, as a person reads it at a glance
system machines        # every machine too, each machine's ties under it
system machine NAME          # one machine whole, and what can be done with it
system machine NAME --json   # system.machine/1, that machine's record
```

A machine's record is its thing, as in `things` below, with its `key`,
`part`, and the `machine` and `read_at` it was read at. Its key is
`machine:` and the name the node gave it, each byte but letters, digits
and `-._~` percent-encoded (`machine:kite`, `machine:kite%E2%80%8B`), so
two shown alike by one plain name keep a record each; one the node gave
no name is `machine:#1`, `machine:#2` in the node's order, and a name the
node gives twice is `machine:kite#2` from its second. A builder's is
`builder:` so too.

`system machine` exits 66 (not found) for a name no part lists, and 69
(unavailable) when the machines couldn't be read at all, so a node that
isn't answering is never taken for a machine that isn't there; a name is
as the node says it, case and all. A machine may be asked for by its key
past `machine:` too, so `system machine kite#2` is the second given that
name, and `system machine '#1'` the first given none; the node's own name
is tried first.

The object has `schema` (system.view/1), `machine` (where it was read),
`read_at` (RFC 3339, UTC), `health`, `side` (every part's, in order) and
`parts`, always in one order: machines, mycelium, network, code. Each
part has `part`, `health`, `says` (a sentence, worst first), `side` (what
is worth a look, an item each, worded to stand at a side: lower case
unless a name leads, no closing stop, without what the part holds, at
most three, and empty when nothing is), `holds` (what it holds, counted
in a few words, as "21 devices", or null when it wasn't read), `things`
(the machines, worst first, then the builders the machines send Nix
builds to, worst first; a builder has `kind` builder, `name`, `health`,
`says` and `side`, a null `address` and null `ties`; a machine has
`kind`, `name`, `health`, `says`, `address`, its home on the local
sites as the site home to it gives it, or null while none is, and
`ties`, what ties it to the other parts: `reached` (false when the
mycelium can't reach it, so a page can set those apart without reading
its words), `heard_at` (when the node last heard from one out of reach,
or null while it is reached or was never heard), `cells` (busy, idle and ended,
all 0 where the health lists none on it, or null when the mycelium's
health wasn't read), `network` (a place for each device the network
names for it, whatever the name's case: `by` its band or `wired`, the
`point` it reaches through, `bars`, `room_mbps` in whole Mb/s and the
`device` id; null when the network wasn't read), `code` (repositories,
checkouts, trees, checkouts behind and open changes, for this machine
only, since repos reads only its own; null for another), `figures` as
the node says them, bytes to the gigabyte and `cpu_busy` to the core
(a share in steps of one core, of a tenth on a machine of ten cores
or fewer, and of 1,024 at the finest, whatever count of cores a
machine says), so a record moves only when what it says moves, with
`costs_money`, true where the machine declares that it costs money, as
the cloud's do, false where it declares that it doesn't, and null where
it declares neither, `lent`, true where the node reached it as a worker
or it declares a cost or a time it leaves, as the launcher and cadence
read it, false where its entry says none of the three and can say so,
and null where it can't: one out of reach or stopped that no link has
spoken of since the node began, whose mark of a worker went with the
node's memory, and `cells_at_most`, the sessions it declares it holds at
most, or null where it declares none and takes any number, and `acts`, the
launcher `link` and the `commands`, or null for a name mycelium-link
wouldn't take;
empty for the other parts, for now) and `deeper`: the `command` that says more, the
`site` (from the local sites' root, at <http://sites.localhost:8484/>) and
where it is in the `launcher`.

It's small, a few kilobytes, so read it whole, or just the parts:

```sh
system status --json | jq -c '{health, parts: [.parts[] | {part, health, says}]}'
```

## How Each Part Is Judged

- **Machines.** One out of reach, or with a nearly or critically full
  disk, is bad. One on battery at 20% or less off the charger is worth
  a look, and so is this machine for a day
  after a boot whose firmware kept an error from before it, as an abrupt
  reset leaves ("booted 3 hours ago after a firmware error"), read from
  the kernel's count in this boot's journal and the uptime. Being short
  of room (memory, processor, disk time) is said but never worth a look:
  agents' builds hold the processor nearly all day, which the person
  can't act on, and memory waits for a day measured to tell a held shortage from a spike.
  A filling disk is said but never worth a look either: the disk guard
  calls a disk filling under a quarter free and takes back what
  regenerates by itself, so only a nearly full one is the person's.
  Each machine's record carries its own `side`, worded for a row ("nearly
  full disk, 40 GB free"), its worst first, and `looks`, every look in
  it in the same order, each an object with its own `health` (the
  machine's is the worst of them), its `side` words and `matters`, a
  sentence saying why it matters to the person; the side is cut to
  three for a line, and the looks keep them all. Another
  machine whose own health says its code is failing is bad, and one
  whose code wants a look is worth a look; its node carries that word
  in its machine record. Only code is taken from it, since the network,
  machines and mycelium are the same whole read from every machine.
  The machine `system` runs on also says its hypha backup once the time
  it last backed up (its time file, `quest-backup/landed` under the
  state home, epoch seconds) is over 2 hours old, worth a look, or 7
  whole hours or more, bad, said in whole hours. A time file that can't
  be read, says no time (0 or less included), or says one more than a
  minute ahead of the clock is worth a look, so a broken writer isn't
  quiet; no file says nothing, as on a machine keeping no backup, and so
  does a backup that has never pushed anything. Only that machine's
  backup is read, since the file is its own; from another machine it
  says nothing of it. When the machines can't be
  read, the machines part says a late backup itself. The backup runs
  hourly and catches up on waking, so a laptop waking from a night reads
  late for the minute or two that run takes.
- **Builders,** in the machines part after them, as `mycelium machines`
  says them on its second line. Only one that should take builds and
  can't is worth a look: one not answering, or one running that
  nix-offload has left out, its proofs failing or its store full. One
  resting until its lender runs it, one not heard from (as one behind a
  jump host left undialled) and one whose last proof failed are said,
  never worth a look. What the part holds counts them after the
  machines ("2 machines and 1 builder"); "ready" counts only machines.
- **Mycelium.** A link that isn't up is bad. A session whose process is
  gone is an agent's leftover, said in what the part holds ("3 sessions
  gone") and never worth a look.
- **Network.** A source that isn't answering is bad. Any other concern the
  network names, but its ceiling, is worth a look.
- **Code.** Good whenever `repos` answers. A tree git still lists whose
  folder is gone is an agent's leftover, which the work tool's tidy
  clears and the person can't act on from the code, so it is said in
  what the part holds ("3 with their folders gone") and is never worth
  a look.

## Answering

Answer in words, short, worst first, as the person would scan it:

1. The whole in one sentence: what's bad, then what's worth a look, or
   that every part is good.
2. Each part that isn't good, with what it `says`.
3. Where to go deeper, only for what he'd act on: the part's `command`
   to run, or its site, or a thing's `address` under the sites' root. Use
   the address as given; never build one by hand.

Then go deeper with the part's own command or skill, never by reading its
sources: `mycelium` for the machines and the sessions, `net` for the
network, `repos` for the code. A part that's unread says why in `says`;
pass that on rather than guessing at the part.
