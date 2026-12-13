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
  # What the two programs can load, and no more: the scripts, the
  # libraries they import, the lists those read and the host's service,
  # which the libraries import from, with the package's name and lock.
  # Read by its files, so the copy moves only when one of them does:
  # the folder's own path would move with every commit, and the whole
  # folder with a word changed in a skill, moving every home that holds
  # pi-fence and, on a Mac, the file its nodes are started from.
  #
  # An import either program makes as it starts that reaches outside the
  # copy fails its checks (checks.nix, ../recall-reader/checks.nix) at
  # the head that makes it. A path read, or a file imported, only as a
  # program runs fails nothing here, so nothing the two reach then may
  # lie in the harness's extensions, skills, docs, packs or verbs, and a
  # head that makes one do so widens the copy in that head.
  source = lib.fileset.toSource {
    root = ../../../harness;
    fileset = lib.fileset.unions [
      ../../../harness/lib
      ../../../harness/data
      ../../../harness/scripts
      ../../../harness/host
      ../../../harness/package.json
      ../../../harness/pnpm-lock.yaml
    ];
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
runCommandLocal "pi-harness-programs"
  {
    # What it is laid from, for the check that the build refuses a yaml
    # the lock doesn't lock.
    passthru = { inherit source yaml; };
  }
  ''
    ${lib.getExe bash} ${./harness.sh} ${source} ${yaml} ${yamlVersion} $out
  ''
