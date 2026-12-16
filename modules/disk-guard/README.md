# The Disk Guard, Explained

What explains how the guard works, for a session whose work needs it.
What a session must hold to is in `AGENTS.md`, beside this.

## What Routine Work Waits For

Upkeep, the store's routine listing, deduplicating and the night's
count wait for the charger, since a battery is the person's.
From the first step off the charger the status says what routine
work waits for (`routine`, with `waits_for`: the charger, on one,
power saving to end, and off one saving power, both), and
`disk-guard status` says it in a line (`src/cli/reads/waits.rs`).
The wait is bounded: a laptop opened only off the charger would
otherwise have no upkeep and no count for as long as it was. Three
days after the machine's last spare moment on the charger, kept in
its memory as `spare_at` and counted from a
guard's first look where it remembers none, upkeep goes on a
battery over half where no upkeep pass has ended for three days
(`upkeep_ran`), and so does the night's count, in its hours, where
none has ended its night for three days; each then waits three
days again, not its own six hours or night, and the charger's
coming starts the days over. What makes upkeep due at once waits
those three days too: a new boot off the charger brings none. The
days are the wall clock's, asleep or off included, so a laptop
shut three days on its charger and opened off it is upkept once,
ten minutes in. A spare moment dated ahead of the clock is kept,
for a clock that read early and is put right, and the days are
counted from the look that found it so (`spare_found`) for as long
as it is; an upkeep or count dated ahead is as none. The status
says since when the bound has let them go (`bound_since`), off the
charger and not saving power only: saving power holds both on a
battery as on a charger, with no bound. The store's listing, its
read after a count the bound let run among it, and deduplicating
still wait for the charger.
`src/daemon/routine.rs` holds the bound and what the status says.

## Where the Power Is Read From

Routine work waits for the charger, so a wrong reading of the power either starts it
on a battery or leaves it waiting for good. Four things keep the reading honest.

- A reading that fails says nothing new. The guard goes by the last look that could
  read, and takes a machine as on the charger only where none ever has. Before, one
  failed look read as a desktop on mains and started upkeep, the night's count and
  deduplicating on a battery.
- A supply that left between being listed and being read, as a headset's battery does,
  is passed over, where it used to fail the whole reading. A battery whose charge won't
  read is a battery still, with no charge to say. A supply whose kind won't read for
  any other reason fails the reading.
- A Linux machine with no battery is on mains whatever its supplies read. A desktop's
  USB port that can give power shows as a supply of the system's, offline for good, and
  read as off the charger it kept routine work waiting for ever. A Mac on a UPS still
  reads as off the charger with no battery, since `pmset` says so itself.
- The first look off the charger after one on it is not yet taken. A dock or a USB
  supply settling its contract anew reads so for a moment, and that look stopped a count
  or a deduplication under way, the deduplication to begin again from its start. A
  second look off the charger is taken.

Not handled: a system battery the kernel takes away for a look and gives back, as some
do on waking, reads for that look as a machine with none.
`src/moments.rs` holds what a look takes of the power, and `src/linux.rs` the reading.
