# Firmware updates through fwupd, for a machine whose maker ships them as
# UEFI capsules, through LVFS or in a remote of the machine's own. With
# lanzaboote, fwupd's EFI program is signed with the machine's keys, and PCR 0
# leaves the TPM's policy as the machine shuts down with an update waiting,
# so an update needs nothing by hand with Secure Boot on.
{
  config,
  pkgs,
  ...
}:
let
  # fwupd's own quirks, and the machine's beside them.
  quirks = pkgs.runCommand "fwupd-quirks" { } ''
    mkdir $out
    ln -s ${config.services.fwupd.package}/share/fwupd/quirks.d/* $out/
    ln -s ${./hp-usb-c-controller.quirk} $out/hp-usb-c-controller.quirk
  '';
in
{
  services.fwupd.enable = true;

  # fwupd lets anyone in the seat's session write signed firmware with no
  # answer, and an administrator any firmware, and logind lets them set
  # the next boot to open the firmware's setup; so would anything running
  # as the account, an agent included. Writing firmware, changing a device's
  # settings and restarting into the setup ask an administrator instead,
  # which in the session is a YubiKey's touch or the password
  # (modules/yubikey/administers.nix), kept for a few minutes so an update
  # of several devices asks once. The rules sit in 10-nixos.rules, which
  # polkit reads before fwupd's own, so these answer first. A plain restart
  # still asks nothing.
  security.polkit.enable = true;
  security.polkit.extraConfig = builtins.readFile ./firmware-asks.rules;

  # The refresh asks polkit, and a switch that changes polkit's settings
  # stops it, reloads systemd and starts it again. A refresh started in that
  # gap fails, and a switch that ends finding it failed, or waiting to try
  # again after a failed try, exits 4; an update reads that as its switch
  # failing and goes back, though nothing the switch changed went wrong.
  # The timer drew its random delay again at each reload, so the switch's
  # own reload could start the refresh inside the gap; a fixed delay is
  # drawn once for the machine and stays put. A refresh begun while polkit
  # isn't running is skipped until the next hour rather than failing: its
  # condition asks systemd itself, as root, so it needs no D-Bus, which a
  # switch may be reloading too. A condition rather than Requisite=,
  # since a retry that Requisite= refused would sit queued and hold its
  # timer from every later hour, where a condition's no ends it inactive.
  # A refresh still running as the switch stops polkit is stopped with it
  # (PartOf=), in the switch's stop phase, whose failures the switch
  # forgets before it looks, rather than left to fail later in it; a
  # restart of polkit only restarts a refresh already running.
  # polkit starts at boot, not when something first asks it, so the
  # refresh isn't skipped until then. It still tries again a minute after
  # a failure of its own, three times in an hour at most, so a machine
  # with no network still says so.
  systemd.timers.fwupd-refresh.timerConfig.FixedRandomDelay = true;
  systemd.services.polkit.wantedBy = [ "multi-user.target" ];
  systemd.services.fwupd-refresh = {
    after = [ "polkit.service" ];
    partOf = [ "polkit.service" ];
    serviceConfig = {
      ExecCondition = "+${config.systemd.package}/bin/systemctl is-active --quiet polkit.service";
      Restart = "on-failure";
      RestartSec = "1min";
    };
    startLimitIntervalSec = 3600;
    startLimitBurst = 3;
  };

  # A switch stops a changed unit before systemd reads the new units and
  # starts it after, and fwupd starts on D-Bus whenever anything asks it
  # something. A question in that gap, from the shell or the firmware
  # notice, starts the old daemon from the old unit, and a new client then
  # refuses it as another version until the next restart. Restarting it
  # once the new units are read leaves no gap.
  systemd.services.fwupd.stopIfChanged = false;

  # fwupd reads its quirks from its package's folder, which this one
  # replaces with the package's quirks and the machine's own side by side;
  # the file says why it's there. Its other folder, in /var/lib/fwupd,
  # can't hold them: fwupd-refresh owns that directory, so tmpfiles
  # refuses to make anything root's inside it.
  systemd.services.fwupd.environment.FWUPD_DATADIR_QUIRKS = "${quirks}";
}
