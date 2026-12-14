# A Mission's Cases, by Subject

Cases of `../mission.rs` that stand out of it, one file to a subject,
each a module of it:

- `plain.rs`: a mission's line holds no character that hides or turns
  it. Each kind is refused in words that name the kind and never the
  character: one that turns a line's direction, a tag, one that draws
  as nothing, a filler and a noncharacter among them, and any other
  format character. A
  variation selector is kept straight after a character it could
  draw, as an emoji's is, and refused as one that draws as nothing
  anywhere else. Every character there is is judged against a table
  written by hand, by itself and before a selector, so neither the
  crate's meaning of unseen nor what its log escapes moves what a
  line holds without a case failing; and the judging and the crate's
  cleaning of a line (`forage::one_line`) are run over the same
  lines, so they keep a selector in the same places.
