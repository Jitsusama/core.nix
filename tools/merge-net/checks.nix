# The checks of merge-net, which checks.nix gathers with every other folder's.
{
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  ...
}:
let
  quarantine = import ./quarantine.nix { inherit lib; };
in
{
  # clippy finds nothing in merge-net, its tests included.
  merge-net-passes-clippy = passesClippy "merge-net-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );

  # Each file of the net's quarantine list is named for its test and holds
  # that test's entries alone, and at least one, since every reader refuses
  # the whole list over one that doesn't (quarantine.nix). Each wrong shape
  # is planted and must be named, and the planted folder's note passed over.
  the-quarantine-holds-one-test-a-file =
    let
      wrong = quarantine.folder ./quarantine;
      named = "isn't named for a test, <test>.json";
      cases = [
        {
          said = quarantine.file "vm-a.json" [
            { test = "vm-a"; }
            {
              test = "vm-a";
              subtests = [ "test_x" ];
            }
          ];
          want = [ ];
        }
        {
          said = quarantine.file "vm-b.json" [ { test = "vm-c"; } ];
          want = [ "vm-b.json holds an entry for \"vm-c\", not vm-b" ];
        }
        {
          said = quarantine.file "vm-b.json" [
            { test = "vm-b"; }
            { reason = "r"; }
          ];
          want = [ "vm-b.json holds an entry for null, not vm-b" ];
        }
        {
          said = quarantine.file "vm-b.json" [ ];
          want = [ "vm-b.json holds no entry: a test taken off has no file" ];
        }
        {
          said = quarantine.file ".vm-b.json" [ { test = ".vm-b"; } ];
          want = [ ".vm-b.json ${named}" ];
        }
        {
          said = quarantine.file "vm-b" [ { test = "vm-b"; } ];
          want = [ "vm-b ${named}" ];
        }
        {
          said = quarantine.folder ./quarantine-planted;
          want = [ "vm-c.json holds an entry for \"vm-a\", not vm-c" ];
        }
      ];
      missed = lib.filter (case: case.said != case.want) cases;
      said = map (
        case: "a planted case read ${builtins.toJSON case.said}, not ${builtins.toJSON case.want}"
      ) missed;
    in
    holds "the-quarantine-holds-one-test-a-file" (lib.concatStringsSep "\n" (wrong ++ said)) (
      wrong == [ ] && missed == [ ]
    );
}
# merge-net reads a process's start from /proc, which only Linux has.
// onLinux {
  # merge-net decides what to run, revert, quarantine and hold from what
  # each run gave, so its tests drive a round against a stand-in for git,
  # nix and GitHub, and run as it builds (tools/merge-net).
  merge-net-catches-a-broken-merge = pkgs.callPackage ./package.nix { };
}
