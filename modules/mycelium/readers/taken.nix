# The check that the node of the mycelium locked here, started on the
# table of senses a machine gives its node, takes each line a reader may
# hand it of a source and refuses each it may not, and still takes a
# sound line after (../../slack/tests/locked-node-takes-senses.sh says
# how it is run, and what the build's sandbox must allow). One file for
# each source a module says and reads by rounds (google's and
# call-transcripts' checks.nix), beside the lines they hand (lines.nix).
{
  lib,
  pkgs,
  self,
}:
{
  # The check's name.
  name,
  # The user services of the machine's home, whose node is started on
  # the table.
  services,
  # The source, and what its reader reads in a few words, as the node's
  # refusals are read by.
  source,
  reads,
  # The lines the node must take, and those it must refuse, each alone.
  sound,
  unsound,
}:
let
  # The table the machine's node is started on, by its store path.
  started = lib.splitString " " (toString services.mycelium.Service.ExecStart);
  table = lib.elemAt started (lib.lists.findFirstIndex (word: word == "--senses") null started + 1);
  mycelium = lib.getExe self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  lines = pkgs.writeText "sound" (lib.concatLines sound);
  refused = pkgs.writeText "unsound" (lib.concatLines unsound);
in
pkgs.runCommandLocal name
  {
    nativeBuildInputs = [
      pkgs.bubblewrap
      pkgs.coreutils
    ];
  }
  ''
    bash ${../../slack/tests/locked-node-takes-senses.sh} ${mycelium} ${table} ${lines} ${refused} \
      ${source} "${reads}"
    touch "$out"
  ''
