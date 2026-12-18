# The checks of a machine that only counts its disks (count.nix), which
# disk-guard's checks.nix gathers beside its own, kept apart since they
# change with count.nix alone.
{
  bareNixos,
  failure,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
let
  # A machine that counts its disks and runs no guard, as one made for a
  # realm's work says its own: a class on each disk it names.
  counting = bareNixos [
    self.nixosModules.disk-guard-count
    {
      jitsusama.disk-guard.count = {
        disks = [
          "/"
          "/work of ours"
        ];
        at = "*-*-* 06:30 UTC";
        within = "12h";
      };
      jitsusama.disk-guard.settings.account = {
        classes.logs = {
          roots = [ "/var/log" ];
          part = "logs";
        };
        classes.runs = {
          roots = [ "/work of ours/runs" ];
          each = true;
          part = "runs";
        };
        rests_while_locked = [ "/work of ours/runs in hand" ];
        rests_while_stalled = 5;
      };
    }
  ];
  # One that takes the guard too, which count.nix refuses.
  both = bareNixos [
    self.nixosModules.disk-guard
    self.nixosModules.disk-guard-count
  ];
in
onLinux {
  # A machine that takes count.nix runs no guard: nothing of it clears,
  # collects or links, and no daemon stays. A timer starts one count a
  # night, of each disk the machine names in its order, behind everything
  # else the machine runs and for no longer than the machine says; a
  # switch neither starts one nor ends one under way. The guard is given
  # what a count rests for and no source to clear, in a config its
  # own check-config takes at build, which builds the guard on the way.
  # One that takes the guard's own module beside it is refused by name.
  a-machine-that-runs-no-guard-counts-its-disks =
    let
      name = "a-machine-that-runs-no-guard-counts-its-disks";
      inherit (counting.config) systemd;
      service = systemd.services.disk-guard-count;
      inherit (service) serviceConfig;
      timer = systemd.timers.disk-guard-count;
      given = builtins.fromJSON (
        builtins.unsafeDiscardStringContext counting.config.jitsusama.disk-guard.configFile.text
      );
      refused = lib.any (
        held: !held.assertion && lib.hasInfix "disk-guard-count or disk-guard, never both" held.message
      ) both.config.assertions;
      unrefused = lib.all (
        held: held.assertion || !lib.hasInfix "disk-guard-count" held.message
      ) counting.config.assertions;
      held =
        !(systemd.services ? disk-guard)
        && timer.wantedBy == [ "timers.target" ]
        && timer.timerConfig == { OnCalendar = "*-*-* 06:30 UTC"; }
        && serviceConfig.Type == "oneshot"
        && lib.hasSuffix ''-disk-guard-count" "/" "/work of ours"'' serviceConfig.ExecStart
        && serviceConfig.TimeoutStartSec == "12h"
        && serviceConfig.Nice == 19
        && serviceConfig.CPUSchedulingPolicy == "idle"
        && serviceConfig.IOSchedulingClass == "idle"
        && serviceConfig.ProtectSystem == "strict"
        && !service.restartIfChanged
        && service.wantedBy == [ ]
        && given.scope == "system"
        && given.sources == { }
        && given.account.rests_while_locked == [ "/work of ours/runs in hand" ]
        && given.account.rests_while_stalled == 5
        && given.account.classes.runs.part == "runs"
        && refused
        && unrefused;
    in
    if held then
      pkgs.runCommandLocal name
        {
          config = counting.config.environment.etc."disk-guard/config.json".source;
        }
        ''
          touch $out
        ''
    else
      failure name "A machine that only counts its disks runs the guard's daemon, isn't counted once a night by a timer, counts ahead of what else it runs or with no end, may write beyond its state folder, is started or ended by a switch, doesn't count each disk it names in order, its guard isn't told the files a count rests for or is given something to clear, or one that takes the guard's own module too isn't refused.";
}
