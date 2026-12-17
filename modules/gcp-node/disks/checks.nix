# The checks of a disk let to a made machine for reading. checks.nix
# gathers them with every other folder's, and what each kind of check
# proves is said where that file opens.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  self,
  ...
}:
let
  shared = import ../checks-machines.nix { inherit bareNixos self; };
  reads = config.systemd.services."read-copy@";
  inherit (shared.node) config pkgs;
in
onLinux {
  # The mounter of a disk let for reading, run as it ships over
  # stand-ins for udev's and the disk's readers, mounts nothing and
  # says why for a device not named read-DISK or holding no ext4, and
  # refuses a name that is no block device's and a word that is
  # neither start nor stop (a-disk-not-let-for-reading-is-left-alone.sh).
  a-disk-not-let-for-reading-is-left-alone =
    pkgs.runCommandLocal "a-disk-not-let-for-reading-is-left-alone" { }
      ''
        ${lib.getExe pkgs.bash} ${./a-disk-not-let-for-reading-is-left-alone.sh} ${./read-copy.sh}
        touch $out
      '';

  # The machine mounts a disk let to it for reading: udev starts the
  # mounter's unit for each block device named read-DISK as it is
  # added, and that alone; the unit is bound to its device, so a copy
  # detached stops it, and it runs the mounter with start and, at its
  # stop, with stop, each for the device it was started for.
  a-made-machine-mounts-a-disk-let-to-it-for-reading =
    holds "a-made-machine-mounts-a-disk-let-to-it-for-reading"
      "A machine given gcp-node no longer mounts a disk let to it for reading as it is attached, or no longer lets it go as it is detached, so a copy of another machine's disk would never be read, or would hold its device."
      (
        lib.hasInfix ''SUBSYSTEM=="block", ACTION=="add", ENV{ID_SERIAL_SHORT}=="read-?*", TAG+="systemd", ENV{SYSTEMD_WANTS}+="read-copy@%k.service"'' config.services.udev.extraRules
        && reads.bindsTo == [ "dev-%i.device" ]
        && reads.after == [ "dev-%i.device" ]
        && reads.serviceConfig.Type == "oneshot"
        && reads.serviceConfig.RemainAfterExit
        && lib.hasSuffix "-read-copy start %i" reads.serviceConfig.ExecStart
        && lib.hasSuffix "-read-copy stop %i" reads.serviceConfig.ExecStop
        && lib.hasPrefix "${builtins.storeDir}/" reads.serviceConfig.ExecStart
      );
}
