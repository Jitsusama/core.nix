# Daemons

A daemon here is a Rust program that holds one domain's records ready, such
as the machine's figures, people or open programs, and answers anyone who
asks over a socket. The shell draws from what daemons hold rather than
starting a program to learn something, so a daemon answers from memory and
never makes the launcher wait. This page says the shape every daemon takes,
so `ps`, `systemctl` and the socket all say one name, and every client asks
every daemon the same way.

## The Convention

A daemon for the domain `<name>` keeps six points, which the
`daemons-agree` check ([`tests/rules/daemons-agree.py`][check]) holds:

- **Held:** systemd holds its socket in a socket unit, and hands the daemon
  the listener as it starts (`LISTEN_FDS`). Asking while it starts or
  restarts waits on the socket rather than finding nothing there, and asking
  starts it should it have stopped.
- **Placed:** the socket is `%t/daemons/<name>.sock`, the user's runtime
  folder, where every client looks.
- **Named:** its socket unit, its service and its program are all named
  `<name>`, so `systemctl --user status <name>` and `ps` find it by the word
  its socket says.
- **Fits:** the name is at most 15 characters, all of a program's name that
  `ps -e` shows.
- **Shown:** its command line starts `@<program> <name>`, which systemd
  reads as the program to run and the name to run it by, so `ps -ef` reads
  `<name>` first rather than a store path.
- **Speaks:** it serves through [daemon-serve][serve], the one copy of the
  interface below, so no daemon answers in a dialect of its own.

The machine daemon's units ([`modules/machine/home.nix`][machine]) are the
model for the first four: a socket unit with `SocketMode = "0600"` and
`DirectoryMode = "0700"`, wanted by `sockets.target`, and a service that
`Requires` and comes `After` it, restarted by a switch
(`X-SwitchMethod = "restart"`).

A daemon that answers in a protocol another program defines, as the agent
proxy speaks ssh-agent's to ssh and git, keeps that protocol's ways, and the
check names it as such.

A door for pi's fence, as the clipboard door is to the fence's wl-copy and
wl-paste, answers only the fence's own commands, from a folder of its own
the fence binds in alone: binding `%t/daemons` would hand a fenced command
every daemon there. It's not a store of records the shell draws from, so
the check names it as a door and holds it to none of the points.

One speaks this interface without daemon-serve: pi-verbs, the launcher's AI
actions, is the harness's TypeScript, since the secret scrubber it refuses a
selection with lives there and guards every tool's output too, and a copy in
Rust would drift from it. It keeps the other five points, and the check
names it with that reason.

## The Interface

Version 1, one JSON object a line in UTF-8, either side writing at any time.
Every ask carries an `id`, which each answer to it repeats. An ask runs to at
most 16 MiB: a connection whose line runs past that unended is hung up on.

- `hello` answers the version, the domain and its state.
- `get` with `keys` answers the record held for each key.
- `list` with a `kind` answers every record of that kind.
- `watch` with a `kind`, and `keys` or a `place` to narrow it, answers the
  records whole, then tells only what changed, by key, and the keys that
  went. An `every` paces it, telling what moved at most once a pace. A
  `limit` asks it to keep the watch told of only that many of the kind's
  records, the first in the order it lists them, as the mycelium node's
  watch does; a daemon that doesn't know it passes over it and tells
  every record.
  `unwatch` ends it, as closing the socket does.
- `health` answers the daemon's state, and each of its sources' state with
  its reason, where every other line says the state's word alone.
- `settings`, for a daemon whose rows are made of something the shell
  knows, as Programs' are of the hidden programs Joel lists and Capture's
  of the folders shots land in: each field named replaces the one before
  and is held until the next, and it answers every setting held. The shell
  says it before its watch and again as it changes. It's the daemon's, not
  a watch's, so every watch is told the same rows; with two watchers, the
  last to say a field wins it for both.

A record is `{"key": "<kind>:<id>", "kind": ..., ...}`: an identity key, and
each field as the [glossary][glossary] names it. Records hold facts, never
the words the shell draws them in. An ask the daemon doesn't know answers
`{"id": ..., "error": {"code": "unknown-ask", ...}}`, and a kind it doesn't
hold `unknown-kind`. The shell's side is [`Daemon.qml`][client]; a daemon
that follows another's records uses daemon-serve's `watch` module, and a
program asking one uses [daemon-client][daemon-client]. The sites' server
([local-sites][local-sites]) is a client too: it bridges a page's feed to
a daemon's socket, holding one watch for each kind pages are reading until
none is, and passes on reads, records trimmed to the kinds and fields its
feed declares and the daemon's health as it gives it. It asks one thing
more, and only for a page it served under its acting name, where it serves
no document a session wrote: a `steer` of the node, which it writes itself,
from Joel, out of an act the feed names, the session's address and a talk's
words, so a page says nothing else of it. Its own `hello` to a page says
which acts that page may ask now, as `acts`, an empty list where it may ask
none, and, to a page barred only by the name it was served under, the origin
that may, as `acting`, and it keeps a line of every act asked, taken or
not. That keeps a document, and a page
elsewhere, from acting through Joel's browser. A process on the machine that
reaches the server's port can say any origin, so where the server's config
names a folder for a word (`proof`) it takes an act only from a browser
proven as Joel's: one whose cookie `proven` holds that word, given it at
`/proven` for a ticket the server's own prover laid in that folder within
the last minute, once. To a page on the acting name whose browser holds no
such cookie its `hello` says no act and, as `prove`, the link
`sites-prove:`, which the page follows so the desktop runs the prover.
`prove` is left out of every other `hello`: to a proven browser, to a page
on a plain name, on a feed that names no act and on a server told no
folder. An act is then as closed as that folder and the browser's own store
are.

A daemon that reads only what's asked for, as Programs makes a preview
once it's got, hands daemon-serve a `fresh` that reads what each get, list
or watch names before it's answered, and hands what it read on like any
other change, so no answer says what a watch wasn't told. What a watch
reads only after its answer, as Programs reads Chrome's session for its
tabs, it starts from `begun`, which daemon-serve calls once the watch is
held, so a read that asks whether it's watched finds it. What else it
counts joins health through `health_too`, never in place of daemon-serve's
own fields, which the check reads alike for every daemon.

## When a Daemon Doesn't Agree Yet

Those that broke a point before the check wait in
[`tests/rules/daemons-agree-waiting/`][waiting], each with the points it
still breaks. The list only shrinks: a daemon that keeps a point takes it
off, and a new daemon keeps every point from its first commit.

[check]: ../tests/rules/daemons-agree.py
[serve]: ../modules/daemon-serve/src/lib.rs
[machine]: ../modules/machine/home.nix
[glossary]: glossary.md
[client]: ../modules/quickshell/Daemon.qml
[daemon-client]: ../modules/daemon-client/Cargo.toml
[local-sites]: ../modules/local-sites/AGENTS.md
[waiting]: ../tests/rules/daemons-agree-waiting/
