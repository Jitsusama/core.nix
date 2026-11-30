# calls-heard in the account's session: it keeps whether a call is on in
# the account's runtime folder, where root's shaper reads it rather than
# becoming the account to ask its PipeWire (src/heard.rs says why).
{ lib, pkgs, ... }:
{
  # It follows PipeWire, as wifid-calls does, since it has nothing to read
  # without it, and it's started again whenever it ends. A file it left
  # meanwhile goes stale in ten seconds, which the shaper takes as unsure,
  # never as no call.
  systemd.user.services.calls-heard = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    Unit = {
      Description = "Keeps whether a call is on where the shaper reads it";
      After = [ "pipewire.service" ];
      BindsTo = [ "pipewire.service" ];
    };
    Service = {
      ExecStart = "${pkgs.callPackage ./package.nix { }}/bin/calls-heard";
      Restart = "always";
      RestartSec = 2;
    };
    # The session wants it too, so a switch that brings it in starts it
    # while PipeWire already runs, as wifid-calls learned on 15 Nov 2026.
    Install.WantedBy = [
      "pipewire.service"
      "default.target"
    ];
  };
}
