# What clears each of Joel's to-dos by itself: the to-do daemon, a program
# of core's own (src/main.rs), runs each to-do's check and hears its
# signals, and writes what it found to ~/.local/state/mission/verdicts.json,
# which the harness settles each to-do by and the mycelium node serves to
# For You. Every session that needs him writes its to-dos beside it, in
# mission/waiting, through mesh_wait. The verdicts are kept in
# mission/verdicts as well, a folder the daemon alone writes, which the
# harness can give a sandbox read-only where the file beside it, replaced
# whole at each write, can't be closed to one.
#
# A check runs with the user manager's environment as it is when the
# check runs, read through systemctl, the one every session's shell
# starts from. The daemon starts before the desktop imports the
# session's PATH (~/.local/bin among it), so a to-do's check finds quick,
# ~/.local/bin and the wrappers as a session's would only by reading it
# afresh; the daemon's own git, journalctl and systemctl are named
# outright instead. A check runs only for a session the harness says is
# outside every sandbox, since here it runs as Joel. Each is stopped, with
# all it started, after 90 seconds, and nothing it started outlives it. A
# switch's core is read from update-to-main's follower's journal, and whether it's past a commit
# from a bare clone of core of the daemon's own, fetched only while a
# to-do waits on a commit it lacks. A switch restarts it, so it runs the
# daemon it was switched to; what it found done stays done.
#
# It holds what waits on Joel for the shell too, over
# $XDG_RUNTIME_DIR/daemons/to-do.sock in the shell's daemon interface:
# each to-do worded for For You, with what it found and Joel's word on it
# from mission/settled.json, which it keeps as he says it, each look the
# agents left him in the harness's looks folder, and all of it counted,
# for the bar's For You mark. Each to-do's record says why it rose to
# wait on him, and whether a surface has noticed that rising, kept in a
# file of this account's alone beside core.git (--rose), so a row that
# stood under now through a start of the daemon rises for none
# (src/rose.rs). What the
# receptors caught and still keep it
# serves as well (--caught), which the launcher finds by typing (Caught.qml) wherever
# the shell is: it reads the mycelium's receptors folder and never
# writes there. A receptor's item names a change and never a host, so
# where the reviews receptor's changes open is said here
# (jitsusama.to-do.reviewsAt, --reviews-at); with none said, none of
# them is shown, since a row would have no page to open.
#
# In an account of a machine in a realm it follows that realm's mycelium
# node as well (--node), as the agents daemon does, for the to-dos
# sessions on other machines say in their presence (src/far.rs): each is
# listed beside this machine's own, sixteen of one presence and 256 in
# all at most, its words held to a bound, and nothing of one is run here.
# An account in no realm follows no node and lists this machine's alone.
# One a session said is kept on this machine's disk (--far, a file of
# this account's alone beside core.git, never under mission/, which a
# sandbox may read) while no session is heard saying it, so it waits on
# him through its session ending, parking or leaving the node, and
# through the daemon and the node starting again, until its own session
# takes it back (src/far/kept.rs). His done on one is kept there beside
# it, so a row he answered stays answered through every start.
# His done on one is handed to its session through the node, and sent
# again while it stays unsent (src/sends.rs). What it doesn't do yet:
# the session that said one is told nothing of what is found of it here
# nor of his put-off, and his put-off on one is kept in memory alone,
# apart from settled.json, until the daemon starts again (src/acts.rs);
# only the home realm's node is followed, and none of a realm the
# machine also joins.
#
# It reads Linux's inotify, /proc and sysfs, so it runs only there.
{
  config,
  lib,
  options,
  pkgs,
  ...
}:
let
  package = pkgs.callPackage ./package.nix { };
  mission = "${config.xdg.stateHome}/mission";
  # The launcher's words, where the shell's module is imported, so each
  # to-do reaches For You worded; without it they're served unworded.
  words = config.jitsusama.quickshell.launcher.words or null;
  reviewsAt = config.jitsusama.to-do.reviewsAt;
  # The realm whose node it follows, read as it may not be there, since
  # an account may hold the daemon and no mycelium.
  realm = config.jitsusama.mycelium.realm or null;
