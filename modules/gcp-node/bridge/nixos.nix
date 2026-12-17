# How worker's model calls on a made machine (../nixos.nix says what
# the machine is) reach the node's lend. pi speaks HTTP over TCP
# alone, and lend serve's socket is the node's account's, so systemd
# holds a port on the machine's own address and hands each connection
# to a bridge run as that account, which carries it on untouched.
#
# Where the machine names a gateway, each call is carried there
# instead of to lend serve: a gateway adds the model key itself and
# counts each call by its node, so no key is on the machine and no
# call crosses its maker's own connection (WCJQSG 2bedb132).
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.gcp-node;
  inherit (cfg.lend) gateway port;
  # Where a call is carried, and the one place the bridge may reach.
  onward =
    if gateway == null then
      {
        to = "UNIX-CONNECT:${cfg.lend.listen}";
        reaches = {
          RestrictAddressFamilies = "AF_UNIX";
        };
      }
    else
      {
        to = "TCP4:${gateway.address}:${toString gateway.port}";
        reaches = {
          IPAddressAllow = "${gateway.address}/32";
          RestrictAddressFamilies = "AF_INET";
        };
      };
in
{
  options.jitsusama.gcp-node.lend = {
    port = lib.mkOption {
      type = lib.types.port;
      default = 7427;
      description = ''
        The port on the machine's own address that worker's model
        calls come to, and no other account's. The rule that keeps it
        to worker reads the port alone, so name one below the range
        the kernel gives a connection's own end from.
      '';
    };
    gateway = lib.mkOption {
      type = lib.types.nullOr (
        lib.types.submodule {
          options = {
            address = lib.mkOption {
              # Dotted, since the bridge dials it as written and is
              # held to it alone as a range of one.
              type =
                let
                  part = "(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])";
                in
                lib.types.strMatching "(${part}\\.){3}${part}";
              example = "192.0.2.7";
              description = "The gateway's IPv4 address, in dotted form.";
            };
            port = lib.mkOption {
              type = lib.types.port;
              description = "The port the gateway takes calls at.";
            };
          };
        }
      );
      default = null;
      description = ''
        Where each of worker's model calls is carried: a gateway that
        adds the model key itself, the one address the bridge may then
        reach. With none, each is carried to the node's lend, at
        `lend.listen`. Only the port on the machine's own address is
        kept to worker: nothing here keeps another account from
        calling a gateway at its own address, so a gateway that trusts
        a call by where it comes from needs a rule of the machine's
        repository's.
      '';
    };
  };

  config = {
    # The lend's port answers worker alone, the account pi runs as, so
    # no other account's process borrows its model calls. Refused at
    # once rather than dropped, so a caller fails fast, not after SYN
    # retries.
    networking.nftables.tables.lend-to-worker = {
      family = "inet";
      content = ''
        chain output {
          type filter hook output priority 0; policy accept;
          ip daddr 127.0.0.0/8 tcp dport ${toString port} meta skuid != ${toString cfg.workerUid} reject with tcp reset
        }
      '';
    };

    systemd.sockets.pi-lend = {
      description = "worker's model calls, carried to the node's lend";
      wantedBy = [ "sockets.target" ];
      # Never listening before the rule keeping the port to worker is
      # loaded, nor at all where it isn't.
      requires = [ "nftables.service" ];
      after = [ "nftables.service" ];
      socketConfig = {
        ListenStream = "127.0.0.1:${toString port}";
        Accept = true;
        # Each connection starts a unit of the node's account's, so
        # worker may hold only so many at once. Sized for a node's ten
        # building lanes and thirty light sessions, a council's four to
        # seven reviewers each, and keep-alives holding a place for
        # socat's eleven quiet minutes: at 16, a council on a busy node
        # had three of four reviewers reset on their first call, since
        # past the cap systemd refuses at once.
        MaxConnections = 256;
        # A burst past systemd's trigger limit would stop the socket
        # for good, as socket units never restart, so there's none. How
        # many are open at once is bounded by MaxConnections, and how
        # fast they come by systemd's polling limit, 150 every two
        # seconds by default, which only pauses the socket.
        TriggerLimitIntervalSec = 0;
      };
    };

    systemd.services."pi-lend@" = {
      description = "One of worker's model calls, carried on";
      # Each connection is a unit, so one that failed, as each does
      # while what it is carried to is away, is let go rather than kept
      # by PID 1.
      unitConfig.CollectMode = "inactive-or-failed";
      serviceConfig = {
        User = "mycelium";
        StandardInput = "socket";
        StandardOutput = "socket";
        # socat's errors go to the journal, never down worker's
        # connection as if they were the answer.
        StandardError = "journal";
        # Ended after eleven quiet minutes, past the lend's own ten for
        # an answer to begin, so an idle keep-alive gives its place
        # back.
        ExecStart = "${lib.getExe pkgs.socat} -T 660 STDIO ${onward.to}";
        # It runs only socat, which reaches the one place it carries a
        # call to and needs nothing more, so it is held to that.
        NoNewPrivileges = true;
        ProtectSystem = "strict";
        ProtectHome = "read-only";
        PrivateTmp = true;
        PrivateDevices = true;
        IPAddressDeny = "any";
        CapabilityBoundingSet = "";
        RestrictNamespaces = true;
        LockPersonality = true;
        MemoryDenyWriteExecute = true;
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectKernelLogs = true;
        ProtectControlGroups = true;
        ProtectProc = "invisible";
        SystemCallFilter = [ "@system-service" ];
      }
      // onward.reaches;
    };
  };
}
