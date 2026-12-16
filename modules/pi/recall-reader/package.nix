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
  writeShellScript,
}:
let
  program = callPackage ../fence-run/harness.nix { };
  # The reader's words as a node is handed them: the store's node, told
  # not to warn of the harness's package.json at every search, and the
  # reader, each path its own store path.
  words = [
    (lib.getExe nodejs)
    "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"
    "${program}/scripts/pi-recall.ts"
  ];
  # The words of the same copy's reader of one session's entries
  # (scripts/pi-record.ts), which a node runs for each ask for them
  # (../../mycelium/node-readers/entries.nix), named as the reader of
  # a search is.
  entriesWords = lib.init words ++ [ "${program}/scripts/pi-record.ts" ];
in
lib.extendDerivation true {
  inherit words entriesWords;
  # The reader of a session's entries as one program, for the same
  # link and by the same reasoning as `command` below.
  entriesCommand = writeShellScript "pi-record-reader" ''
    exec ${lib.escapeShellArgs entriesWords} "$@"
  '';
  # Those words as one program, for a home to lay a link to where its
  # system links its packages (home.nix): a node handed the link runs
  # whichever reader the last switch laid, and no word of the node moves
  # when the harness does. The words themselves name the harness's copy
  # by its store path, which moves with every change to a file of it, so
  # a node handed them is started again by each switch that brings one
  # wherever a switch starts a node whose words moved, as on a Mac. It
  # is one file in the store and no command on a path: only a node runs
  # it, and what it answers is the reader's own.
  command = writeShellScript "pi-recall-reader" ''
    exec ${lib.escapeShellArgs words} "$@"
  '';
} program
