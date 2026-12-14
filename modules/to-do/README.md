# The To-Do Daemon

What only Joel can do, held ready for the shell: a Rust program, `to-do`,
that reads the to-dos each session wrote to `mission/waiting`, finds one
done or ready by itself by running its check and hearing its signal, and
answers over `$XDG_RUNTIME_DIR/daemons/to-do.sock` in version 1 of the
shell's [daemon interface][daemons]. [`src/main.rs`][main] says what it
reads and when, [`src/stream.rs`][stream] what each record holds, and
[`src/interface.rs`][interface] its kinds and its two asks of its own.

Given a mycelium node's socket (`--node`), it also lists the to-dos that
sessions on other machines say of themselves, beside this machine's
([`src/far.rs`][far]). A key the folder says stays the folder's.

## Records

A to-do's record is `to-do:<quest>:<id>`, with `item`, `verdict`, `joel`,
`state` and `order` as [`src/stream.rs`][stream] says them. Given the
launcher's words it carries `acts` too, each with the ask that does it.

`of` is who says a to-do: the address its session goes by, a slash, and
the name the session says of itself, as `SKIFF1/s-skiff`. Both are the
session's own words as the node hands them on, so `of` tells apart
sessions that say different ones and no more: one that says another's
address and name is read as that one. A record that says it is of a
to-do a session on another machine said, and each of its acts' asks says
the same `of`. A record without it is the folder's own, and so is an ask
without it; an ask whose `of` is empty or no text is refused `changed`.

## Acts

`{"ask": "act", "act": "done" | "notNow", "item": "<quest>:<id>"}` keeps
Joel's word on a to-do and is answered `{"done": true}` once kept, or an
error ([`src/acts.rs`][acts]).

- With no `of`, the act is on the folder's to-do and is kept in
  `mission/settled.json`, whatever the key is told as at that moment.
- With `of`, the act is on the to-do that one says. It is kept in the
  daemon's memory alone, never in a file, and told only of that one's
  to-do, until the daemon starts again. Its session is told nothing yet.
- `changed` refuses an act whose `of` is no longer who says the to-do
  under its key, as when the folder took the key since the row was drawn:
  nothing is kept, and the act wants pressing again on the row as it
  reads now.
- `unknown-item` is a key the daemon tells no to-do of, `bad-act` an act
  that is neither, and `refused` nowhere to keep his word or a file
  that couldn't be written, in the system's words.

`{"ask": "settle-look", "look", "state", "how"}` keeps his word on a
look in the look's own file, answered the same way.

[daemons]: ../../docs/daemons.md
[main]: src/main.rs
[stream]: src/stream.rs
[interface]: src/interface.rs
[far]: src/far.rs
[acts]: src/acts.rs
