# A Session's Entries, the Parts Kept Apart

What `../entries.rs` keeps apart from itself, each a module of it:

- `last_word.rs`: a reader's own words of why it ended. What a reader
  writes on its error stream is read as it comes, the last 256 bytes
  of it kept, and the last line among them that holds anything is
  what a reader that ended badly is said to have failed with.
