# A disk let to a made machine for reading (../nixos.nix says what the
# machine is). A maker attaches a copy of another machine's disk
# read-only, named read-DISK, and each such disk and partition starts
# read-copy@, which mounts it read-only at /read (read-copy.sh). It
# mounts by the device it was started for alone, never by label or
# UUID, so a boot disk's copy never meets the machine's own root.
{
  config,
  pkgs,
  ...
}:
let
  # Kept in Nix because each line but the last names a tool's store
  # path, and the program itself is read-copy.sh.
  readCopy = pkgs.writeShellScript "read-copy" (
    ''
      udevadm=${config.systemd.package}/bin/udevadm
      blkid=${pkgs.util-linux}/bin/blkid
      mount=${pkgs.util-linux}/bin/mount
      umount=${pkgs.util-linux}/bin/umount
      mountpoint=${pkgs.util-linux}/bin/mountpoint
      mkdir=${pkgs.coreutils}/bin/mkdir
      rmdir=${pkgs.coreutils}/bin/rmdir
      rm=${pkgs.coreutils}/bin/rm
      cat=${pkgs.coreutils}/bin/cat
    ''
    + builtins.readFile ./read-copy.sh
  );
in
{
  config = {
    services.udev.extraRules = ''
      SUBSYSTEM=="block", ACTION=="add", ENV{ID_SERIAL_SHORT}=="read-?*", TAG+="systemd", ENV{SYSTEMD_WANTS}+="read-copy@%k.service"
    '';
    # BindsTo its device, so detaching the copy stops the unit, and the
    # stop unmounts it.
    systemd.services."read-copy@" = {
      description = "Mount the disk %i let to this machine for reading at /read";
      bindsTo = [ "dev-%i.device" ];
      after = [ "dev-%i.device" ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = "${readCopy} start %i";
        ExecStop = "${readCopy} stop %i";
      };
    };
  };
}
