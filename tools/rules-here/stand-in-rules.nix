# The rules rules-here's check gives rules.nix in place of tests/rules/checks.nix:
# one that's a script over the tree, waiting on nothing, one whose check
# builds, and one that's a derivation of its own rather than a rule's check,
# as tests/rules/checks.nix's check of its waiting folders is. rules-here
# names the last two as not run.
{ pkgs, self, ... }:
{
  a-check-of-its-own = pkgs.runCommandLocal "a-check-of-its-own" { } "touch $out";
  every-assert-says-what-was-wrong = self.lib.everyAssertSaysWhatWasWrong pkgs {
    src = ./.;
    waiting = { };
  };
  comments-name-what-exists = self.lib.commentsNameWhatExists pkgs { src = ./.; };
}
