# The checks of second-copy, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
onLinux {
  # second-copy run whole against a stand-in for ssh, with keys made in the
  # build: what it sends is sealed and signed, reads back byte for byte,
  # and is refused where another hand laid it
  # (reads-back-what-it-sealed.sh).
  second-copy-reads-back-what-it-sealed =
    pkgs.runCommandLocal "second-copy-reads-back-what-it-sealed"
      {
        nativeBuildInputs = [
          pkgs.age
          pkgs.gnutar
          pkgs.jq
          pkgs.openssh
          pkgs.zstd
        ];
      }
      ''
        ${lib.getExe pkgs.bash} ${./reads-back-what-it-sealed.sh} ${
          lib.getExe (pkgs.callPackage ./package.nix { })
        }
        touch $out
      '';

  # An account that names a machine to copy to gets an hourly run in the
  # background, bounded in processor and memory, that catches up on an
  # hour slept through; one that names none gets nothing.
  second-copy-stays-in-the-background =
    let
      named = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.users.someone = {
            imports = [ self.homeModules.second-copy ];
            jitsusama.second-copy = {
              machine = "a-machine";
              to.host = "another-machine";
              recipients = [ "age1someone" ];
            };
          };
        }
      ]);
      unnamed = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.users.someone = {
            imports = [ self.homeModules.second-copy ];
            jitsusama.second-copy.machine = "a-machine";
          };
        }
      ]);
      unit = named.systemd.user.services.second-copy.Unit;
      service = named.systemd.user.services.second-copy.Service;
      timer = named.systemd.user.timers.second-copy.Timer;
    in
    holds "second-copy-stays-in-the-background"
      "second-copy runs outside background.slice, on more than one core or with no bound on its memory, counts a run that stood down as failed, misses an hour slept through, is restarted by a switch, or runs for an account that names no machine to copy to."
      (
        service.Slice == "background.slice"
        && service.CPUQuota == "100%"
        && service.IOSchedulingClass == "idle"
        && service.MemoryMax == "3G"
        && service.SuccessExitStatus == "75"
        && unit.X-RestartIfChanged == false
        && timer.Persistent
        && !(unnamed.systemd.user.services ? second-copy)
      );
}
