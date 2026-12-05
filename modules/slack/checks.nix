# The checks of slack, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  graphical,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  shellFolderLint,
  ...
}:
# slack-people serves the Linux desktop's shell, and builds only on Linux.
onLinux {
  # slack-people's tests run as it builds: who Slack knows by an address is
  # read from its answer, by a search a profile confirms where a grid
  # refuses the look-up, with whether they're active, away or in a huddle
  # and their status while it lasts; one it knows nobody by said so, a
  # sign-in it refuses said once and nobody more asked about, who each
  # address is found once, kept across a restart, and how they are asked
  # each time, their conversation with Joel found in plain words, asking
  # ahead taken only after a step-in, finding their conversation once and
  # never asking how they are, nothing but reads ever asked, and with no sign-in
  # nothing asked at all, said so; and slack-unreads keeps what wants Joel in
  # a file, whole, each conversation named once, signed out kept as such,
  # with no sign-in no file, and over its socket what's unread, what Joel
  # read last and how Slack stands are listed and watched, each record
  # said only as it changes and gone once read, each message wanting Joel
  # held until it's said done, read in Slack, its history read once, and a
  # search says each message found and what's around one, Slack too busy
  # told apart, and a channel's notice is said a post or a thread's reply
  # by the channel's history. For the cells that sense Slack it asks a
  # stand-in mycelium what they want, reads only that, a channel's newest
  # stamp, a thread's with its count of replies, and what waits on Joel
  # from what it already read, and hands it on; with nothing wanted it asks
  # Slack nothing; and a message is planted in the stand-in Slack, held by
  # the daemon and served to the shell, and no word of it, of who said it
  # or of its channel's name may show in any file the daemon or its
  # mycelium wrote, its journal among them. A step-in holds Write in Slack's place,
  # looking in Slack, until Slack answers, or no one at this address once
  # it finds nobody; Reply in Slack leads while Joel owes an answer, and a
  # conversation waits on whoever owes the other. A stand-in on the
  # machine answers for Slack.
  slack-finds-who-it-knows = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in slack-people, its tests included.
  slack-passes-clippy = passesClippy "slack-passes-clippy" (pkgs.callPackage ./package.nix { });
  # sign-in-program's tests run as it builds: a sign-in's token is taken
  # trimmed, slow, ending after its output or once a hold writing it is
  # let go; one failing, printing nothing, missing, printing what isn't
  # text or past the most is none; one hanging, lingering or printing for
  # good runs over, and what it started is killed with it.
  sign-in-program-never-waits-for-good = pkgs.callPackage ./sign-in-program/package.nix { };
  # clippy finds nothing in sign-in-program, its tests included.
  sign-in-program-passes-clippy = passesClippy "sign-in-program-passes-clippy" (
    pkgs.callPackage ./sign-in-program/package.nix { }
  );
  # slack-unreads starts at login, reads pi's sign-in from the keyring,
  # comes back as the new one after a switch, is restarted once its
  # watchdog hears nothing, and takes its ask in For You with it however
  # it stops, so For You never shows what nothing is keeping current.
  # Its socket is systemd's, so it stays when the daemon stops, and both
  # start at login without the file pi kept its sign-in in before the
  # keyring, which the daemon reads through a reader of pi's own item.
  slack-unreads-go-with-the-service =
    let
      home = account (bareNixos [ { home-manager.sharedModules = [ self.homeModules.slack ]; } ]);
      unit = home.systemd.user.services.slack-unreads;
      socket = home.systemd.user.sockets.slack-unreads;
      waiting = "${home.xdg.stateHome}/mission/waiting/slack.json";
    in
    holds "slack-unreads-go-with-the-service"
      "slack-unreads lacks its start, keyring, switch restart, watchdog, ask cleanup, socket or words."
      (
        # Each start is listed, as home-manager takes ExecStart.
        lib.any (lib.hasInfix waiting) (lib.toList unit.Service.ExecStart)
        && lib.hasInfix waiting unit.Service.ExecStopPost
        && !(home.systemd.user.paths ? slack-unreads)
        && lib.elem "default.target" unit.Install.WantedBy
        && unit.Unit.X-SwitchMethod == "restart"
        && unit.Service.WatchdogSec > 0
        && unit.Service.NotifyAccess == "main"
        && !(lib.hasInfix "%t/daemons/slack-unreads.sock" unit.Service.ExecStopPost)
        && socket.Socket.ListenStream == "%t/daemons/slack-unreads.sock"
        && !(socket.Unit ? ConditionPathExists)
        && lib.elem "slack-unreads.socket" unit.Unit.Requires
        # Handed the launcher's vocabulary, its rows are said in it.
        && lib.any (lib.hasPrefix "LAUNCHER_WORDS=/nix/store/") (lib.toList unit.Service.Environment)
        && lib.any (lib.hasSuffix "-slack-sign-in") (lib.toList unit.Service.Environment)
      );
  # The daemon reads Slack for cells only where the machine says both a
  # realm and the workspace's word: it is then told its mycelium, the
  # realm and the word, and not the receptor's hosts and owners, which a
  # machine declares apart. With the word and no realm, or a realm and no
  # word, it is told none of them, so it asks no node and reads nothing
  # for a cell.
  slack-senses-only-a-workspace-the-machine-says =
    let
      told =
        settings:
        lib.toList
          (account (bareNixos [
            self.nixosModules.workstation
            {
              home-manager.sharedModules = [ self.homeModules.slack ];
              home-manager.users.someone.jitsusama = settings;
            }
          ])).systemd.user.services.slack-unreads.Service.Environment;
      sensing = told {
        mycelium.realm = "harbour";
        slack.senseWorkspace = "acme";
      };
      wordless = told { mycelium.realm = "harbour"; };
      realmless = told { slack.senseWorkspace = "acme"; };
      names = prefix: lib.any (lib.hasPrefix prefix);
      silent = environment: !(names "MYCELIUM" environment) && !(names "SLACK_SENSE_" environment);
    in
    holds "slack-senses-only-a-workspace-the-machine-says"
      "slack-unreads isn't told its workspace, node and realm together, or is told one alone."
      (
        lib.elem "SLACK_SENSE_WORKSPACE=acme" sensing
        && lib.elem "MYCELIUM_REALM=harbour" sensing
        && names "MYCELIUM=/nix/store/" sensing
        && !(names "SLACK_RECEPTOR_" sensing)
        && silent wordless
        && silent realmless
      );
  # A Slack message's one row, held or found, SlackMessage.js's, run in
  # Qt's own engine (tests/slack-message.qml).
  slack-message-is-one-row =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "slack-message-is-one-row" { } ''
      cp ${./tests/slack-message.qml} slack-message.qml
      cp ${./SlackMessage.js} SlackMessage.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml slack-message.qml
      touch $out
    '';
  # Now's Slack piece shows a count only while Slack's daemon answers and
  # Slack answered it, says why there's none when not, and names who and where,
  # SlackUnreads.js's, run in Qt's own engine (tests/slack-unreads.qml).
  slack-says-only-whats-current =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "slack-says-only-whats-current" { } ''
      cp ${./tests/slack-unreads.qml} slack-unreads.qml
      cp ${./SlackUnreads.js} SlackUnreads.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml slack-unreads.qml
      touch $out
    '';
  # Slack's notice of a message read in Slack is read in Notices once, by
  # SlackUnreads.qml itself in offscreen Quickshell beside a stand-in
  # daemon and Notices (tests/read-there.qml), and Quickshell logs no
  # binding loop doing it, which its exit alone wouldn't show.
  slack-reads-a-notice-read-there-once =
    pkgs.runCommandLocal "slack-reads-a-notice-read-there-once" { }
      # Kept in Nix because each line copies a file Nix gives it beside the
      # case, sets what Quickshell runs it with, or reads what it logged.
      ''
        mkdir -p runtime shell && chmod 700 runtime
        cd shell
        cp ${./SlackUnreads.qml} SlackUnreads.qml
        cp ${./SlackUnreads.js} SlackUnreads.js
        cp ${./tests/stand-ins/Daemon.qml} Daemon.qml
        cp ${./tests/stand-ins/Notices.qml} Notices.qml
        cp ${./tests/stand-ins/SlackSays.qml} SlackSays.qml
        cp ${./tests/read-there.qml} shell.qml
        export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
        export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
        ${shellFolderLint}
        timeout 60 ${lib.getExe' graphical.pkgs.quickshell "qs"} -p shell.qml > ../said 2>&1 \
          || { cat ../said; exit 1; }
        cat ../said
        if grep -q "Binding loop" ../said; then exit 1; fi
        touch $out
      '';
}
