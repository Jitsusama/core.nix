# Firings

How often a harness mechanism fired beside how often its condition
held, kept in one file for the machine, so a mechanism that silently
stops running shows as a zero. For `firings-workflow`, whose README
says why, which mechanisms are counted and the file's format.

## Files

- **`kept.ts`**: the file: a line each time a mechanism's condition
  held, saying how often it fired, added in one append, bound at
  1 MiB with the file before it kept beside it, and read back since a
  time.
- **`silence.ts`**: a mechanism whose condition held three times in a
  day and which never fired, and the mark that has one session of the
  machine's many raise it, once, until it fires again; given back by
  a session that could tell nobody.
- **`rest.ts`**: the cache warmer's condition and firing: when an
  idle session's rest comes to hold, a little after a warm of its
  cache fell due, whether the timer set for that moment ran on time,
  which a machine that slept past it did not, and the warms the
  session's log holds since its last request.
- **`selection.ts`**: the compaction classifier's condition and
  firing, read from the record the selection leaves on a compaction's
  entry: whether it was asked what to quote, and whether it had a
  classifier to choose with.
- **`line-need.ts`**: the three counts of a line the person typed,
  whether the machine's node holds its mark, whether it was judged
  and whether one that asks beyond its session went as a need, and
  the channel `line-needs-workflow` says each on
  for `firings-workflow` to keep.
- **`line-ref.ts`**: the name a typed line goes by in those counts
  and in a session's log, its sum keyed under a secret the machine
  keeps in a file of its own, so a copy of either tells nothing of
  what was typed; and the making of that key, once.
