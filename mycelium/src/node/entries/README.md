# A Session's Entries, the Parts Kept Apart

What `../entries.rs` keeps apart from itself, each a module of it:

- `carried.rs`: a follow that stands, held to its session's own
  machine. Where the node would say `Quiet` such a follow asks the
  record whether its session runs on another machine now, by the
  judgment its ask began with, and is cut where it does, in words
  that name that machine, so its asker asks again over the link.
- `last_word.rs`: a reader's own words of why it ended. What a reader
  writes on its error stream is read as it comes, the last 256 bytes
  of it kept, and the last line among them that holds anything is
  what a reader that ended badly is said to have failed with. Past
  such an end the stream's end is waited for one second at the most,
  since what the reader started may hold it open for good, and all
  the stream holds by then is read.
- `untaken.rs`: an asker of a follow that stands, held to taking
  what it is written. Each line the node writes it has 30 seconds to
  be taken in, and the asker that leaves one longer is hung up on,
  the log saying so once by what it asked.
