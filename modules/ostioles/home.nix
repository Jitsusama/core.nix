# The ostioles daemon: the one address a program asks about ostiole
# windows: which are open, what each shows, and to show a cell in one.
# Each ostiole that runs serves one record of itself at a socket of its
# own, named for its process, in $XDG_RUNTIME_DIR/portal/windows. This
# follows every one of them and serves their records together over
# $XDG_RUNTIME_DIR/daemons/ostioles.sock, in the shell's daemon interface
# (docs/daemons.md), so the launcher, and any program that keeps a
# connection open, asks one socket that stays rather than finding each
# window's, and a show of a cell asked there is passed to the window that
# takes it (src/main.rs says how). The role that brings the portal brings
# it.
#
# It reads Linux's inotify and /proc, so it runs only there.
{ lib, pkgs, ... }:
let
  ostioles = pkgs.callPackage ./package.nix { };
in
{
  config = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    # It isn't in background.slice: what it holds is what the launcher
    # shows as Joel opens it. It wakes only as a window opens, ends or
    # says its record moved, so it costs nothing idle.
    systemd.user.services.ostioles = {
      Unit = {
        Description = "Holds every ostiole window's record ready at one address";
        # Restarted after a switch reloads the units, it comes back as the
        # new one.
        X-SwitchMethod = "restart";
        # Its socket is systemd's, handed to it as it starts.
        Requires = [ "ostioles.socket" ];
        After = [ "ostioles.socket" ];
      };
      Service = {
        # Run by its name, so ps -ef reads ostioles rather than a store
        # path (docs/daemons.md, Shown).
        ExecStart = lib.concatStringsSep " " [
          "@${lib.getExe ostioles}"
          "ostioles"
          "%t/daemons/ostioles.sock"
          "--windows"
          "%t/portal/windows"
        ];
        Restart = "on-failure";
        RestartSec = 5;
      };
      # Started with the login, not at the first ask, so the windows open
      # then are held before anything asks for one.
      Install.WantedBy = [ "default.target" ];
    };

    # Its socket, held by systemd whether or not the daemon runs, so a
    # program asking while it starts, or starts again, waits on it rather
    # than finding no socket; asking starts it, should it have stopped.
    # Its name goes once systemd holds it no longer, stopped or failed,
    # so a program finds nothing there and does what it does with no
    # daemon, where a name nothing answers would have it wait. What
    # reads nothing there can't tell a daemon stopped from one never
    # laid, so then only this unit's own standing, ostioles.socket,
    # says one is meant here and isn't held.
    systemd.user.sockets.ostioles = {
      Unit.Description = "Where programs ask about ostiole windows";
      Socket = {
        ListenStream = "%t/daemons/ostioles.sock";
        SocketMode = "0600";
        DirectoryMode = "0700";
        RemoveOnStop = true;
      };
      Install.WantedBy = [ "sockets.target" ];
    };
  };
}
