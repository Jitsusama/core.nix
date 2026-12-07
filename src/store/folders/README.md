# The Folders Store, by Part

What `../folders.rs` keeps apart from itself, each a module of it:

- `laid.rs`: messages where another account may write in `messages/`.
  What the node's account put is read from its own copy; a file with
  no copy is judged once, taken by a message's mark where it is the
  account's own and, another account's, only as a session held here
  that says no more than a worker's session may. What is refused is
  remembered up to a bound, and the copies go with their messages.
  Its own parts are in `laid/`, whose note says each.
- `rows.rs`: the machine rows of the claims folder, kept between asks.
  The names are listed again only where the folder's stamp moved, and
  a row is opened again only where its file's did; either is read
  again where it was read too soon after a change to be sure of. The node's marks are
  laid on what is answered, never on what is kept.
