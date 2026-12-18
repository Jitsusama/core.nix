# State, in Parts

What `../state.rs` keeps apart from itself for its length:

- `kept.rs`: which messages a node keeps in memory and which it lets
  go. Every one sent within a day and a minute of the newest, past
  those the newest fifty thousand, a quarter of a million at most;
  the same of what a node reads of its store.
- `named.rs`: how many times a session came, went or moved a word a
  name is made of, the count the names a node keeps are held to.
- `tests/`: cases of the tests in `../state.rs` kept apart.
- `sessions.rs`: how the sessions a node holds are handed to those
  that read them, shared and uncopied, or a copy of each for a reader
  that changes what it is handed.
- `taken.rs`: the messages a node holds as a reader takes them, whole
  or those sent after the last it read, with the counts that say
  whether these are all that came since, and one alone by its id.
