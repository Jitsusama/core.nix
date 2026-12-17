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
# Root says two things back by the VM's guest attributes, which the
# provider reads over Google's API with no link to the machine: its
# host key, which every link pins, and whether its node runs.
#
# A repository that makes machines imports this into the machine its
# image is built from, and says the rest of that machine itself: what
# it declares, what else its sshd holds to, and what the node runs.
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
in
{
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
        and the end root kept beside it.
      '';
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

    environment.etc."mycelium/declared.json".text = builtins.toJSON cfg.declared;

    # What a boot cut off while keeping left beside the folders, cleared
    # before they're kept, since only the folders themselves are read.
    systemd.tmpfiles.rules = [
      "R ${cfg.keptKeys}.taking-* - - - - -"
      "R ${cfg.said}.taking-* - - - - -"
      "R ${cfg.said}.later-* - - - - -"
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
  };
}
