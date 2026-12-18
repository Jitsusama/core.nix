# The checks of how a made machine's runs go to worker, gathered by
# checks.nix with every other folder's. That file's opening comment
# says what each kind of check proves.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  self,
  ...
}:
let
  inherit (shared.node) pkgs;
  shared = import ../checks-machines.nix { inherit bareNixos self; };
  inherit (shared.node.config.jitsusama.gcp-node) worker;
  # A string as its words alone, so one naming a store path is read
  # for what it says and builds nothing.
  plain = builtins.unsafeDiscardStringContext;
  # A launcher's words, built as a machine's repository builds one:
  # a level's five programs and what else is given.
  laid =
    given:
    plain
      (worker.launcher (
        {
          name = "made";
          level = "/made/level";
          cut = "/made/cut";
          treeCut = "/made/tree-cut";
          treeOwn = "/made/tree-own";
        }
        // given
      )).text;
  says = words: line: lib.hasInfix "\n${line}\n" words;
  body = builtins.readFile ./run-as-worker.sh;
  # What a launcher says before run-as-worker.sh, which a shell
  # script built in the store ends with two lines' ends of its own.
  before = words: lib.removeSuffix "${body}\n\n" words;
  # The stopper a launcher's opening names, by its place in the store.
  stopper = words: builtins.head (builtins.match ".*\nstopRuns=([^\n]*)\n.*" (before words));
  # Each word run-as-worker.sh reads as one it must be given.
  reads = lib.unique (
    lib.concatLists (builtins.filter builtins.isList (builtins.split "\\$\\{([A-Za-z]+):[?]}" body))
  );
