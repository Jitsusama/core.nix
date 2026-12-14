# The checks of the launcher's Spec, which the folder's checks.nix gathers
# with every other place's; its opening comment says why each place keeps
# its own.
{
  account,
  copied,
  graphical,
  launcherOnNiri,
  lib,
  noFonts,
  pkgs,
  qs,
  shellFolderLint,
  ...
}:
let
  # A check that a place reads what the cadence-spec daemon itself serves,
  # over a stand-in for cadence. Spec's and Asked For's differ only in the
  # stand-in, the shell's files the place takes beyond these, the place's
  # QML and the case, and in how the case runs: once, unless `runs` says.
  servedOver =
    {
      name,
      standIn,
      takes,
      place,
      case,
      runs ? "timeout 60 ${qs} -p shell.qml",
    }:
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what the shell runs them with.
    pkgs.runCommandLocal name { } ''
      export HOME=$TMPDIR
      printf '#!%s\nexec %s %s "$@"\n' ${pkgs.runtimeShell} ${pkgs.runtimeShell} ${standIn} \
        > cadence
      chmod +x cadence
      ${copied (
        [
          "Daemon.qml"
          "Fuzzy.js"
          "Options.qml"
          "Words.qml"
          "launcher/Provider.qml"
          "launcher/ReadyRows.qml"
          "launcher/words.json"
        ]
        ++ takes
      )}
      cp ${place} launcher/${baseNameOf place}
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      cp ${case} shell.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/PlaceCase.qml} PlaceCase.qml
      cp ${../../../tests/lib/Until.qml} Until.qml
      mkdir -p runtime/daemons
      chmod 700 runtime
      export XDG_RUNTIME_DIR=$PWD/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      export CADENCE_SPEC=${lib.getExe (pkgs.callPackage ../../cadence/spec/package.nix { })}
      export CADENCE=$PWD/cadence WORDS=${(import ../launcher/words.nix).file}
      ${runs}
      touch $out
    '';
in
{
  # Spec reads what the cadence-spec daemon itself serves, run here over a
  # stand-in for cadence (modules/cadence/tests/served-stand-in.sh), twice:
  # once printing two axes, one out of spec with a reading inside it, which
  # it gives as the head the daemon says with the alert glyph, which Agents'
  # Spec row shows, the axes in the order served, each a step in, and the
  # out axis's reading inside it; and once failing, as cadence does when it
  # can't run, which it gives as the daemon's unread head with no axis
  # (modules/quickshell/tests/spec-served.qml).
  the-launcher-reads-spec-from-its-daemon = servedOver {
    name = "the-launcher-reads-spec-from-its-daemon";
    standIn = ../../cadence/tests/served-stand-in.sh;
    takes = [ ];
    place = ../../cadence/Spec.qml;
    case = ../tests/spec-served.qml;
    runs = ''
      for read in rows unread; do
        rm -f runtime/daemons/cadence-spec.sock
        SPEC_READ=$read timeout 60 ${qs} -p shell.qml
      done
    '';
  };

  # Asked For reads what the cadence-spec daemon itself serves, run here over
  # a stand-in for cadence (modules/cadence/tests/asked-stand-in.sh), twice:
  # once printing two sessions' rows with what each has open inside, which it
  # gives as served, warning, Return on one talking to its session only
  # where Agents holds it and copying his words where not; and once
  # failing, as cadence does when it can't run, which it gives as the
  # daemon's unread head with no rows. Both times it says it's still asking
  # before the daemon answers, and gives no answer of its own once the
  # daemon stops (modules/quickshell/tests/asked-served.qml).
  the-launcher-says-what-you-asked-for = servedOver {
    name = "the-launcher-says-what-you-asked-for";
    standIn = ../../cadence/tests/asked-stand-in.sh;
    takes = [ "launcher/Seen.js" ];
    place = ../../cadence/Asked.qml;
    case = ../tests/asked-served.qml;
    runs = ''
      for read in rows unread; do
        rm -f runtime/daemons/cadence-spec.sock
        ASKED_READ=$read timeout 60 ${qs} -p shell.qml
      done
    '';
  };

  # On the whole launcher, over cadence-spec itself and a stand-in for cadence
  # printing a file the cases rewrite, Agents finds Spec once as it's typed
  # there, where its own rows are the agents daemon's alone, with the cursor
  # staying on it as the daemon's answer changes, and a step held in Spec takes
  # the rows the daemon serves after a restart (modules/quickshell/tests/
  # spec-on-niri-test.py). `spend-watch serve` gives Agents' other part,
  # Budgets, so a - out of Now is held to making neither again while what
  # each is made of stands, and Budgets to going while spend-watch is down.
  # Spec's place among the parts is held in Qt's own engine
  # (tests/ranking.qml); the order here is the cadence module's.
  agents-lists-spec-once-on-niri = launcherOnNiri {
    name = "agents-lists-spec-once-on-niri";
    tests = ../tests/spec-on-niri-test.py;
    given = [
      "CADENCE_SPEC=${lib.getExe (pkgs.callPackage ../../cadence/spec/package.nix { })}"
      "SPEC_ROWS=${../../cadence/tests/served-stand-in.sh}"
      "WORDS=${(import ../launcher/words.nix).file}"
      "SPEND_WATCH=${lib.getExe (pkgs.callPackage ../../spend-watch/package.nix { })}"
    ];
    shell.launcher.providers.spec = {
      order = 54;
      source = ../../cadence/Spec.qml;
    };
  };
}