in
{
  imports = [ ../quickshell/providers.nix ];

  options.jitsusama.to-do.reviewsAt = lib.mkOption {
    type = lib.types.nullOr (lib.types.strMatching "https://[a-z0-9]([a-z0-9.-]{0,251}[a-z0-9])?");
    default = null;
    example = "https://changes.example";
    description = ''
      Where a change the reviews receptor keeps opens: `https://` and a
      host's name, and nothing after it. The receptor's item says an
      owner, a name and a number and never a host, so the launcher opens
      such a change at this, then `/owner/name/pull/number`. None by
      default, and with none it finds no change of that receptor's.
    '';
  };

  config = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    # What the receptors caught, as rows typing finds (Caught.qml), beside
    # the safe word's.
    jitsusama.quickshell.launcher.providers.caught = {
      order = 47;
      source = ./Caught.qml;
    };
    # What the rows work out apart from drawing them, beside them, only
    # where the shell is to read it: the providers option is declared
    # without it, but the shell's surfaces option is its own.
    xdg.configFile = lib.mkIf (options ? jitsusama.quickshell.surfaces) {
      "quickshell/launcher/Caught.js".source = ./Caught.js;
    };

    home.packages = [ package ];

    systemd.user.services.to-do = {
      Unit = {
        Description = "Runs each to-do's check and hears its signals";
        X-SwitchMethod = "restart";
        # Its socket is systemd's, handed to it as it starts.
        Requires = [ "to-do.socket" ];
        After = [ "to-do.socket" ];
      };
      Service = {
        # Run by its name, so ps -ef reads to-do rather than a store path
        # (docs/daemons.md, Shown).
        ExecStart = lib.escapeShellArgs (
          [
            "@${lib.getExe package}"
            "to-do"
            "${mission}/waiting"
            "${mission}/verdicts.json"
            "${mission}/signins"
            "${config.xdg.stateHome}/to-do/core.git"
            "--own"
            "${mission}/verdicts"
            "--git"
            (lib.getExe pkgs.git)
            "--journalctl"
            "${pkgs.systemd}/bin/journalctl"
            "--systemctl"
            "${pkgs.systemd}/bin/systemctl"
            "--socket"
            "%t/daemons/to-do.sock"
            "--looks"
            "${config.xdg.stateHome}/pi/agentic-harness.pi/looks"
            "--settled"
            "${mission}/settled.json"
            "--rose"
            "${config.xdg.stateHome}/to-do/rose.json"
            "--caught"
            "${config.xdg.stateHome}/mycelium/receptors"
          ]
          ++ lib.optionals (realm != null) [
            "--node"
            "%t/mycelium/${realm}.sock"
            "--far"
            "${config.xdg.stateHome}/to-do/far.json"
          ]
          ++ lib.optionals (reviewsAt != null) [
            "--reviews-at"
            reviewsAt
          ]
          ++ lib.optionals (words != null) [
            "--words"
            (pkgs.writeText "words.json" (builtins.toJSON words))
          ]
        );
        Restart = "always";
        RestartSec = 5;
        Slice = "background.slice";
      };
      Install.WantedBy = [ "default.target" ];
    };

    # Its socket, held by systemd whether or not the daemon runs, so the
    # shell asking while it starts, or starts again, waits on it rather than
    # finding no socket.
    systemd.user.sockets.to-do = {
      Unit.Description = "Where the shell asks what waits on Joel";
      Socket = {
        ListenStream = "%t/daemons/to-do.sock";
        SocketMode = "0600";
        DirectoryMode = "0700";
      };
      Install.WantedBy = [ "sockets.target" ];
    };
  };
}
