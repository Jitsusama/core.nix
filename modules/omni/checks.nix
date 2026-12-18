# The checks of omni, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
let
  # Every command the table runs, wherever it sits: the system's, a noun's
  # own or an action's.
  runsIn =
    value:
    if builtins.isList value then
      lib.concatMap runsIn value
    else if builtins.isAttrs value then
      lib.optional (value ? runs) value.runs
      ++ lib.concatMap runsIn (builtins.attrValues (removeAttrs value [ "runs" ]))
    else
      [ ];
  routes = runsIn (lib.importJSON ./routes.json);
  # Those of them that run mycelium, each once, and those that run
  # open-work.
  myceliumRuns = lib.unique (lib.filter (words: lib.head words == "mycelium") routes);
  openWorkRuns = lib.unique (lib.filter (words: lib.head words == "open-work") routes);
  # The words of a route that name its command: those before its first flag.
  commandOf =
    words:
    lib.concatStringsSep " " (
      lib.take (lib.lists.findFirstIndex (lib.hasPrefix "-") (lib.length words) words) words
    );
  # A word a line of fields parted by tabs carries as it is: not an
  # empty one, which a reader runs into its neighbour, nor one holding
  # a tab or a line break, which it would read as two.
  carried = word: word != "" && !(lib.hasInfix "\t" word) && !(lib.hasInfix "\n" word);
  # A line for each of `runs`, its fields parted by tabs: the command it
  # means, then its words after the program's name, as omni hands them
  # over. A route with a word no line carries stops the check there,
  # rather than being asked as other words than omni would hand over.
  asksOf =
    runs:
    pkgs.writeText "omni-routes-asked" (
      lib.concatMapStrings (
        words:
        assert lib.assertMsg (lib.all carried words)
          "omni's route ${builtins.toJSON words} holds an empty word, a tab or a line break";
        lib.concatStringsSep "\t" ([ (commandOf words) ] ++ lib.tail words) + "\n"
      ) runs
    );
  asks = asksOf myceliumRuns;
  locked = self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
