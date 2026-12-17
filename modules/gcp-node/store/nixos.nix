# The Nix store of a made machine (../nixos.nix says what the machine
# is): signed once, at its first boot, as it was laid, and kept free by
# one collector of root's.
#
# An image lays its store from a closure's registration, which holds no
# signatures, so every path a machine boots with is unsigned, and a
# take of a build laid with it would be refused. Root signs what the
# machine booted before either Nix daemon opens, by a key made there
# and gone before they do (laid-store-signs.sh).
#
# The Nix daemon collects nothing as it builds, since each build's
# daemon process started a whole pass of its own. Root writes what the
# store keeps free, by the root disk's size, at each boot
# (room-nix-free.sh), and one collector takes a pass once less than
# that is free (room-store-collects.sh).
#
# The store keeps one copy of a file and links every later one to it,
# since most of what a machine adds is a tree it already holds with a
# few files changed.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.gcp-node;
  # The one file that adds the laid store's key to nix.conf's trust,
  # root's, outside every session's reach.
  laidTrusted = "/var/lib/room-laid-key/trusted.conf";
  # What the store keeps free and collects to, written by root at each
  # boot and read by the store's one collector.
  nixFree = "/run/room-nix-free/free.conf";
  roomNixFree = pkgs.writeShellApplication {
    name = "room-nix-free";
    runtimeInputs = [ pkgs.coreutils ];
    text = builtins.readFile ./room-nix-free.sh;
  };
  roomStoreCollects = pkgs.writeShellApplication {
    name = "room-store-collects";
    runtimeInputs = [
      pkgs.coreutils
      config.nix.package
    ];
    text = builtins.readFile ./room-store-collects.sh;
  };
  # Kept in Nix because each line but the last sets a path the signer
  # reads, and the signer itself is laid-store-signs.sh.
  laidStoreSigns = pkgs.writeShellScript "laid-store-signs" ''
    nix=${lib.getExe config.nix.package}
    runtime=/run/laid-store-signs
    trusted=${laidTrusted}
    machineId=/etc/machine-id
    laid=${lib.escapeShellArg (lib.concatStringsSep " " (map toString ([ cfg.mycelium ] ++ cfg.laid)))}
    ${builtins.readFile ./laid-store-signs.sh}
  '';
  daemons = [
    "nix-daemon.socket"
    "nix-daemon.service"
    "nix-untrusted-worker.socket"
  ];
in
{
  options.jitsusama.gcp-node.laid = lib.mkOption {
    type = lib.types.listOf lib.types.package;
    default = [ ];
    description = ''
      What the image lays beside its mycelium for a take to replace,
      such as the harness its sessions run: each is signed by name at
      the first boot with the booted system, so a later take of a build
      sharing its closure finds every path signed.
    '';
  };

  config = {
    # The laid store's key, added to those the machine trusts by the
    # one line its signer writes, never replacing them. A boot before
    # the file is there reads none.
    nix.extraOptions = ''
      !include ${laidTrusted}
    '';

    # A file the store already holds is swapped for a link to it as a
    # path is added, so only what differs stays.
    # Every head of core a machine evaluates lays its 290 MB tree in the
    # store, and trees cut from it beside, though a head changes a few
    # files: of 28.9 GB of source folders one machine added in six
    # hours on 17 December 2026, 0.7 GB was content it didn't already
    # hold. That day one of the two machines that keep main's base, set
    # so, added 119 source folders in an hour that took 0.8 GB, where
    # the other added 118 that took 11.8 GB, and its lanes ran no
    # slower. It costs every add a hash of each file it brings, built
    # or copied, 1.3 s more for that tree, and each collecting pass a
    # walk of the links, two seconds a million names. The collector's
    # count of what a pass frees stays true: Nix counts a deleted file
    # only when no other path still links it. Before Nix 2.35 an add
    # failed when a collector took a link from under it (upstream
    # 85587e7e3), so checks.nix holds the machine's Nix to 2.35 or later.
    nix.settings.auto-optimise-store = true;

    # Written before either Nix daemon opens. Neither daemon requires
    # it: where it fails, nothing is written and the collector keeps a
    # large disk's two.
    systemd.services.room-nix-free = {
      description = "Say what the store keeps free by the root disk's size";
      unitConfig.DefaultDependencies = false;
      wantedBy = [ "sysinit.target" ];
      before = [ "sysinit.target" ] ++ daemons;
      after = [ "local-fs.target" ];
      requires = [ "local-fs.target" ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = "${lib.getExe roomNixFree} ${nixFree}";
        RuntimeDirectory = "room-nix-free";
        RuntimeDirectoryMode = "0755";
        UMask = "0022";
        TimeoutStartSec = 60;
      };
    };

    # The store's one collector: a store that changes starts it, and it
    # takes one pass once less than the floor is free, rather than
    # every build's daemon process taking its own. It waits half a
    # minute after each look before it can be started again, so a
    # fetch of thousands of paths starts a look at most each half
    # minute, and a store that doesn't change starts none.
    #
    # Its start ends as the look begins, and the wait comes after the
    # look's end, as the unit stops. Were the look and the wait one
    # start, as a oneshot's are, every boot would hold multi-user.target
    # for the half minute, and a boot under the floor for the whole
    # pass: measured in this core's boot test, where userspace took 35
    # seconds so and 14 without the unit.
    systemd.services.room-store-collects = {
      description = "Collect the store in one pass once it keeps less free than its floor";
      wantedBy = [ "multi-user.target" ];
      after = [
        "room-nix-free.service"
        "nix-daemon.socket"
      ];
      serviceConfig = {
        Type = "exec";
        ExecStart = "${lib.getExe roomStoreCollects} ${nixFree}";
        ExecStopPost = "${pkgs.coreutils}/bin/sleep 30";
        RuntimeMaxSec = "2h";
      };
    };
    systemd.paths.room-store-collects = {
      description = "Start the store's one collector when the store changes";
      wantedBy = [ "paths.target" ];
      pathConfig.PathChanged = "/nix/store";
    };

    # The laid store is signed before either Nix daemon opens, and
    # neither opens if it isn't, so nothing but what the machine booted
    # is ever signed by its key and no take or session runs on a store
    # that isn't (HBZALA aed386db (1) and (3)): the node and every
    # session reach the store only through those two.
    systemd.services.laid-store-signs = {
      description = "Sign the store the machine was laid with, once, by a key gone before Nix opens";
      unitConfig.DefaultDependencies = false;
      wantedBy = [ "sysinit.target" ];
      requiredBy = daemons;
      before = [
        "sysinit.target"
        "sockets.target"
      ]
      ++ daemons;
      after = [ "local-fs.target" ];
      requires = [ "local-fs.target" ];
      path = [ pkgs.coreutils ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = laidStoreSigns;
        RuntimeDirectory = "laid-store-signs";
        RuntimeDirectoryMode = "0700";
        # A oneshot waits forever unless told, and this one holds sshd
        # and every later unit behind sysinit (1OGSE7 b84bbca3);
        # signing a closure of a thousand paths takes seconds.
        TimeoutStartSec = 300;
        StandardError = "journal+console";
      };
    };
  };
}
