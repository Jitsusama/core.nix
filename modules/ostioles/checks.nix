# The checks of the ostioles daemon, which checks.nix gathers with every
# other folder's; its opening comment says what each kind of check proves.
{
  account,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  workstation,
  ...
}:
# It reads Linux's inotify and /proc, and builds only there.
onLinux {
  # Its tests run as it builds, over windows standing in, each a process
  # of its own serving one record at a socket named for it: a window open
  # before the daemon started is in its first answer though slow to say
  # itself, one that came since holds that answer up no longer, one
  # opened after is told to a watch as its own socket says it, what it
  # says anew is told,
  # one whose socket went or that was killed is told gone, the window
  # touched last is listed first, a record under another window's key or
  # naming another's process is no window's and neither is a socket
  # another process listens on, a window that takes no connection, never
  # answers or answers a letter at a time holds up no answer past a
  # second, one that says more than is taken is read no further, names it
  # follows no longer keep no window out and a place is free only once
  # its thread has ended, a name laid over and over is the journal's
  # once, a folder that can't be watched is said so for each reason it
  # can't be and watched anew once it can be, it answers on the socket
  # systemd hands
  # it, and it answers the examples the page of what an ostiole answers
  # keeps of it as they read. A show of a cell goes to a window already
  # on it, else the one touched last, or the one named, and is said back
  # as that window answered it; with none open it's refused, a window
  # that ended or a socket another process listens on is passed over,
  # one that says nothing is the only one tried, and one wait bounds
  # however many are. A show is his own press: one asked by a process
  # that carries what a pi session's command carries, or that such a
  # command started, is refused and no window is asked, though it reads
  # the windows as any program does; the refusal reads as a window's of
  # such an ask does and names the process that carries it where that
  # isn't the asker, and the journal says who asked each show passed on
  # and, paced by its kind, each refused. A window that says it let a
  # show go is passed over as one that ended is, one that took it and
  # hung up is the only one tried unless its socket says it ended,
  # which the journal is told, an address past the most letters a
  # window takes is refused, and a show past as many as are passed on
  # at once is refused at once. Started carrying a session's name, it
  # says so to the journal, and how to end that. The page's examples of a show are asked
  # too, each with the windows it says are open and at the time it
  # says.
  ostioles-holds-every-window-at-one-address = pkgs.callPackage ./package.nix { };
  # The daemon and an ostiole, each the program that is installed and
  # neither stood in for: the daemon is handed its socket as its unit
  # is, by systemd's own systemd-socket-activate, the window runs on a
  # pseudo-terminal against the portal's
  # stand-in node, the daemon lists it, and once the cell it opened on
  # has drawn its whole screen a show of another, asked of the daemon as
  # his launcher's row would ask it, is passed to that window and
  # answered, the window's line says so, the daemon lists it on the cell
  # and the cell's screen is drawn on its terminal, its first words to
  # its last (tests/show-in-a-real-ostiole.py). The driver runs as a pi
  # session's command does, carrying each name one carries, so an asker
  # that kept one or a daemon whose starter stayed is refused its show
  # on a builder as under a session, and a show its own process asks is
  # held to be refused. Twenty more shows follow, each let draw its
  # whole screen, and then a line to say, which the daemon passes to
  # the window and the window draws on its row. Its output is how long each step took in milliseconds
  # on the builder that ran it and how busy that was, for a person to
  # read as a baseline, and one time is held: the quickest show's
  # screen is drawn within fifty milliseconds of its ask, stretched by
  # how busy the builder is, since any one show may wait its turn
  # behind a builder's neighbours and the quickest is the programs' own.
  ostioles-shows-a-cell-in-an-ostiole-that-runs =
    pkgs.runCommand "ostioles-shows-a-cell-in-an-ostiole-that-runs"
      {
        nativeBuildInputs = [
          pkgs.python3
          pkgs.systemd
        ];
      }
      ''
        mkdir $out shared
        # How long a busy builder is given, which every paced test reads.
        cp ${../../tests/lib/vm_helpers.py} shared/vm_helpers.py
        PYTHONPATH=shared python3 ${./tests/show-in-a-real-ostiole.py} \
          ${lib.getExe (pkgs.callPackage ./package.nix { })} \
          ${pkgs.callPackage ../portal/package.nix { }}/bin/ostiole \
          ${../portal/tests/node-standing-in.py} $out/times \
          ${lib.getExe pkgs.bash} ${../portal/tests/cell-standing-in.sh}
      '';
  # clippy finds nothing in the ostioles daemon, its tests included.
  ostioles-passes-clippy = passesClippy "ostioles-passes-clippy" (pkgs.callPackage ./package.nix { });
  # A machine code is written on brings the daemon beside the portal, on
  # the daemons' socket, held by systemd whether or not the daemon runs,
  # started with the login so the windows open then are held before a
  # press asks for one, and told the folder each window's socket is in.
  # Its socket's name goes as systemd stops holding it, so a program
  # finds nothing there rather than a name nothing answers.
  ostioles-runs-beside-the-portal =
    let
      home = account workstation;
      service = home.systemd.user.services.ostioles;
      started = lib.concatStringsSep " " (lib.toList service.Service.ExecStart);
    in
    holds "ostioles-runs-beside-the-portal"
      "The ostioles daemon doesn't run beside the portal on systemd's socket, told its windows."
      (
        lib.hasInfix "ostioles %t/daemons/ostioles.sock --windows %t/portal/windows" started
        && service.Unit.X-SwitchMethod == "restart"
        && builtins.elem "ostioles.socket" service.Unit.Requires
        && builtins.elem "default.target" service.Install.WantedBy
        && home.systemd.user.sockets.ostioles.Socket.ListenStream == "%t/daemons/ostioles.sock"
        && home.systemd.user.sockets.ostioles.Socket.SocketMode == "0600"
        && (home.systemd.user.sockets.ostioles.Socket.RemoveOnStop or false)
      );
}
