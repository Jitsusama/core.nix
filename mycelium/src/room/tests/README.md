# The Room's Cases Kept Apart

Each file here is a module of the tests in `../../room.rs` and shares
their helpers.

`idle_cores.rs` holds what a machine's own kernel says it is past
where its processors are pressed: nothing while under half its cores
are busy over the last minute, as where runs held to their share
stall beside idle cores; its processors from half; its processors by
pressure alone where the kernel says no load or no cores; and its
memory whatever its cores do.
