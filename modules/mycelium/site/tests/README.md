# The Mycelium Map's Tests

`model.test.ts` proves the map is made right from the node's records, `builders.test.ts`
that the builders are read from their own records and never as cells, `basins.test.ts`
that a basin's machines are drawn as one stand, `fed.test.ts` what the map keeps of
a receptor feeding a cell something, and for how long, `woven.test.ts` how a network of
ties is kept and which of its ties join its cells, `lineage.test.ts` who started
each cell and what it split from, `weave.test.ts` which cell each stands by
and that it keeps standing there while who talks most shifts,
`asked.test.ts` that a cell stands by the cell its start said asked for it
where that unseats no other cell, `found.test.ts` that who a cell's
node found asking is kept apart from that and hangs no cell,
`windows.test.ts` that a window is told lost only of a cell that had a
terminal joined, and no count as not known, `sow.test.ts`
that a word heard late seats each cell as one heard at once does, and that
no other reading moves a seated cell, `groups.test.ts` where a cell in no
network is drawn, `names.test.ts` what each cell is called,
`branches.test.ts` which network grows out of which, `reach.test.ts` how
the map judges whether it reaches every cell, and
`keys.test.ts` what each key asks, `outline.test.ts` what hangs from what in the
tree beside the map and where its keys go, `words.test.ts` what each cell,
network and machine is in words, `labels.test.ts` that no two networks'
labels read alike on the map nor run past its room, `when.test.ts` how the drawer says a time
against the reading's own, `health.test.ts` how each cell and machine stands
and why, `doing.test.ts` what each is doing and how much of the talk asked
something, `spend.test.ts` what each spent today and how the drawer lists it,
`waits.test.ts` what waits on each cell and what holds stand, `lines.test.ts`
how wide a line is drawn at each zoom, `strands.test.ts` which talk gathers
into one strand between two grounds and how wide it is drawn,
`motion.test.ts` how the map's motion is timed, `layout.test.ts` where
everything stands and that it stays there,
`canvas.test.ts` what the ground layer says and which line a pointer touches,
`shape.test.ts` when a reading draws the whole map again, and `sprout.test.ts`
the link new work hands the Launcher and the cell and machine its line offers,
judging addresses by `addresses.txt` and machines' names by `machines.txt`,
`return.test.ts` what Return on that line comes to, and
`acts.test.ts` what a cell's drawer offers, going to it first, and its question
said whole; all thirty-three run as the site builds (`mycelium-site-holds`).
`map-reads-live-test.py` proves the built page reads live through the sites' server in Chromium, from
the realm in `node.json`, with a key of each kind pressed and the map's own
page checks in `site-checks.js` (`mycelium-site-reads-live`).

Many entries because each module of the map has a test file of its own,
named for it, and the two tests that read the page live sit beside them
with the cases they read.

## The Address Cases

A session's address on the mesh is 1 to 12 capital letters and digits, in
ASCII. `addresses.txt` holds what is one and what isn't, a case a line: `is` or
`not`, a space, then the text to the end of the line, spaces and all, with
`not` alone the empty text. A line opening with `#` is a note. In the text,
`\u{HEX}` is the character with that code, written as 1 to 6 capital hex
digits naming a character (never a surrogate, D800 to DFFF), so a case can
hold a tab, a line break, a backslash (`\u{5C}`) or a space at its end where
it can be seen. Any other backslash, or a carriage return anywhere, fails
each test reading it, and each reader has a case seeing it refuse them.

Three copies of the rule read it in their tests, so none drifts from the
others unseen: the map's `isAddress` (`../sprout.ts`), the notices daemon's
`address_shaped` (`modules/notices/src/notice.rs`) and mycelium-link's
`addressed` (`modules/quickshell/mycelium-link/src/main.rs`). The two Rust
copies share one reader of it, `addresses.rs` beside it, which their tests
take in with `include!`. It holds the bare rule alone, never the `@machine`
and `#anchor` a whole cell link adds.

Other copies don't read it yet. A grep under `modules/` for the `[A-Z0-9]`
patterns and `is_ascii_uppercase` found these, so there may be more:

- The same rule: the sites' kit (`modules/local-sites/kit/cell.ts`), and the
  launcher's Start New Work (`modules/quickshell/launcher/Sprouting.js`) and
  Explain It (`modules/quickshell/launcher/Explaining.js`, which upper-cases
  first).
- Looser, any length: For You's reader of the notices daemon's cell links
  (`modules/quickshell/launcher/ForYouCells.js`, which takes either case and
  upper-cases it), session rows (`modules/quickshell/launcher/SessionRow.js`),
  places (`modules/quickshell/Places.js`), the sessions list's orchestrator
  and workspace (`modules/quickshell/Sessions.qml`), and cadence's sender of a
  hold (`modules/cadence/src/watch/held.rs`, after trimming and dropping an
  `@`).
- Stricter, exactly 6: rhythm's reading of a session's message
  (`modules/rhythm/src/seed.rs`), so a message from a shorter or longer
  address counts there as typed by Joel; and nix-offload's gate
  (`plain_session` in `modules/nix-offload/offload/src/gate.rs`), which
  refuses a gate request, and `nix-offload ask --session`, from any other
  length as no mesh address.

Outside this tree, the harness that sends the addresses and mycelium hold
copies too.

Three builds read this file. The notices daemon and mycelium-link hold it in
their source, and only graphical NixOS machines build them; the map site
builds this whole folder and runs these tests, on any machine with local
sites in a realm. So editing the file, its notes included, rebuilds all
three, and the next switch restarts the notices daemon, which is safe since
the bus holds notices meanwhile. A bad line fails all three, so those
machines' switches fail until it is reverted. The notes kept in this README
spare the two Rust packages a rebuild, though not the map site.

## The Machine Cases

A machine's name, as a link may carry one, is up to 64 ASCII letters,
digits, dots, hyphens and underscores, a letter or a digit first, so `qs`
never takes it for a flag. `machines.txt` holds what is one and what isn't,
written and read as the address cases are. `cloud` is one, though the map
and the Launcher read it as any of the cloud's machines.

The same rule names a network, and a cell link's `@machine`. Two copies
read it in their tests: the sites' kit's `isNamed`
(`modules/local-sites/kit/cell.ts`), which the map's `isMachine`
(`../sprout.ts`), its network and machine links (`../view.js`) and cell
links all use, tested here through `isMachine`; and mycelium-link's `named`
(`modules/quickshell/mycelium-link/src/main.rs`), which takes in
`cases_in` from `addresses.rs`. The Launcher's reading of a link's `on:`
(`plain` in `modules/quickshell/launcher/Cloud.js`) doesn't read it; it is
looser, taking every name these cases call one and some they don't, such
as `_x` and 200 letters, so it refuses nothing a link carries. The notices
daemon writes a cell link's `@machine` too, by its own `machine_shaped`
(`modules/notices/src/notice.rs`), which doesn't read it either; it is
stricter, a host name's label of 63 at most with no dots, so every machine
it names, mycelium-link takes.

Editing it, its notes included, rebuilds the map site and mycelium-link.
mycelium-link holds it in its source and runs its tests as it builds, and
only graphical NixOS machines build it, so a bad line fails those
machines' switches until it is reverted, as well as the map site's build.
