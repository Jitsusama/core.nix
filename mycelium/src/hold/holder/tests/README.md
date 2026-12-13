# The Holder's Tests, by Area

The holder's tests past those in `../../holder.rs`, one file to an
area, each a module of its `tests` that shares its helpers:

- `viewers.rs`: what a hold's record says its viewers say. The key is
  there from the holder's start, saying none. A terminal names what
  its viewer draws in a frame before its size, and the record says
  the names every terminal joined now said, in the order of the one
  joined longest, and none where one said none or none is joined.
  Names that break their shape are read as none and their terminal
  stays joined, and names said after a terminal's size are passed
  over.
