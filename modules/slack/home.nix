# Slack's keys, for the launcher to list over its window, whose app id is
# slack, Slack as one of People's sources, and what in Slack wants Joel as
# one of what's on in Now. Slack comes from wherever
# the machine gets it, so this lists its keys and installs nothing of
# Slack's own; a machine with Slack imports it. Slack takes no settings
# for its keys, so these are its own, from its help's list for Windows and
# Linux.
#
# slack-unreads also says Slack's receptor to the machine's realm: how many
# messages wait on Joel, and each change one of them links to, as
# owner/name#N, on the hosts and of the owners declared here alone
# (src/receptor.rs). A machine declaring no realm, host or owner says
# nothing.
#
# And it reads Slack for the realm's cells that sense it, where the machine
# says the workspace's word (senseWorkspace): each round it asks the node
# which channels, threads and mentions cells want, reads those with the
# sign-in it already holds, and hands the node a stamp, a count and ids,
# never a message's words (src/sense.rs). So no cell holds a Slack sign-in
# or asks Slack anything to wait on a thread, and a channel a cell comes to
# want needs no line here. A machine saying no word reads nothing for cells.
# The source is said to the machine's nodes beside it (source.nix).
{
  mycelium,
  people,
  quickshell,
}:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  grouped = group: map (key: key // { inherit group; });
  # Who Slack knows by an address, only ever read (slack-people), and
  # what in Slack wants Joel (slack-unreads).
  lookUp = pkgs.callPackage ./package.nix { };
  credentials = "${config.xdg.configHome}/agentic-harness/slack/credentials.json";
  # Prints pi's Slack sign-in from the desktop's keyring, or says the
  # keyring is locked (keyring.nix).
  keyring = pkgs.callPackage ./keyring.nix { };
  # Where Slack's ask of Joel waits, beside each quest's in For You
  # (WaitingOnYou.qml), named so no quest's address is it.
  waiting = "${config.xdg.stateHome}/mission/waiting/slack.json";
  # Where slack-unreads keeps the messages done with, so a restart, as a
  # switch brings, loses none of the day's from History (src/done.rs):
  # the runtime folder, as its socket is, which a fenced session is given
  # one of its own in place of and which is never on a disk. No
  # RuntimeDirectory of the unit's, which systemd would take as it stops.
  done = "%t/slack-unreads/done.json";
  # Where it keeps which of his direct messages are a bot's, beside
  # those, so a restart knows them before its rounds have named every
  # conversation again (src/bots.rs).
  bots = "%t/slack-unreads/bots.json";
  # The launcher's vocabulary, which the rows slack-unreads serves are
  # said in (src/rows.rs), and slack-people's facts of someone
  # (src/person.rs).
  words = pkgs.writeText "words.json" (builtins.toJSON config.jitsusama.quickshell.launcher.words);
  inherit (config.jitsusama.slack)
    receptorHosts
    receptorOwners
    senseTeam
    senseWorkspace
    ;
  realm = config.jitsusama.mycelium.realm or null;
  says = realm != null && receptorHosts != [ ] && receptorOwners != { };
  senses = realm != null && senseWorkspace != null;
  # Every realm's owners are given, so an owner declared for two is named
  # in neither, joined by ';' into one word, since systemd splits an
  # unquoted item at whitespace, as repos' receptor gives them.
  owned = name: owners: "${name}=${lib.concatStringsSep "," owners}";
  # The node is named once, to whichever of the two the machine declares:
  # each is off without its own words, so one never starts the other.
  receptor =
    lib.optionals (says || senses) [
      "MYCELIUM=${lib.getExe mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default}"
      "MYCELIUM_REALM=${realm}"
    ]
    ++ lib.optionals says [
      "SLACK_RECEPTOR_HOSTS=${lib.concatStringsSep "," receptorHosts}"
      "SLACK_RECEPTOR_OWNERS=${lib.concatStringsSep ";" (lib.mapAttrsToList owned receptorOwners)}"
    ]
    ++ lib.optional senses "SLACK_SENSE_WORKSPACE=${senseWorkspace}"
    ++ lib.optional (senses && senseTeam != null) "SLACK_SENSE_TEAM=${senseTeam}";
  word = lib.types.strMatching "[A-Za-z0-9._-]+";
in
{
  options.jitsusama.slack.receptorHosts = lib.mkOption {
    type = lib.types.listOf (lib.types.strMatching "[A-Za-z0-9][A-Za-z0-9.-]*\\.[A-Za-z0-9.-]+");
    default = [ ];
    example = [ "github.com" ];
    description = ''
      The hosts whose pull request links, in a Slack message waiting on
      Joel, the Slack receptor names to mycelium as changes. None by
      default, and with none the receptor is never said.
    '';
  };

  options.jitsusama.slack.receptorOwners = lib.mkOption {
    type = lib.types.attrsOf (lib.types.listOf word);
    default = { };
    example = {
      work = [ "some-company" ];
    };
    description = ''
      The owners whose changes each realm's Slack receptor names, by
      realm; mycelium is told them too, and takes no other owner's change.
      An owner listed under two realms is named in neither.
    '';
  };

  options.jitsusama.slack.senseWorkspace = lib.mkOption {
    # A word of a table of senses, as mycelium takes one and as
    # src/sense.rs does: it is a unit's part and one of a list the table
    # says.
    type = lib.types.nullOr (lib.types.strMatching "[a-z][a-z0-9-]{0,31}");
    default = null;
    example = "acme";
    description = ''
      The word this machine gives the Slack workspace it is signed in to,
      the second part of every unit cells sense of it, as
      `slack/acme/channels/C0123`. With it and a realm, the Slack daemon
      asks that realm's node, and no other realm's, what its cells sense
      of Slack, reads only that, and the source is said in the machine's
      table of senses. None by default, and with none nothing is read
      for a cell.

      Every reading is made with the person's own sign-in, so a unit
      `jitsusama.mycelium.senses` opens is a reading granted to the cells
      it opens it to: a stamp, a count and ids of a channel or thread the
      person can read, never a word of a message. No direct message is
      read, one person's or a group's, whatever is opened: what sort a
      conversation is is Slack's to say, never read from its id nor
      from the list Slack files it in, so each is asked of once
      (`conversations.info`, a reading too) and read only where Slack
      says it is a channel. What Slack says is a channel is read as
      one whatever its list held it as before: a conversation Slack
      turns from a group's direct messages into a channel is asked
      of anew once the list of direct messages drops it. One Slack
      itself answered is a direct message stays shut while a unit
      names it, until the daemon starts again. A cell sensing what
      waits on the person is
      told how many messages wait, direct ones counted among them, and
      of a direct message nothing else: not its stamp, nor which
      conversation it is in. Nothing is opened by this word alone, and
      the machine is warned while no unit of the workspace is, or while
      the word is said with no realm.

      A unit Slack keeps failing on, or won't read, is left some rounds
      before it is asked of again, and a conversation Slack won't say
      the sort of is left longer. Each such rest, and each stop held
      against a conversation, lasts only while the daemon runs: one
      started again, as at each change of the machine, asks of every
      unit anew, so a unit Slack fails on stops two rounds of reading
      again after each start.

      A node reads its table as it starts, and no change of the machine
      starts one again, while the Slack daemon starts again at each. So
      the word holds from the node's next start: until then the node
      refuses a cell's sense of Slack and tells the daemon no cell
      wants any, so nothing is read, and the daemon's journal says so
      with the reminder that a node opens these units only as it
      starts, until a cell has wanted one of this word since the
      daemon started, which shows the node opens them. Where a later
      change alters what the table takes of the source, a node still
      running refuses what the daemon hands it: the receptor then says
      failing, and the daemon's journal says once that the node must
      start again. The machine's mycelium must be of a build that reads
      a table's `sources`: an earlier one takes no table saying one and
      shuts every unit, those of changes too.
    '';
  };

  options.jitsusama.slack.senseTeam = lib.mkOption {
    # An id as Slack gives one.
    type = lib.types.nullOr (lib.types.strMatching "[A-Z0-9]{1,32}");
    default = null;
    example = "T0123ABCD";
    description = ''
      The id Slack gives the workspace `senseWorkspace` names. Where it
      is said, a sign-in of any other workspace reads nothing for cells,
      so another workspace's channels are never told under this one's
      word. None by default, and then the first workspace the daemon
      finds itself signed in to is the one read under the word until the
      daemon starts again, its id said once in the daemon's journal so
      it can be written here: a sign-in of another workspace after it
      reads nothing for cells, as does one naming no workspace. The
      machine is warned while this is said and the word isn't.
    '';
  };

  imports = [
    ../keys/home.nix
    ../subvolumes/home.nix
    ./source.nix
    people
    quickshell
    # Told mycelium, slack-unreads says its receptor each half minute by
    # running it, which writes the receptor's record in the nodes' state
    # folder, so that folder's move is told of it.
    (import ../mycelium/state-subvolume/writers.nix {
      when = says || senses;
      writers = [ "slack-unreads.service" ];
    })
  ];

  config = {
    # Slack's IndexedDB and LevelDB commits each wait on a write and fsync,
    # which in the home's own tree wait their turn behind every agent's. Joel
    # opens Slack himself, so nothing waits on the move, and a Slack opened
    # partway through it keeps its folder where it is until Slack next quits.
    jitsusama.subvolumes.folders.".config/Slack" = { };

    xdg.configFile = {
      # A Slack conversation's one row, which every surface showing one
      # takes (SlackConversation.qml), a message's, wherever it's listed
      # (SlackMessage.qml), what in Slack wants him, watched on Slack's
      # daemon (SlackUnreads.qml), and For You's rows of it, as the daemon
      # serves them (SlackRows.qml).
      "quickshell/SlackConversation.qml".source = ./SlackConversation.qml;
      "quickshell/SlackMessage.qml".source = ./SlackMessage.qml;
      "quickshell/SlackMessage.js".source = ./SlackMessage.js;
      "quickshell/SlackRows.qml".source = ./SlackRows.qml;
      "quickshell/SlackUnreads.qml".source = ./SlackUnreads.qml;
      "quickshell/SlackUnreads.js".source = ./SlackUnreads.js;
      "quickshell/SlackReadThere.js".source = ./SlackReadThere.js;
    };

    # Slack's daemon tells a busy channel's post from a reply in a thread
    # Joel follows, which its notices say alike, over its socket below.
    # It says there what he set in Slack too, his names and the channels
    # that tell him every message, so Slack's notices are judged by who
    # he is in it with nothing typed on any machine. Only by default: a
    # machine that says false has Slack's judged by its level alone.
    jitsusama.quickshell.notices.senders.Slack = {
      posted = "daemons/slack-unreads.sock";
      addressed = lib.mkDefault true;
    };

    # What in Slack wants Joel, wearing the chat mark; right after the mail,
    # as VKCF3Z placed it, since both keep.
    jitsusama.quickshell.margin.pieces.slack = {
      order = 62;
      source = ./NewSlack.qml;
      label = "slack";
      tier = "when";
      mark = "chat";
    };

    # Why Slack can't be checked, said on its program row rather than in
    # Now, with Sign In first while it's signed out; after Tuple's and
    # GIMP's, beside the desktop's actions.
    jitsusama.quickshell.launcher.providers.slack-program = {
      order = 47;
      source = ./SlackProgram.qml;
    };

    # Write in Slack for anyone Slack knows by one of their addresses, through
    # the harness's Slack sign-in, read only (Joel, 2026-10-28). It's the
    # first source asked, since a message is the lightest way to reach
    # someone, before a call or a mail (VKCF3Z, 3bbad443). With no sign-in,
    # nothing is asked. The people daemon serves Slack's part of a person
    # whole, its act, conversation and facts ready, so it has no QML source.
    jitsusama.people.sources.slack = {
      order = 5;
      # Write in Slack stands in its place, looking in Slack, from the first
      # rows of someone Joel steps into while Slack is asked, and lights
      # there once it answers, rather than coming in below what's drawn. The
      # people daemon serves that place, so the shell makes no row of it.
      holds = "verb:person:slack";
      # Slack's reader, run by the people daemon alone, which asks it only
      # what a client of the daemon asks, or ahead of those it lists. It's
      # handed the vocabulary through env, which becomes slack-people, since
      # the daemon runs a source's command as it's given.
      daemon = [
        "${pkgs.coreutils}/bin/env"
        "LAUNCHER_WORDS=${words}"
        "SIGN_IN_KEYRING=${keyring}"
        (lib.getExe lookUp)
        credentials
      ];
      # How someone stands in Slack, worded by the daemon for each entry it
      # serves and for those it lists in order: which of People's words (words.json) each
      # presence is, a presence People doesn't know said as it is, and their
      # status's emoji after it.
      stands = {
        field = "presence";
        words = {
          active = {
            word = "active";
            order = 0;
          };
          "in a huddle" = {
            word = "huddle";
            order = 1;
          };
          away = {
            word = "away";
            order = 2;
          };
        };
        others = true;
        mark = "emoji";
      };
    };

    # Search Slack for ‹words›, the act ending every search while Slack is
    # signed in, asked of Slack's daemon once Joel steps in (SlackSearch.qml).
    jitsusama.quickshell.launcher.providers.slack-search = {
      order = 51;
      source = ./SlackSearch.qml;
    };

    # What in Slack is unread, held by Slack's daemon for Now's Slack piece
    # and Slack's Unread: direct messages with unreads, mentions of him, his
    # mentions in threads and channels merely unread; and the conversations
    # he read last, for Slack's Recent. Read only, and started at login,
    # reading the sign-in afresh at each ask, so it's taken once pi signs in
    # to Slack. While Slack refuses that sign-in, signing in again waits in
    # For You, in the file of what waits on Joel that's Slack's own beside
    # each quest's.

    # Slack's daemon's socket, held by systemd whether or not it runs, so the
    # shell asking while it starts, or starts again, waits on it rather than
    # finding no socket and trying again blind (Quickshell warns of each,
    # every 2 s).
    systemd.user.sockets.slack-unreads = {
      Unit.Description = "Where the shell asks Slack's daemon";
      Socket = {
        ListenStream = "%t/daemons/slack-unreads.sock";
        SocketMode = "0600";
        DirectoryMode = "0700";
      };
      Install.WantedBy = [ "sockets.target" ];
    };

    systemd.user.services.slack-unreads = {
      Unit = {
        Description = "Keeps what in Slack wants Joel for the shell";
        # As google's does: restarted after a switch reloads the units, it
        # comes back as the new one.
        X-SwitchMethod = "restart";
        # Its socket is systemd's, handed to it as it starts.
        Requires = [ "slack-unreads.socket" ];
        After = [ "slack-unreads.socket" ];
      };
      Service = {
        Slice = "background.slice";
        # Shown in ps by its name, not its store path (docs/daemons.md).
        ExecStart = lib.concatStringsSep " " [
          "@${lookUp}/bin/slack-unreads slack-unreads"
          (lib.escapeShellArg credentials)
          # Slack's daemon, where the shell watches what's unread and
          # searches Slack (src/daemon.rs).
          "%t/daemons/slack-unreads.sock"
          (lib.escapeShellArg waiting)
        ];
        # The vocabulary by its store path, read once as it starts, the
        # keyring's reader, run at each ask, and where it keeps what's
        # done with and the bots it knows.
        Environment = [
          "LAUNCHER_WORDS=${words}"
          "SIGN_IN_KEYRING=${keyring}"
          "SLACK_DONE=${done}"
          "SLACK_BOTS=${bots}"
        ]
        ++ receptor;
        Restart = "on-failure";
        RestartSec = 30;
        # It tells the watchdog after each ask, half a minute apart, so one
        # that hangs is killed and started again.
        WatchdogSec = 180;
        NotifyAccess = "main";
        # What it asked of Joel goes with it, however it stops, so For You
        # never shows an ask nothing is keeping current; what it counted
        # goes from the shell as its socket stops answering.
        ExecStopPost = lib.concatStringsSep " " [
          "${pkgs.coreutils}/bin/rm -f"
          (lib.escapeShellArg waiting)
          (lib.escapeShellArg "${dirOf waiting}/.writing/${baseNameOf waiting}")
        ];
      };
      Install.WantedBy = [ "default.target" ];
    };

    jitsusama.keys.slack =
      grouped "conversations" [
        {
          chord = "Ctrl+k";
          does = "Jump to a conversation";
        }
        {
          chord = "Alt+Up";
          does = "The conversation above";
        }
        {
          chord = "Alt+Down";
          does = "The conversation below";
        }
        {
          chord = "Alt+Shift+Up";
          does = "The unread conversation above";
        }
        {
          chord = "Alt+Shift+Down";
          does = "The unread conversation below";
        }
        {
          chord = "Alt+Left";
          does = "Back in Slack";
        }
        {
          chord = "Alt+Right";
          does = "Forward in Slack";
        }
        {
          chord = "Ctrl+Shift+a";
          does = "Every unread message";
        }
        {
          chord = "Ctrl+Shift+t";
          does = "The threads";
        }
        {
          chord = "Ctrl+Shift+m";
          does = "The activity";
        }
        {
          chord = "Ctrl+Shift+2";
          does = "Browse direct messages";
        }
        {
          chord = "Ctrl+Shift+l";
          does = "Browse channels";
        }
      ]
      ++ grouped "messages" [
        {
          chord = "Ctrl+n";
          does = "Write a new message";
        }
        {
          chord = "Ctrl+o";
          does = "Upload a file";
        }
        {
          chord = "Ctrl+j";
          does = "The newest unread message";
        }
        {
          chord = "Escape";
          does = "Mark the conversation read";
        }
        {
          chord = "Shift+Escape";
          does = "Mark everything read";
        }
        {
          chord = "Ctrl+g";
          does = "Search Slack";
        }
        {
          chord = "Ctrl+f";
          does = "Search the conversation";
        }
      ]
      ++ [
        {
          chord = "Ctrl+Shift+h";
          does = "Start, join or leave a huddle";
        }
        {
          chord = "Ctrl+Shift+Space";
          does = "Mute or unmute the huddle";
        }
        {
          chord = "Ctrl+Shift+y";
          does = "Set your status";
        }
        {
          chord = "Ctrl+Shift+i";
          does = "The conversation's details";
        }
        {
          chord = "Ctrl+.";
          does = "Hide the right side";
        }
        {
          chord = "Ctrl+/";
          does = "Slack's own list of keys";
        }
      ];
  };
}
