# The checks of the harness built whole (package.nix), beside pi's own in
# ../checks.nix.
{
  holds,
  lib,
  onLinux,
  pkgs,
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

  # The build above holds the harness's own extensions to their source
  # by what they register, which says nothing of a module that asks
  # where it is, since the harness's that do are run by no load, nor of
  # what the bundler refuses, since the harness holds none of it. This
  # has the bundler build a small harness that holds each, on the node
  # and the rolldown the build uses, and runs what it built beside its
  # source, in seconds and without building the harness.
  the-harness-bundler-builds-a-module-as-its-source =
    pkgs.runCommandLocal "the-harness-bundler-builds-a-module-as-its-source" { }
      ''
        ${lib.getExe unnamed.nodejs} --disable-warning=MODULE_TYPELESS_PACKAGE_JSON \
          ${./bundled-as-its-source.mjs} ${./bundled.mjs} ${unnamed.rolldown} "$PWD"
        touch $out
      '';

  # A session's carry reads each file never added for a credential with
  # gitleaks before the file goes, and believes its report only as
  # harness/lib/internal/carry/credential-files.ts tells. The harness's
  # own cases run a stand-in, so a gitleaks whose flags, rules or report
  # moved with nixpkgs would pass them all, and every carry from a
  # person's machine would then leave every such file behind. This runs
  # that read, from the harness built whole and on the node pi-carry
  # runs on, against the gitleaks an account with pi is given.
  a-carry-reads-with-the-gitleaks-it-is-given =
    pkgs.runCommandLocal "a-carry-reads-with-the-gitleaks-it-is-given" { }
      ''
        ${lib.getExe pkgs.nodejs} --disable-warning=MODULE_TYPELESS_PACKAGE_JSON \
          ${./carry-reads-with-gitleaks.mjs} ${unnamed} ${lib.getExe pkgs.gitleaks}
        touch $out
      '';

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
