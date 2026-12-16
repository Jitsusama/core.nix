# A Session's Entries Over a Link, Their Cases Kept Apart

What `../entries.rs` keeps apart from itself, each a module of it:

- `as_session.rs`: a session's asks counted apart from the machine's.
  With two of the machine's reads being answered over a link, two a
  session asks are put to the node beside them, and a third of either
  kind is refused at once in its own kind's words; so with eight
  follows of each, and the ninth.
- `looser.rs`: a session's ask said to run looser than strictly
  fenced. The answering end puts the word to its node beside the
  session it is said of, leaves the key out where the frame says
  nothing or no, and hands on nothing of it where no session asks;
  the asking end says it only of a session its node judged so; and
  what a node hands a link that runs apart keeps it, the key left
  out where it isn't so.
