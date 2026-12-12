# A Join's Parts, a File Each

`../rejoin.rs` holds the command `mycelium rejoin`: the loop that
joins a session, tries again where its link drops and waits where
its session went, the `Joining` it is tested through, the window
that stays on a join that ended, and the tests that stand in no
part's own file. Its parts that stand by themselves are here, a file
each, so that file grows no further:

- `carries.rs`: what this machine's node says of a carry that takes
  a join's session away from the machine it is joined on: which
  carry is the newest, where the carries lead the session, and the
  lines a window that waits on one says.
- `driven.rs`: a join run from a terminal here as the loop drives
  it: what `Over` answers each thing `Joining` asks, the sessions
  its node lists for it, and how far it takes the words its node
  says reach its session.
- `hung.rs`: a join whose own terminal hangs up: how its going is
  heard, once and on no clock, and how what the join started is
  ended with it, or let go for another reason.
- `keys.rs`: the keys a person types at a window that hears them:
  each byte read as its terminal hands it over, plain or spelt out
  after an escape, and what such a key closes a window that stays
  on a join that ended with. What one closes a window that waits
  on a carry with is `waited.rs`'s.
- `listed.rs`: what this machine's node lists of the session a join
  joins: the seat a waiting join follows, where it moved, the watch
  of the node that says so, and the words that reach it now.
- `lost.rs`: the one line a join keeps of a link that is down:
  when it was lost and the tries since, kept alone at the window's
  top.
- `over.rs`: a join run from a terminal here (`Over`): the words it
  runs, the window it waits for where it is a hold's own program,
  how it follows its session where this machine's node says it
  moved, and how it outwaits a carry that took its session away.
- `terminal.rs`: the modes of the terminal a join reads: kept as
  the command begins, set so keys come as typed where a hold's own
  program hears keys and where a window waits on a carry, and put
  back as each try begins and as the command ends. A join that is
  killed puts nothing back.
- `told.rs`: this machine's node told which window a join is in,
  for as long as the word is kept.
- `waited.rs`: a wait at a window that waits on a carry: what ends
  it before what was waited for comes, and what the command ends
  with where a key or a hang-up did.
- `windows.rs`: the terminals joined to the hold a join is the
  program of, and what such a join keeps while none is joined.

`keys.rs` holds its own cases at its foot, and `carries.rs` all of
its own but one. The rest are in `../rejoin.rs`: the loop's, those
of every other part, and that one of `carries.rs`, of the account
whose word of a carry moves a window. They reach a part by the names
`../rejoin.rs` hands on and, where it hands none on, by the part's
own path.
