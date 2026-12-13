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
  # guard's own answer less what names a place, so no path and no
  # folder's name reaches a record or health, with its key, its kind and
  # when it was read, and tells each field the guard's list names; what
  # it serves of an account that says every field, its key, its kind
  # and when it was read among it, is the record the disk's page's
  # tests draw (../disk-guard/site/tests), which says none only as
  # nothing and a budget for each thing the guard holds to one; asks
  # in a burst, or soon after a slow read ended, read the disk once; a kept
  # file that moved, by its time, its size or which file it is, is read
  # at the next look and told to a watch, as a tenth of a GiB on a disk
  # or in swap is, and a look that saw nothing move reads nothing; a disk
  # that says the same keeps its record's time; a disk that won't read
  # has no record, health says why and answers while one is read; a
  # folder within a mount, a mount with a colon in its path, or no
  # socket named, is refused; a watch of another disk's key isn't
  # counted as a watch; and it says
  # `disk-account: ready in N ms` once its socket answers, the program
  # on its error stream, and nothing where it can't listen.
  disk-account-holds-each-disk-as-the-guard-says-it = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in disk-account, its cases included.
  disk-account-passes-clippy = passesClippy "disk-account-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
  # The daemon links the guard as a crate and resolves the guard's
  # dependencies in a lock of its own. An update in one folder and not
  # the other would build the guard's source here against other
  # versions than the guard's own suite ran with, and `serde_json` is
  # among them, which shapes every number the account answers. So each
  # crate both locks fetch at one major is held to one version of it,
  # by checksum, or by source where it's from no registry. A lock
  # names no feature: what a crate is built with here and not there
  # isn't held.
  disk-account-resolves-the-guards-crates-as-the-guard-does =
    let
      # The versions of a crate cargo takes for one another: one
      # major, one minor under 1.0, and the version itself under 0.1.
      line =
        version:
        let
          parts = lib.splitVersion version;
          led =
            if lib.head parts != "0" then
              1
            else if lib.elemAt parts 1 != "0" then
              2
            else
              3;
        in
        lib.concatStringsSep "." (lib.take led parts);
      # Each crate a lock fetches, by its name and line, with what
      # it's held at there: a path crate has no source.
      fetched = lock: lib.filter (crate: crate ? source) (lib.importTOML lock).package;
      held = crate: "${crate.name}@${crate.version} ${crate.checksum or crate.source}";
      resolved =
        lock:
        lib.mapAttrs (_: map held) (
          lib.groupBy (crate: "${crate.name} ${line crate.version}") (fetched lock)
        );
      ours = resolved ./Cargo.lock;
      guards = resolved ../disk-guard/Cargo.lock;
      # Each lock resolves what only it builds too, the guard's suite
      # or the daemon's socket, which may bring either a line of a
      # crate that the other lacks, and no update could mend that. So
      # a crate is apart where both locks hold one line of it and not
      # at the same version, which an update always can.
      apart = lib.filterAttrs (line: here: guards ? ${line} && guards.${line} != here) ours;
      versions = lib.concatMapStringsSep " and " (held: lib.head (lib.splitString " " held));
      said = lib.mapAttrsToList (
        line: here: "${versions here} (the guard's ${versions guards.${line}})"
      ) apart;
    in
    holds "disk-account-resolves-the-guards-crates-as-the-guard-does" (
      "The disk-account daemon's lock and the disk guard's are apart, by version, checksum or "
      + "source, at ${lib.concatStringsSep ", " said}: in the folder that is behind, run "
      + "`cargo update -p <crate>@<its version> --precise <the other's>`."
    ) (apart == { });
  # The daemon is started by nothing but an ask at its socket, which is
  # held from login, kept to the account, gone once its unit stops and
  # named to the program, and a switch restarts it as the new one. This
  # holds the units' shape: that the ask starts it and is answered
  # through the socket systemd hands it is systemd's and daemon-serve's,
  # which no check here runs.
  disk-account-starts-only-when-asked =
    let
      home = account workstation;
      service = home.systemd.user.services.disk-account;
      socket = home.systemd.user.sockets.disk-account;
      # A unit's line is kept as a list of one or as the line itself.
      started = lib.concatStringsSep " " (lib.toList service.Service.ExecStart);
    in
    holds "disk-account-starts-only-when-asked"
      "The disk-account daemon starts with the session rather than at the first ask, its socket isn't held from login and kept to the account, or stays once its unit stops, it isn't told that socket, a switch doesn't restart it, or it runs outside the background slice."
      (
        !(service ? Install)
        && socket.Install.WantedBy == [ "sockets.target" ]
        && socket.Socket.ListenStream == "%t/daemons/disk-account.sock"
        && socket.Socket.SocketMode == "0600"
        && (socket.Socket.RemoveOnStop or false)
        && service.Unit.X-SwitchMethod == "restart"
        && service.Unit.Requires == [ "disk-account.socket" ]
        && service.Service.Slice == "background.slice"
        && lib.hasPrefix "@" started
        && lib.hasSuffix "/bin/disk-account disk-account serve --socket ${socket.Socket.ListenStream}" started
      );
}
