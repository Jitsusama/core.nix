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
  # libraries they import and the lists those read, with the package's
  # name and lock, as the harness's own test of pi-fence lays its copy
  # (harness/tests/scripts/pi-fence.test.ts). Not the host's service:
  # two libraries import from it, which only extensions import, and it
  # loads a package this copy doesn't lay, so a head that leads either
  # program there adds it and that package in that head.
  # Read by its files, so the copy moves only when one of them does:
  # the folder's own path would move with every commit, and the whole
  # folder with a word changed in a skill, moving every home that holds
  # pi-fence. A Mac's nodes are started from a file that names pi-fence
  # by the profile's link (../../mycelium/home.nix), so none starts
  # again when the copy does move. That holds while a Mac's node is told
  # no other program of this copy by its store path: the reader of
  # sessions' logs is one, which pi tells a node on Linux alone, and
  # which a Mac that says its own names by the link pi lays to it
  # (../recall-reader/home.nix's `recallReader`).
  #
  # An import either program makes as it starts that reaches outside the
  # copy fails its checks (checks.nix, ../recall-reader/checks.nix) at
  # the head that makes it. A path read, or a file imported, only as a
  # program runs fails nothing here, so nothing the two reach then may
  # lie in the harness's extensions, host, skills, docs, packs or verbs,
  # and a head that makes one do so widens the copy in that head.
  # cadence reads a merge to those six alone as one no switch brings
  # (../../cadence/src/records.rs), so that head takes the folder it
  # widens into out of that list too.
  source = lib.fileset.toSource {
    root = ../../../harness;
    fileset = lib.fileset.unions [
      ../../../harness/lib
      ../../../harness/data
      ../../../harness/scripts
      ../../../harness/package.json
      ../../../harness/pnpm-lock.yaml
    ];
  };
  # The programs load yaml, pi-fence for its census and the reader by
  # way of what reads a quest's documents, and no other package: their
  # other imports are only types. It is the version the harness's
  # pnpm-lock.yaml locks, which the build below holds it to, so a head
  # that moves yaml in the lock fails here until this follows. The
  # tarball is held to the lock too: it is fetched by the lock's own
  # hash of it, and the build refuses a hash the lock doesn't give that
  # version.
  yamlVersion = "2.9.0";
  yamlIntegrity = "sha512-2AvhNX3mb8zd6Zy7INTtSpl1F15HW6Wnqj0srWlkKLcpYl/gMIMJiyuGq2KeI2YFxUPjdlB+3Lc10seMLtL4cA==";
  yaml = fetchurl {
    url = "https://registry.npmjs.org/yaml/-/yaml-${yamlVersion}.tgz";
    hash = yamlIntegrity;
  };
in
# Node looks for a package in node_modules beside the real path of the
# file importing it, so the harness is copied in beside it, not linked.
runCommandLocal "pi-harness-programs"
  {
    # What it is laid from, for the checks that the build refuses a yaml
    # the lock doesn't lock and that the copy holds no more than is said.
    passthru = {
      inherit
        source
        yaml
        yamlVersion
        yamlIntegrity
        ;
    };
  }
  ''
    ${lib.getExe bash} ${./harness.sh} ${source} ${yaml} ${yamlVersion} ${yamlIntegrity} $out
  ''
