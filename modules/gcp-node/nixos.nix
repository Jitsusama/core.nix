# The NixOS machine gcp-provider makes (modules/gcp-provider), as far as
# core holds it: its accounts fixed, who its sshd lets in, its metadata
# server left to root, and what root keeps of that metadata for the
# node and says back by it.
#
# Its accounts are the ones its configuration says: Google's guest agent,
# which makes a sudoer of every ssh-keys user, OS Login and the metadata's
# shutdown scripts are all off, so whoever holds the project's account
# can't add an account by metadata. Whether its startup script runs is
# the machine's to say.
#
# Only root reaches the metadata server: nothing another account runs
# can read the project's metadata, or write the guest attributes a host
# key is published in, at either of its addresses.
#
# sshd takes two keys from the VM's own metadata, each made for this VM
# alone: mycelium's, pinned to its end of the link, and worker's, for the
# provider's runs. Both are kept by root on the VM's first boot, before
# sshd starts (modules/node-keys), on the boot disk, never asked again
# on a later boot, and sshd reads only the files kept, deciding nothing
# at login. So metadata changed after the provider made the VM, as
# anyone holding the project's account may change it and then reset the
# VM, lets nobody in by a key.
#
# It keeps no such holder off the machine, though. A machine built as
# nixpkgs' Compute Engine image fetches the metadata's startup script
# at every boot and runs it as root, which is how a provider gives its
# machines a script of its own, and this module turns that neither on
# nor off. Whoever may set a VM's metadata and reset it is root on it:
# what is held here is that no account and no key comes of the
# metadata by itself, not that the project's account is kept out.
#
# The node runs as the account mycelium and what it starts as worker,
# the two sharing the group mesh and nothing else, each by a number
# fixed here, since a session's root part takes in nothing but numbers.
# Neither reads the metadata, so root keeps at the first boot, on the
# boot disk, what the node reads of it: the realm, the VM's name, its
# end and the machine that made it, beside the declaration the node is
# started with (node-said.sh). Metadata changed after the provider made
# the VM changes nothing the node was told, but for an end put off.
#
# Root says three things back by the VM's guest attributes, which the
# provider reads over Google's API with no link to the machine: its
# host key, which every link pins, whether its node runs, and, last
# at each boot, that this boot answers, which a start waits for.
#
# The node starts in mycelium's own manager, from boot and again 5 s
# after each end, on what root kept (node-starts.sh), and lend serve
# beside it, which carries the machine's model calls through the node
# to the machine that made it (lend-serves.sh). No switch stops or
# starts either: the node's start is the one judge of which build it
# runs. The folders that start names are laid here, each to whom it
# says, and the mycelium the link's key runs is on the system's path.
#
# The node's own programs run beside it, each from its folder here:
# the system's mycelium is the build the node's take led to, which
# root publishes for the other accounts (taken); root says the
# machine's way and reads the ways the node holds (ways); mycelium's
# manager keeps the node's health line (health); and the node's stop
# ends what its runs left (runs).
#
# What every session on the machine shares is held here too: the store
# is signed as it was laid, kept free by one collector and, where the
# machine's repository says so, signs what it builds by a key of the
# machine's own and trusts the keys a list names (store);
# builds and sessions each take a share of the cores (cores); the
# kernel boots closed where a session's code could reach it (kernel);
# and a disk let to the machine for reading is mounted so (disks).
# What each session's scope sends and receives is counted at the
# firewall, where the node reads it (../slice-tally).
# And each run goes to worker by a launcher the machine's repository
# builds from what this module gives it (worker); worker's model calls
# are carried to the node's lend or to a gateway the machine names
# (bridge); and sshd lets in, beyond the metadata's keys, a certificate
# a signer the machine names signed and a builder it names (enters).
#
# A repository that makes machines imports this into the machine its
# image is built from, and says the rest of that machine itself: what
# it declares, the mycelium its node is, the kit and the senses it
# gives it, what else its sshd holds to, and what the node runs.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.gcp-node;
  nodeKeys = pkgs.callPackage ../node-keys/package.nix { };
  nodeSaid = import ./node-said.nix {
    inherit pkgs;
    inherit (cfg) named piCarry;
  };
  curl = lib.getExe pkgs.curl;
  node = import ./node-starts.nix {
    inherit pkgs;
    inherit (cfg) mycelium guards feeds;
  };
  lendServes = import ./lend-serves.nix {
    inherit pkgs;
    inherit (cfg) mycelium;
  };
  # What a unit's environment names only where the machine names it.
  given = lib.filterAttrs (_: value: value != null);
  # The node's unit by the name node-unit.nix says, read here and not
  # from the option, since a unit's name can't wait on the options.
  nodeName = lib.removeSuffix ".service" (import ./node-unit.nix);
  ownGroup = config.users.users.mycelium.group;
  runtime = "/run/user/${toString cfg.myceliumUid}";
