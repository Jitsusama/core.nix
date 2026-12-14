# A Record's Parts, a File Each

`../record.rs` holds what a node's records are made of: a session,
what it wants of its person, what its plan is doing, a message, an
event. Its parts that stand by themselves are here, a file each, so
that file grows no further:

- `arrangement.rs`: a person's arrangement with an author on a host,
  as a node keeps it: one repository a record, narrowed to paths or
  whole, to post or to show them first, standing or ended, by its
  person and its host's names whatever their case, with the surface
  it was made at and when, read whole or not at all, and replaced
  only by one made later.
- `bidding.rs`: what a person bids of a post in their name on a
  change, to post, to show them first or to decline, as a node keeps
  it: by its change and its person, with the surface it was made at
  and when, read whole or not at all, and replaced only by one bid
  later.
- `landing.rs`: what a session says it landed, a change merged, an
  item of its plan done, an approving review it posted on another's
  change or what else it posted on one, as its record keeps it.
- `letters.rs`: the bound a part holds a word it keys or keeps by,
  in letters: one empty or past it is refused, and none is cut.
- `stuck.rs`: that a session is stuck, as its record says it: why,
  in one of a closed set of words, since when, whose word it is and
  what it is stuck on. A node lays it on the record of a session it
  finds so; it is no field of a session, so neither an answer that
  lists sessions nor a link's frames carry it.
- `want.rs`: what a session waits on its person for, as its presence
  says it: the want, its id and its marks, and what its ask may be
  answered by, each word past the want's own read leniently and held
  to its bound.
- `tests/`: the cases of these parts, a file each.
