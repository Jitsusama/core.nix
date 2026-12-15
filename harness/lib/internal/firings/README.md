# Firings

How often each harness mechanism fired beside how often its condition
held, kept in one file for the machine, so a mechanism that silently
stops running shows as a zero. For `firings-workflow`, whose README
says why and gives the file's format.

## Files

- **`kept.ts`**: the file: a line each time a mechanism's condition
  held, saying how often it fired, added in one append, bound at
  1 MiB with the file before it kept beside it, and read back since a
  time.
- **`silence.ts`**: a mechanism whose condition held three times in a
  day and which never fired, and the mark that has one session of the
  machine's many raise it, once, until it fires again.
- **`rest.ts`**: the cache warmer's condition and firing: whether an
  idle session's rest outlasted the latest moment its first warm could
  go out, the machine's sleep left out, and the warms its log holds
  since its last request.
