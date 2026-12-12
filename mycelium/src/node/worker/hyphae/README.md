# A Quest Read's Parts

What `../hyphae.rs` keeps apart from itself:

- `machines.rs`: the asks a quest's read makes of other machines
  over this node's links. The machine a node hangs from, where it
  hangs from one, and the machines beside it: in what order and for
  how long each is asked, whose answer is taken, and what a refusal
  says where none answers. It looks at no store and at no record of
  what a room was given; which machines a record names is
  `../hyphae.rs`'s to find.