in
{
  imports = [
    ./bridge/nixos.nix
    ./cores/nixos.nix
    ./disks/nixos.nix
    ./enters/nixos.nix
    ./health/nixos.nix
    ./kernel/nixos.nix
    ./store/nixos.nix
    ./taken/nixos.nix
    ./ways/nixos.nix
    ./worker/nixos.nix
    ../slice-tally/nixos.nix
  ];

  options.jitsusama.gcp-node = {
    keptKeys = lib.mkOption {
      type = lib.types.str;
      default = "/var/lib/mycelium-keys";
      readOnly = true;
      description = ''
        Where the keys sshd takes are kept, a file an account, on the
        boot disk, since a folder in /run would be gone, and the
        metadata asked again, after a reset.
      '';
    };
    metadata = lib.mkOption {
      type = lib.types.str;
      default = import ./metadata.nix;
      readOnly = true;
      description = "The VM's metadata server, by its address, for a unit that asks it.";
    };
    attribute = lib.mkOption {
      type = lib.types.package;
      default = import ./attribute.nix { inherit pkgs; };
      readOnly = true;
      description = "The program that prints one of the VM's own metadata, as node-keys asks it.";
    };
    said = lib.mkOption {
      type = lib.types.str;
      default = "/var/lib/mycelium-said";
      readOnly = true;
      description = ''
        Where root keeps what the node reads of the VM's metadata, on
        the boot disk as the keys are, for a unit of the node's to read.
      '';
    };
    nodeUnit = lib.mkOption {
      type = lib.types.str;
      default = import ./node-unit.nix;
      readOnly = true;
      description = ''
        The unit of mycelium's own manager the machine runs its node as,
        which the repository that builds the machine names its node's
        unit by: the one started again when its end is put off or its
        declaration is laid anew, and the one whose running the machine
        says to its maker.
      '';
    };
    nodeSaid = lib.mkOption {
      type = lib.types.package;
      default = nodeSaid;
      readOnly = true;
      description = "The program that keeps it, as the machine's unit runs it.";
    };
    declared = lib.mkOption {
      type = lib.types.attrsOf lib.types.anything;
      example = {
        agents = [ ];
      };
      description = ''
        What the machine declares to its realm, as mycelium reads a
        declaration: its agents and its fences. It's written to
        /etc/mycelium/declared.json, and the node is started with it
        and the end root kept beside it. A machine whose parked
        sessions are to be frozen where they stand, rather than quit,
        says `freezes = true` here: its node has a holder freeze a
        program only where the declaration says so.
      '';
    };
    mycelium = lib.mkOption {
      type = lib.types.package;
      description = ''
        The mycelium the machine's node is, whose `bin/mycelium` its
        start becomes and the link's key runs from the system's path.
      '';
    };
    kit = lib.mkOption {
      type = lib.types.str;
      example = "/etc/mycelium/kits/made";
      description = ''
        The realm's kit the node is given, by a path whose every folder
        and link is root's alone: each session and run it starts finds
        the kit's `bin` first on its path.
      '';
    };
    senses = lib.mkOption {
      type = lib.types.path;
      description = ''
        The table of what the machine's cells may sense of outside
        sources, a file of the store's, as mycelium reads one.
      '';
    };
    guards = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      example = "made-up-network";
      description = ''
        The network the machine's node guards by name, or none: a
        machine that reaches it is held to a worker's rules.
      '';
    };
    feeds = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [ "tokens=/run/tokens-feed" ];
      description = ''
        Where each feed the node's lender sends is written, a word for
        each: the feed's name, `=` and its folder, which the machine
        makes and says who reads.
      '';
    };
    takeKey = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      example = "made-up-cache-1:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
      description = ''
        The one key a build of mycelium the node takes after its image
        was made must be signed by, as nix names a public key. With
        none, the node takes no build and runs the image's own.
      '';
    };
    recalls = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = ''
        The reader of what the machine's sessions wrote, by its store
        path, which the node runs for each search, or none.
      '';
    };
    entries = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = ''
        The reader of one session's entries, by its store path, which
        the node runs for each ask of them, or none, and then it
        refuses each.
      '';
    };
    taints = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      example = "/var/lib/mycelium-taints/vias-taints";
      description = ''
        The file of taints root lays, whose lines keep the work this
        node places off the machines they name, or none.
      '';
    };
    lend = {
      listen = lib.mkOption {
        type = lib.types.str;
        default = "${runtime}/lend/agents.sock";
        defaultText = lib.literalExpression ''"/run/user/''${toString myceliumUid}/lend/agents.sock"'';
        description = ''
          The socket lend serve listens on, mycelium's own, which
          whatever carries the machine's model calls connects to.
        '';
      };
      budget = lib.mkOption {
        type = lib.types.str;
        example = "made";
        description = ''
          The name of the budget the machine that made this one lends
          its model calls by, which lend serve asks by. A made machine
          keeps the name its image was built with, and its lender
          refuses one asking by another.
        '';
      };
    };
    node = lib.mkOption {
      type = lib.types.package;
      default = node;
      readOnly = true;
      description = "The program the node's unit runs, for a check that holds the unit to it.";
    };
    lendServes = lib.mkOption {
      type = lib.types.package;
      default = lendServes;
      readOnly = true;
      description = "The program lend serve's unit runs, for a check that holds the unit to it.";
    };
    named = {
      kept = lib.mkOption {
        type = lib.types.listOf lib.types.str;
        default = [ ];
        example = [ "made-gcp-machine-1700000001" ];
        description = ''
          The made machines said kept, each by the full name its maker
          gave it: never software's to empty or stop. Every made machine
          runs the one system, so the list rides in node-said, which
          declares `kept` only on the machine whose kept name is on it.
        '';
      };
      setAside = lib.mkOption {
        type = lib.types.listOf lib.types.str;
        default = [ ];
        example = [ "made-gcp-machine-1700000002" ];
        description = ''
          The made machines set aside from new work, each by its full
          name: node-said declares the `cordoned` taint, refusing never,
          only on the machine whose kept name is on it, and never on one
          that is kept.
        '';
      };
    };
    piCarry = lib.mkOption {
      type = lib.types.nullOr lib.types.package;
      default = null;
      description = ''
        The pi-carry the machine's sessions and its node run, which
        node-said asks, as worker, what a carry's arrival takes here,
        keeping its one line beside the declaration. With none, the
        line said before any was asked is the one kept.
      '';
    };
    myceliumUid = lib.mkOption {
      type = lib.types.ints.positive;
      default = 1000;
      readOnly = true;
      description = "The number of the account the node runs as.";
    };
    workerUid = lib.mkOption {
      type = lib.types.ints.positive;
      default = 1001;
      readOnly = true;
      description = "The number of the account what the node starts runs as, and of its group.";
    };
    meshGid = lib.mkOption {
      type = lib.types.ints.positive;
      default = 1500;
      readOnly = true;
      description = "The number of the group the two accounts share.";
    };
  };

  config = {
    users.mutableUsers = false;
    # Nobody logs in as root or a sudoer: the machine is never changed
    # once made, only made again from a new image.
    users.allowNoPasswordLogin = true;
    security.googleOsLogin.enable = lib.mkForce false;
    systemd.services.google-guest-agent.enable = false;
    systemd.services.google-shutdown-scripts.enable = false;

    users.users.mycelium = {
      isNormalUser = true;
      uid = cfg.myceliumUid;
      # Its user manager runs the node from boot, with nobody logged in.
      linger = true;
      extraGroups = [ "mesh" ];
    };
    users.users.worker = {
      isNormalUser = true;
      uid = cfg.workerUid;
      group = "worker";
      # Its user manager runs from boot too, so what it's lent outlasts
      # the ssh that lent it.
      linger = true;
      extraGroups = [ "mesh" ];
    };
    # worker's group is its own, so no file shared with the users group
    # is worker's to read or write.
    users.groups.worker.gid = cfg.workerUid;
    # The group of mycelium and worker alone.
    users.groups.mesh.gid = cfg.meshGid;

    # `lands_parked` is said only from worker.landsParked, by which its
    # launchers take a parked arrival too: given here, it's refused.
    environment.etc."mycelium/declared.json".text =
      assert lib.assertMsg (!(cfg.declared ? lands_parked)) ''
        gcp-node's declared says lands_parked: set jitsusama.gcp-node.worker.landsParked instead.
      '';
      builtins.toJSON (cfg.declared // lib.optionalAttrs cfg.worker.landsParked { lands_parked = true; });

    # The mycelium the link's key runs, by the system's path (node-keys
    # below), and the one a login as either account finds.
    # The build its take led to goes ahead of it (taken/nixos.nix).
    environment.systemPackages = [ cfg.mycelium ];

    systemd.tmpfiles.rules = [
      # What a boot cut off while keeping left beside the folders,
      # cleared before they're kept, since only the folders themselves
      # are read.
      "R ${cfg.keptKeys}.taking-* - - - - -"
      "R ${cfg.said}.taking-* - - - - -"
      "R ${cfg.said}.later-* - - - - -"
      # Where steers go, outside mycelium's home, which worker can't
      # enter: the group's to read and write, and so whatever either
      # account makes in it, by its default ACL, whatever mode it asks
      # for but the owner's own; setgid keeps the group on what's made
      # there. The link's key and the node's start both name it.
      "d /var/lib/mycelium-steer 2770 root mesh -"
      "A+ /var/lib/mycelium-steer - - - - group:mesh:rwx,mask::rwx,default:group:mesh:rwx,default:mask::rwx"
      # The one folder the node alone writes its asks of an idle session
      # into, and each session reads.
      "d /var/lib/mycelium-ease 2750 mycelium mesh -"
      # The worker socket's folder, the node's alone to write, as it
      # demands before binding; made once at boot.
      "d /run/mycelium 0755 mycelium root -"
      # The machine's own way, root's alone to write and open to read,
      # as the node's --way takes it, and the ways the node holds, which
      # it writes into a folder of its own that any account reads.
      "d /run/mycelium-way 0755 root root -"
      "d /var/lib/mycelium-ways 0755 mycelium ${ownGroup} -"
      # The folders of the links mycelium's take moves (node-starts.sh)
      # and of the maker's record (node-maker.sh), mycelium's alone, so
      # no session points its node elsewhere.
      "d /home/mycelium/.local 0700 mycelium ${ownGroup} -"
      "d /home/mycelium/.local/state 0700 mycelium ${ownGroup} -"
      "d /home/mycelium/.local/state/mycelium 0700 mycelium ${ownGroup} -"
      "d /home/mycelium/.local/state/mycelium/links 0700 mycelium ${ownGroup} -"
      # The room bar's folder, /var/lib/room-bar, is not laid here: a
      # machine's maker writes it once the machine runs, and a node
      # that finds no file of the bar's there starts with none of its
      # words (node-starts.sh).
    ];

    # The metadata server answers only root, at either of its addresses.
    # DNS still reaches it, since the VM's resolver is there, and so does
    # its time, udp 123, which systemd-timesyncd asks as an account of
    # its own.
    networking.nftables = {
      enable = true;
      tables.metadata-to-root = {
        family = "inet";
        content = ''
          chain output {
            type filter hook output priority 0; policy accept;
            ip daddr 169.254.169.254 udp dport 123 accept
            ip daddr 169.254.169.254 meta l4proto { tcp, udp } th dport != 53 meta skuid != 0 drop
            ip6 daddr fd20:ce::254 meta l4proto { tcp, udp } th dport != 53 meta skuid != 0 drop
          }
        '';
      };
    };

    services.openssh = {
      enable = true;
      # Only the files node-keys kept at boot, and no program run at login.
      authorizedKeysInHomedir = false;
      authorizedKeysFiles = lib.mkForce [ "${cfg.keptKeys}/%u" ];
    };

    systemd.services.node-keys = {
      description = "Keep the keys sshd takes from the VM's metadata, once";
      wantedBy = [ "sshd.service" ];
      before = [ "sshd.service" ];
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        # Two minutes of asking until the metadata says the realm, the
        # machine and both keys, two seconds apart, no try begun past
        # them, and asked again ten seconds after any run that kept
        # nothing, so a boot whose metadata server was slow to answer
        # isn't left letting nobody in. The maker's line runs the
        # system's mycelium by the profile's path rather than a store
        # path, so a switch in place moves it with the system, and a line
        # an older system kept is made to run it (modules/node-keys's
        # `following`; on the machine ending 442102 the maker's end ran
        # the first boot's mycelium after its switch, 9R6RA6 and PUR3W9,
        # 14 Dec).
        ExecStart = "${lib.getExe nodeKeys} ${cfg.attribute} ${cfg.keptKeys} /run/current-system/sw/bin/mycelium 120";
        Restart = "on-failure";
        RestartSec = 10;
        # A run ended after 150 s, whatever the server does: each ask of
        # attribute's ends within 5 s, so the last try, begun before
        # 118 s, ends by 140 s, and a run that took longer, by a slow
        # disk, would never be five within the start limit below, so
        # would be asked for good.
        TimeoutStartSec = 150;
        # Each way an ask failed, and why it gave up, goes to the serial
        # console too, since a VM whose keys aren't kept lets nobody in
        # to read its journal.
        StandardError = "journal+console";
      };
      # Started five times at most within fifteen minutes, each run and
      # its restart within 160 s, so the boot that first asks stops
      # asking by its fourteenth minute, and keys set in the metadata
      # long after the provider made the VM aren't kept in it. A boot
      # that kept nothing leaves nothing for the next to find, so the
      # next boot asks afresh.
      unitConfig = {
        StartLimitIntervalSec = 900;
        StartLimitBurst = 5;
      };
    };

    systemd.services.node-said = {
      description = "Keep what the node reads of the VM's metadata, once";
      wantedBy = [ "multi-user.target" ];
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      # Started again by a switch to a system that declares otherwise, so
      # what's kept follows it (node-said.sh's follows), or whose
      # node-said is another, so what a newer one keeps, such as `takes`,
      # reaches a machine switched past the boot that kept its folder.
      restartTriggers = [
        config.environment.etc."mycelium/declared.json".source
        nodeSaid
      ];
      environment = { inherit (cfg) said; };
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = lib.getExe nodeSaid;
        Restart = "on-failure";
        RestartSec = 10;
        # Why it refused or gave up goes to the serial console too, which
        # the provider reads with no login, since nobody logs in here as
        # root, who alone reads this unit's journal, while the node only
        # says nothing is kept yet.
        StandardError = "journal+console";
      };
      unitConfig = {
        StartLimitIntervalSec = 900;
        StartLimitBurst = 5;
      };
    };

    systemd.services.host-key-published = {
      description = "Publish the host key over Google's API";
      wantedBy = [ "multi-user.target" ];
      # Once the network is up, so the metadata server answers, and asked
      # again while it doesn't or while the key isn't there yet, since a
      # key never published is a VM never linked.
      after = [
        "sshd-keygen.service"
        "network-online.target"
      ];
      wants = [
        "sshd-keygen.service"
        "network-online.target"
      ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        Restart = "on-failure";
        RestartSec = 10;
        # Why it failed goes to the serial console too, as node-keys'
        # does, since every link pins the host key, so a VM that never
        # published one lets nobody in to read its journal.
        StandardError = "journal+console";
      };
      unitConfig = {
        StartLimitIntervalSec = 900;
        StartLimitBurst = 20;
      };
      # Kept in Nix because it's one call, naming curl and the metadata
      # server's address by what this file says of them. The key is read
      # first, so a key not there yet fails the unit, to be asked again,
      # rather than publishing an empty one for good. It asks as
      # node-said does (node-said.sh): reading no .curlrc, through no
      # proxy, so no proxy swallows the key every link pins.
      script = ''
        key=$(${pkgs.coreutils}/bin/cut -d' ' -f1-2 /etc/ssh/ssh_host_ed25519_key.pub)
        [[ "$key" == ssh-ed25519\ ?* ]] || exit 1
        ${curl} -q --noproxy '*' -fsS --max-time 30 \
          --retry 20 --retry-all-errors --retry-delay 3 \
          -X PUT -H 'Metadata-Flavor: Google' --data "$key" \
          ${cfg.metadata}/instance/guest-attributes/hostkeys/ssh-ed25519
      '';
    };

    systemd.user.services.${nodeName} = {
      description = "mycelium's node, of the realm the VM's metadata names";
      wantedBy = [ "default.target" ];
      # A switch never stops or starts the node: the node's own start,
      # by its take, is the one judge of which build it runs, since only
      # it reads the build it is started as. A switch that restarted it
      # came back on the image's own build, older than the one it ran,
      # and dropped its links mid-word (KP0L6A b1ebc08f, 15 Dec).
      restartIfChanged = false;
      # No start limit: the watch on the room bar's file below starts it
      # again as often as that file changes, and a limit hit would leave
      # the node down for good, where Restart= never mends it (1OGSE7
      # d26a3343).
      unitConfig = {
        ConditionUser = "mycelium";
        StartLimitIntervalSec = 0;
      };
      # Its take runs nix-store and nix off this PATH, which a user
      # unit's own carries neither of (KP0L6A d6d1ef3c), and it runs ssh
      # by name for each --ssh link (KP0L6A ce7d9e02).
      path = [
        config.nix.package
        pkgs.openssh
      ];
      environment = {
        inherit (cfg) said kit;
        senses = "${cfg.senses}";
        workerUid = toString cfg.workerUid;
      }
      // given {
        inherit (cfg) recalls entries taints;
        # The node takes it out of its environment and starts itself
        # again without it, so nothing it starts is given it; a build it
        # let in runs only while the unit still names the key
        # (node-starts.sh; 9R6RA6 9877b56b).
        MYCELIUM_TAKE_KEY = cfg.takeKey;
      };
      serviceConfig = {
        ExecStart = lib.getExe node;
        Restart = "always";
        RestartSec = 5;
        # What a run that ended by itself left in its own scope, ended
        # once the node's processes are gone, since the manager's stop
        # of the scope signals as mycelium, which worker's processes
        # refuse (runs/end-run-scopes.sh).
        ExecStopPost = import ./runs/end-run-scopes.nix { inherit pkgs; };
      };
    };

    # A node started alone, the room bar's file refused (node-starts.sh),
    # starts again once that file changes in any way, its rights among
    # them, where the bar restarts it only when it writes the file anew
    # (PUR3W9 d729a25f; 1OGSE7 20d140fa). Root watches, since mycelium's
    # own manager can't watch a file it can't read, nor see the change
    # of rights that mends it (1OGSE7 af26dd84). Only a node marked
    # alone is started again, and only while it runs; each other change
    # is the bar's. No start limit nor trigger limit, so a burst of
    # changes never leaves the watch failed for good.
    systemd.paths.mycelium-node-bar = {
      description = "A change of the room bar's file, for a node started alone";
      wantedBy = [ "multi-user.target" ];
      pathConfig = {
        PathChanged = "/var/lib/room-bar/link/args";
        TriggerLimitIntervalSec = 0;
      };
    };
    systemd.services.mycelium-node-bar = {
      description = "Starts again a node started alone, once the room bar's file changes";
      unitConfig.StartLimitIntervalSec = 0;
      serviceConfig = {
        Type = "oneshot";
        ExecCondition = "${pkgs.coreutils}/bin/test -f ${runtime}/mycelium-node.alone";
        ExecStart = "${config.systemd.package}/bin/systemctl --user --machine=mycelium@.host try-restart --no-block ${cfg.nodeUnit}";
      };
    };

    # Model calls go to the node's lend rather than to any model host:
    # lend serve carries each request through the node to the machine
    # that made this one, whose node adds the key there, so no key or
    # token is ever on this machine. It answers each request 503 while
    # no link reaches its lender.
    systemd.user.services.mycelium-lend = {
      description = "Carries this machine's model calls to the node that lends them";
      wantedBy = [ "default.target" ];
      # A switch leaves the model road standing, as it leaves the node
      # it asks: a restart mid-switch drops the model calls in flight.
      restartIfChanged = false;
      # It asks the node per request, so it needs neither, but starts
      # beside it.
      wants = [ cfg.nodeUnit ];
      after = [ cfg.nodeUnit ];
      unitConfig.ConditionUser = "mycelium";
      environment = {
        inherit (cfg) said;
        inherit (cfg.lend) listen budget;
      };
      serviceConfig = {
        ExecStart = lib.getExe lendServes;
        Restart = "always";
        RestartSec = 5;
      };
    };

    # A user manager that fails is started again, so one failed start
    # doesn't leave the machine with no node until its next boot. A
    # drop-in, so user@.service stays as it ships.
    systemd.services."user@${toString cfg.myceliumUid}" = {
      overrideStrategy = "asDropin";
      serviceConfig = {
        Restart = "on-failure";
        RestartSec = "10s";
      };
    };

    # Whether the node runs, said from two minutes after boot and each
    # minute on, written again only when it changes: to the guest
    # attribute room/node, which the machine's maker reads over Google's
    # API with no link to it, and each "down" to the console too, so a
    # machine that comes back without its node is never lost in silence.
    systemd.services.node-down-said = {
      description = "Say whether the machine's node runs";
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      serviceConfig = {
        Type = "oneshot";
        RuntimeDirectory = "node-down-said";
        RuntimeDirectoryPreserve = true;
        StandardError = "journal+console";
      };
      # Kept in Nix because it's two reads and one call, naming
      # systemctl, curl and the metadata server's address by what this
      # file says of them. It asks as host-key-published does, reading
      # no .curlrc, through no proxy; a word not sent is sent again a
      # minute later.
      script = ''
        said=/run/node-down-said
        systemctl=${config.systemd.package}/bin/systemctl
        manager=user@${toString cfg.myceliumUid}
        node=$($systemctl --user --machine=mycelium@ \
          is-active ${cfg.nodeUnit} 2>/dev/null) || true
        managed=$($systemctl is-active "$manager.service" 2>/dev/null) || true
        word=up
        [[ "$node" == active ]] ||
          word="down: mycelium-node ''${node:-unreachable}, $manager ''${managed:-unknown}"
        [[ -r "$said/last" && "$(<"$said/last")" == "$word" ]] && exit 0
        [[ "$word" == up ]] || printf 'room: the node is %s\n' "$word" >&2
        ${curl} -q --noproxy '*' -fsS --max-time 30 \
          --retry 3 --retry-all-errors --retry-delay 3 \
          -X PUT -H 'Metadata-Flavor: Google' --data "$word" \
          ${cfg.metadata}/instance/guest-attributes/room/node
        printf '%s' "$word" >"$said/last"
      '';
    };
    systemd.timers.node-down-said = {
      wantedBy = [ "timers.target" ];
      timerConfig = {
        OnBootSec = "2min";
        OnUnitActiveSec = "1min";
      };
    };

    # That this boot answers, said last at each boot to the guest
    # attribute room/boot as the boot's own id, which the provider's
    # start waits for before it says the machine started: a node that
    # dialled at the cloud's word met an sshd that greeted it and then
    # said nothing for 74 s while the boot went on (0KURZN, 18 Dec).
    # The id is new at every boot, so the word of a boot before can't
    # pass for this one's. Said once the boot's target is reached, with
    # sshd and the host key's word before it, and once the node runs,
    # waited for a minute at most: a node that never comes up is said
    # by node-down-said, and a start held for it would be held to its
    # end for nothing.
    systemd.services.boot-answers-said = {
      description = "Say that this boot answers";
      wantedBy = [ "multi-user.target" ];
      after = [
        "multi-user.target"
        "sshd.service"
        "host-key-published.service"
        "user@${toString cfg.myceliumUid}.service"
        "network-online.target"
      ];
      wants = [ "network-online.target" ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        Restart = "on-failure";
        RestartSec = 5;
        StandardError = "journal+console";
      };
      unitConfig = {
        StartLimitIntervalSec = 900;
        StartLimitBurst = 20;
      };
      # Kept in Nix because it's one wait and one call, naming
      # systemctl, curl and the metadata server's address by what this
      # file says of them. It asks as host-key-published does, reading
      # no .curlrc, through no proxy.
      script = ''
        boot=$(</proc/sys/kernel/random/boot_id)
        [[ "$boot" =~ ^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$ ]] || exit 1
        systemctl=${config.systemd.package}/bin/systemctl
        for _ in {1..60}; do
          node=$($systemctl --user --machine=mycelium@ \
            is-active ${cfg.nodeUnit} 2>/dev/null) || true
          [[ "$node" != active ]] || break
          sleep 1
        done
        ${curl} -q --noproxy '*' -fsS --max-time 30 \
          --retry 20 --retry-all-errors --retry-delay 3 \
          -X PUT -H 'Metadata-Flavor: Google' --data "$boot" \
          ${cfg.metadata}/instance/guest-attributes/room/boot
      '';
    };
  };
}
