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
  # held until it's said done, read in Slack, its history read once, and
  # said done still by a daemon started after it, from the file it's
  # given to keep them in, and a
  # search says each message found and what's around one, Slack too busy
  # told apart, and a channel's notice is said a post or a thread's reply
  # by the channel's history. For the cells that sense Slack it asks a
  # stand-in mycelium what they want, reads only that, a channel's newest
  # stamp, a thread's with its count of replies, and what waits on Joel
  # from what it already read, and hands it on; with nothing wanted it asks
  # Slack nothing; a direct message, one person's or a group's and however
  # its id is lettered, is read for no cell and told of only as one more
  # waiting; a wait Slack asks for while reading for cells leaves Joel's
  # own unreads read; a sign-in of another workspace than the machine
  # names reads nothing for cells; the receptor says itself failing while
  # nothing a cell wants was read or taken; every unit read and field
  # handed on is one the machine's table says (senses.json); and a
  # message is planted in the stand-in Slack, held by
  # the daemon and served to the shell, and no word of it, of who said it
  # or of its channel's name may show in any file the daemon or its
  # mycelium wrote, its journal among them, given no file to keep what's
  # done in. A step-in holds Write in Slack's place,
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
  # It is told where to keep the messages done with, in the runtime
  # folder beside its socket, so a switch restarting it loses none of
  # them: nothing takes that file as it stops, nor systemd its folder.
  # The bots it knows are kept beside them, for the same restart. Its
  # socket is the one the notices daemon asks who Joel is in Slack, and
  # Slack's notices are judged by that with nothing given by a machine:
  # the notices daemon is told of Slack and that socket, and of no
  # program named for its level alone, and a home that takes the
  # socket away from Slack is refused, since nothing then says who he
  # is and every notice of Slack's would knock.
  slack-unreads-go-with-the-service =
    let
      # With the notices daemon, which is told whom to ask, and a
      # program named only for how far its notices reach.
      with-notices = more: [
        self.homeModules.slack
        self.homeModules.notices
        { jitsusama.quickshell.notices.senders.Tunes.level = "history"; }
        more
      ];
      home = account (bareNixos [ { home-manager.sharedModules = with-notices { }; } ]);
      unasked = account (bareNixos [
        {
          home-manager.sharedModules = with-notices {
            jitsusama.quickshell.notices.senders.Slack.posted = lib.mkForce null;
          };
        }
      ]);
      unit = home.systemd.user.services.slack-unreads;
      notices = home.jitsusama.quickshell.notices.senders.Slack;
      # What the notices daemon is told, as modules/notices/home.nix
      # writes it: a file's path in the store says its whole text. Only
      # its name is looked for, so the path is kept as plain text.
      told = builtins.unsafeDiscardStringContext "${pkgs.writeText "notices-addressed.json" (
        builtins.toJSON { slack.posted = "daemons/slack-unreads.sock"; }
      )}";
      judging = lib.concatStringsSep " " (
        lib.toList home.systemd.user.services.notices.Service.ExecStart
      );
      socket = home.systemd.user.sockets.slack-unreads;
      waiting = "${home.xdg.stateHome}/mission/waiting/slack.json";
      done = "%t/slack-unreads/done.json";
      bots = "%t/slack-unreads/bots.json";
    in
    holds "slack-unreads-go-with-the-service"
      "slack-unreads lacks a start, keyring, restart, watchdog, cleanup, socket, word, file or asker."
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
        && lib.elem "SLACK_DONE=${done}" (lib.toList unit.Service.Environment)
        && lib.elem "SLACK_BOTS=${bots}" (lib.toList unit.Service.Environment)
        && !(lib.hasInfix "%t/slack-unreads/" unit.Service.ExecStopPost)
        && !(unit.Service ? RuntimeDirectory)
        && notices.addressed == true
        && "%t/${notices.posted}" == socket.Socket.ListenStream
        && lib.hasInfix "--addressed ${told} " judging
        && lib.all (held: held.assertion) home.assertions
        && lib.any (held: !held.assertion) unasked.assertions
      );
  # The daemon reads Slack for cells only where the machine says both a
  # realm and the workspace's word: it is then told its mycelium, the
  # realm and the word, each once whether or not the machine says the
  # receptor's hosts and owners too, which it declares apart, and the
  # workspace's id only where the machine says one. With the word and no
  # realm, or a realm and no word, it is told none of them, so it asks no
  # node and reads nothing for a cell. Where it reads, the machine's table
  # of senses says Slack as a source in the workspace's word (source.nix),
  # and nowhere else, its shapes and fields those of senses.json, which
  # the reader's own tests hold it to; and the machine is warned while it
  # opens no unit of the workspace, opens one of Slack that nothing here
  # reads, says the word with no realm, or says the workspace's id with
  # no word. Where it reads, the harness's sessions are given the same
  # word to sense a thread by, in the harness's own settings beside any
  # other the machine declares, so the unit a session asks for is one the
  # daemon reads; where it doesn't, none is declared. That is held of
  # what a machine declares, not of the file its sessions read, which
  # keeps a word once given (source.nix). Each thing held is named by
  # what is wrong where it doesn't, and the check says every one that
  # failed.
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
          said:
          lib.any (words: lib.hasInfix words said) [
            "opens no unit of slack/"
            "which nothing on"
            "so there is no node to ask what cells sense of Slack"
            "so the id names a workspace nothing is read from"
          ]
        ) at.warnings;
      source = at: at.jitsusama.mycelium.senses.sources.slack or null;
      # The word the harness's sessions sense a thread they read twice by.
      sections = at: at.jitsusama.pi.harness.settings.sections or { };
      sessions = at: (sections at).slack-read-interceptor.workspace or null;
      # A setting of the harness's own that a machine declares beside it.
      budget = at: (sections at).quest-workflow.budgetWhenCapped or null;
      # Whether a machine declares the harness nothing of Slack's at all,
      # which a word declared as null is not.
      undeclared = at: !(sections at ? slack-read-interceptor);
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
      # It declares a setting of the harness's own too, for the word to
      # be merged beside.
      both = home {
        mycelium = opening [ "slack/acme/channels" ];
        slack = receptor // {
          senseWorkspace = "acme";
        };
        pi.harness.settings.sections.quest-workflow.budgetWhenCapped = "a-budget";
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
      # Slack as the table says it: each shape the reader takes
      # (senses.json), beneath the workspace's word, and its fields.
      grammar = builtins.fromJSON (builtins.readFile ./senses.json);
      said = {
        units = map (shape: [ [ "acme" ] ] ++ shape) grammar.units;
        inherit (grammar) fields about means;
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
        "one opening a unit of Slack and saying an id with no word isn't warned of each once" =
          lib.length (warned wordless) == 2
          && lib.count (lib.hasInfix "opens slack/acme/channels, which nothing on") (warned wordless) == 1
          &&
            lib.count (lib.hasInfix "jitsusama.slack.senseTeam is T0ACME, and jitsusama.slack.senseWorkspace") (
              warned wordless
            ) == 1;
        "one saying the word and no realm isn't warned that no node is asked" =
          map (lib.hasInfix "senseWorkspace is acme, and this machine says no jitsusama.mycelium.realm") (
            warned realmless
          ) == [ true ];
        "one saying the receptor alone is warned" = warned saying == [ ];
        "a machine that senses doesn't give the harness's sessions its word to sense by" =
          sessions sensing == "acme" && sessions teamed == "acme" && sessions both == "acme";
        "one that doesn't sense gives the harness's sessions a word" =
          undeclared saying && undeclared wordless && undeclared realmless;
        "one that senses and declares a harness setting of its own loses it, or the word" =
          sessions both == "acme" && budget both == "a-budget";
      };
      wrong = lib.attrNames (lib.filterAttrs (_: holding: !holding) held);
    in
    holds "slack-senses-only-a-workspace-the-machine-says"
      "Of what a machine says of sensing Slack: ${lib.concatStringsSep "; " wrong}."
      (wrong == [ ]);
  # The table a machine that senses Slack gives its node, handed to the
  # node of the mycelium locked here, started on it, with each line as
  # the reader hands one (a channel's newest, a thread's newest and
  # replies, what waits on the person alone and with its newest and
  # where, a direct message's sort; src/sense/unit.rs, waits.rs and
  # direct.rs) and a line of every shape
  # with every field senses.json says: plain, and at the longest id and
  # stamp and the largest count written here. The reader's own cases
  # hold it to senses.json and to those bounds (src/sense/unit/tests.rs
  # refuses an id, a stamp and a count one past each), and its stand-in
  # mycelium takes anything, so this is where the grammar meets the
  # mycelium a machine runs: a table the locked node won't start on, a
  # shape or a field it refuses, a line of some fields and not others
  # it won't take, or a longest it holds shorter fails here and not on
  # a machine, where a node refusing its table shuts every unit. Nothing
  # but a stamp, a count, an id or a word of the table leaves for a cell
  # by the node's own hand too: a line of a field the table doesn't
  # say, of words where a stamp belongs or of a shape of no unit must be
  # refused, and the node still take a sound line after. No cell wants
  # anything, so a line taken is passed over, which is all a reader's
  # words are held to here; what the node says of a refusal isn't read,
  # so a lock that words it otherwise passes.
  #
  # The node owns its runtime folder and reads its home and state from
  # set places, so it is started as the one user of a root of the
  # build's own (bubblewrap), which needs the build's sandbox to let a
  # user namespace be made; where it doesn't, the check says so and
  # fails, rather than passing with nothing asked.
  slack-says-its-senses-as-the-locked-node-takes-them =
    let
      machine = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.sharedModules = [ self.homeModules.slack ];
          home-manager.users.someone.jitsusama = {
            mycelium = {
              realm = "harbour";
              senses.unfenced = [ "slack/acme" ];
            };
            slack.senseWorkspace = "acme";
          };
        }
      ]);
      # The table the machine's node is started on, by its store path.
      started = lib.splitString " " (toString machine.systemd.user.services.mycelium.Service.ExecStart);
      table = lib.elemAt started (lib.lists.findFirstIndex (word: word == "--senses") null started + 1);
      mycelium = lib.getExe self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
      grammar = builtins.fromJSON (builtins.readFile ./senses.json);
      # A value of a kind, plain or the reader's longest and largest.
      plain = {
        id = "C0123ABCD";
        stamp = "1796497200.000200";
        count = 4;
      };
      longest = {
        id = lib.concatStrings (lib.genList (_: "C") 32);
        stamp = "${lib.concatStrings (lib.genList (_: "1") 23)}.000200";
        count = 999999999;
      };
      # A line of `shape` with every field, its values taken from `of`.
      line =
        of: shape:
        builtins.toJSON {
          unit = lib.concatStringsSep "/" (
            [
              "slack"
              "acme"
            ]
            ++ map (level: if lib.isList level then lib.head level else of.${level}) shape
          );
          fields = lib.mapAttrs (
            _: kind: if lib.isList kind then lib.head kind else of.${kind}
          ) grammar.fields;
        };
      # A line of UNIT with FIELDS alone, as the reader hands one.
      said =
        unit: fields:
        builtins.toJSON {
          inherit fields;
          unit = "slack/acme/${unit}";
        };
      handed = [
        (said "channels/C0123ABCE" { latest = plain.stamp; })
        (said "channels/C0123ABCF/1796497200.000300" {
          latest = plain.stamp;
          replies = plain.count;
        })
        (said "channels/D0123ABCE" { sort = "direct"; })
        (said "mentions/U0123ABCE" { waiting = 0; })
        (said "mentions/U0123ABCF" {
          waiting = plain.count;
          latest = plain.stamp;
          where = plain.id;
        })
      ];
      sound = handed ++ map (line plain) grammar.units ++ map (line longest) grammar.units;
      one =
        fields:
        builtins.toJSON {
          inherit fields;
          unit = "slack/acme/channels/C0123ABCD";
        };
      # Lines no reader may hand on, each alone.
      unsound = [
        (one { name = "planted-words"; })
        (one { latest = "planted words"; })
        (one { where = "planted-words"; })
        (one { replies = "many"; })
        (builtins.toJSON {
          unit = "slack/acme/people/U0123ABCD";
          fields.waiting = 1;
        })
      ];
      lines = pkgs.writeText "sound" (lib.concatLines sound);
      refused = pkgs.writeText "unsound" (lib.concatLines unsound);
    in
    pkgs.runCommandLocal "slack-says-its-senses-as-the-locked-node-takes-them"
      {
        nativeBuildInputs = [
          pkgs.bubblewrap
          pkgs.coreutils
        ];
      }
      ''
        bash ${./tests/locked-node-takes-senses.sh} ${mycelium} ${table} ${lines} ${refused}
        touch $out
      '';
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
      cp ${./SlackReadThere.js} SlackReadThere.js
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
        cp ${./SlackReadThere.js} SlackReadThere.js
        cp ${../quickshell/Hearing.js} Hearing.js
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
  # Search Slack asks and keeps words naming a member every object has as
  # it does any, by SlackSearch.qml itself in offscreen Quickshell beside a
  # stand-in daemon, Provider, words and message row (tests/search.qml).
  # The case says how many it held as it ends, and that line is read: an
  # exit of 0 from a shell that ran no case would pass without it. Read
  # for the very count, since any count from one up let a loop that
  # stopped early pass, and one loop over five words holds 35 of them
  # (a council, 2026-12-09); a case added moves the count here.
  slack-search-keeps-any-words =
    pkgs.runCommandLocal "slack-search-keeps-any-words" { }
      # Kept in Nix because each line copies a file Nix gives it beside the
      # case, sets what Quickshell runs it with, or reads what it logged.
      ''
        mkdir -p runtime shell && chmod 700 runtime
        cd shell
        cp ${./SlackSearch.qml} SlackSearch.qml
        cp ${../quickshell/Hearing.js} Hearing.js
        cp ${./tests/stand-ins/Daemon.qml} Daemon.qml
        cp ${./tests/stand-ins/Provider.qml} Provider.qml
        cp ${./tests/stand-ins/SlackMessage.qml} SlackMessage.qml
        cp ${./tests/stand-ins/SlackSays.qml} SlackSays.qml
        cp ${./tests/stand-ins/Words.qml} Words.qml
        cp ${./tests/search.qml} shell.qml
        export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
        export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
        ${shellFolderLint}
        timeout 60 ${lib.getExe' graphical.pkgs.quickshell "qs"} -p shell.qml > ../said 2>&1 \
          || { cat ../said; exit 1; }
        cat ../said
        ended="Search Slack kept any words: 51 held"
        grep -q "$ended\$" ../said \
          || { echo "no line ending '$ended' among what the case said"; exit 1; }
        touch $out
      '';
}
