# The checks of omni, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  lib,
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
  # Those of them that run mycelium, each once.
  myceliumRuns = lib.unique (
    lib.filter (words: lib.head words == "mycelium") (runsIn (lib.importJSON ./routes.json))
  );
  # The words of a route that name its command: those before its first flag.
  commandOf =
    words:
    lib.concatStringsSep " " (
      lib.take (lib.lists.findFirstIndex (lib.hasPrefix "-") (lib.length words) words) words
    );
  # A line of the check's script for each: the command it means, then its
  # words as omni hands them over.
  asks = lib.concatMapStrings (
    words: "ask ${lib.escapeShellArgs ([ (commandOf words) ] ++ lib.tail words)}\n"
  ) myceliumRuns;
  locked = self.inputs.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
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
        export HOME=$TMPDIR
        asked=0
        failed=
        ask() {
          command=$1
          shift
          asked=$((asked + 1))
          if ! timeout 30 ${locked}/bin/mycelium "$@" --help < /dev/null > help 2> refusal; then
            echo "omni's table runs '$command', which the mycelium core locks refuses:"
            cat refusal
            failed=1
            return
          fi
          usage=$(sed -n '/^ *Usage: */{s///p;q}' help)
          case $usage in
            "$command" | "$command "[[\<-]*) ;;
            *)
              echo "omni's table runs '$command', which the mycelium core locks reads as: $usage"
              failed=1
              ;;
          esac
        }
        ${asks}
        if [ "$asked" -eq 0 ]; then
          echo "omni's table runs no mycelium command, so nothing was asked."
          exit 1
        fi
        if [ -n "$failed" ]; then
          echo "Move core's mycelium lock to one that takes each, or change the route in"
          echo "modules/omni/routes.json in the change that moves the lock."
          exit 1
        fi
        touch $out
      '';

  # clippy finds nothing in omni, its tests included.
  omni-passes-clippy = passesClippy "omni-passes-clippy" (pkgs.callPackage ./package.nix { });

  # omni's tests run as it builds: core's table reads, a table whose words
  # would name two things is refused, every action routes to its command
  # with every word after it, an answer to an ask runs mycelium's send
  # with --proposes ahead of any word typed, a hypha is listed and shown
  # by mycelium's hyphae and started by its sprout, watching the flumen runs
  # mycelium's watch, help after an action alone is omni's, a flag before
  # the action that would seem to hold is refused, each action answers
  # help under its part saying what it runs, the root, each part and each
  # noun typed bare answer their help on a screen, a mistyped word is put
  # right at each level, and a renamed noun or action answers by its old
  # word.
  omni-routes-every-word = pkgs.callPackage ./package.nix { };
}
