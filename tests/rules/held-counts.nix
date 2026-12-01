# The code-health counts WCJQSG ruled ratchets, under Joel's word against
# busy work: suppressions at 30 November's count, repeated lines and VM
# tests' lines at 1 December's, the last raised once on 2 December for the
# agents' door subtest, and repeated lines lowered on 2 December to the
# 10756 that main counted then, below the figure it was held at, then
# raised by 16 for the orphans probe, which carries shown and forEarsOnly
# as floor.js, names.js and words.js do, since a probe can import nothing. `held`
# is the most each may count, and `setOn` the day it was set, so a
# week's records from before it don't lower it.
# checks.nix holds core to `held` at each change, and the flake gives both
# to a reader of core's hourly figures as `core.lib.heldCounts`, so the
# hour holds core where its own check does rather than at a copy that a
# raise here leaves behind.
{
  held = {
    duplicated-lines = 10772;
    suppressions = 564;
    vm-test-lines = 45513;
  };
  setOn = {
    duplicated-lines = "2026-12-02";
    suppressions = "2026-11-30";
    vm-test-lines = "2026-12-02";
  };
}
