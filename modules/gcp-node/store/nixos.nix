# The Nix store of a made machine (../nixos.nix says what the machine
# is): signed once, at its first boot, as it was laid, kept free by
# one collector of root's, and, where its repository says so, signing
# what it builds with a key of its own and trusting the keys a list
# names.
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
#
# A machine signs nothing it builds unless its repository names a mark
# (ownKey.mark): once that file lies, root makes a key named for the
# machine and the daemon signs with it from then on
# (own-store-key.sh). Which other machines' such keys this one trusts
# is read from a folder its repository names (ownKey.trusted), a file
# a key, less those a second folder drops (store-keys-trusted.sh).
# Neither is this module's to choose: a mark laid where an account
# other than root can act as root gives that account the key, and a
# list anyone can add to gives them every store that reads it.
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
  own = cfg.ownKey;
  # Kept in Nix because each line but the last sets a path the maker
  # reads, and the maker itself is own-store-key.sh.
  ownStoreKey = pkgs.writeShellScript "own-store-key" ''
    nix=${lib.getExe config.nix.package}
    systemctl=${config.systemd.package}/bin/systemctl
    curl=${pkgs.curl}/bin/curl
    mark=${lib.escapeShellArg own.mark}
    named=${cfg.said}/name
    folder=${own.folder}
    attribute=${cfg.metadata}/instance/guest-attributes/${own.attribute}
    ${builtins.readFile ./own-store-key.sh}
  '';
  # The same of the reader, store-keys-trusted.sh.
  storeKeysTrusted = pkgs.writeShellScript "store-keys-trusted" ''
    systemctl=${config.systemd.package}/bin/systemctl
    from=${lib.escapeShellArg own.trusted}
    dropped=${lib.escapeShellArg own.dropped}
    folder=${own.folder}
    most=${toString own.most}
    ${builtins.readFile ./store-keys-trusted.sh}
  '';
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
  options.jitsusama.gcp-node.ownKey = {
    mark = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = ''
        The file whose lying, as root's own, says this machine makes a
        store key of its own and signs what it builds with it from
        then on; no machine makes one while this is unset. The
        repository lays it only where no account but root can act as
        root, since root reads the key. A key once made stays though
        the file goes.
      '';
    };
    trusted = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = ''
        The folder of the store keys this machine trusts beside those
        its nix.conf names: a file for each, named for the key, as
        NAME-store-N, and holding its one public line. Unset, it
        trusts none so. Whoever can add a file there is trusted with
        this machine's store.
      '';
    };
    dropped = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = ''
        The folder that drops a key from those trusted, by a file of
        the key's name, whatever it holds. Named wherever `trusted`
        is.
      '';
    };
    most = lib.mkOption {
      type = lib.types.ints.positive;
      default = 500;
      description = ''
        How many files either folder may hold before the reader takes
        it for no list of keys and leaves what it trusts as it was.
      '';
    };
    folder = lib.mkOption {
      type = lib.types.str;
      default = "/var/lib/room-store-key";
      readOnly = true;
      description = ''
        Where the machine keeps its own key and what it read of the
        list: `kept/secret`, root's alone, `public`, the key's one
        public line for any account, and `signs.conf` and
        `trusted.conf`, which its nix.conf includes.
      '';
    };
    attribute = lib.mkOption {
      type = lib.types.str;
      default = "room/store-key";
      readOnly = true;
      description = ''
        The guest attribute of its own instance the machine says its
        key's public line as, for its maker to read.
      '';
    };
  };

  config = {
    assertions = [
      {
        assertion = (own.trusted == null) == (own.dropped == null);
        message = ''
          jitsusama.gcp-node.ownKey names one of trusted and dropped
          without the other: a list of keys nothing can be dropped
          from, or drops of no list.
        '';
      }
    ];

    # The laid store's key, added to those the machine trusts by the
    # one line its signer writes, never replacing them. A boot before
    # the file is there reads none.
    nix.extraOptions = lib.mkMerge [
      ''
        !include ${laidTrusted}
      ''
      # The machine's own key and the keys of the list, each by a file
      # root writes, so a switch that lays nix.conf anew keeps both. A
      # file not there yet is read as nothing.
      (lib.mkIf (own.mark != null) ''
        !include ${own.folder}/signs.conf
      '')
      (lib.mkIf (own.trusted != null) ''
        !include ${own.folder}/trusted.conf
      '')
    ];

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

    # The machine's own key: made at the boot or switch after its mark
    # lies, and at once when the mark is laid later, which the watch
    # starts it for. It runs at every boot, mark or none, so a key
    # already kept is said to the maker again; without a key or a mark
    # it does nothing. Tried again while the maker can't be told, with
    # no limit, since the key is made by then and only the telling is
    # left.
    systemd.services.own-store-key = lib.mkIf (own.mark != null) {
      description = "Make this machine's own store key once its mark lies, and say its public half";
      wantedBy = [ "multi-user.target" ];
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      unitConfig.StartLimitIntervalSec = 0;
      path = [ pkgs.coreutils ];
      serviceConfig = {
        Type = "oneshot";
        ExecStart = ownStoreKey;
        Restart = "on-failure";
        RestartSec = 30;
      };
    };
    systemd.paths.own-store-key = lib.mkIf (own.mark != null) {
      description = "The mark that says this machine makes a store key of its own";
      wantedBy = [ "multi-user.target" ];
      pathConfig = {
        PathChanged = own.mark;
        TriggerLimitIntervalSec = 0;
      };
    };

    # The list is read a minute after boot and each five minutes on: it
    # lies where no watch of a file's change reaches, and a key added
    # or dropped is one the machines agree on within that.
    systemd.services.store-keys-trusted = lib.mkIf (own.trusted != null) {
      description = "Trust the store keys the list names, less those dropped";
      path = [ pkgs.coreutils ];
      serviceConfig = {
        Type = "oneshot";
        ExecStart = storeKeysTrusted;
        TimeoutStartSec = 120;
      };
    };
    systemd.timers.store-keys-trusted = lib.mkIf (own.trusted != null) {
      wantedBy = [ "timers.target" ];
      timerConfig = {
        OnBootSec = "1min";
        OnUnitActiveSec = "5min";
      };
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
