# What a Node Does as Its Addresses Move, in Parts

What `../addresses_moved.rs` keeps apart from itself for its length,
each a module of it, on its ways in to wren:

- `stayed_down.rs`: what the log says of a way that has stayed down.
  A way dialled with no link standing over it, while another link of
  the node's stands, says so once, at the first dial to fail five
  minutes or more after its last link stood, or after the node began
  dialling it where none stood yet, and says which; no dial before
  that says it, and none after says it again. A way down while no
  link of the node's stands says nothing of it, however long, and
  its minutes are counted from the last dial that failed so.
