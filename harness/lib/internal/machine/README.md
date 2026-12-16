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
the name beside it.

| Name                    | Number | What it bounds                                        |
| ----------------------- | ------ | ----------------------------------------------------- |
| `CLOCK_STEP_MS`         | 1 s    | A move of the wall clock that reads the boot again    |
| `BOOT_TIME_AGAIN_MS`    | 30 s   | A Mac's boot time that didn't read is let be this long |
| `BOOT_TOKEN_TIMEOUT_MS` | 3 s    | How long one ask of `sysctl` may hold its caller      |

A boot's time is the wall clock less the time since boot, on Linux
and on a Mac alike, so a clock stepped forward moves it later by the
step. Whatever this boot wrote less than the step after it began then
reads as an earlier boot's: a park marker written then is cleared,
though its session is parked and its holder runs. That is known
wrong, of the step's own size, and not mended here. Whether a Mac's
wake from sleep moves its `kern.boottime` by more than the clock's
own correction is not known: the one Mac read, on 16 December 2026,
had not slept since it booted.