in
onLinux {
  # A machine's launcher (run-as-worker.sh) stays beside its sudo, which
  # takes no signal of the node's and starts the command in a session of
  # its own, and at the node's stop has stop-worker-runs.sh end, as
  # worker, what that sudo began, within mycelium's ten seconds: a run
  # that sets the terminate signal aside, what it began and what it left
  # in a session its sudo began or, in one shared, in its sudo's group,
  # but no other run sharing it; its words, output, input and exit pass
  # as an exec's would, an interrupt is sudo's to pass on, and a
  # launcher that became sudo leaves its run going; a run held in a
  # scope of its own has it made in the node's slice, bound to the
  # node's unit and ordered before it, and ended nine seconds into the
  # stop and not before; and the stopper refuses any but a pid and a
  # run's own scope (a-rooms-run-ends-at-its-stop.sh).
  a-rooms-run-ends-at-its-stop =
    pkgs.runCommandLocal "a-rooms-run-ends-at-its-stop" { nativeBuildInputs = [ pkgs.util-linux ]; }
      ''
        ${lib.getExe pkgs.bash} ${./a-rooms-run-ends-at-its-stop.sh} ${./run-as-worker.sh} \
          ${./stop-worker-runs.sh}
        touch $out
      '';

  # A launcher starts a session only at a level that names one, as root
  # by the level's own program, and hands any other run to worker; a
  # sprout asked for no tree that stands in the folder every tree is
  # cut in starts nothing and says why, and one standing elsewhere
  # starts; the node's pass that lays a scratch ahead has the level's
  # program that cuts trees ahead run first, as worker, and no other
  # run has; and a launcher never told that folder starts no session
  # (a-launcher-starts-a-session-at-its-level.sh).
  a-launcher-starts-a-session-at-its-level =
    pkgs.runCommandLocal "a-launcher-starts-a-session-at-its-level" { }
      ''
        ${lib.getExe pkgs.bash} ${./a-launcher-starts-a-session-at-its-level.sh} ${./run-as-worker.sh}
        touch $out
      '';

  # The launcher the module builds for a machine's repository says each
  # program it was given, the machine's trees and stops, the system's
  # mycelium, the stopper and each program a stop is kept by, and no
  # more, then run-as-worker.sh whole, which reads no word it wasn't
  # given: a level that starts no session names none, one that does
  # names its program and level, one that cuts trees ahead names the
  # program it cuts by, and the beside launcher alone says it is one.
  # A word given with a space or a quote in it is laid as one word, a
  # trees' folder not spelt as the kernel would name it is refused as
  # the machine is built, and so is a program to cut trees ahead
  # given to a launcher that would never run it. And each level's opening asks
  # where it is by coreutils' own pwd.
  a-made-machines-launcher-says-what-its-level-was-given =
    let
      bare = laid { };
      starts = laid {
        session = "/made/session";
        sessionLevel = "strict";
      };
      beside = laid { besideOnly = true; };
      spaced = laid {
        level = "/made/a level";
        cut = "/made/it's cut";
        treeCut = "/made/tree cut";
        treeOwn = "/made/tree own";
        treeAhead = "/made/tree ahead";
        session = "/made/a session";
        sessionLevel = "strict level";
      };
      trees = shared.node.options.jitsusama.gcp-node.worker.trees.type;
    in
    holds "a-made-machines-launcher-says-what-its-level-was-given"
      "The launcher gcp-node builds for a level no longer says what the level was given, the machine's trees or stops, the system's mycelium or the stopper, so a run would go to another program than sudo's rule names, or start a session where none may."
      (
        lib.hasSuffix "${body}\n\n" bare
        && lib.all (word: lib.hasInfix "\n${word}=" (before bare)) reads
        && lib.length reads > 12
        &&
          builtins.replaceStrings [ (stopper bare) ] [ "/made/stopper" ] (before bare) == lib.concatLines [
            "#!${plain pkgs.runtimeShell}"
            "sudo=/run/wrappers/bin/sudo"
            "level=/made/level"
            "cut=/made/cut"
            "treeCut=/made/tree-cut"
            "treeOwn=/made/tree-own"
            "treeAhead=''"
            "session=''"
            "sessionLevel=''"
            "besideOnly=0"
            "stops=/var/lib/pineapple/stops"
            "trees=/srv/trees"
            "jq=${plain (lib.getExe pkgs.jq)}"
            "mv=${plain "${pkgs.coreutils}"}/bin/mv"
            "rm=${plain "${pkgs.coreutils}"}/bin/rm"
            "stopRuns=/made/stopper"
            "systemdRun=${plain "${shared.node.config.systemd.package}"}/bin/systemd-run"
            "cgroups=/sys/fs/cgroup"
            "runtimes=/run/user"
            "sleep=${plain "${pkgs.coreutils}"}/bin/sleep"
            "timeout=${plain "${pkgs.coreutils}"}/bin/timeout"
            "say=${plain "${pkgs.util-linux}"}/bin/logger"
            "mycelium=${plain (lib.getExe shared.asTaken)}"
          ]
        && lib.hasSuffix "-stop-worker-runs" (stopper bare)
        && lib.all (says spaced) [
          "level='/made/a level'"
          "cut='/made/it'\\''s cut'"
          "treeCut='/made/tree cut'"
          "treeOwn='/made/tree own'"
          "treeAhead='/made/tree ahead'"
          "session='/made/a session'"
          "sessionLevel='strict level'"
        ]
        && trees.check "/srv/trees"
        && trees.check "/srv/.trees/..kept"
        && lib.all (wrong: !trees.check wrong) [
          "/srv/trees/"
          "/srv/trees/."
          "/srv/../trees"
          "srv/trees"
          "/"
        ]
        && says starts "session=/made/session"
        && says starts "sessionLevel=strict"
        && says beside "besideOnly=1"
        && lib.all (given: !(builtins.tryEval (laid given)).success) [
          { treeAhead = "/made/tree-ahead"; }
          {
            treeAhead = "/made/tree-ahead";
            besideOnly = true;
          }
        ]
        && lib.hasPrefix "pwd=${plain "${pkgs.coreutils}"}/bin/pwd\n" (plain worker.entered)
        && lib.hasInfix (builtins.readFile ./worker-enters.sh) worker.entered
      );
}
