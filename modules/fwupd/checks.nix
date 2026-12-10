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
  # A refresh that fails while a switch has polkit stopped waits for its
  # next try as activating, never failed, so the switch doesn't end finding
  # a failed unit and go back.
  a-refresh-in-a-switch-leaves-no-failed-unit =
    let
      refresh = (bareNixos [ self.nixosModules.fwupd ]).config.systemd.services.fwupd-refresh;
    in
    holds "a-refresh-in-a-switch-leaves-no-failed-unit"
      "fwupd-refresh goes failed between its tries, so a switch its timer fires inside, while polkit is stopped, ends with a failed unit and goes back."
      (
        (refresh.serviceConfig.Restart or "") == "on-failure"
        && (refresh.serviceConfig.RestartMode or "") == "direct"
      );
}
