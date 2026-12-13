# The harness as the programs core runs from the store read it: this
# repository's own harness folder (../../../harness) as the tree being
# built holds it, with yaml beside it. pi-fence (package.nix) and the
# reader of sessions' logs (../recall-reader/package.nix) are both
# scripts of it, run by the store's node, so one copy serves the two and
# neither waits on a revision named here: a change to the harness's
# fence or to what it writes in a log is the programs' at the commit
# that makes it.
{
  bash,
  fetchurl,
  lib,
  runCommandLocal,
}:
let
  # The folder less its tests, which no program loads and which are more
  # than half of it, and less the packages a checkout installs beside
  # it, which a tree read from a folder rather than from git would bring
  # along. Read by its files, so the copy moves only when one of them
  # does, where the folder's own path would move with every commit.
  source = lib.fileset.toSource {
    root = ../../../harness;
    fileset = lib.fileset.difference ../../../harness (
      lib.fileset.unions [
        ../../../harness/tests
        (lib.fileset.maybeMissing ../../../harness/node_modules)
      ]
    );
  };
  # The programs load yaml, pi-fence for its census and the reader by
  # way of what reads a quest's documents, and no other package: their
  # other imports are only types. It is the version the harness's
  # pnpm-lock.yaml locks, which the build below holds it to, so a head
  # that moves yaml in the lock fails here until this follows: the same
  # tarball as the lock's sha512, named here by its sha256.
  yamlVersion = "2.9.0";
  yaml = fetchurl {
    url = "https://registry.npmjs.org/yaml/-/yaml-${yamlVersion}.tgz";
    hash = "sha256-AI+iBMsbpwDgJyugRau/Cab/5jRW6BRrqXysbCrR75E=";
  };
in
# Node looks for a package in node_modules beside the real path of the
# file importing it, so the harness is copied in beside it, not linked.
runCommandLocal "pi-harness-programs" { } ''
  ${lib.getExe bash} ${./harness.sh} ${source} ${yaml} ${yamlVersion} $out
''
