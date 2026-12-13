# A Memory Store's Parts

What `../memory.rs` holds past the store itself, one file to a part,
each a module of it and built for tests alone, as it is:

- `reads.rs`: how a test holds the reads of its messages, every one or
  one message's alone, fails one, hears each begin and counts how many
  were under way at once.
