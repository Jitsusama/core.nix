# The check of how worker's model calls reach a made machine's lend,
# one of the checks checks.nix gathers from every folder. What each
# kind of check proves is in that file's opening comment.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  self,
  ...
}:
let
  bridged = machine: machine.config.systemd.services."pi-lend@";
  shared = import ../checks-machines.nix { inherit bareNixos self; };
  inherit (shared.node) config pkgs;
  socket = config.systemd.sockets.pi-lend;
  kept = config.networking.nftables.tables.lend-to-worker;
  keptAlone = shared.least.config.networking.nftables.tables.lend-to-worker;
  gateway = shared.node.options.jitsusama.gcp-node.lend.gateway.type.getSubOptions [ ];
  # The machine that names every setting names a gateway; the one that
  # names nothing it may leave unnamed carries each call to its lend.
  toGateway = (bridged shared.node).serviceConfig;
  toLend = (bridged shared.least).serviceConfig;
  socat = "${lib.getExe pkgs.socat} -T 660 STDIO";
  # What the bridge is held to wherever it carries a call: each of
  # these on, and each of those as said.
  on = [
    "NoNewPrivileges"
    "PrivateTmp"
    "PrivateDevices"
    "RestrictNamespaces"
    "LockPersonality"
    "MemoryDenyWriteExecute"
    "ProtectKernelTunables"
    "ProtectKernelModules"
    "ProtectKernelLogs"
    "ProtectControlGroups"
  ];
  said = {
    User = "mycelium";
    StandardInput = "socket";
    StandardOutput = "socket";
    StandardError = "journal";
    ProtectSystem = "strict";
    ProtectHome = "read-only";
    IPAddressDeny = "any";
    CapabilityBoundingSet = "";
    ProtectProc = "invisible";
    SystemCallFilter = [ "@system-service" ];
  };
  held = said // lib.genAttrs on (_: true);
in
onLinux {
  # The machine carries worker's model calls on, and no other
  # account's: systemd listens on the machine's own address at the
  # port the machine names, only once its table, which keeps that port
  # to worker, is loaded, and hands each connection to a bridge run as
  # the node's account, which runs socat alone, reaches the one place
  # it carries a call to and nothing else, and is let go when it
  # fails. A machine that names a gateway carries each call to it, and
  # its table keeps the gateway's address and port to the node's
  # account, so no other dials it past the bridge; one that names none
  # carries each to its own lend's socket and lays the one rule, and a
  # gateway's address that isn't a dotted one is refused as the
  # machine is built.
  a-made-machine-carries-its-sessions-model-calls-on =
    holds "a-made-machine-carries-its-sessions-model-calls-on"
      "A machine given gcp-node no longer carries worker's model calls, and worker's alone, to the gateway it names or else to its own lend, by a bridge held to that one place, with a gateway kept to the node's account, so a session's calls would go nowhere, another account could borrow them at the port or at the gateway itself, or the bridge could reach more than it carries to."
      (
        kept.family == "inet"
        &&
          kept.content == ''
            chain output {
              type filter hook output priority 0; policy accept;
              ip daddr 127.0.0.0/8 tcp dport 7429 meta skuid != 1001 reject with tcp reset
              ip daddr 192.0.2.7 tcp dport 7428 meta skuid != 1000 reject with tcp reset
            }
          ''
        && keptAlone.family == "inet"
        &&
          keptAlone.content == ''
            chain output {
              type filter hook output priority 0; policy accept;
              ip daddr 127.0.0.0/8 tcp dport 7427 meta skuid != 1001 reject with tcp reset
            }
          ''
        && gateway.address.type.check "192.0.2.7"
        && lib.all (wrong: !gateway.address.type.check wrong) [
          "gateway.example"
          "192.0.2.999"
          "010.0.0.7"
          "192.0.2"
        ]
        && socket.wantedBy == [ "sockets.target" ]
        && socket.requires == [ "nftables.service" ]
        && socket.after == [ "nftables.service" ]
        &&
          socket.socketConfig == {
            ListenStream = "127.0.0.1:7429";
            Accept = true;
            MaxConnections = 256;
            TriggerLimitIntervalSec = 0;
          }
        && (bridged shared.node).unitConfig.CollectMode == "inactive-or-failed"
        &&
          toGateway == held
          // {
            ExecStart = "${socat} TCP4:192.0.2.7:7428";
            IPAddressAllow = "192.0.2.7/32";
            RestrictAddressFamilies = "AF_INET";
          }
        &&
          toLend == held
          // {
            ExecStart = "${socat} UNIX-CONNECT:/run/user/1000/lend/agents.sock";
            RestrictAddressFamilies = "AF_UNIX";
          }
      );
}
