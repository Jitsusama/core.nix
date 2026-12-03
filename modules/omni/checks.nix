# The checks of omni, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  passesClippy,
  pkgs,
  ...
}:
{
  # clippy finds nothing in omni, its tests included.
  omni-passes-clippy = passesClippy "omni-passes-clippy" (pkgs.callPackage ./package.nix { });

  # omni's tests run as it builds: core's table reads, a table whose words
  # would name two things is refused, every action routes to its command
  # with every word after it, an answer to an ask runs mycelium's send
  # with --proposes ahead of any word typed, watching the flumen runs
  # mycelium's watch, help after an action alone is omni's, a flag before
  # the action that would seem to hold is refused, each action answers
  # help under its part saying what it runs, the root, each part and each
  # noun typed bare answer their help on a screen, a mistyped word is put
  # right at each level, and a renamed noun or action answers by its old
  # word.
  omni-routes-every-word = pkgs.callPackage ./package.nix { };
}
