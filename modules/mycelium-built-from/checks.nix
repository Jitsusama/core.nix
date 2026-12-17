# The checks of the module that says which commit of core a machine's
# system was built from, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
# The first reads machines' evaluations and runs nothing; the second
# runs the one command the module's step runs, and the step itself
# where its folder can't be made. Neither boots a machine: that the
# step runs as a machine starts, after /etc is laid and with /var/lib
# there, and what the clock reads as the unit runs, is read on the
# first machine that takes it. The third reads a Mac's evaluation the
# same way.
{
  bareDarwin,
  bareNixos,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
let
  # A commit as git writes one and the second it was made, both made up,
  # and a machine handed them as the module is handed core's own.
  one = "0123456789abcdef0123456789abcdef01234567";
  made = 1700000000;
  handed =
    commit:
    bareNixos [
      (import ./nixos.nix {
        inherit commit;
        floor = made;
      })
    ];
  whole = handed one;
  # The same machine handed the commit whole and a floor of another kind.
  floored =
    floor:
    bareNixos [
      (import ./nixos.nix {
        commit = one;
        inherit floor;
      })
    ];
  # What the node reads the commit from and what keeps the moment.
  file = "mycelium/system.json";
  moment = "/var/lib/mycelium-system/since";
  says = machine: machine.config.environment.etc ? ${file};
  keeps = machine: machine.config.system.activationScripts ? mycelium-system-since;
  beats = machine: machine.config.systemd.services ? mycelium-system-since;
  silent = machine: !says machine && !keeps machine && !beats machine;
  unit = machine: machine.config.systemd.services.mycelium-system-since;
  said = machine: builtins.fromJSON machine.config.environment.etc.${file}.text;
  step = machine: machine.config.system.activationScripts.mycelium-system-since;
  since = import ./since.nix pkgs;
  # Words as text alone: a search is refused words that name a build.
  plain = builtins.unsafeDiscardStringContext;
  ran = machine: plain (step machine).text;
  runs = machine: words: lib.hasInfix (plain "${lib.getExe since} ${words} ||") (ran machine);
  # The machine a machine repository gets: the module as core gives it,
  # handed what the flake is. A tree with changes is no one commit.
  given = bareNixos [ self.nixosModules.mycelium-built-from ];
  # The node's reader, whose two paths are these two.
  reader = builtins.readFile ../../mycelium/src/facts/built_from.rs;
  # A Mac handed the same, and what its activation runs once /etc is
  # laid.
  mac =
    commit: floor:
    bareDarwin [
      (import ./darwin.nix { inherit commit floor; })
    ];
  macWhole = mac one made;
  after = machine: plain machine.config.system.activationScripts.postActivation.text;
  # The command as a Mac's own packages build it, which is another
  # build than this system's, with the words it is handed.
  macKeep =
    machine: words:
    lib.splitString " " (plain "${lib.getExe (import ./since.nix machine.pkgs)} ${words}");
  macRuns =
    machine: words:
    lib.hasInfix "${lib.concatStringsSep " " (macKeep machine words)} ||" (after machine);
  macBeats = machine: machine.config.launchd.daemons ? mycelium-system-since;
  daemon = machine: machine.config.launchd.daemons.mycelium-system-since.serviceConfig;
  macSilent =
    machine:
    !says machine && !macBeats machine && !lib.hasInfix "mycelium-system-since" (after machine);
  macGiven = bareDarwin [ self.darwinModules.mycelium-built-from ];
in
onLinux {
  # A machine whose configuration imports the module, handed a commit
  # whole, says that commit and no more in the file a node reads it
  # from, and keeps the moment by a step that waits for /etc and is
  # handed the same commit, the file the node reads and the second the
  # commit was made. A unit runs the same command with the same words
  # once more in each boot, after the time target. A switch starts again
  # what its targets want that isn't running and ends as failed where a
  # unit stands failed, so the unit stays as run and ends well whatever
  # the command says. Handed none, as a core taken by a path is, or anything
  # that isn't forty of 0-9 and a-f, as a dirty tree's word, it lays
  # none of the three; nor does it handed a floor that is no count of
  # seconds above nought. The module core gives is handed the commit
  # and the moment the flake is, where it is one, and lays nothing
  # where it is none. The two paths are the ones the node's reader holds. That no
  # role or example takes it is every-module-meets-the-others' to hold,
  # by the tree's own words.
  mycelium-a-system-says-the-commit-it-was-built-from =
    holds "mycelium-a-system-says-the-commit-it-was-built-from"
      (
        "A NixOS machine handed a whole commit doesn't say it alone in /etc/mycelium/system.json "
        + "and keep when it first met it by a step after /etc handed that commit, the node's file "
        + "and the commit's moment; or no unit runs those same words once in a boot after the "
        + "time target, staying as run so no switch starts it again and ending well whatever "
        + "they say so it fails none; or one handed none, a short one, one in capitals "
        + "or one with more after it lays something, or one handed no floor, nought, one below "
        + "nought, a fraction or one in text does; or the module core gives isn't handed the "
        + "flake's own commit and moment; or the node's reader names other paths."
      )
      (
        says whole
        && keeps whole
        && said whole == { commit = one; }
        && (step whole).deps == [ "etc" ]
        && runs whole "${one} ${moment} ${toString made}"
        &&
          plain (unit whole).serviceConfig.ExecStart
          == plain "-${lib.getExe since} ${one} ${moment} ${toString made}"
        && (unit whole).serviceConfig.Type == "oneshot"
        && (unit whole).serviceConfig.RemainAfterExit == true
        && (unit whole).wantedBy == [ "multi-user.target" ]
        && (unit whole).wants == [ "time-sync.target" ]
        && (unit whole).after == [ "time-sync.target" ]
        && !(unit whole).restartIfChanged
        && lib.all (commit: silent (handed commit)) [
          null
          (lib.substring 0 39 one)
          (lib.toUpper one)
          "${one}-dirty"
          "${one}0"
        ]
        && lib.all (floor: silent (floored floor)) [
          null
          0
          (-1)
          1.5
          (toString made)
        ]
        && (
          if self ? rev then
            said given == {
              commit = self.rev;
            }
            && runs given "${self.rev} ${moment} ${toString self.lastModified}"
          else
            silent given
        )
        && lib.hasInfix ''commit: "/etc/${file}".into()'' reader
        && lib.hasInfix ''since: "${moment}".into()'' reader
      );

  # A Mac whose configuration imports the module says the same commit
  # in the same file and runs the same command, its own build of it
  # with the same words, in the step nix-darwin runs once it has laid
  # /etc, and once more by a daemon as it is loaded, which isn't kept
  # running. Handed no whole commit or no floor it lays none of the
  # three, and the module core gives a Mac is handed the flake's own
  # commit and moment, where it is one.
  mycelium-a-mac-says-the-commit-its-system-was-built-from =
    holds "mycelium-a-mac-says-the-commit-its-system-was-built-from"
      (
        "A Mac handed a whole commit doesn't say it alone in /etc/mycelium/system.json and "
        + "keep when it first met it in the step after /etc is laid, by its own build of the "
        + "command handed that commit, the node's file and the commit's moment; or no daemon "
        + "runs those same words once as it is loaded, without being kept running; or one "
        + "handed none, a short one, one with more after it, no floor, nought or one in text "
        + "lays something; or the module core gives a Mac isn't handed the flake's own commit "
        + "and moment."
      )
      (
        says macWhole
        && said macWhole == { commit = one; }
        && macRuns macWhole "${one} ${moment} ${toString made}"
        && lib.hasInfix "couldn't be kept" (after macWhole)
        && macBeats macWhole
        &&
          map plain (daemon macWhole).ProgramArguments == macKeep macWhole "${one} ${moment} ${toString made}"
        && (daemon macWhole).RunAtLoad
        && (daemon macWhole).KeepAlive == null
        && lib.all (commit: macSilent (mac commit made)) [
          null
          (lib.substring 0 39 one)
          (lib.toUpper one)
          "${one}-dirty"
          "${one}0"
        ]
        && lib.all (floor: macSilent (mac one floor)) [
          null
          0
          (-1)
          1.5
          (toString made)
        ]
        && (
          if self ? rev then
            said macGiven == {
              commit = self.rev;
            }
            && macRuns macGiven "${self.rev} ${moment} ${toString self.lastModified}"
            &&
              map plain (daemon macGiven).ProgramArguments
              == macKeep macGiven "${self.rev} ${moment} ${toString self.lastModified}"
          else
            macSilent macGiven
        )
      );

  # The command the step runs writes one whole line the first time it
  # meets a commit, leaves that line and its file alone at every later
  # run of the same commit, writes another commit's by a rename that
  # leaves the old line whole for whoever holds it, writes again a line
  # the node wouldn't take, leaves nothing beside the line, writes
  # nothing while the clock reads before the commit was made, refuses a
  # folder that isn't its own and a line that is a link, and fails
  # where its folder can't be made or a folder stands where the line
  # should. The step ends well where the line can't be kept, and says
  # so.
  mycelium-a-system-keeps-when-it-first-met-its-commit =
    pkgs.runCommandLocal "mycelium-a-system-keeps-when-it-first-met-its-commit" { }
      ''
        bash ${./since-test.sh} ${lib.getExe since} ${pkgs.writeText "since-step" (step whole).text}
        touch $out
      '';
}
