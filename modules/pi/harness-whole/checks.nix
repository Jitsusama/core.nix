# The check of the harness built whole (package.nix), beside pi's own in
# ../checks.nix.
{ onLinux, pkgs, ... }:
onLinux {
  # The flake's own harness names the commit it was read at, so it moves
  # with every change to the repository and nothing could hold it as a
  # check. Built at no commit, it moves only with the harness's folder,
  # its dependencies and this recipe, and a change to any of them builds
  # it here before it merges: one that leaves the dependencies' hash
  # behind their lockfile, a native module that no longer builds, or a
  # loader that no longer takes what was made ahead would otherwise be
  # found by the machine that builds the harness for the others, after
  # which none of them takes a newer one.
  the-harness-builds-whole = import ./package.nix {
    inherit pkgs;
    commit = "0000000000000000000000000000000000000000";
    committed = 0;
  };
}
