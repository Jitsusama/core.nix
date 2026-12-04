# The code-health counts WCJQSG ruled ratchets, under Joel's word against
# busy work: suppressions at 30 November's count, repeated lines and VM
# tests' lines at 1 December's, the last raised on 2 December for the
# agents' door subtest and by 56 on 3 December for the loopback's rate read
# through PipeWire, which needs the loopback's driver and an account's
# PipeWire together, as a VM alone has them, and by 10 more that day for
# the check that the driver loaded is its own build, which only a loaded
# driver shows, and by 43 more that day for that check's warning reaching
# the journal once another build is loaded and the camera starts again,
# and for a read of a gone node given no other camera, which need the driver, systemd
# and PipeWire together, and by 8 more that day for the brightness pick
# asked of the backlight daemon on the session's bus until it takes one,
# which only a VM's logind and session bus show, and by 27 more that day
# for the gone-node read's control without the check's setting, for
# waiting on the check's own next run, so neither test passes whatever the
# setting or the journal did, and for the check run again on a restart
# systemd makes itself, and by 13 on 4 December for the shaper kept off
# through a switch's restart, shaped first and skipped by its condition,
# which only systemd's start condition and the link's queues show
# together, and by 29 more that day for mycelium's watch telling a change
# once a second, which the reopen, burst and keeps-up tests wait out, as
# only a VM's node and shell show it, and by 20 more that day for
# keeps-pace reading from its builder that its machine's memory lies
# under a policy, which only a running VM's QEMU shows, its reading of
# the builder's words proven apart from any VM, and repeated lines lowered on 2
# December to the 10756 that main counted then, below the figure it was
# held at, then set to 10762: main's 10752 at 1563b50d and 10 for the
# orphans probe, whose forEarsOnly repeats floor.js's, since a probe can
# import nothing, then raised by 8 on 4 December for the spawn decider's
# case taking the node stand-in's tell from Watch.js: its imports and root
# then open it as they open the hosted reopen's case, and QML shares no
# import block.
# `held` is the most each may count, and `setOn` the day it was set, so a
# week's records from before it don't lower it.
# checks.nix holds core to `held` at each change, and the flake gives both
# to a reader of core's hourly figures as `core.lib.heldCounts`, so the
# hour holds core where its own check does rather than at a copy that a
# raise here leaves behind.
{
  held = {
    duplicated-lines = 10770;
    suppressions = 564;
    vm-test-lines = 45719;
  };
  setOn = {
    duplicated-lines = "2026-12-04";
    suppressions = "2026-11-30";
    vm-test-lines = "2026-12-04";
  };
}
