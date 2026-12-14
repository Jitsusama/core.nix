# The work named for sessions, held once: home.nix declares the option
# and hands the hour's unit the file, and checks.nix reads both. It is
# apart from home.nix so that file, long already, grows by its three
# lines alone.
{ lib, pkgs }:
let
  # The file the hour reads: each session's address and its work's words.
  file = named: pkgs.writeText "cadence-named-work.json" (builtins.toJSON named);
  # Whether `name` is a session's address as a landing holds one, to the
  # letter (src/hour/owing.rs, `address`): six to eight capitals and
  # digits, a capital among them. The hour matches a name whole, so one
  # in small letters or with a blank beside it would name nobody.
  address = name: builtins.match "[A-Z0-9]{6,8}" name != null && builtins.match "[0-9]+" name == null;
  # Words a line of the card can hold: not blank, and no tab, line end
  # or other such mark within them, each of which the hour drops. One
  # line end may close them, as a string written over lines ends, since
  # the hour takes the blanks round them off. Held on each line's own
  # value, after the module system has settled it, so a line set under
  # `lib.mkIf` or at a priority is read as its words, and one refused is
  # named in the error.
  words = lib.types.strMatching "[^[:cntrl:]]*[^[:cntrl:][:space:]][^[:cntrl:]]*\n?" // {
    description = "words that aren't blank and hold no tab or line end within them";
  };
  # Held where it's set, so a line that could name nobody stops the
  # build that brings it in: the hour drops it, saying so in its
  # journal alone, and the orchestrator would go on being asked to
  # steer its session. The names are held as the value is read, by
  # their names alone, so the error says which line it is.
  held =
    named:
    let
      nobody = lib.filter (name: !address name) (lib.attrNames named);
    in
    if nobody == [ ] then
      named
    else
      throw "jitsusama.cadence.namedWork names ${
        lib.concatMapStringsSep ", " builtins.toJSON nobody
      }, which is no session's address: six to eight capitals and digits, a capital among them.";
in
{
  inherit file;
  option = lib.mkOption {
    type = lib.types.attrsOf words;
    apply = held;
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
      its run asks nobody to steer it, and says every session named on
      a line of its own each hour, with its work's words and its run,
      never judged. Name the address `cadence landed` lists the run
      under: a change merged for its writer is the writer's only where
      the merger's note says so. Take a line out when its work ends:
      its session is counted with the others from the next hour. An
      hour run by hand is handed no file, names none and says so.
    '';
  };
  # What the hour's unit is told of in its environment (src/hour/
  # measures/to_see/named.rs): a file, since the words hold spaces,
  # which systemd would split an environment line at.
  environment = named: "CADENCE_NAMED_WORK=${file named}";
}
