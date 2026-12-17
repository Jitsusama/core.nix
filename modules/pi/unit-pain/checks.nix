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
# A failed unit's saying is systemd's to start, so these read the units
# of the Linux workstation's account, which a Mac can't evaluate.
onLinux {
  # Every service of the account's starts the saying unit as it fails, by
  # a drop-in for the kind; the saying unit is kept out of it by a file of
  # the same name in its own folder, which names no unit; it runs once,
  # in the background, two minutes at most, on the failed unit's name,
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
      "A failed service of the account's doesn't start the unit that says its pain, that unit isn't kept out of the drop-in by a file of its name that names no unit, runs outside background.slice, more than once, past two minutes, without the failed unit's name, the count's script and systemctl, or where the harness has no count, or a Mac is given one."
      (
        dropIn "service.d/50-pi-unit-pain.conf" == "[Unit]\nOnFailure=pi-unit-pain@%N.service\n"
        && lib.hasPrefix "#" (dropIn "pi-unit-pain@.service.d/50-pi-unit-pain.conf")
        && !(lib.hasInfix "OnFailure" (dropIn "pi-unit-pain@.service.d/50-pi-unit-pain.conf"))
        && unit.Service.Type == "oneshot"
        && unit.Service.TimeoutStartSec == "2min"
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
  # with a stand-in count and systemctl: what it says of a unit left
  # failed, what it passes over, how often it says one unit, and that it
  # never fails a unit of its own.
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
