# Agents' rows, ready for the launcher: the agents daemon, a program of
# core's own (src/main.rs), follows the home realm's mycelium node for
# every pi session and the machine's queue, the to-do daemon for what
# waits on Joel, the windows daemon for when each session's window was
# last used, spend-watch's collection for what each spent, and the
# harness's list of orchestrators, and makes every row Agents shows from
# all of it, worded from the launcher's own words.json. It serves the
# sessions there are to reopen too, from the harness's restore.json,
# keeping what Joel said of them in a file of its own. It serves them
# over $XDG_RUNTIME_DIR/daemons/agents.sock in the shell's daemon
# interface, each watch told only the rows that moved, so the launcher
# holds and makes nothing of Agents (Joel, 2026-11-10: "the daemons need
# to be the data layer, and they need to serve the launcher").
#
# A machine with no realm runs no node and has no sessions to show, so the
# daemon follows none there, and serves only the sessions to reopen, which
# pi keeps whether or not a node holds them. It reads Linux's inotify, so
# it runs only there.
#
# The node proves a sprout came from this daemon, and so keeps the surface
# the daemon says asked for it (src/sprout.rs), by what the machine
# declares: the unit the daemon runs in, and its program by the link the
# system keeps to the account's packages. Only root writes that link, and
# the switch that moves it moves the program at once, so a new agents
# package restarts no node (modules/mycelium's provesSurfaces; the pi
# hosts' host-calls.nix names a-call-is-on the same way). A home that no
# system holds has no such link and declares none, so no surface is proved
# on it.
{
  config,
  lib,
  options,
  osConfig ? { },
  pkgs,
  ...
}:
let
  package = pkgs.callPackage ./package.nix { };
  # The harness's door for a line said into the void, from the store.
  voidLine = pkgs.callPackage ../pi/void-line/package.nix { };
  # The slice the daemon's unit runs in, which is part of what names it to
  # the node.
  slice = "background.slice";
  # The link the system keeps to the daemon's program for the account.
  link = "/etc/profiles/per-user/${config.home.username}/bin/${package.meta.mainProgram}";
  # Whether this account's mycelium takes what proves a surface: one may
  # be imported that doesn't, or none.
  proves = (options.jitsusama.mycelium or { }) ? provesSurfaces;
  realm = config.jitsusama.mycelium.realm or null;
  # Whether the account serves the realm's map (modules/local-sites, which
  # mounts it only in a realm). Read as it may not be there, since a
  # machine may hold the daemon and no local sites.
  sites = config.jitsusama.local-sites or { };
  mapped = (sites.mounts or { }) ? mycelium;
