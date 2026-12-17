# A Machine's Room, Its Parts Kept Apart

Each file here is a module of `../room.rs`.

- `felt.rs`: this machine's room as its own kernel says it, and
  that a machine pressed on its processors is over them only where
  half its cores are busy over the last minute, since the kernel's
  pressure counts a run held to its share of the cores beside idle
  ones; and that one whose load of the last minute is at its cores,
  with work stalled for a processor or for memory through half of
  it, is over them, its processors saturated, whatever its pressure
  of the last ten seconds, which a load of tasks asleep on a disk
  never is.
- `felt/`: that module's own parts, with a note of their own.
- `tests/`: the room's cases kept apart, with a note of their own.
