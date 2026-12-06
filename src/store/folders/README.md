# The Folders Store, by Part

What `../folders.rs` keeps apart from itself, each a module of it:

- `laid.rs`: messages where another account may write in `messages/`.
  What the node's account put is read from its own copy; a file with
  no copy is judged once, taken by a message's mark where it is the
  account's own and, another account's, only as a session held here
  that says no more than a worker's session may. What is refused is
  remembered up to a bound, and the copies go with their messages.
  Its own parts are in `laid/`, whose note says each.
