# The checks of the harness built whole (package.nix), beside pi's own in
# ../checks.nix.
{
  holds,
  onLinux,
  self,
  ...
}:
let
  # The harness as the flake gives it for no commit.
  unnamed = self.lib.harnessAt {
    commit = null;
    committed = null;
  };
  # The flake's own output, which says the commit the flake is read at.
  own = self.packages.x86_64-linux.harness;
in
onLinux {
  # The flake's own harness names the commit it was read at, so it moves
  # with every change to the repository and nothing could hold it as a
  # check. Built for no commit, it moves only with what is built of the
  # harness's folder, its dependencies and this recipe, and a change to
  # any of them builds it here before it merges: one that leaves the
  # dependencies' hash behind their lockfile, a native module that no
  # longer builds, an extension pi can't load, or a loader that no
  # longer takes what was made ahead would otherwise be found by the
  # machine that builds the harness for the others, after which none of
  # them takes a newer one.
  the-harness-builds-whole = unnamed;

  # The build above is the function's, and machines and their builder
  # ask the output: one of them rewired alone would pass every build
  # here and give the machines a path of another recipe, or none.
  the-flake-gives-the-harness-it-checks =
    holds "the-flake-gives-the-harness-it-checks"
      "packages.x86_64-linux.harness is not lib.harnessAt of the flake's own commit, built of the source the-harness-builds-whole builds."
      (
        own.drvPath == (self.lib.harnessAt {
          commit = self.rev or null;
          committed = if self ? rev then self.lastModified else null;
        }).drvPath
        && "${own.src}" == "${unnamed.src}"
        && own.pnpmDeps.drvPath == unnamed.pnpmDeps.drvPath
      );
}
