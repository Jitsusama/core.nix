# The check that a repository built on core reads it by its outputs and
# never by a path into its source, as docs/architecture.md's The Library's
# Interface asks, for any such repository, as `core.lib.coreIsReadByItsOutputs
# pkgs`: core-is-read-by-its-outputs.py, beside this, says what counts. It
# first sees the rule judge a planted repository, as
# core-is-read-by-its-outputs.sh says.
{
  bash,
  lib,
  python3,
  runCommandLocal,
  writeText,
}:
{
  # The repository's tree, as its flake sees it.
  src,
  # What the repository's flake calls core, each name it takes it by.
  inputs ? [ "core" ],
  # How many lines reading inside core each file held before the rule, while
  # core comes to give an output for what each reads. The check fails on a
  # file holding more, and on one holding fewer until its count is lowered.
  waiting ? { },
  name ? "core-is-read-by-its-outputs",
}:
runCommandLocal name { } ''
  ${lib.getExe bash} ${./core-is-read-by-its-outputs.sh} ${lib.getExe python3} \
    ${./core-is-read-by-its-outputs.py} ${import ../lib/as-stored.nix src} \
    ${writeText "settings.json" (builtins.toJSON { inherit inputs waiting; })}
  touch $out
''
