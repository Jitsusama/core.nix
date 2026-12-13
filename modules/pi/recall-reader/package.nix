# The harness's reader of its own sessions' logs (scripts/pi-recall.ts),
# which a mycelium node runs to answer a search of what this machine's
# sessions wrote (../../mycelium/node-readers/recalls.nix). A node runs
# its reader outside any session's fence, so the reader is the harness
# as this repository holds it, laid out in the store as pi-fence's is
# (../fence-run/harness.nix) and run by the store's node, where no
# fenced command can write it. The version pi-packages installs lies
# under the account's home, which the switch warns of. The reader reads
# a log as this repository's harness reads one; the harness that wrote
# the log is whichever pi installed, which may be another.
{
  callPackage,
  lib,
  nodejs,
}:
let
  program = callPackage ../fence-run/harness.nix { };
in
# The reader's words as a node is handed them: the store's node, told
# not to warn of the harness's package.json at every search, and the
# reader, each path its own store path.
lib.extendDerivation true {
  words = [
    (lib.getExe nodejs)
    "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"
    "${program}/scripts/pi-recall.ts"
  ];
} program
