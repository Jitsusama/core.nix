# The checks of fwupd, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  bareNixos,
  holds,
  onLinux,
  self,
  ...
}:
# fwupd is Linux's.
onLinux {
  # A switch's reload no longer starts the refresh, and a refresh started
  # while a switch has polkit stopped is skipped rather than failed, so the
  # switch doesn't end finding a failed unit, or one waiting to try again
  # after failing, and go back.
  a-refresh-in-a-switch-leaves-no-failed-unit =
    let
      inherit (bareNixos [ self.nixosModules.fwupd ]) config;
      refresh = config.systemd.services.fwupd-refresh;
      timer = config.systemd.timers.fwupd-refresh;
    in
    holds "a-refresh-in-a-switch-leaves-no-failed-unit"
      "fwupd-refresh can start and fail while a switch has polkit stopped, so the switch goes back."
      (
        (timer.timerConfig.FixedRandomDelay or false)
        && builtins.elem "polkit.service" refresh.requisite
        && builtins.elem "polkit.service" refresh.after
      );
}
