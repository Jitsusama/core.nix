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
  # Those of them that run mycelium, less its name, a line each.
  myceliumWords = lib.unique (
    map (words: lib.concatStringsSep " " (lib.tail words)) (
      lib.filter (words: lib.head words == "mycelium") (runsIn (lib.importJSON ./routes.json))
    )
  );
  locked = self.inputs.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
in
{
  # A route can name a command of mycelium's that the mycelium core locks
  # doesn't have yet, which omni's own tests can't see: they hold the
  # table to itself. So each of the table's mycelium commands is asked
  # for its help of the locked program, which answers for a command it
  # has and refuses one it lacks. A route written ahead of its command
  # fails here until the lock moves.
  omni-runs-only-what-mycelium-takes =
    pkgs.runCommandLocal "omni-runs-only-what-mycelium-takes"
      {
        words = lib.concatLines myceliumWords;
        passAsFile = [ "words" ];
      }
      ''
        export HOME=$TMPDIR
        failed=
        count=0
        while read -r line; do
          count=$((count + 1))
          # shellcheck disable=SC2086
          if ! ${locked}/bin/mycelium $line --help > /dev/null 2> refusal; then
            echo "omni runs 'mycelium $line', which the mycelium core locks refuses:"
            cat refusal
            failed=1
          fi
        done < "$wordsPath"
        if [ "$count" -eq 0 ]; then
          echo "omni's table runs no mycelium command, so nothing was asked."
          exit 1
        fi
        [ -z "$failed" ]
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