in
{
  # A route can name a command of mycelium's that the mycelium core locks
  # doesn't have, which omni's own tests can't see: they hold the table
  # to itself. So the locked program is asked for the help of each of the
  # table's mycelium commands, with the route's own words. It refuses a
  # command or a flag it lacks, and its usage line names the command it
  # read, so a word it took as a name, as `cells` takes any, is caught
  # too. A route written ahead of its command fails here until the lock
  # moves, and a lock whose mycelium renamed one fails until the route
  # moves with it. Whether a running node answers the command is
  # mycelium's to say, since a node is kept through a switch.
  omni-runs-only-what-mycelium-takes =
    pkgs.runCommandLocal "omni-runs-only-what-mycelium-takes" { }
      ''
        bash ${./runs-what-mycelium-takes.sh} ${locked}/bin/mycelium ${asks}
        touch $out
      '';

  # The asking script, shared with mycelium's check of core's callers,
  # passes a table the program takes; fails a refused command saying
  # whose and where to change it, and a command it reads as another
  # saying how it reads, without blaming the lines it took; and fails a
  # table that asks nothing (runs-what-mycelium-takes-test.sh).
  omni-asks-say-why-mycelium-refused =
    pkgs.runCommandLocal "omni-asks-say-why-mycelium-refused" { }
      ''
        $BASH ${./runs-what-mycelium-takes-test.sh} ${./runs-what-mycelium-takes.sh}
        touch $out
      '';

  # The script that asks open-work reads help/1, the terminal kit's own
  # record of a command, where mycelium's reads clap's usage line, so it
  # has a test of its own, against a stand-in on every system: it passes
  # a table the program takes; fails, saying which route, once, and
  # where to change it, a command refused, read as another, hung on
  # whether or not it heeds being stopped, answered without help/1, or
  # that is a group or kept only to refuse; asks the routes after a
  # command that reads what it is given; passes over a line with no word
  # and reads a last line with no line break; ends at a program that
  # couldn't be started, or at no jq to read with, blaming no route; and
  # fails a table that asks nothing (runs-what-open-work-takes-test.sh).
  omni-asks-say-why-open-work-refused =
    pkgs.runCommandLocal "omni-asks-say-why-open-work-refused" { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        $BASH ${./runs-what-open-work-takes-test.sh} ${./runs-what-open-work-takes.sh}
        touch $out
      '';

  # A route's words reach each asking script as a line of fields parted
  # by tabs, so a route holding a word no line carries is refused where
  # the file is made: here a route of plain words is made into one, and
  # one with a tab, a line break or an empty word is not.
  omni-asks-refuse-a-word-tabs-cant-part =
    pkgs.runCommandLocal "omni-asks-refuse-a-word-tabs-cant-part"
      {
        made = map (route: lib.boolToString (builtins.tryEval "${asksOf [ route ]}").success) [
          [
            "open-work"
            "show"
          ]
          [
            "open-work"
            "list\t--json"
          ]
          [
            "open-work"
            "list\n"
          ]
          [
            "open-work"
            ""
          ]
        ];
      }
      ''
        [ "$made" = "true false false false" ] || { echo "made, in turn: $made"; exit 1; }
        touch $out
      '';

  # clippy finds nothing in omni, its tests included.
  omni-passes-clippy = passesClippy "omni-passes-clippy" (pkgs.callPackage ./package.nix { });

  # omni's tests run as it builds: core's table reads, a table whose words
  # would name two things is refused, every action routes to its command
  # with every word after it, an answer to an ask runs mycelium's send
  # with --proposes ahead of any word typed, a hypha is listed and shown
  # by mycelium's hyphae and started by its sprout, watching the flumen runs
  # mycelium's watch, holding a machine's link off runs mycelium's
  # hold-off, going to a session runs the portal with no word added,
  # open work is shown and listed by open-work's own two words, a
  # program the path lacks is said not to be on this machine,
  # help after an action alone is omni's, a flag before
  # the action that would seem to hold is refused, each action answers
  # help under its part saying what it runs, the root, each part and each
  # noun typed bare answer their help on a screen, a mistyped word is put
  # right at each level, a renamed noun or action answers by its old
  # word, and a leaf's help asked as text draws the options the command
  # it runs says are its own, asked of a stand-in here, with the page as
  # it was where that command isn't there, hangs or answers no help/1.
  omni-routes-every-word = pkgs.callPackage ./package.nix { };
}
# What is built for Linux alone is checked only there: open-work, and
# the portal, whose tests run on a pseudo-terminal, which the checks'
# builders, all Linux, have.
// onLinux {
  # open-work is built from this tree, for Linux alone, and nothing
  # joined the table's words to its own: commands-agree runs its commands
  # by a list of its own, which a rename inside open-work would move and
  # the table's not. So the open-work built here is asked for the help
  # of each command the table runs. It refuses a word it doesn't hold,
  # and its help names the command it read, so a route fails here
  # until it moves with the command, each said with whose it is and
  # where to change it; a route to a group, which runs nothing, or to a
  # command kept only to refuse, fails, and so does a table that runs
  # none of open-work's, as this check
  # would then hold nothing. A flag in a route is not held: the kit
  # answers help before it refuses one it lacks.
  omni-runs-only-what-open-work-takes =
    pkgs.runCommandLocal "omni-runs-only-what-open-work-takes" { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        bash ${./runs-what-open-work-takes.sh} ${
          pkgs.callPackage ../open-quests/open-work/package.nix { }
        }/bin/open-work ${asksOf openWorkRuns}
        touch $out
      '';

  # omni's tests hold what it becomes on Tab past a route to a command
  # that completes, and no test of its own runs that command. Here the
  # omni and the portal built from this tree are joined: asked as the
  # kit's script asks about `omni mycelium session go -`, omni answers
  # the portal's own options, which only the portal knows. A table that
  # that says the portal completes when it doesn't, or an omni that
  # stopped handing Tab on, offers none of them. What was offered is
  # printed first, so a failure's log says which it was.
  omni-hands-tab-to-the-portal =
    pkgs.runCommandLocal "omni-hands-tab-to-the-portal"
      {
        nativeBuildInputs = [
          (pkgs.callPackage ./package.nix { })
          (pkgs.callPackage ../portal/package.nix { })
        ];
      }
      ''
        omni __complete -- mycelium session go - > offered
        cat offered
        grep -q '^--hold' offered
        touch $out
      '';
}
