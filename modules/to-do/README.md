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

`far` is true on the record of a to-do a session on another machine
said, whoever that is, and on no record of the folder's.

`of` is who says a to-do: the address its session goes by, a slash, and
the name the session says of itself, as `SKIFF1/s-skiff`. Both are the
session's own words as the node hands them on, so `of` tells apart
sessions that say different ones and no more: one that says another's
address and name is read as that one. A record that says it is of a
to-do a session on another machine said, and each of its acts' asks says
the same `of`, beside `said`: what its row shows as the record is told,
the count of this saying and then what the to-do says. A surface sends
`said` back as it was given and reads nothing in it.

A record without `of` is the folder's own. Where a session gives no
address of an address's shape (at most twelve letters and digits, which
a session that goes by its id alone doesn't give) or no name, that half
of `of` is empty, and of its `acts` the record bears the put-off alone:
a done on it could be told to nobody.

## Acts

`{"ask": "act", "act": "done" | "notNow", "item": "<quest>:<id>"}` keeps
Joel's word on a to-do and is answered `{"done": true}` once kept, or an
error ([`src/acts.rs`][acts]).

- With no `of`, the act is on the folder's to-do and is kept in
  `mission/settled.json`, whatever the key is told as at that moment.
  Where a session on another machine says that key just then, the
  journal is told, once a run.
- With `of` and `said`, as the record's ask gives both, the act is on
  the to-do that one says, as it says it now. It is kept in the daemon's
  memory alone, never in a file, until the daemon starts again, and told
  only of that one's to-do and only of that saying of it: its session
  counts each time it says the to-do anew (`item.said`), and one said
  anew waits on him again. A session that gives no count says 0 each
  time, so one it says anew in the same words reads as the saying
  before. A done is told only while the to-do still says the words it
  was given on. Its session is told nothing yet.

An act that can't be kept keeps nothing and is refused, by the first of
these that holds:

1. `unknown-item`: the daemon tells no to-do under the key by now.
2. `bad-ask`, of an act that names `of` or `said`: either is missing,
   empty or no text. No press mends it: what sends an act sends both as
   the record gives them. The journal is told of the first in a run.
3. `changed`, of an act with `of`: another says the to-do under the key
   by now, the folder among them, or its row shows another saying or
   other words than the act names. The act is asked again from the row
   as it reads now, where that row still offers it.
4. `refused`, of an act with no `of`: the daemon was given no file to
   keep his word in.
5. `bad-act`: the act is neither `done` nor `notNow`, or is a `done` on
   a to-do whose `of` has an empty half.
6. `refused`, of an act with no `of`: `settled.json` holds no object, or
   couldn't be read or written, the latter two in the system's words.

`{"ask": "settle-look", "look", "state", "how"}` keeps his word on a
look in the look's own file, answered the same way.

[daemons]: ../../docs/daemons.md
[main]: src/main.rs
[stream]: src/stream.rs
[interface]: src/interface.rs
[far]: src/far.rs
[acts]: src/acts.rs
