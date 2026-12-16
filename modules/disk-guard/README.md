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
