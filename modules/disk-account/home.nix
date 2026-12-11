# The disk-account daemon: each disk's account, as `disk-guard account
# --json` says it, held ready over $XDG_RUNTIME_DIR/daemons/disk-account.sock
# in the shell's daemon interface, for a page that watches where a disk's
# bytes are (src/main.rs and src/serve.rs say how). It reads what the two
# disk guards kept, by the guard's own code, and neither guard serves it.
#
# Linux alone: a Mac's guard counts no classes yet, and has no runtime
# folder for systemd to hold a socket in.
{
  lib,
  pkgs,
  ...
}:
let
  disk-account = pkgs.callPackage ./package.nix { };
  # Where it answers, in the account's runtime folder, which systemd
  # writes as %t: the one value the disk's page's feed asks at too
  # (socket.nix).
  socket = "%t/${import ./socket.nix}";
in
lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
  home.packages = [ disk-account ];

  # In background.slice: a page waits a moment for where a disk's bytes
  # are, and the work in front never waits for it. Nothing wants it at
  # login, so it runs from the first ask at its socket on, and reads
  # nothing while nobody watches. Where cadence is imported that first
  # ask is cadence's, which asks every socket in the daemons folder how
  # it is: health reads no disk, so the daemon then runs and sleeps.
  systemd.user.services.disk-account = {
    Unit = {
      Description = "Holds each disk's account ready for whoever watches";
      # Restarted after a switch reloads the units, it comes back as the
      # new one, if it was running.
      X-SwitchMethod = "restart";
      # Its socket is systemd's, handed to it as it starts.
      Requires = [ "disk-account.socket" ];
      After = [ "disk-account.socket" ];
    };
    Service = {
      # Run by its name, so ps -ef reads disk-account rather than a store
      # path (docs/daemons.md, Shown). The socket is always named: the
      # program takes none as meant, so one started by hand never puts
      # its own in the place of this one.
      ExecStart = "@${lib.getExe disk-account} disk-account serve --socket ${socket}";
      Restart = "on-failure";
      RestartSec = 5;
      Slice = "background.slice";
    };
  };

  # Its socket, held by systemd whether or not the daemon runs, so a page
  # asking starts it, and one asking while it starts waits on it rather
  # than finding no socket.
  systemd.user.sockets.disk-account = {
    Unit.Description = "Where a page asks the disk-account daemon";
    Socket = {
      ListenStream = socket;
      SocketMode = "0600";
      DirectoryMode = "0700";
    };
    Install.WantedBy = [ "sockets.target" ];
  };
}
