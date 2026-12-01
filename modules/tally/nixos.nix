# The tally: the firewall's counts of what the machine's links carry, by kind, each way
# (tally.nft says which kinds), kept in /run/tally/counters.json for every account to
# read. A count of sockets says which slice each TCP connection belongs to, but on a
# working day it left 8 to 11 per cent of what the Wi-Fi card carried unexplained, UDP,
# forwarded traffic and short connections among it. The tally leaves none: its kinds add
# up to all of a link's traffic, and the socket count then splits the TCP part.
# It only counts. Nothing in it drops, marks or delays a packet, and taking out its
# import takes out its table and its reader with nothing left behind. No role imports
# it: a machine that wants its traffic accounted for imports it itself.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  vpns = config.jitsusama.tally.vpns;
in
{
  # The table loads only where the firewall is on nftables.
  imports = [ ../nftables/nixos.nix ];

  options.jitsusama.tally.vpns = lib.mkOption {
    # A link's name as the kernel allows it, so a name can't carry nft's own syntax.
    type = lib.types.listOf (lib.types.strMatching "[A-Za-z0-9_.-]{1,15}");
    default = config.jitsusama.shaper.vpns or [ ];
    defaultText = lib.literalExpression "config.jitsusama.shaper.vpns or [ ]";
    example = [ "wg0" ];
    description = ''
      The VPNs' links, by name, whose traffic the tally counts as tunnelled:
      what programs send inside them, apart from the sealed packets the VPN
      sends on the link beneath. It defaults to the shaper's VPNs, where the
      shaper is imported.
    '';
  };

  config.networking.nftables.tables.tally = {
    family = "inet";
    content = ''
      set vpns {
        type ifname;
        ${lib.optionalString (vpns != [ ])
          "elements = { ${lib.concatMapStringsSep ", " (vpn: ''"${vpn}"'') vpns} }"
        }
      }
    ''
    + builtins.readFile ./tally.nft;
  };

  # Reading a counter needs the firewall's privilege, so a small service holds it and
  # writes the counts out; it reaches no network and writes nowhere else.
  config.systemd.services.tally = {
    description = "Writes the firewall's tally of each link's traffic for any account";
    wantedBy = [ "multi-user.target" ];
    after = [ "nftables.service" ];
    path = [ pkgs.nftables ];
    script = builtins.readFile ./tally-read.sh;
    # The wall clock's stamp is JSON only with a point for its decimals.
    environment.LC_ALL = "C";
    # While the firewall is down the reader fails each try; it tries again every ten
    # seconds for as long as that lasts, and never gives up.
    startLimitIntervalSec = 0;
    serviceConfig = {
      Restart = "on-failure";
      RestartSec = 10;
      RuntimeDirectory = "tally";
      RuntimeDirectoryMode = "0755";
      UMask = "0022";
      CapabilityBoundingSet = "CAP_NET_ADMIN";
      AmbientCapabilities = "CAP_NET_ADMIN";
      DynamicUser = true;
      NoNewPrivileges = true;
      RestrictAddressFamilies = "AF_NETLINK";
      IPAddressDeny = "any";
      ProtectSystem = "strict";
      ProtectHome = true;
      PrivateTmp = true;
      PrivateDevices = true;
      ProtectKernelTunables = true;
      ProtectKernelModules = true;
      ProtectKernelLogs = true;
      ProtectControlGroups = true;
      ProtectClock = true;
      ProtectHostname = true;
      # The reader reads the boot clock from /proc/uptime, so all of /proc stays.
      ProtectProc = "invisible";
      LockPersonality = true;
      MemoryDenyWriteExecute = true;
      RestrictNamespaces = true;
      RestrictRealtime = true;
      RestrictSUIDSGID = true;
      SystemCallArchitectures = "native";
      SystemCallFilter = [ "@system-service" ];
      CPUWeight = 10;
    };
  };
}
