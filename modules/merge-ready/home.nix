# merge-net on the account's PATH, with no net: the commands a change's
# writer gates and merges it with (tools/merge-net), `needs`, which says
# whether a change's VM tests run before it merges, and `ready`, which
# says whether it may merge, for a machine whose changes are written and
# merged from it while the net under main runs on another. Each writer
# merges its own change once `ready` passes at its head, so a machine
# without the command can merge nothing: on 6 December 2026 a merge
# asked from one ended 127, the net having moved to a machine of its own
# and taken the command with it. The net's module (modules/merge-net)
# imports this, so an account that runs the net has the command as before.
#
# merge-net carries changed-checks itself, and runs git, gh, nix and
# nix-offload as the account does, from the account's PATH.
{ pkgs, ... }:
{
  home.packages = [ (pkgs.callPackage ../../tools/merge-net/package.nix { }) ];
}
