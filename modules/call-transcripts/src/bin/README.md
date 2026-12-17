# Programs Beside transcripts-people

One program built beside transcripts-people from this crate, so it
builds and tests in seconds without the dictation crate's OpenVINO:

- `calls-senses/` is the program the calls' reader runs each round
  ([senses.nix](../../senses.nix)): what each unit of the calls the
  realm's cells want holds now, from the calls call-transcripts' daemon
  holds. `main.rs` asks the daemon and says the lines, and `sense.rs`
  makes them, with its cases in `sense/tests.rs`.
