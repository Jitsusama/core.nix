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
  # one that can't be removed fails the run once the rest have gone
  # (kept-check.sh).
  kept-folders-go-after-three-days = pkgs.runCommandLocal "kept-folders-go-after-three-days" { } ''
    ${pkgs.bash}/bin/bash ${./kept-check.sh} ${./own-subvolumes.sh}
    touch $out
  '';

  # An account with folders named removes their kept copies each day by a
  # timer, in the background's slice, and never as the account's manager
  # starts: a move runs then, and a removal beside a login or a switch
  # holds both up.
  kept-folders-are-removed-each-day =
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
      # With none named the run would be asked wrongly each day, and fail.
      none = naming (lib.mkForce { });
      service = home.systemd.user.services.own-subvolumes-kept.Service;
      asked = lib.concatStringsSep " " (lib.toList service.ExecStart);
      timer = home.systemd.user.timers.own-subvolumes-kept;
      folders = lib.attrNames home.jitsusama.subvolumes.folders;
    in
    holds "kept-folders-are-removed-each-day"
      "An account's kept folders aren't removed each day before dawn, and not as the account's manager starts, by a run in the background's slice that yields to all else, names every folder moved, each quoted, and moves none; or an account moving no folder has that run."
      (
        timer.Timer.OnCalendar == "*-*-* 04:30:00"
        && !(timer.Timer.Persistent or false)
        && timer.Install.WantedBy == [ "timers.target" ]
        && service.Type == "oneshot"
        && service.Nice == 19
        && service.IOSchedulingClass == "idle"
        && service.Slice == "background.slice"
        && lib.hasInfix " --kept " asked
        && lib.elem "some folder" folders
        && lib.all (folder: lib.hasInfix " \"%h/${folder}\"" asked) folders
        && !(none.systemd.user.services ? own-subvolumes-kept)
        && !(none.systemd.user.timers ? own-subvolumes-kept)
      );
}
