# What Stands out of the Telling of Idle Lanes

`../idle.rs` tells the cells that started and own a lane that it sat
idle. It is long, so what is added to that telling stands here, each a
module of it:

- `outlasts.rs`: how long a lane holds its process past the mark
  before its cells are told, so that one its harness parks at the
  mark, which holds no process from then on, is told to nobody.
