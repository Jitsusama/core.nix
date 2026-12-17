# The Lender's Tests, by Area

The lender's tests past those in `../tests.rs`, one file to an area, each
a module of `tests.rs` that shares its helpers:

- `asked_again.rs`: a lend its relay answers 421, asked once more on a
  fresh connection before any of its answer reaches the borrower, and
  counted and charged as one lend.
- `draining.rs`: the node's stop and the lends in flight. None is taken
  once it has begun, each in flight runs to its end, and what is left at
  the bound, or at a second stop, is cut and says so.
- `families.rs`: what a model's lend takes and counts of each family of
  models. A messages request, a chat completion's and a responses
  request each name their most tokens, end their stream and count their
  cache's tokens in their own way, and each is settled to what its
  answer says it used, never under it.
- `families/`: its tests past those, one file to an area.
- `feeding.rs`: the tokens fed beside a lend. Each is minted when none is
  held or the one held runs short, fed only while its own `exp` says it
  stands, and written on a worker for its folder's group alone.
- `feeding/`: its tests past those, one file to an area.
- `kept.rs`: what a lender was handed, held again by the lender its node
  makes as it starts. It is kept in one file of the login's runtime
  folder, only where that folder is kept in memory, and one that fails
  a check is removed unread. Linux alone, where a folder says so.
- `moved_onto.rs`: that a feed's name is only ever moved onto as each
  token comes, by what a watch of its folder says, and that the watch
  says each thing the name is never to meet. Linux alone.
- `noting.rs`: the reasons a lender notes of the machines it hands
  nothing. One noted again in the same words is ended by what was said
  of it last.
- `refused.rs`: a lend's refusal as its borrower hears it, read by
  every test that asks for one, and which refusals are counted as a
  difference between a machine lent to and one made for the person.
  One made of what the borrower may ask is counted as it is said, by
  what it is, and one past its day each time; a fault, a request no
  upstream would take and a refusal left unsaid for another lender
  are not.
- `spending.rs`: what a model's lend may spend. The machine's cap holds
  through what each request reserves before it is sent, and each request
  is settled to what its answer says it used. Spend-watch's word on the
  budget it spends is tested here too.
