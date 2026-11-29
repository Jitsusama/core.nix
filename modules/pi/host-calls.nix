# The call a pi host's own restart waits out first: a-call-is-on, asked where
# the system links the account's packages rather than by its store path. A
# change to its crate's sources, a test in a crate it builds on included,
# would otherwise move every host's unit and restart the hosts, though they
# run nothing new. Only root writes that link, as under ~/.nix-profile the
# account could repoint it, and the switch that moves it moves the program
# at once. The rest of what a restart waits on is host.nix's.
{
  config,
  lib,
  pkgs,
  osConfig ? { },
  ...
}:
let
  callIsOn = pkgs.callPackage ../calls/package.nix { };
in
{
  jitsusama.pi.hostRestartWaitsWhile = lib.mkBefore [
    {
      command = [ "/etc/profiles/per-user/${config.home.username}/bin/${callIsOn.meta.mainProgram}" ];
      why = "a call is on";
    }
  ];

  # Where the hosts' restart finds it, whatever else the machine imports.
  home.packages = [ callIsOn ];

  # The link exists only where the system links the account's packages;
  # without it a restart would ask a missing file.
  assertions = [
    {
      assertion = osConfig.home-manager.useUserPackages or true;
      message = "The pi hosts name a-call-is-on under /etc/profiles/per-user, which only home-manager.useUserPackages writes.";
    }
  ];
}
