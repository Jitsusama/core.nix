# The Lend

A model call one machine lends another: the borrower's pi asks as it
would ask a model's relay, and the lender makes the call with its own
credentials, which never leave it. Each lend crosses the link both
machines' nodes already share. `mod.rs` says what a lend is on the
wire and what a lender hands a machine it made in place of lending
across the link.

## What Each Folder Holds

- `serve/`: the lend's end on a machine borrowing it. It takes pi's
  model requests on a Unix socket, hands each to this machine's node
  as a lend and streams the answer back to pi.
- `lender/`: the lend's end on the machine lending. Each request is
  judged, counted against its machine's day, carried to this machine's
  model relay with the key added, and said in one line of the log. Its
  own note names each file.
- `forge/`: a lend's other upstream, the branches a machine lending
  pushes for the machines it made, each commit signed there. It holds
  the borrower's push, the lender's taking of it, and what both share.

## Tests

Each folder keeps its own: `serve/tests.rs`, `forge/tests.rs`, and
`lender/tests.rs` with the folder `lender/tests/` beside it.
`tests.rs` here holds how what a lender hands a machine it made is
read off the wire: its lend as the map its lender wrote. It holds,
too, the line a lend is asked of a node by and the line of each piece
of its answer to their letters, since a `lend serve` and the node it
asks may be of two builds.
