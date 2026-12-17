# The Files Read by Path: Their Tests

Each file is a module of `../../plain.rs`'s tests:

- `kept.rs`: the claims folder's files read by their path are kept
  between asks. A mark is opened once while it stands, by the store
  and by a clone of it; one written again, in place or by a file put
  in its place, reads as it now says and is opened once more, also
  through a link; one just written is opened at each ask until it
  has settled; one taken away or never written opens nothing, and
  what was kept of one taken away is let go; one
  that doesn't read is kept as it is, and a folder in its place is
  tried at each ask. Each kind of file read so is opened once while
  it stands: a machine's marks, the asks for its claim, its endings,
  its tally, the carries it told and the names a way in keeps. A
  file past the longest kept is opened at each ask, and one past the
  most kept empties the keeping.
- `named.rs`: the names the claims folder holds are kept between
  asks. A hundred asks whether a way keeps a machine list the folder
  once; a way first kept is found at the next ask with one listing
  more; a folder just changed is listed at each ask until it has
  settled; one out of reach is listed for no way, and once when it
  is back.
