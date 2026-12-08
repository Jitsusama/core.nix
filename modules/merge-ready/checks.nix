# The checks of merge-net's command without its net, which checks.nix
# gathers with every other folder's.
{
  account,
  bareNixos,
  holds,
  lib,
  self,
  ...
}:
{
  # An account importing merge-ready has merge-net on its PATH and runs
  # neither the net nor main's keeper; one importing the net's module has
  # the command too, with both.
  merge-ready-gives-the-command-and-no-net =
    let
      home = module: account (bareNixos [ { home-manager.sharedModules = [ module ]; } ]);
      alone = home self.homeModules.merge-ready;
      netted = home self.homeModules.merge-net;
      commanded = home: lib.any (package: lib.getName package == "merge-net") home.home.packages;
      running = home: name: home.systemd.user.services ? ${name};
    in
    holds "merge-ready-gives-the-command-and-no-net"
      "An account importing merge-ready has no merge-net on its PATH, or runs the net or main's keeper; or one importing the net's module lacks the command, the net or the keeper."
      (
        commanded alone
        && !running alone "merge-net"
        && !running alone "changed-checks-keeps-main"
        && commanded netted
        && running netted "merge-net"
        && running netted "changed-checks-keeps-main"
      );
}
