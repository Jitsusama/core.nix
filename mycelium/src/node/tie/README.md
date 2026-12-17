# The Ties of Talk, in Parts

What `mod.rs` keeps apart from itself: it folds the day's messages
into the talk between cells and makes its records.

- `folded.rs`: the fold a node keeps, handed to every ask while it
  says what a fold of the day would, and what a fold is made of as a
  node holds it.
- `standing.rs`: a fold's talk kept once its records are made, which
  hears each message that comes after the last one folded, and says
  when the day must be folded again.
- `named.rs`: the node as a fold reads it: its messages, what its
  arrivals brought, and the ties it says of the fold it keeps.
- `names.rs`: the names every cell goes by as the ties name it, made
  of every session and kept until a session comes, goes or moves a
  word that bears a name, or one arrives.
- `spans.rs`: the day's talk by ten-minute spans (`talked`), folded
  of the same talk and of what waits when a node is asked, and kept
  by nothing.
- `tests.rs`: what the talk and its records say of messages.
