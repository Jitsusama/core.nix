# The checks of btrfs, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  exampleLaptop,
  lib,
  onLinux,
  pkgs,
  workstation,
  ...
}:
onLinux {
  # systemd-tmpfiles turns Btrfs's reclaim on for every filesystem mounted,
  # data and metadata, and leaves the system chunks alone. It writes into a
  # copy of sysfs with two filesystems, since a pattern that matches none
  # passes without a word (tests/btrfs-reclaims-its-chunks.sh).
  btrfs-reclaims-its-chunks =
    let
      rules = lib.filter (lib.hasInfix "/sys/fs/btrfs/") workstation.config.systemd.tmpfiles.rules;
    in
    pkgs.runCommandLocal "btrfs-reclaims-its-chunks" { nativeBuildInputs = [ pkgs.systemd ]; } ''
      ${lib.getExe pkgs.bash} ${./tests/btrfs-reclaims-its-chunks.sh} ${pkgs.writeText "btrfs.conf" (lib.concatLines rules)}
      touch $out
    '';

  # The example laptop's polkit rules, as polkitd assembles them, run in
  # duktape, polkit's own engine, after polkit's init.js: an administrator
  # starts, or starts again, the unit that sets how often the root
  # filesystem commits at thirty seconds, one, two and five minutes, from a
  # terminal and from a pi session, and at no other interval, does nothing
  # else to it, and an account outside wheel is given nothing
  # (tests/commit-interval-test.rules). It's the laptop's rules, since
  # both its roles' are read there: the workstation's holds this grant and
  # the graphical's the slices' refusals of what agents ask, which a grant
  # must pass. The slices' stand-in for polkitd serves here too.
  # The unit remounts / with the interval its instance names and with
  # nothing else, so no other option of the mount changes.
  an-administrator-sets-how-often-btrfs-commits =
    let
      rules = exampleLaptop.config.environment.etc."polkit-1/rules.d/10-nixos.rules".text;
      commit = exampleLaptop.config.systemd.services."btrfs-commit@";
    in
    assert lib.assertMsg (
      commit.serviceConfig.Type == "oneshot"
      && commit.serviceConfig.ExecStart == "${pkgs.util-linux}/bin/mount -o remount,commit=%i /"
    ) "btrfs-commit@ doesn't remount / with its instance's interval and nothing else, once";
    pkgs.runCommandLocal "an-administrator-sets-how-often-btrfs-commits" { } ''
      ${lib.getExe' pkgs.duktape "duk"} ${../slices/agents-ask-polkit.rules} \
        ${pkgs.polkit.src}/src/polkitbackend/init.js \
        ${pkgs.writeText "10-nixos.rules" rules} ${./tests/commit-interval-test.rules}
      touch $out
    '';
}
