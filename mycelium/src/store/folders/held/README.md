# What the Held-Back Record Keeps Apart

What `../held.rs` keeps in files of their own:

- `lines.rs`: the lines of what moved in a machine's record since
  it was written whole, in `MACHINE.heldsince` beside it. A read
  lays them on the whole; a keep adds one where the disk holds what
  the store last found or wrote there and the lines stay within
  their bound, and otherwise writes the whole and takes them away.
