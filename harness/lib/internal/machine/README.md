# Machine

This machine: its name, the realm a session on it lives in, when it
booted, and whether it has room for heavy work now.

## Files

- **`booted.ts`**: when the machine booted, which bounds what is
  still under way: the kernel's `btime` where there is a `/proc`, and
  on a Mac its `kern.boottime`, asked of Apple's own `sysctl`.
- **`machine.ts`**: this machine's name as its realm's other
  machines say it, its hostname's short form, and what may be one.
- **`room.ts`**: whether the machine has room now, read from its
  pressure and memory counts: for a council's round, all three bars,
  its CPU read from the agents' and Joel's slices where they can be;
  for a hosted conversation's roll, the machine's CPU alone.
- **`realm.ts`**: which realm a session lives in, set by
  `MYCELIUM_REALM` as it starts, and where that realm keeps its own
  beside the machine's home realm.

## Numbers

The clocks and bounds `booted.ts` judges by, each said in source by
the name beside it; the last is said in `../boot-token.ts`, whose
ask of `sysctl` it bounds too.

| Name                    | Number | What it bounds                                        |
| ----------------------- | ------ | ----------------------------------------------------- |
| `CLOCK_STEP_MS`         | 1 s    | A move of the wall clock that reads the boot again    |
| `BOOT_TIME_AGAIN_MS`    | 30 s   | A Mac's boot time that didn't read is let be this long |
| `BOOT_TOKEN_TIMEOUT_MS` | 3 s    | How long one ask of `sysctl` may hold its caller      |

A boot's time is the wall clock less the time since boot, on Linux
and on a Mac alike, so a clock stepped forward moves it later by the
step. Whatever this boot wrote less than the step after it began then
reads as an earlier boot's. For a park marker written then, no
message wakes its session from that read on, and the next session to
start removes the marker, though the session is parked and its
holder runs: it waits until its person opens its window. The idle
clocks that park a session are two minutes at the shortest, so a
clock's ordinary correction, of seconds, reaches no park. That is
known wrong, of the step's own size, and not mended here. The
clearing's line names the boot it judged by, so a boot later than
the machine's real one shows there
(`extensions/park-workflow/outlived.ts`).

Three things about a Mac are not known. Whether its wake from sleep
moves `kern.boottime` by more than the clock's own correction: the
one Mac read, on 16 December 2026, had not slept since it booted,
and a move the size of a sleep would end every park made before the
lid closed. Whether a wake reads as a stepped clock here, which asks
`sysctl` once more in each process and costs no more than that. And
whether the node, which reads the boot once for its whole life
(`mycelium/src/node/standing.rs`), and this, which reads it again
after a step, then judge one marker differently until the node
starts again.
