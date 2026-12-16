# State, in Parts

What `../state.rs` keeps apart from itself for its length:

- `sessions.rs`: how the sessions a node holds are handed to those
  that read them, shared and uncopied, or a copy of each for a reader
  that changes what it is handed.
- `taken.rs`: the messages a node holds as a reader takes them, whole
  or those sent after the last it read, with the counts that say
  whether these are all that came since.
