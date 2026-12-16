# The checks of a failed unit saying its own pain, which pi's checks.nix
# gathers beside its own, kept apart since they change with default.nix
# and the script it runs, beside it.
{
  account,
  holds,
  lib,
  macWorkstation,
  onLinux,
  pkgs,
  workstation,
  ...
}:
# They read the Linux workstation's own units, which a Mac can't evaluate.
onLinux {
  # Every service of the account's starts the saying unit as it fails, by
  # a drop-in for the kind; the saying unit starts none as it fails
  # itself; it runs once, in the background, on the failed unit's name,
  # only where the harness's count is installed; and a Mac gets none.
  pi-has-a-failed-unit-say-its-pain =
    let
      home = account workstation;
      mac = account macWorkstation;
      unit = home.systemd.user.services."pi-unit-pain@";
      dropIn = name: home.xdg.configFile."systemd/user/${name}".text or "";
      first = value: lib.head (lib.toList value);
      count = first unit.Unit.ConditionPathExists;
      words = lib.splitString " " (first unit.Service.ExecStart);
    in
    holds "pi-has-a-failed-unit-say-its-pain"
      "A failed service of the account's doesn't start the unit that says its pain, that unit starts one as it fails itself, runs outside background.slice, more than once, without the failed unit's name, the count's script and systemctl, or where the harness has no count, or a Mac is given one."
      (
        dropIn "service.d/50-pi-unit-pain.conf" == "[Unit]\nOnFailure=pi-unit-pain@%N.service\n"
        && dropIn "pi-unit-pain@.service.d/90-says-none-of-its-own.conf" == "[Unit]\nOnFailure=\n"
        && unit.Service.Type == "oneshot"
        && unit.Service.Slice == "background.slice"
        && lib.hasSuffix "/current/scripts/own-pain.ts" count
        && lib.length words == 4
        && lib.hasSuffix "/bin/pi-unit-pain" (lib.elemAt words 0)
        && lib.elemAt words 1 == "%i"
        && lib.elemAt words 2 == count
        && lib.hasSuffix "/bin/systemctl" (lib.elemAt words 3)
        && !(mac.systemd.user.services ? "pi-unit-pain@")
        && !(mac.xdg.configFile ? "systemd/user/service.d/50-pi-unit-pain.conf")
      );

  # The program the unit runs is held to each case in says-what-failed.sh,
  # with a stand-in count and systemctl: what it says of a failed unit,
  # what it passes over, and that it never fails a unit of its own.
  pi-says-what-failed-of-a-unit =
    let
      unit = (account workstation).systemd.user.services."pi-unit-pain@";
      program = lib.head (lib.splitString " " (lib.head (lib.toList unit.Service.ExecStart)));
    in
    pkgs.runCommandLocal "pi-says-what-failed-of-a-unit" { } ''
      ${lib.getExe pkgs.bash} ${./says-what-failed.sh} ${program}
      touch $out
    '';
}
