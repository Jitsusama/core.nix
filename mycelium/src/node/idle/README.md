# Lanes Left Idle: Its Parts

`pi_runs.rs` holds whether a pi's process runs still, as the harness
judges its own notes. It is beside `../idle.rs`, which reads those
notes, so that file grows no longer than it is.

`notes.rs` holds the reading of those notes: which sessions they
show with jobs out, and what the log is told of a note unread. It
seeks one note for each session it is asked of and lists no folder,
so what a read costs is its asker's count and not the notes'
writer's.
