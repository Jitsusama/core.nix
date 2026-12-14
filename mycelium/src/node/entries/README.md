# A Session's Entries, the Parts Kept Apart

What `../entries.rs` keeps apart from itself, each a module of it:

- `as_session.rs`: a session's entries asked as a session. This
  node judges no such ask: it holds the entries asked to an ask's
  shape and then refuses, naming the session that asked, its own
  machine and the session asked for, and runs no reader.
- `carried.rs`: a follow that stands, held to its session's own
  machine. Once the node has said `Quiet` such a follow asks the
  record whether its session runs on another machine now, by the
  judgment its ask began with, and is cut where it does, in words
  that name that machine, so its asker asks again over the link.
- `last_word.rs`: a reader's own words of why it ended. What a reader
  writes on its error stream is read as it comes, the last 256 bytes
  of its last line that holds anything kept, and those are what a
  reader that ended badly is said to have failed with, after `...`
  where the line was longer: to its asker, and in no log. Past such
  an end the stream's end is waited for one second at the most,
  since what the reader started may hold it open or write on it for
  good; the time is looked at before the stream, and what the stream
  holds then is still taken, a pipe's worth at the most.
- `untaken.rs`: an asker of a follow that stands, held to taking
  what it is written. Each line the node writes it has 30 seconds to
  be taken in, and the asker that leaves one longer is hung up on,
  the log saying so once by what it asked. The node's end of its
  connection is asked to hold the least unsent, so a write to an
  asker that reads nothing waits within a few lines.
