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
  # The harness said to be of a commit and a time, as a machine asks
  # for it and as no tree with changes gives it by itself.
  stand = "0123456789abcdef0123456789abcdef01234567";
  said =
    committed:
    self.lib.harnessAt {
      commit = stand;
      inherit committed;
    };
  one = said 1;
  manager = (builtins.fromJSON (builtins.readFile ../../../harness/package.json)).packageManager;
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
  # here and give the machines a path of another recipe, or none. A
  # tree with changes has no commit, so there the output is the build
  # above and says nothing of the form a machine takes: the function
  # is asked for a commit and a time of its own as well, and must give
  # a harness named for them, of the same source and dependencies, and
  # another for another time. Two things beside, which the build can't
  # see: that nixpkgs' pnpm is the one the harness names, and that no
  # `.gitattributes` at the top makes a commit's archive, which the
  # machines read, another harness than the checkout built here.
  the-flake-gives-the-harness-it-checks =
    holds "the-flake-gives-the-harness-it-checks"
      "One of these is untrue: packages.x86_64-linux.harness is lib.harnessAt of the flake's own commit; lib.harnessAt of a commit and a time is named for the commit, differs by the time and is built of the source and the dependencies the-harness-builds-whole builds; nixpkgs' pnpm_12 is harness/package.json's packageManager; the repository has no .gitattributes at its top."
      (
        own.drvPath == (self.lib.harnessAt {
          commit = self.rev or null;
          committed = if self ? rev then self.lastModified else null;
        }).drvPath
        && "${own.src}" == "${unnamed.src}"
        && own.pnpmDeps.drvPath == unnamed.pnpmDeps.drvPath
        && one.version == "0.1.0-${builtins.substring 0 8 stand}"
        && one.drvPath != unnamed.drvPath
        && one.drvPath != (said 2).drvPath
        && "${one.src}" == "${unnamed.src}"
        && one.pnpmDeps.drvPath == unnamed.pnpmDeps.drvPath
        && manager == "pnpm@${unnamed.pnpm.version}"
        && !builtins.pathExists ../../../.gitattributes
      );
}
