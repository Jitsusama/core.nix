# The ceiling on one session's cores as its unit runs it (nixos.nix,
# ExecStart=): sessions-share-cores.sh with its words, half the room's
# cores for each session and each run, in a file of its own so
# checks.nix holds the unit to this command and no other.
{ pkgs }:
let
  ceiling = pkgs.writeShellScript "sessions-share-cores" (
    builtins.readFile ./sessions-share-cores.sh
  );
in
"${ceiling} /run/systemd/user 50"
