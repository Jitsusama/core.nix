# The harness's door for a line said into the void
# (scripts/void-line.ts), which the launcher's agents daemon runs at
# each Return on the talk line (../../agents/src/void.rs): it writes
# the line down, sends it to the live cell that claims it, or says none
# does, so the shell starts one. The daemon runs it outside any
# session's fence and as the person's own line, so it is the harness as
# this repository holds it, laid out in the store as pi-fence's is
# (../fence-run/harness.nix) and run by the store's node, where no
# fenced command can write it. The version pi-packages installs lies
# under the account's home, which a session there may write.
{
  callPackage,
  lib,
  nodejs,
}:
let
  program = callPackage ../fence-run/harness.nix { };
in
# The door's words as the daemon is handed them: the store's node, told
# not to warn of the harness's package.json at every line, and the
# door, each path its own store path. The daemon's unit adds the places
# it reads and writes after them (../../agents/home.nix).
lib.extendDerivation true {
  words = [
    (lib.getExe nodejs)
    "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"
    "${program}/scripts/void-line.ts"
  ];
} program
