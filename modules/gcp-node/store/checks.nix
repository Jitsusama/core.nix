# The checks of a made machine's store: its signing as it was laid and
# its one collector. checks.nix gathers them with every other folder's,
# and says in its opening comment what each kind of check proves.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  self,
  ...
}:
let
  shared = import ../checks-machines.nix { inherit bareNixos self; };
  inherit (shared) mycelium;
  inherit (shared.node) config pkgs;
  nix = config.nix.settings;
  signs = config.systemd.services.laid-store-signs;
  free = config.systemd.services.room-nix-free;
  collects = config.systemd.services.room-store-collects;
  daemons = [
    "nix-daemon.socket"
    "nix-daemon.service"
    "nix-untrusted-worker.socket"
  ];
  conf = "/run/room-nix-free/free.conf";
  # A string as its words alone, so one naming a store path is read
  # for what it says and builds nothing.
  plain = builtins.unsafeDiscardStringContext;
in
onLinux {
  # A machine's store keeps free by its root disk's size
  # (a-rooms-store-keeps-free-by-its-disk.sh).
  a-rooms-store-keeps-free-by-its-disk =
    pkgs.runCommandLocal "a-rooms-store-keeps-free-by-its-disk" { }
      ''
        ${lib.getExe pkgs.bash} ${./a-rooms-store-keeps-free-by-its-disk.sh} ${./room-nix-free.sh}
        touch $out
      '';

  # A machine's one collector takes one pass of nix-store --gc only
  # once less than its keep is free
  # (a-rooms-store-collects-once-under-its-floor.sh).
  a-rooms-store-collects-once-under-its-floor =
    pkgs.runCommandLocal "a-rooms-store-collects-once-under-its-floor" { }
      ''
        ${lib.getExe pkgs.bash} ${./a-rooms-store-collects-once-under-its-floor.sh} \
          ${./room-store-collects.sh}
        touch $out
      '';

  # Root's signer of the laid store signs, at a first boot alone, the
  # booted system and each path named as laid with it, by closure, with
  # a key of the machine's given as a file, removes the secret before
  # its trust file is in place, and stops at a trust file it can't
  # take, a machine id naming no laid key or a sign that fails
  # (the-laid-store-signer-signs-once.sh).
  the-laid-store-signer-signs-once = pkgs.runCommandLocal "the-laid-store-signer-signs-once" { } ''
    ${lib.getExe pkgs.bash} ${./the-laid-store-signer-signs-once.sh} ${./laid-store-signs.sh}
    touch $out
  '';

  # The machine signs the store it was laid with before either Nix
  # daemon opens, and neither opens without it: a oneshot both require,
  # bounded so a hung one can't hold the boot, naming the machine's
  # mycelium as laid, its key trusted by the one line of root's file
  # and no other way. Its store links a file it already holds, by a
  # Nix new enough that an add outlives a collector taking that link
  # from under it. Its daemons collect nothing as they build:
  # root's one collector does, started by a change to the store, its
  # start ended as its look begins so no boot waits on it, and waiting
  # half a minute after each look, reading what root writes by the
  # root disk's size before either daemon opens. Neither daemon
  # requires that write, so one that fails leaves the machine's Nix
  # open.
  a-made-machine-signs-and-keeps-its-store =
    let
      start = toString free.serviceConfig.ExecStart;
      collectsStart = toString collects.serviceConfig.ExecStart;
    in
    holds "a-made-machine-signs-and-keeps-its-store"
      "A machine given gcp-node no longer signs the store it was laid with before its Nix daemons open, no longer links a file its store already holds or does so by a Nix before 2.35, or no longer keeps that store free by root's one collector, so a take of a build laid with it would be refused, or the store would fill with copies or be collected by every build at once."
      (
        lib.hasInfix "!include /var/lib/room-laid-key/trusted.conf\n" config.nix.extraOptions
        && (nix.secret-key-files or [ ]) == [ ]
        && signs.requiredBy == daemons
        && lib.all (unit: lib.elem unit signs.before) ([ "sysinit.target" ] ++ daemons)
        && !signs.unitConfig.DefaultDependencies
        &&
          removeAttrs signs.serviceConfig [ "ExecStart" ] == {
            Type = "oneshot";
            RemainAfterExit = true;
            RuntimeDirectory = "laid-store-signs";
            RuntimeDirectoryMode = "0700";
            TimeoutStartSec = 300;
            StandardError = "journal+console";
          }
        && lib.hasSuffix "-laid-store-signs" (toString signs.serviceConfig.ExecStart)
        && lib.hasInfix "\nlaid=${plain "${mycelium}"}\n" (plain signs.serviceConfig.ExecStart.text)
        && nix.auto-optimise-store
        && lib.versionAtLeast config.nix.package.version "2.35"
        && !(nix ? min-free)
        && !(nix ? max-free)
        && !free.unitConfig.DefaultDependencies
        && free.wantedBy == [ "sysinit.target" ]
        && free.requiredBy == [ ]
        && lib.all (unit: lib.elem unit free.before) daemons
        &&
          removeAttrs free.serviceConfig [ "ExecStart" ] == {
            Type = "oneshot";
            RemainAfterExit = true;
            RuntimeDirectory = "room-nix-free";
            RuntimeDirectoryMode = "0755";
            UMask = "0022";
            TimeoutStartSec = 60;
          }
        && lib.hasSuffix "-room-nix-free/bin/room-nix-free ${conf}" start
        && collects.serviceConfig.Type == "exec"
        && collects.serviceConfig.RuntimeMaxSec == "2h"
        && !(collects.serviceConfig ? ExecStartPost)
        && lib.hasSuffix "-room-store-collects/bin/room-store-collects ${conf}" collectsStart
        && lib.hasSuffix "/bin/sleep 30" (toString collects.serviceConfig.ExecStopPost)
        && lib.elem "room-nix-free.service" collects.after
        && config.systemd.paths.room-store-collects.pathConfig.PathChanged == "/nix/store"
        && config.systemd.paths.room-store-collects.wantedBy == [ "paths.target" ]
      );
}
