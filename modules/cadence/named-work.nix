# The work named for sessions, held once: home.nix declares the option
# and hands the hour's unit the file, and checks.nix reads both. It is
# apart from home.nix so that file, long already, grows by its three
# lines alone.
{ lib, pkgs }:
let
  # The file the hour reads: each session's address and its work's words.
  file = named: pkgs.writeText "cadence-named-work.json" (builtins.toJSON named);
in
{
  inherit file;
  option = lib.mkOption {
    # One line each, since each is said on a line of the hourly card.
    type = lib.types.attrsOf lib.types.singleLineStr;
    default = { };
    example = {
      ABC123 = "the split of the launcher's words";
    };
    description = ''
      The pieces of work named for sessions, each a session's address
      and the orchestrator's words for the work asked of it: one that
      lands as many changes in a row with nothing new for the person to
      see until its last. The hour leaves a session named here out of
      its count of landings in a row that gave him nothing to see, so
      its run asks nobody to steer it, and says each such run past the
      bound on a line of its own with the work's words, never judged.
      Take a line out when its work ends: its session is counted with
      the others from the next hour. Words that are blank name nothing.
      An hour run by hand is handed no file and names none.
    '';
  };
  # What the hour's unit is told of in its environment (src/hour/
  # measures/to_see/named.rs): a file, since the words hold spaces,
  # which systemd would split an environment line at.
  environment = named: "CADENCE_NAMED_WORK=${file named}";
}
