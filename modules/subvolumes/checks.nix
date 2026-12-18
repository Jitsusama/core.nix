# The checks of the folders' own subvolumes, which checks.nix gathers with
# every other folder's; its opening comment says what each kind of check
# proves. That a folder really moves, and its copy is kept under a stamped
# name, is the VM test's to show (tests/vm/disks/subvolumes.nix).
{
  bareNixos,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
onLinux {
  # A copy its move stamped three days ago or more is removed, and nothing
  # else: a younger one, a name no move gave, what stands beside a link;
  # one that can't be removed fails the run once the rest have gone, and
  # a run spends the time it's told and no longer over every copy and
  # folder, a later one taking the rest (kept-check.sh, with
  # never-ending-rm.sh standing in for a removal that outlasts the run).
  kept-folders-go-after-three-days = pkgs.runCommandLocal "kept-folders-go-after-three-days" { } ''
    ${pkgs.bash}/bin/bash ${./kept-check.sh} ${./own-subvolumes.sh} ${./never-ending-rm.sh}
    touch $out
  '';

  # A folder moves only while none of the writers its move is told runs,
  # and which of them counts as running is read from how systemd says
  # each stands: every one that goes on running is said in one line, one
  # only starting, stopping or mid-run is said when none goes on, and one
  # standing with no process isn't running. What a move counted under
  # other writers than it's told now is forgotten, so a machine whose
  # move spent its tries before it knew a writer tries again
  # (writers-check.sh, with standing-systemctl.sh standing in for the
  # account's manager).
  a-move-counts-its-writers-as-they-stand =
    pkgs.runCommandLocal "a-move-counts-its-writers-as-they-stand"
      { nativeBuildInputs = [ pkgs.gawk ]; }
      ''
        ${pkgs.bash}/bin/bash ${./writers-check.sh} ${./own-subvolumes.sh} ${./standing-systemctl.sh}
        touch $out
      '';

  # An account with folders named removes their kept copies by a timer,
  # two seconds each hour, ended at a minute whatever the clock does, in
  # the background's slice. The timer's
  # settings are held whole and the service is wanted by nothing, so
  # nothing brings a run back as the account's manager starts: a move
  # runs then, and a removal beside a login or a switch holds both up.
  kept-folders-are-removed-a-little-each-hour =
    let
      # The one account of a workstation naming these folders beside its own.
      naming =
        folders:
        (bareNixos [
          self.nixosModules.workstation
          {
            home-manager.users.someone = {
              imports = [ self.homeModules.subvolumes ];
              jitsusama.subvolumes.folders = folders;
            };
          }
        ]).config.home-manager.users.someone;
      home = naming { "some folder" = { }; };
      # With none named the run would be asked wrongly each hour, and fail.
      none = naming (lib.mkForce { });
      unit = home.systemd.user.services.own-subvolumes-kept;
      service = unit.Service;
      asked = lib.concatStringsSep " " (lib.toList service.ExecStart);
      timer = home.systemd.user.timers.own-subvolumes-kept;
      folders = lib.attrNames home.jitsusama.subvolumes.folders;
    in
    holds "kept-folders-are-removed-a-little-each-hour"
      "An account's kept folders aren't removed each hour and at no other time, for two seconds at most and ended at a minute, by a run in the background's slice that yields to all else, names every folder moved, each quoted, and moves none; or an account moving no folder has that run."
      (
        timer.Timer == {
          OnCalendar = "hourly";
        }
        && timer.Install.WantedBy == [ "timers.target" ]
        && !(unit ? Install)
        && service.Type == "oneshot"
        && service.Nice == 19
        && service.IOSchedulingClass == "idle"
        && service.Slice == "background.slice"
        && service.TimeoutStartSec == "1min"
        && lib.hasInfix " --kept 2 " asked
        && lib.elem "some folder" folders
        && lib.all (folder: lib.hasInfix " \"%h/${folder}\"" asked) folders
        && !(none.systemd.user.services ? own-subvolumes-kept)
        && !(none.systemd.user.timers ? own-subvolumes-kept)
      );
}
