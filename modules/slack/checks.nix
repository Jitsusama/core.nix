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
  # realm and the word, each once whether or not the machine says the
  # receptor's hosts and owners too, which it declares apart, and the
  # workspace's id only where the machine says one. With the word and no
  # realm, or a realm and no word, it is told none of them, so it asks no
  # node and reads nothing for a cell. Where it reads, the machine's table
  # of senses says Slack as a source in the workspace's word (source.nix),
  # and nowhere else; and the machine is warned while it opens no unit of
  # the workspace, or opens one of Slack that nothing here reads. Each
  # thing held is named by what is wrong where it doesn't, and the check
  # says every one that failed.
  slack-senses-only-a-workspace-the-machine-says =
    let
      home =
        settings:
        account (bareNixos [
          self.nixosModules.workstation
          {
            home-manager.sharedModules = [ self.homeModules.slack ];
            home-manager.users.someone.jitsusama = settings;
          }
        ]);
      told = at: lib.toList at.systemd.user.services.slack-unreads.Service.Environment;
      # What the switch says of Slack's units and what reads them.
      warned =
        at:
        lib.filter (
          said: lib.hasInfix "opens no unit of slack/" said || lib.hasInfix "which nothing on" said
        ) at.warnings;
      source = at: at.jitsusama.mycelium.senses.sources.slack or null;
      receptor = {
        receptorHosts = [ "code.example" ];
        receptorOwners.harbour = [ "acme" ];
      };
      opening = units: {
        realm = "harbour";
        senses.open = units;
      };
      sensing = home {
        mycelium = opening [ "slack/acme/channels" ];
        slack.senseWorkspace = "acme";
      };
      teamed = home {
        mycelium = opening [ "slack/acme" ];
        slack = {
          senseWorkspace = "acme";
          senseTeam = "T0ACME";
        };
      };
      both = home {
        mycelium = opening [ "slack/acme/channels" ];
        slack = receptor // {
          senseWorkspace = "acme";
        };
      };
      saying = home {
        mycelium.realm = "harbour";
        slack = receptor;
      };
      shut = home {
        mycelium.realm = "harbour";
        slack.senseWorkspace = "acme";
      };
      strayed = home {
        mycelium = opening [
          "slack/acme/mentions"
          "slack/other/channels"
          "slack/acmes"
        ];
        slack.senseWorkspace = "acme";
      };
      wordless = home {
        mycelium = opening [ "slack/acme/channels" ];
        slack.senseTeam = "T0ACME";
      };
      realmless = home { slack.senseWorkspace = "acme"; };
      names = prefix: lib.any (lib.hasPrefix prefix);
      once = prefix: environment: lib.count (lib.hasPrefix prefix) environment == 1;
      node = environment: once "MYCELIUM=/nix/store/" environment && once "MYCELIUM_REALM=" environment;
      silent = environment: !(names "MYCELIUM" environment) && !(names "SLACK_SENSE_" environment);
      # Slack as the table says it, in the workspace's word.
      said = {
        units = [
          [
            [ "acme" ]
            [ "channels" ]
            "id"
          ]
          [
            [ "acme" ]
            [ "channels" ]
            "id"
            "stamp"
          ]
          [
            [ "acme" ]
            [ "mentions" ]
            "id"
          ]
        ];
        fields = {
          latest = "stamp";
          replies = "count";
          waiting = "count";
          where = "id";
        };
      };
      held = {
        "a machine saying a realm and the word doesn't tell slack-unreads the word, or tells it twice" =
          lib.elem "SLACK_SENSE_WORKSPACE=acme" (told sensing) && once "SLACK_SENSE_" (told sensing);
        "one saying a realm and the word doesn't tell it the realm and its mycelium once each" =
          lib.elem "MYCELIUM_REALM=harbour" (told sensing) && node (told sensing);
        "one saying no host or owner tells it the receptor's" = !(names "SLACK_RECEPTOR_" (told sensing));
        "one saying the workspace's id doesn't tell it the id beside the word" =
          lib.elem "SLACK_SENSE_TEAM=T0ACME" (told teamed)
          && lib.elem "SLACK_SENSE_WORKSPACE=acme" (told teamed);
        "one saying the receptor's hosts and owners too doesn't tell it both, with the node once" =
          node (told both)
          && lib.elem "SLACK_SENSE_WORKSPACE=acme" (told both)
          && lib.elem "SLACK_RECEPTOR_HOSTS=code.example" (told both)
          && lib.elem "SLACK_RECEPTOR_OWNERS=harbour=acme" (told both);
        "one saying the receptor alone isn't told the node once, or is told a workspace" =
          node (told saying)
          && names "SLACK_RECEPTOR_HOSTS=" (told saying)
          && !(names "SLACK_SENSE_" (told saying));
        "one saying a realm and no word, though it says an id, tells it something of sensing" = silent (
          told wordless
        );
        "one saying the word and no realm tells it something of sensing" = silent (told realmless);
        "a machine that senses doesn't say Slack in its table of senses as the reader reads it" =
          source sensing == said && source teamed == said && source both == said;
        "one that doesn't sense says Slack in its table" =
          source saying == null && source wordless == null && source realmless == null;
        "one opening a unit of its workspace, or the workspace whole, is warned" =
          warned sensing == [ ] && warned teamed == [ ] && warned both == [ ];
        "one saying the word and opening no unit of the workspace isn't warned of it once" =
          map (lib.hasInfix "opens no unit of slack/acme,") (warned shut) == [ true ];
        "one opening units of Slack outside its workspace isn't warned of exactly those" =
          map (lib.hasInfix "opens slack/other/channels, slack/acmes, which nothing on") (warned strayed)
          == [ true ];
        "one opening a unit of Slack and saying no word isn't warned that nothing reads it" =
          map (lib.hasInfix "opens slack/acme/channels, which nothing on") (warned wordless) == [ true ];
        "one with no realm, or saying the receptor alone, is warned" =
          warned realmless == [ ] && warned saying == [ ];
      };
      wrong = lib.attrNames (lib.filterAttrs (_: holding: !holding) held);
    in
    holds "slack-senses-only-a-workspace-the-machine-says"
      "Of what a machine says of sensing Slack: ${lib.concatStringsSep "; " wrong}."
      (wrong == [ ]);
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
