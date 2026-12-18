# The Link Between Two Machines

A link is one connection between two machines' nodes. This folder
holds all that one end of it does: dialling the other machine, opening
the link, holding the other end to its name, and each thing that
crosses.

`mod.rs` holds a link's end: the loop that hears and says its frames,
and what it keeps of the other machine. It is far too long, and is
being cut by the map below, a concern a head.

## The Map

A folder holds one concern whole: its rules, the end's part in them
and their tests. The third column names the files here that move into
it, and the fourth what comes out of `mod.rs`, by the names of its
largest pieces.

| Folder | What it holds | Files that move in | Out of `mod.rs` |
| --- | --- | --- | --- |
| `end/` | An end's state, the loop that runs it and its beats: a look, a keep, a catch-up, leaving; and the taking of a frame heard | `leaving.rs` | `End`, `run_paced`, `keep`, `look`, `catch_up`, `take_as_weighed`, `refused_of_worker` |
| `frames/` | The frames a link says: their kinds, reading and writing them, the order waiting ones are heard in, which cross to the machine that keeps copies, and what is counted of them | none | `Frame`, `read_frames`, `send`, `pull`, `heard_ahead` |
| `opening/` | A link's first lines: the hello, who is let in, and a newer link taking an older one's place | `membership.rs`, `line.rs`, `takeover.rs`, `before_it_stood.rs` | `greet`, `hello`, `let_in` |
| `named/` | What holds the other end to its name, and which machine made which | `reached.rs`, `dialled.rs` | `pinned`, `known_as`, `bear_out`, `judge_again`, `weighed` |
| `ways/` | What a link does with the ways a node keeps to machines like its own | `ways_passed.rs` | `ways_of`, `say_ways`, `hear_ways` |
| `dialling/` | How, when and whether another machine is dialled | `dial.rs`, `dial/`, `discovery.rs`, `discovery/`, `budget.rs`, `refused.rs`, `at_rest.rs`, `aside.rs`, `moved.rs`, `successor.rs` | none |
| `machines/` | What each machine declares and is: measured, said, kept, and whose links stand | `build_said.rs`, `declared_heard.rs`, `here_watch.rs`, `lacks_watch.rs`, `told_few.rs` | `Homed`, `keep_machine`, `say_machine`, `relink` |
| `presence/heard/` | What is kept of the other end's sessions | `before.rs`, `twice.rs`, `shown.rs`, `other_words.rs`, `said_again.rs` | `hear_presence`, `names_back`, `put_unkept`, `settle_left` |
| `presence/told/` | What is told of this machine's sessions | `paced.rs`, `stubs.rs` | `send_presence`, `fewer`, `retell` |
| `messages/heard/` | The messages the other end sends | `waiting.rs`, `last_words.rs`, `filed.rs`, `late.rs`, `set_aside.rs`, `said_together.rs` | `hear_message`, `message_refused`, `take_waiting`, `tell_refused` |
| `messages/sent/` | The messages sent and those held back | `usable.rs`, `ahead.rs`, `fared.rs` | `send_messages`, `HeldBack`, `take_have`, `read_its_own_back` |
| `asks/` | What one machine's node asks of another's over a link, both halves, a file or a folder for each thing asked: starts, runs, carries, lends, builds, quests, senses and talks | `starts.rs`, `carried.rs`, `node_away.rs`, `steers.rs`, `runs.rs`, `entries.rs`, `hands.rs`, `secret.rs`, `stands.rs`, `unbegun.rs`, `weigh.rs`, `said_refused.rs`, `settle.rs`, `settle/`, `stops.rs`, `starts_of.rs`, `brake.rs`, `beside.rs`, `stood.rs`, `too_old.rs`, `hyphae.rs`, `stand_in.rs` | `ask`, `Handing`, `answer_arrival`, `Runs`, `take_build`, `senses_here`, `follow_again` |
| `sending/` | What waits to be written and the pace it goes at, a share's files among it | `outbox.rs`, `share_pace.rs` | `share`, `exchange_with`, `hand_over` |
| `tests/` | The cases of `mod.rs`, until each moves beside what it holds | none | its `mod tests` |

## How a Piece Moves

Each move is a head of its own that moves items between files and
changes no token of any. New in such a head are only these: a `mod`
line; `use` lines; a word of visibility on what the file a piece left
still names; the new file's opening comment; the `impl` block an
end's methods stand in; a folder's note; and what rustfmt lays anew
of a line a word of visibility made too long. A file its tests keep
past the bar leaves them in a file of their own, in a folder of its
name: each case as it stood less the module's indent, and what
rustfmt lays anew of a line the lesser indent lets fit. A line a
`\` carries a string onto is set in anew with the rest:
`scripts/red-first.sh` reads a carried string by its value, as Rust
does, so one set in or wrapped anew is the same string, whether or not
a line of it holds `//`. A raw string it keeps as written, a quote in
it and all, and so a plain string written over lines with no `\`,
since the blanks a line of either opens with are the string's own: one
set in anew reads as added. Code laid again after a raw string that
holds a quote reads as the same code.

A folder's module is the file of its name beside it, as `ways.rs` is
for `ways/`, and a file that has a folder of its own, as `hands.rs`
has `hands/`, moves with it. One kind of folder departs from it:
where files of `tests/` are folded into a folder to keep `tests/`
within the forty entries a folder may hold, the folder's module is
its own `mod.rs`, since a file beside it would be the entry the fold
saved.

A piece has moved once its file stands in its folder and the folder's
note names it. What else a move must see to:

- A file that holds a case may move: the proof for moved cases is
  main, where `scripts/red-first.sh` reads a case that only changed
  file as moved and `scripts/writers-gate.sh` holds that a test of
  its name passed where the tests ran.
- A case of `mod.rs` reaches a moved item through its `use super::*`
  only while `mod.rs` itself still names the item: the head greps
  the cases for each name it moves, and gives their own `use` block
  what they alone name.
- A doc's link that named a module of `mod.rs` no longer resolves
  from the new file, and nothing the gate runs says so: the head gives
  the link its full path at the doc's end, in a commit of its own. A
  link left behind in `mod.rs` to a name that moved, and that `mod.rs`
  no longer names in a `use`, is given its path the same way.
- Cases of `tests/sources/` open `dial.rs`, `frames/copies.rs`,
  `frames/kinds.rs`, `hyphae.rs`, `hyphae/counted.rs` and `mod.rs` by
  path, and fail when one is gone: the head that moves one, or moves
  out of `mod.rs` what a case there reads it for, renames it there.
  Cases there that count where a word is written name
  `node_away.rs`, `asks/carries.rs` and `mod.rs` by path as well, and
  fail when what they count moves to another file.
  One case reads every file under this folder but its tests, so a
  piece is held to `said!` wherever it moves.
- Comments and notes name files here by path too, in
  `tests/sources/`, `RETRIES.md` and the node's tests, and nothing
  fails when one goes stale: the head that moves a file greps the
  tree for its old path and renames each.
- Nothing the tree runs holds a move to its rule, so the head's
  description carries the proof: the added and the removed lines of
  its Rust diff, each sorted with its leading blanks out, and of
  them every line that is new, said by its kind.
- A file on `nix/long-files-waiting.txt`, or one with a count in
  `nix/suppressions-waiting.txt`, can't move as it is: each list is
  keyed by path and only shrinks. It is brought under the bar first.

Many entries because the map above is still being moved into: each
head takes one concern out to its folder, and this sentence goes with
the head that leaves forty entries or fewer.
