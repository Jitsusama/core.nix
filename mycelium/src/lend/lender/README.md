# The Lender

The lend's end on the machine lending: each model call a machine it made
asks of it, judged, carried to this machine's model relay with the key
added here, and its answer streamed back as it comes. `mod.rs` says the
rules whole in its opening note.

`mod.rs` holds the lender itself: what it is made of, the bounds and
records its files share, how one reading a lend file is made, and the
file helpers the rest share.

## What Each File Holds

A lend from the ask to its end, in the order it goes:

- `answering.rs`: a lend answered. It is taken in a task of its own for
  the machine that asked or a worker beside it, counted in its day,
  carried, charged as it ended and said in one line of the log.
- `named.rs`: which lend of a lend file is a machine's own.
- `cuts.rs`: the machines the lend is cut off from, read at every ask,
  and the making and lifting of a cut.
- `day.rs`: a machine's day, the tally its lends are counted in, and
  what one more request is weighed against.
- `allowed.rs`: what a machine may ask of its lend, judged before
  anything is sent: the path, the body, the model and what it may spend.
- `spend.rs`: each model's price, the most a request may cost and what
  its answer says it used; and spend-watch's word on a budget.
- `relay.rs`: a lend as it crosses to its budget's upstream and comes
  back, its answer's head and body streamed to the borrower.
- `refusal.rs`: a refusal as it is said to the borrower, and the
  difference it is counted as where it is one (`../../unlike.rs`).
- `drain.rs`: the lends in flight, counted so the node's stop lets each
  end before the node does.

What the lender reads and keeps:

- `written.rs`: the sealed lend file read, and what a lender was handed
  read as a lend.
- `kept.rs`: what a lender was handed, kept through its node's start.

A lend handed to this machine by the one that made it:

- `handed.rs`: a lender of what it is handed made, how it sees the
  machine that handed it its lend, and the taking of a hand.
- `held.rs`: what it was handed, held: how long that stands with a
  link to the machine that handed it and with none, and its ending.
- `past.rs`: the lends made of it past the time it stands with a link,
  counted and said in the log every so often.

What the lender hands the machines it lends to, and says of itself:

- `looked.rs`: one look at what a lender hands one machine, its cuts and
  its lend file read once.
- `feeds.rs`: the tokens a lender feeds the workers it hands to, each
  minted here and held while it stands.
- `fed.rs`: those tokens as a worker's node writes them where its
  programs read them, a folder for each feed named and one for every
  other, and takes away only what it wrote.
- `passes_on.rs`: which machines a lender says it would feed, and what
  a worker it fed passes on to a machine beside it until that machine's
  own lender hands.
- `noted.rs`: why each machine was last said to be handed nothing, so
  the log says a reason once.
- `health.rs`: how the lend stands, for the node's `health`.

## Tests

`tests.rs` holds the lender's cases and the helpers they share, and
`tests/` its cases by area; `tests/README.md` says which file holds
what.
