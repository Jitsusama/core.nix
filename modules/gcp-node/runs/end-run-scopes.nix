# The node's sweep at its stop as its unit runs it (../nixos.nix,
# ExecStopPost=): end-run-scopes.sh with its words, in a file of its own
# so checks.nix holds the unit to this command and no other.
{ pkgs }:
let
  sweep = pkgs.writeShellScript "end-run-scopes" (builtins.readFile ./end-run-scopes.sh);
in
"${sweep} /sys/fs/cgroup ${pkgs.util-linux}/bin/logger /proc/self/cgroup"
