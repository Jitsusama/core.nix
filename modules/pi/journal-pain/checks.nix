# The checks of a journal line saying a program's pain, which pi's
# checks.nix gathers beside its own, kept apart since they change with
# default.nix and the script it runs, beside it.
{
  account,
  holds,
  lib,
  macWorkstation,
  onLinux,
  pkgs,
  workstation,
  ...
}:
let
  # What the Linux workstation's account runs to follow its journal.
  follower = (account workstation).systemd.user.services.pi-journal-pain;
  # A unit's value, which the account's module may hold as a list of one.
  one = value: lib.head (lib.toList value);
  ran = lib.splitString " " (one follower.Service.ExecStart);
  rows = import ./lines.nix;
  places = import ./places.nix;
  # Whether a row is one the count takes and its source still writes:
  # a program the count can name, a process, a unit and a slice the
  # journal can, a kind of pain, words of a length the count keeps with
  # no digit in them, and one line of the file it names that opens its
  # words as the row says, where it says, and holds every word the row
  # looks for, none of them part of the line's pattern. Where it says
  # its program counted it, or that its line names what it is about, it
  # says so as yes or no and says how the line opens. A line that names
  # what it is about is held whole, as its reading holds it: one line of
  # the source opens as the row says, fills in one word and then says
  # the words it keeps under the name the row gives, and nothing more;
  # the line that keeps them opens them as the row's one `holds` says;
  # and a line closes them as its `ends` says. A line that names nothing
  # and whose source keeps its fixed parts apart is held to them as they
  # are kept: an array under the name the row gives, of the row's
  # opening and then each of its words, a line each and nothing more;
  # and to what the row says the source writes where it builds the line
  # from them, each on a line of it, so a line built another way fails
  # with the array untouched. Words a row says its line lacks are words
  # the program prints, as those it looks for are. Every opening and
  # word is plain letters, since a line the journal kept as bytes is
  # read by those alone, and so is what a row says its program's logger
  # opens a line with, which no source says and nothing more holds.
  sound =
    row:
    let
      counted = row.counted or false;
      named = row.named or false;
      under = row.under or "";
      ends = row.ends or "";
      worded = line: lib.all (held: lib.hasInfix held line) row.holds;
      written = line: lib.hasInfix "\"${row.opens or ""}" line && worded line;
      plain = words: builtins.match "[ -~]*" words != null;
      printed = words: builtins.match "[^{}\\]*" words != null && plain words;
      source = lib.splitString "\n" (builtins.readFile row.said);
      says = words: lib.any (lib.hasInfix words) source;
      whole =
        builtins.match "[A-Z][A-Z_]*" under != null
        && ends != ""
        && printed ends
        && lib.length row.holds == 1
        && says "\"${row.opens}{} {${under}}\""
        && says "${under}: &str = \"${lib.head row.holds}"
        && says "${ends}\";";
      parts = [ row.opens ] ++ row.holds;
      built = row.written or [ ];
      kept =
        builtins.match "[A-Z][A-Z_]*" under != null
        && built != [ ]
        && lib.all says built
        && lib.hasInfix (lib.concatStringsSep "\n" (
          [ "const ${under}: [&str; ${toString (lib.length parts)}] = [" ]
          ++ map (part: "    \"${part}\",") parts
          ++ [ "];" ]
        )) (builtins.readFile row.said);
    in
    builtins.match "[A-Za-z0-9_.][A-Za-z0-9_.-]{0,59}" row.program != null
    && builtins.match "[A-Za-z0-9_.-]{1,15}" row.comm != null
    && builtins.match "[a-z0-9-]+" row.unit != null
    && builtins.match "[a-z0-9-]+" row.slice != null
    && builtins.isBool counted
    && builtins.isBool named
    && (!(counted || named || under != "") || (row.opens or "") != "")
    && lib.all printed (
      [
        (row.opens or "")
        (row.logged or "")
      ]
      ++ row.holds
      ++ (row.lacks or [ ])
    )
    && lib.all (lacked: lacked != "") (row.lacks or [ ])
    && (row.logged or "so") != ""
    && lib.elem row.kind [
      "failed"
      "refused"
    ]
    && builtins.match "[^0-9\n]{1,160}" row.words != null
    && row.holds != [ ]
    && lib.all (held: held != "") row.holds
    && (
      if named then
        whole
      else if under != "" then
        kept
      else
        lib.any written source
    );
  # The words of each row whose program counted its line, said here a
  # second time: `counted` makes one line sore, so a row that gains or
  # loses the word fails until this says so too.
  countedWords = [ "was refused at its bar" ];
  # The rows that name an array of their line's fixed parts.
  arrayed = lib.filter (row: (row.under or "") != "" && !(row.named or false)) rows;
  # Whether the file a place names still says it, as a quoted word that
  # begins so: a slice alone is said without the stroke that ends it.
  stands = place: lib.hasInfix "\"${lib.removeSuffix "/" place.part}" (builtins.readFile place.said);
