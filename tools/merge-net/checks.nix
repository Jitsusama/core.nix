# The checks of merge-net, which checks.nix gathers with every other folder's.
{
  lib,
  onLinux,
  passesClippy,
  pkgs,
  ...
}:
{
  # clippy finds nothing in merge-net, its tests included.
  merge-net-passes-clippy = passesClippy "merge-net-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );

  # Each file of the net's quarantine list is named for its test and holds
  # that test's entries alone, and at least one, since every reader refuses
  # the whole list over one that doesn't, and the one file holds none beside
  # them (quarantine-holds.py). It reads the files as it builds, so one that
  # isn't JSON is named rather than stopping the evaluation of every check.
  # Each wrong shape is planted and must be named, and the planted folder's
  # note and its one good file passed over.
  the-quarantine-holds-one-test-a-file =
    let
      held = "${pkgs.python3.interpreter} ${./quarantine-holds.py}";
      # The one file is gone once every entry is in the folder.
      kept = if builtins.pathExists ./quarantine.json then ./quarantine.json else "/none";
      planted = ./quarantine-planted;
      named = "isn't named for a test, <test>.json";
      want = pkgs.writeText "planted-said" (
        lib.concatLines [
          ".vm-h.json ${named}"
          "vm+j.json ${named}"
          "vm-b.json holds an entry for \"vm-c\", not vm-b"
          "vm-d.json holds no entry: a test taken off has no file"
          "vm-e.json doesn't parse as JSON, at line 2 column 1"
          "vm-f.json isn't a list"
          "vm-g.json holds an entry for null, not vm-g"
          "vm-i ${named}"
          "quarantine.json still holds entries beside the folder's, so no reader holds them"
        ]
      );
    in
    pkgs.runCommandLocal "the-quarantine-holds-one-test-a-file" { } ''
      ${held} ${./quarantine} ${kept}
      if ${held} ${planted}/quarantine ${planted}/quarantine.json > said; then exit 1; fi
      diff ${want} said
      touch $out
    '';
}
# merge-net reads a process's start from /proc, which only Linux has.
// onLinux {
  # merge-net decides what to run, revert, quarantine and hold from what
  # each run gave, so its tests drive a round against a stand-in for git,
  # nix and GitHub, and run as it builds (tools/merge-net).
  merge-net-catches-a-broken-merge = pkgs.callPackage ./package.nix { };
}
