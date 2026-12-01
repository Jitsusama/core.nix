# wifid joins Wi-Fi networks through wpa_supplicant and gives networkd a file
# for each one the launcher saves, and checks each network it reaches with
# the pages wifid.conf names. It runs as root only to reach wpa_supplicant
# and networkd, with no capabilities, and writes nowhere but its own state
# and networkd's runtime files.
#
# It answers over varlink, as io.jitsusama.Wifi, on a socket systemd holds
# for it, which the shell and varlinkctl talk to, and serves the launcher's
# Wi-Fi rows ready on a second, /run/wifid/rows, in the daemon interface
# every daemon of the shell's speaks (daemon/src/face.rs). Every account
# home-manager keeps is in its group, wifi, and nobody else can reach
# either, since through them a network can be joined, trusted or forgotten.
# The rows name the networks in reach, so they're kept to the group too.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  wifid = pkgs.callPackage ./package.nix { };
in
{
  imports = [
    ../systemd-networkd/nixos.nix
    ../wpa_supplicant/nixos.nix
  ];

  # Kept off a frequency, a card joins and roams on the others alone, which
  # differs by the networks a machine is taken to (daemon/src/frequencies.rs).
  options.jitsusama.wifid.avoid = lib.mkOption {
    type = lib.types.attrsOf (
      lib.types.listOf (
        lib.types.submodule {
          options = {
            from = lib.mkOption {
              type = lib.types.ints.positive;
              description = "Where the range starts, in MHz.";
            };
            to = lib.mkOption {
              type = lib.types.ints.positive;
              description = "Where it ends, in MHz, this one kept off too.";
            };
          };
        }
      )
    );
    default = { };
    example = {
      Home = [
        {
          from = 5735;
          to = 5835;
        }
      ];
    };
    description = ''
      The frequencies each network's cards are kept off, by the network's
      name. A network named here joins and roams only on every other
      channel; the rest keep every channel. Changing it has wifid give the
      network to wpa_supplicant again, so a card on it rejoins once.
    '';
  };

  config = {
    environment.etc."wifid/wifid.conf".source = ./wifid.conf;
    environment.etc."wifid/avoid.json".text = builtins.toJSON config.jitsusama.wifid.avoid;
    # The pair wpa_supplicant's settings give every card, which wifid
    # writes back to each card and network it gives wpa_supplicant, so an
    # act's pair never outlasts either daemon (daemon/src/scans.rs).
    environment.etc."wifid/scanning.json".text = builtins.toJSON {
      every = config.jitsusama.wpaSupplicant.weakLinkLookEvery;
      forget = config.jitsusama.wpaSupplicant.forgetUnheardAfter;
    };

    users.groups.wifi = { };
    users.users = lib.mapAttrs (_: _: {
      extraGroups = [ "wifi" ];
    }) config.home-manager.users;
    # Each of them has the sign-in window too.
    home-manager.sharedModules = [ ./home.nix ];

    # systemd keeps the socket while wifid starts again, so whoever's talking
    # to it waits a moment rather than finding nothing there.
    systemd.sockets.wifid = {
      description = "Where the shell talks to wifid";
      wantedBy = [ "sockets.target" ];
      listenStreams = [ "/run/wifid/io.jitsusama.Wifi" ];
      socketConfig = {
        # Where varlinkctl list-registry finds it, beside systemd's own.
        Symlinks = [ "/run/varlink/registry/io.jitsusama.Wifi" ];
        FileDescriptorName = "varlink";
        SocketGroup = "wifi";
        SocketMode = "0660";
        DirectoryMode = "0755";
      };
    };

    # The launcher's rows, which wifid tells apart from varlink by the name
    # systemd hands it each socket under.
    systemd.sockets.wifid-rows = {
      description = "Where the launcher reads Wi-Fi's rows";
      wantedBy = [ "sockets.target" ];
      listenStreams = [ "/run/wifid/rows" ];
      socketConfig = {
        Service = "wifid.service";
        FileDescriptorName = "rows";
        SocketGroup = "wifi";
        SocketMode = "0660";
        DirectoryMode = "0755";
      };
    };

    systemd.services.wifid = {
      description = "Wi-Fi networks, joined and checked for a sign-in";
      # It reads wifid.conf, avoid.json and scanning.json once, as it starts.
      restartTriggers = [
        config.environment.etc."wifid/wifid.conf".source
        config.environment.etc."wifid/avoid.json".text
        config.environment.etc."wifid/scanning.json".text
      ];
      wants = [ "wpa_supplicant.service" ];
      requires = [
        "wifid.socket"
        "wifid-rows.socket"
      ];
      after = [
        "wifid.socket"
        "wifid-rows.socket"
        "wpa_supplicant.service"
        "systemd-networkd.service"
      ];
      wantedBy = [ "multi-user.target" ];
      # Without wifid no card joins anything, so it never stays down: it
      # comes back however it ended, the bus going away included, waiting a
      # little longer each time up to a minute, and is never given up on.
      # Starting again leaves every card on its network.
      startLimitIntervalSec = 0;
      # A switch restarts it in place rather than stopping it before it
      # activates, as wpa_supplicant is, so a switch that hangs later still
      # brings it back: on 14 Nov 2026 one hung starting the account's
      # home-manager unit, and wifid stayed down until a reboot.
      stopIfChanged = false;
      serviceConfig = {
        ExecStart = lib.getExe wifid;
        # Both sockets, varlink's first, each by its name.
        Sockets = [
          "wifid.socket"
          "wifid-rows.socket"
        ];
        Restart = "always";
        RestartSec = "1s";
        RestartSteps = 6;
        RestartMaxDelaySec = "1min";
        StateDirectory = "wifid";
        StateDirectoryMode = "0700";
        # Each point that warned a card it drops it, which a restart must
        # remember and a boot needn't, as no warning lasts past an hour.
        # It's kept in memory, beside the sockets in /run/wifid, rather than
        # with wifid's state on the disk, as the points and when each warned
        # say where the laptop has been. The journal still says each as it
        # comes, as it says each point wifid moves to, for as long as the
        # journal keeps its lines. It's kept as wifid stops, so a
        # switch, which restarts wifid in place, and a stop and start both
        # remember it. Every keep-off ends at once with wifid stopped, its
        # sockets with it so nothing starts it meanwhile, then
        # /run/wifid/kept/warned deleted and all the stop took down started
        # again: `systemctl stop wifid.socket wifid-rows.socket wifid`, the
        # delete, then `systemctl start wifid.socket wifid-rows.socket wifid
        # wifid-online`. The stop takes wifid-online down with wifid.socket,
        # which it requires, and starting wifid brings back only the two
        # sockets wifid requires: wifid-online is wanted by
        # network-online.target alone, which stays up. Its start waits, as at
        # boot, until wifid answers Settled. Deleted while wifid runs, the file
        # comes back whole with the next warning, which writes every
        # keep-off wifid holds, so one heard before a restart undoes it.
        # Beside it, /run/wifid/kept/found-worse-video-in-calls keeps each trusted
        # network's access points the chooser found worse, and how often,
        # so a switch's restart doesn't cut a point's next keep-off back to
        # an hour; it's deleted the same way.
        RuntimeDirectory = "wifid/kept";
        RuntimeDirectoryMode = "0700";
        RuntimeDirectoryPreserve = "yes";
        UMask = "0077";
        # networkd reads what wifid writes here, so it must exist before the
        # filesystem is made read-only around wifid.
        ReadWritePaths = [ "/run/systemd/network" ];
        CapabilityBoundingSet = "";
        NoNewPrivileges = true;
        LockPersonality = true;
        MemoryDenyWriteExecute = true;
        # The radios' switches are the one device wifid needs, to say whether
        # Wi-Fi is on and turn it off and on for the shell. A machine without
        # them still starts wifid, which then shows Wi-Fi on.
        PrivateDevices = true;
        BindPaths = [ "-/dev/rfkill" ];
        DeviceAllow = [ "/dev/rfkill rw" ];
        PrivateTmp = true;
        ProtectClock = true;
        # Read-only, in the host's cgroup namespace: an asker's path is read
        # from /proc as wifid sees it (calling.rs), and a namespace of its
        # own, as `private` or `strict` give, would say each relative to
        # wifid's, as `../backdoor.service` or `../../user.slice/...`. For
        # the same line, PrivateUsers and PrivatePIDs stay off: the first
        # would say every asker but root as uid 65534, and the second would
        # give every asker pid 0, whose cgroup can't be read.
        ProtectControlGroups = true;
        ProtectHome = true;
        ProtectHostname = true;
        ProtectKernelLogs = true;
        ProtectKernelModules = true;
        ProtectKernelTunables = true;
        ProtectSystem = "strict";
        RestrictAddressFamilies = [
          "AF_UNIX"
          "AF_INET"
          "AF_INET6"
          # nl80211, which says a card's station and tuning (nl80211.rs).
          "AF_NETLINK"
        ];
        RestrictNamespaces = true;
        RestrictRealtime = true;
        SystemCallArchitectures = "native";
        SystemCallFilter = [ "@system-service" ];
      };
    };

    # The boot waits for the network only while there's one to wait for:
    # wifid answers Settled once a card or cable reaches beyond the machine,
    # Wi-Fi is off, or every card has looked and heard no saved network it
    # can join. networkd's own wait can't tell a card still joining from one
    # with nothing to join, so it's turned off. Thirty seconds is a backstop.
    systemd.network.wait-online.enable = false;
    systemd.services.wifid-online = {
      description = "Wait for Wi-Fi to join what it can";
      wantedBy = [ "network-online.target" ];
      before = [
        "network-online.target"
        "shutdown.target"
      ];
      requires = [ "wifid.socket" ];
      after = [ "wifid.socket" ];
      conflicts = [ "shutdown.target" ];
      unitConfig.DefaultDependencies = false;
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = lib.escapeShellArgs [
          "${config.systemd.package}/bin/varlinkctl"
          "call"
          "--timeout=30"
          "/run/wifid/io.jitsusama.Wifi"
          "io.jitsusama.Wifi.Settled"
          "{}"
        ];
      };
    };

    systemd.tmpfiles.rules = [ "d /run/systemd/network 0755 root root -" ];
  };
}