in
# They read the Linux workstation's own units, which a Mac can't evaluate.
onLinux {
  # One unit of the account's follows its journal for as long as its
  # session lasts, in the background, begun again a minute after it ends,
  # given the count's script, journalctl, the table and the reading of a
  # line, only where the harness's count is installed; and a Mac gets none.
  pi-has-a-journal-entry-say-a-pain =
    holds "pi-has-a-journal-entry-say-a-pain"
      "The unit that says the journal's pains into the harness's count isn't wanted by the account's session, runs outside background.slice, isn't begun again a minute after it ends, isn't given the count's script, journalctl, the table and the reading of a line, runs where the harness has no count, or a Mac is given one."
      (
        follower.Install.WantedBy == [ "default.target" ]
        && follower.Service.Slice == "background.slice"
        && follower.Service.Restart == "always"
        && follower.Service.RestartSec == "1min"
        && lib.length ran == 5
        && lib.hasSuffix "/bin/pi-journal-pain" (lib.elemAt ran 0)
        && lib.hasSuffix "/current/scripts/own-pain.ts" (lib.elemAt ran 1)
        && one follower.Unit.ConditionPathExists == lib.elemAt ran 1
        && lib.hasSuffix "/bin/journalctl" (lib.elemAt ran 2)
        && lib.hasSuffix "-pi-journal-pain-lines.json" (lib.elemAt ran 3)
        && lib.hasSuffix "-pain-of.jq" (lib.elemAt ran 4)
        && !((account macWorkstation).systemd.user.services ? pi-journal-pain)
      );

  # Each line the table reads as a pain is one the count takes and the
  # source it names still writes, so a line reworded in a program's
  # source fails here rather than being read by nothing from then on.
  pi-reads-words-their-programs-still-write =
    holds "pi-reads-words-their-programs-still-write"
      "A row of modules/pi/journal-pain/lines.nix names a program or a kind the count doesn't take, or a process, unit or slice the journal couldn't, tells it words that are empty, too long or hold a digit, looks for no words, for a brace or backslash or for other than plain letters, says other than yes or no whether its program counted it or its line names what it is about, says either of a line with no opening, names what its line is about without its source saying the line whole so, is counted and not among the words checks.nix lists as counted, names an array of its line's fixed parts that its source doesn't keep whole as the row's opening and words in their order, or builds the line from in the ways the row says, says its line lacks words, or that its logger opens it with words, that are empty, hold a brace or backslash or are not plain letters, or looks for an opening and words that no one line of the source file it names writes any more; or a row whose words no source says, or whose opening none does, is read as sound."
      (
        lib.all sound rows
        && map (row: row.words) (lib.filter (row: row.counted or false) rows) == countedWords
        && lib.all (
          row:
          !sound (row // { holds = row.holds ++ [ "words no source says" ]; })
          && !sound (row // { opens = "never opens so "; })
          && !sound (row // { holds = [ "{}" ]; })
          && !sound (row // { counted = "yes"; })
          && !sound (row // { named = "yes"; })
          && !sound (removeAttrs row [ "opens" ] // { counted = true; })
          && !sound (removeAttrs row [ "opens" ] // { named = true; })
          && !sound (removeAttrs row [ "opens" ] // { under = "WORDS"; })
          && !sound (
            row
            // {
              opens = row.opens or "so ";
              named = false;
              under = "NO_SUCH_WORDS";
            }
          )
          && !sound (
            row
            // {
              opens = row.opens or "so ";
              named = false;
              under = row.under or "WORDS";
              holds = row.holds ++ [ "a part too many" ];
            }
          )
          && !sound (row // { lacks = [ "" ]; })
          && !sound (row // { lacks = [ "{}" ]; })
          # A word that is not plain letters is refused though no source
          # need say what a line lacks.
          && !sound (row // { lacks = [ "«" ]; })
          && !sound (row // { logged = "«"; })
          && !sound (row // { logged = ""; })
        ) rows
        # The array's parts are held in their order, and the line to how
        # the source builds it: shown on each row that names an array,
        # there being one, by its words turned about, which are the same
        # words and as many, and by a line of its building the source
        # doesn't say.
        && arrayed != [ ]
        && lib.all (
          row:
          !sound (row // { holds = lib.reverseList row.holds; })
          && !sound (row // { written = row.written ++ [ "built some other way" ]; })
          && !sound (removeAttrs row [ "written" ])
        ) arrayed
        && lib.all (
          row:
          !sound (
            row
            // {
              opens = row.opens or "so ";
              named = true;
              under = "NO_SUCH_WORDS";
              ends = row.ends or "so";
            }
          )
          && !sound (
            row
            // {
              opens = row.opens or "so ";
              named = true;
              under = row.under or "WORDS";
              ends = "never ends so";
            }
          )
        ) rows
      );

  # Each of the agents' units a line with the fields is not heard from,
  # and the person's part of them, is still said by the file it names,
  # so a slice or a unit renamed there fails here rather than letting
  # an agent's line through, or shutting a program of core's out.
  pi-knows-the-agents-places-as-their-owners-say-them =
    holds "pi-knows-the-agents-places-as-their-owners-say-them"
      "A place in modules/pi/journal-pain/places.nix is no longer said by the file it names, there are none of the agents', or one doesn't end where a unit's name goes on."
      (
        places.agents != [ ]
        && lib.all stands (places.agents ++ places.persons)
        && lib.all (place: builtins.match ".*[/-]" place.part != null) (places.agents ++ places.persons)
      );

  # The program the unit runs is held to each case in hears-a-pain.sh,
  # with a stand-in count and journalctl: which lines it says and under
  # what name, which it passes over, where it begins, how often it says
  # one pain, and that the count failing fails nothing. It is given the
  # table the unit is given too, so every row of that counts a line made
  # of its own words.
  pi-hears-a-pain-in-the-journal =
    pkgs.runCommandLocal "pi-hears-a-pain-in-the-journal" { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        ${lib.getExe pkgs.bash} ${./hears-a-pain.sh} \
          ${lib.elemAt ran 0} ${lib.elemAt ran 4} ${lib.elemAt ran 3}
        touch $out
      '';
}
