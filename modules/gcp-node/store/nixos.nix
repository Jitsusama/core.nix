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
# instance and the daemon signs with it from then on, beside any key
# nix.conf itself names (own-store-key.sh). Which other machines'
# such keys this one trusts is read from a folder its repository
# names (ownKey.trusted), a file a key, less those a second folder
# drops, and only those a third holds a signature of, by a key the
# repository names (ownKey.signers; store-keys-trusted.sh).
# None is this module's to choose: a mark laid where an account
# other than root can act as root gives that account the key, and
# whoever can sign a line of the list is given every store that
# reads it.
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
  # A list is read only where its drops and its signatures are named
  # too, so one named without them is refused by the assertion
  # below, in its words.
  listed = own.trusted != null && own.dropped != null && own.signed != null;
  # The machine's own key and the list it trusts, as own-key.nix gives
  # their units to any machine, given this one's words.
  ownKey = import ./own-key.nix {
    inherit pkgs;
    inherit (cfg) metadata;
    inherit (own)
      mark
      trusted
      dropped
      signed
      signers
      only
      most
      ;
    nix = lib.getExe config.nix.package;
    systemctl = "${config.systemd.package}/bin/systemctl";
  };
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
        root, since root reads the key, and in a folder only root
        writes, which the maker holds it to. A key once made stays
        though the file goes.
      '';
    };
    trusted = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = ''
        The folder of the store keys this machine trusts beside those
        its nix.conf names: a file for each, named for the key, as
        NAME-store-N, and holding its one public line. Unset, it
        trusts none so. A file there is taken only where `signed`
        holds a signature of its line by one of `signers`, so
        whoever holds such a key's secret half is trusted with this
        machine's store, and whoever only writes the folder is not.
      '';
    };
    signed = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = ''
        The folder of the signatures of the list's lines, named
        wherever `trusted` is: a file named for the key, holding
        the one line SIGNER:SIGNATURE that
        `core.lib.storeKeyLineSigner` prints for the key's line. A
        key with no file here, or one that doesn't verify, is
        trusted no longer. So the order is the repository's to
        keep: each line of the list is signed, from the machine's
        own word of its key and never from the list, before the
        machines that trust it take an image that reads this
        folder. A machine that reads first trusts none of the
        list's keys, saying so and ending 0, until the signatures
        lie; and a machine that trusted keys by an image from
        before the lines were signed trusts none at its first read,
        until each is taken again by its signature.
      '';
    };
    signers = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [ "list-signer-1:0123456789abcdefghijklmnopqrstuvwxyzABCDEFG=" ];
      description = ''
        The public lines of the keys a line of the list may be
        signed by, each as `nix key convert-secret-to-public` writes
        one, and no two of one name. With none, the machine takes
        no line of the list. The repository keeps a signer's secret
        half where nothing that can write the list's folders reads
        it, and gives one signer one list: a line it signed is taken
        from every list whose readers carry it. A machine whose
        signers change trusts the list's keys again only as each is
        taken by a signature of those it carries now.
      '';
    };
    dropped = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = ''
        The folder that drops a key from those trusted, by a file of
        the key's name, whatever it holds. Named wherever `trusted`
        is, and there from the list's first day: beside a list with
        no such folder a machine adds no key. A machine about to make
        its own key names it for the lowest number neither folder
        holds, so one on a new disk is trusted again by its next key
        once that is listed, and one whose own key is dropped signs
        with it no longer.
      '';
    };
    only = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = ''
        The file whose lying, as a plain file, says this machine
        believes the list: without it the machine trusts no key of
        the list, those it trusted before included. Unset, the list
        is believed wherever it is named. For a repository whose
        machines at times sign with a key trusted further than the
        list's keys are, which would hand on under that key what
        they built from a path taken by the list: it lays the file
        in a folder only root writes, on the machines that hold no
        such key.
      '';
    };
    most = lib.mkOption {
      type = lib.types.ints.positive;
      default = 500;
      description = ''
        How many files `trusted` or `dropped` may hold before the reader takes
        it for no list of keys and adds none. A dropped key's file
        counts while it lies in the list, so whoever keeps the list
        removes those. The drop of a key a machine trusts is found
        by that key's own name, however many drops there are.
      '';
    };
    folder = lib.mkOption {
      type = lib.types.str;
      default = ownKey.folder;
      defaultText = lib.literalExpression ''"/var/lib/room-store-key"'';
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
      default = ownKey.attribute;
      defaultText = lib.literalExpression ''"room/store-key"'';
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
        assertion =
          (own.trusted == null) == (own.dropped == null) && (own.trusted == null) == (own.signed == null);
        message = ''
          jitsusama.gcp-node.ownKey names some of trusted, dropped and
          signed without the others: a list of keys nothing can be
          dropped from or no key signs, or drops or signatures of no
          list.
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
      # The machine's own key and the keys of the list, where each is
      # named (own-key.nix); a machine naming neither keeps its
      # nix.conf byte for byte.
      (lib.mkIf (ownKey.includes != "") ownKey.includes)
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

    # The machine's own key is made by root's unit, at each boot and
    # when its mark is laid, only where a mark is named; the list is
    # read by root's timer only where one is named (own-key.nix says
    # how each runs).
    systemd.services.own-store-key = lib.mkIf (own.mark != null) ownKey.makes.service;
    systemd.paths.own-store-key = lib.mkIf (own.mark != null) ownKey.makes.path;
    systemd.services.store-keys-trusted = lib.mkIf listed ownKey.trusts.service;
    systemd.timers.store-keys-trusted = lib.mkIf listed ownKey.trusts.timer;
    systemd.paths.store-keys-trusted = lib.mkIf (listed && own.only != null) ownKey.trusts.path;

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
