# The switch's reader, which net's daemon reads the home's TP-Link Easy
# Smart switch through (AGENTS.md, The Switch's Reader). The switch shows
# its ports only once signed in, and its admin password lets its holder
# mirror ports or change VLANs, so the password never reaches an account:
# every agent runs as Joel's. A system service of its own, under a user
# made for it alone, holds the password as an encrypted credential, signs
# in, and writes /run/net-switch/report.json, which any account may read
# and which holds only what the switch's status pages show and, while they
# don't answer, the hardware address kept and the address read.
#
# The credential is written by hand, never as a Nix value:
#   systemd-creds encrypt --name=switch-password - /etc/credstore.encrypted/switch-password
# Until it is, the report says the switch is signed out and nothing else
# changes. A machine with no switch leaves the address unset and runs no
# reader; net then says its report isn't there.
#
# It also lets net's socket through pi's agent fence, so a fenced session
# reads and acts on the home's devices as the launcher does. net judges
# what such a caller may do: it unlocks a door only for a caller beside
# it, outside any sandbox, at the person's own ask (AGENTS.md, Home). The socket is named alone and not net's runtime folder, whose
# records a fenced command then can't read. The name is laid by this
# module, so it comes in the same system as the net that judges it.
{ pi-fence-doors }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.net.switch;
  net = pkgs.callPackage ./package.nix { };
in
{
  options.jitsusama.net.switch.address = lib.mkOption {
    type = lib.types.nullOr lib.types.str;
    default = null;
    example = "10.0.0.30";
    description = ''
      The IPv4 address the home's TP-Link Easy Smart switch answers at,
      the only address its reader may reach; or null where there's no
      switch to read. It must be on the machine's own network, reached
      over a wired or Wi-Fi card, or a bridge, bond, VLAN, macvlan or
      team over one, with no router between: rounds reaching it any other way,
      as over a container's bridge, a VPN or a VXLAN, or over a link
      whose card the kernel lists in another namespace, are taken as
      made away, and never
      count toward the hour after which its silence is told.
    '';
  };

  imports = [ pi-fence-doors ];

  config = lib.mkMerge [
    { jitsusama.pi.fenceThrough = [ "daemons/net.sock" ]; }
    (lib.mkIf (cfg.address != null) {
      systemd.services.net-switch = {
        description = "Reads the home switch's status pages for net";
        wants = [ "network-online.target" ];
        after = [ "network-online.target" ];
        wantedBy = [ "multi-user.target" ];
        serviceConfig = {
          # Background work, behind everything Joel uses, as net's daemon is.
          Slice = "background.slice";
          ExecStart = "${lib.getExe net} switch-reader ${cfg.address}";
          Restart = "on-failure";
          RestartSec = 60;
          # A user made for this service alone, so no account, Joel's
          # included, can read the password it's handed.
          DynamicUser = true;
          # Given by name only, it's looked for in /etc/credstore.encrypted/
          # and a missing one isn't fatal, so the reader starts signed out.
          LoadCredentialEncrypted = "switch-password";
          # The report's folder, readable by every account, the one place it
          # writes. Its files are written whole and renamed into place.
          RuntimeDirectory = "net-switch";
          RuntimeDirectoryMode = "0755";
          UMask = "0022";
          # The hardware address the switch first served its status from,
          # kept across boots, so a box on another network holding its
          # address isn't sent the password. Removing it at home learns the
          # switch anew; removed elsewhere, the box there is sent it.
          StateDirectory = "net-switch";
          StateDirectoryMode = "0700";
          # It reaches the switch and nothing else: no other address, no name
          # lookup, no other kind of socket.
          IPAddressDeny = "any";
          IPAddressAllow = cfg.address;
          RestrictAddressFamilies = [
            "AF_INET"
            "AF_UNIX"
          ];
          CapabilityBoundingSet = "";
          NoNewPrivileges = true;
          PrivateDevices = true;
          PrivateTmp = true;
          ProtectSystem = "strict";
          ProtectHome = true;
          ProtectKernelTunables = true;
          ProtectKernelModules = true;
          ProtectKernelLogs = true;
          ProtectControlGroups = true;
          ProtectClock = true;
          ProtectHostname = true;
          ProtectProc = "invisible";
          ProcSubset = "pid";
          RestrictNamespaces = true;
          RestrictRealtime = true;
          RestrictSUIDSGID = true;
          LockPersonality = true;
          MemoryDenyWriteExecute = true;
          SystemCallArchitectures = "native";
          SystemCallFilter = [
            "@system-service"
            "~@privileged @resources"
          ];
        };
      };
    })
  ];
}
