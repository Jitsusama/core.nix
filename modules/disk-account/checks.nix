# The checks of disk-account, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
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
onLinux {
  # Its cases run as it builds, each asked over a socket: a record is the
  # guard's own answer with its key, its kind and when it was read; asks
  # in a burst read the disk once a second; a kept file that moved is
  # read at the next look and told to a watch, and a look that saw
  # nothing move reads nothing; a disk that won't read has no record and
  # health says why; and a folder within a mount is refused.
  disk-account-holds-each-disk-as-the-guard-says-it = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in disk-account, its cases included.
  disk-account-passes-clippy = passesClippy "disk-account-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
  # The daemon costs a workstation nothing until a page asks: its socket
  # is held from login, and nothing starts the service but an ask there.
  disk-account-starts-only-when-asked =
    let
      home = account workstation;
      service = home.systemd.user.services.disk-account;
      socket = home.systemd.user.sockets.disk-account;
      # A unit's line is kept as a list of one or as the line itself.
      started = lib.concatStringsSep " " (lib.toList service.Service.ExecStart);
    in
    holds "disk-account-starts-only-when-asked"
      "The disk-account daemon starts with the session rather than at the first ask, its socket isn't held from login, or it runs outside the background slice."
      (
        !(service ? Install)
        && socket.Install.WantedBy == [ "sockets.target" ]
        && socket.Socket.ListenStream == "%t/daemons/disk-account.sock"
        && service.Unit.Requires == [ "disk-account.socket" ]
        && service.Service.Slice == "background.slice"
        && lib.hasPrefix "@" started
        && lib.hasSuffix "/bin/disk-account disk-account serve" started
      );
}