in
{
  # pi-packages says where the harness is installed.
  imports = [ ../pi-packages/home.nix ];

  config = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    systemd.user.services.agents = {
      Unit = {
        Description = "Makes Agents' rows ready for the launcher";
        X-SwitchMethod = "restart";
        # Its socket is systemd's, handed to it as it starts.
        Requires = [ "agents.socket" ];
        After = [ "agents.socket" ];
      };
      Service = {
        ExecStart = lib.escapeShellArgs (
          [
            # Run by its name, so ps reads agents rather than a store path
            # (docs/daemons.md, Shown).
            "@${lib.getExe package}"
            "agents"
            "--vocabulary"
            "${(import ../quickshell/launcher/words.nix).file}"
          ]
          ++ lib.optionals (realm != null) [
            "--node"
            "%t/mycelium/${realm}.sock"
            # What does a line said into the void at his Return, with no
            # session's turn (src/void.rs): the harness's own door from
            # the store, and after its words every place it reads and
            # writes, since the daemon runs it with none of a session's
            # environment: the void's folder, whose answers the node
            # serves the shell, the mesh's messages, the quests and the
            # realm's node, whose cells are the live ones. Only in a
            # realm: with no node no cell is live to claim a line, and
            # the shell says it to the void's session as before.
            "--void-with"
            (builtins.toJSON (
              voidLine.words
              ++ [
                "--record"
                "${config.xdg.stateHome}/void"
                "--messages"
                "${config.xdg.stateHome}/pi/agentic-harness.pi/mesh-workflow/messages"
                "--quests"
                "${config.xdg.dataHome}/pi/agentic-harness.pi/quest-workflow/quests"
                "--node"
                "%t/mycelium/${realm}.sock"
              ]
            ))
          ]
          # The realm's map as local-sites serves it, which each session's
          # Map act opens its place on, at the address local-sites says it
          # serves. Told only where the map is served, so no row offers a
          # link that leads nowhere.
          ++ lib.optionals mapped [
            "--map"
            "${sites.address}mycelium/"
          ]
          ++ [
            "--to-do"
            "%t/daemons/to-do.sock"
            "--windows"
            "%t/daemons/windows.sock"
            "--spend"
            "%t/spend-watch/collection.json"
            # spend-watch's own socket on this machine, which alone answers a
            # session's turns one by one: it prices them as it is asked, and
            # writes none of them to the collection or any other file.
            "--spend-socket"
            "%t/spend-watch/socket"
            "--orchestrators"
            "${config.xdg.stateHome}/pi/agentic-harness.pi/quest-workflow/orchestrators.json"
            # The quests' own folders, each with its README: a quest that keeps
            # its documents home is said by its id alone where every machine
            # reads, so its rows take its title from its README here.
            "--quests"
            "${config.xdg.dataHome}/pi/agentic-harness.pi/quest-workflow/quests"
            "--restore"
            "${config.xdg.stateHome}/pi/restore.json"
            "--kept"
            "${config.xdg.stateHome}/agents/reopen.json"
            "--landed"
            "${config.xdg.stateHome}/agents/landed.json"
            # The harness's steer folders, whose inboxes keep each session's
            # talks, where the daemon says Joel read an answer.
            "--steer"
            "${config.xdg.stateHome}/pi/agentic-harness.pi/steer"
            # What of core runs, as update-to-main last followed it, and the
            # bare clone cadence fetches each tick, whose history says what
            # that core merged and where it pins mycelium: a landing of core's
            # or mycelium's waits for the switch that brings it before To Try
            # holds it. Where either isn't there, as with no cadence, nothing
            # waits.
            "--switched"
            "/run/update-to-main/last.json"
            "--clone"
            "${config.xdg.stateHome}/cadence/core.git"
            # Where pi-packages installs the harness, its commit and a mirror
            # of its history, so a landing of the harness's waits until it's
            # installed: one of core's whose merge moved files under harness/
            # too, which the install's commit is looked up in core's clone
            # for. Where the install can't be read, such a landing is held
            # off To Try and counted in the journal, not let through.
            "--harness"
            config.jitsusama.pi-packages.harness.install
            # The integration's record of switches, a line each saying when
            # and the core it ran, so a landing of core's says since when the
            # machine has had it. Where it isn't there, no landing says.
            "--switches"
            "${config.xdg.stateHome}/integration/switches.jsonl"
            # Where Quickshell keeps each shell's own state, in which the
            # launcher kept the landings Joel read before the daemon did.
            "--shells"
            "${config.xdg.stateHome}/quickshell/by-shell"
            "--socket"
            "%t/daemons/agents.sock"
          ]
        );
        # git, to read what core and the harness merged from their clones;
        # systemctl, to ask which process is the shell's main one, and
        # which the sessions' terminal's, before a sprout is taken from
        # the shell or from a portal (src/asker.rs).
        Environment = [
          "PATH=${
            lib.makeBinPath [
              pkgs.git
              pkgs.systemd
            ]
          }"
        ];
        Restart = "always";
        RestartSec = 5;
        Slice = slice;
        # Where the daemon keeps his answers to sessions it couldn't reach
        # past a start of its own (src/wants/kept/owed.rs): it hands them to
        # its manager as a sealed memory file, and is handed them back when
        # started again. Taken from its main process alone, so no program
        # beside it lays one; kept while the unit stands, so a stop and a
        # start keep them as a restart does; two, so the one being put in
        # place has room beside the one it replaces.
        NotifyAccess = "main";
        FileDescriptorStoreMax = 2;
        FileDescriptorStorePreserve = "yes";
      };
      Install.WantedBy = [ "default.target" ];
    };

    # Its socket, held by systemd whether or not the daemon runs, so the
    # shell asking while it starts, or starts again, waits on it rather than
    # finding no socket.
    systemd.user.sockets.agents = {
      Unit.Description = "Where the launcher asks for Agents' rows";
      Socket = {
        ListenStream = "%t/daemons/agents.sock";
        SocketMode = "0600";
        DirectoryMode = "0700";
      };
      Install.WantedBy = [ "sockets.target" ];
    };

    # Where the link to the daemon's program is laid, beside the unit that
    # goes on starting it by its store path.
    home.packages = [ package ];

    # Said as a default, so a machine that names its own, or null to
    # prove none, has its say with no clash.
    jitsusama = lib.optionalAttrs proves {
      mycelium.provesSurfaces = lib.mkIf (osConfig.home-manager.useUserPackages or false) (
        lib.mkDefault {
          unit = "${slice}/agents.service";
          program = link;
        }
      );
    };
  };
}
