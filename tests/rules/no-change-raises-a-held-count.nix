# The check that no change raises a count ruled a ratchet above the figure
# it's held at, for core and for any repository built on it, as
# `core.lib.noChangeRaisesAHeldCount pkgs`: code-health's measures (its
# src/measure.rs) count each, the same rules that count them each hour, so
# a change raising one fails at its own review, where its author sees it,
# once no-change-raises-a-held-count.sh, beside this, has seen code-health
# refuse a planted tree counted above its figure.
{
  bash,
  callPackage,
  lib,
  runCommandLocal,
}:
{
  # The repository's tree, as its flake sees it.
  src,
  # Each measure held, by its name, at the most it may count: a figure a
  # change may raise only by editing it, saying why for its reviewer, and
  # one lowered to keep what a change brings down.
  held,
  name ? "no-change-raises-a-held-count",
}:
let
  codeHealth = callPackage ../../modules/code-health/package.nix { };
  given = lib.mapAttrsToList (measure: figure: "${measure}=${toString figure}") held;
in
runCommandLocal name { nativeBuildInputs = [ codeHealth ]; } ''
  HOME=$TMPDIR ${lib.getExe bash} ${./no-change-raises-a-held-count.sh} ${import ../lib/as-stored.nix src} \
    ${lib.escapeShellArgs given}
  touch $out
''
