# Call Transcripts' Tests

Three, one for each part of the module that reaches beyond its crate:

- `source.rs` runs transcripts-people as the people daemon runs it, over a
  stand-in calls.sock, as Cargo runs any test beside a crate's sources.
- `senses.rs` runs calls-senses as the calls' reader runs it, over a
  stand-in calls.sock: each wanted unit said, and no word of a call.
- `transcripts.qml` runs the shell's `Transcripts.js` in Qt's own engine,
  as the `the-desktop-reads-the-transcripts` check does.
