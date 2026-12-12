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
  # after failing, and go back. polkit runs from boot, so the condition
  # skips nothing outside a switch.
  a-refresh-in-a-switch-leaves-no-failed-unit =
    let
      inherit (bareNixos [ self.nixosModules.fwupd ]) config;
      refresh = config.systemd.services.fwupd-refresh;
      timer = config.systemd.timers.fwupd-refresh;
      condition = toString (refresh.serviceConfig.ExecCondition or "");
    in
    holds "a-refresh-in-a-switch-leaves-no-failed-unit"
      "fwupd-refresh can fail while a switch has polkit stopped, so the switch goes back."
      (
        (timer.timerConfig.FixedRandomDelay or false)
        && builtins.match "[+].*/bin/systemctl is-active --quiet polkit[.]service" condition != null
        && refresh.requisite == [ ]
        && builtins.elem "polkit.service" refresh.after
        && builtins.elem "polkit.service" refresh.partOf
        && (refresh.serviceConfig.Restart or "") == "on-failure"
        && refresh.startLimitBurst == 3
        && builtins.elem "multi-user.target" config.systemd.services.polkit.wantedBy
      );
}
