# The slice tally: the firewall's counts of what each slice's programs sent and
# received, and each scope's or unit's in a slice (slice-tally.nft says how and what it
# leaves out), kept in /run/slice-tally/counters.json for every account to read. The
# kernel counts a control group's processor time, memory and disk for anyone who asks,
# and nothing of its network, so what one agent's session sent, or all of the agents'
# slice, had no figure. Each group there is its path under the control groups' root,
# with its number, since when its counts run and the bytes it received and sent, on a
# link that leaves the machine and, apart, within it.
# It only counts. Nothing in it drops, marks or delays a packet, and taking out its
# import takes out its table and its reader with nothing left behind. Like the
# tally, no role brings it: a machine whose node is to say what its sessions send and receive
# names it, and gcp-node names it for the machines a provider makes, which exist to run sessions.
{ lib, pkgs, ... }:
{
  # The table loads only where the firewall is on nftables.
  imports = [ ../nftables/nixos.nix ];

  config.networking.nftables.tables.slice-tally = {
    family = "inet";
    content = builtins.readFile ./slice-tally.nft;
  };

  # The ruleset is checked as it builds, against a kernel built as a library, which can't
  # match a socket's control group. The eight rules that do are left out of the copy it
  # checks, which still holds their sets and chains; a machine's own kernel loads them whole.
  config.networking.nftables.preCheckRuleset = ''
    sed -i '/add @[a-z_]*[45] { socket cgroupv2 level [45] }$/d' ruleset.conf
  '';

  # Reading a counter, and taking out an ended group's, needs the firewall's privilege,
  # so a small service holds it and writes the counts out; it reaches no network and
  # writes nowhere else.
  config.systemd.services.slice-tally = {
    description = "Writes the firewall's tally of each slice's traffic for any account";
    wantedBy = [ "multi-user.target" ];
    after = [ "nftables.service" ];
    path = [
      pkgs.jq
      pkgs.nftables
    ];
    # Each half minute, which is as fresh as a figure of bytes since an hour or a day ago
    # needs to be, and costs a few milliseconds of processor each time. A read that
    # fails, as each does while the firewall is down, doesn't end the unit: systemd
    # takes the folder away with a unit that ends, and the last file is to stay, so its
    # reader sees counts gone stale and not a machine that counts nothing. Keeping the
    # folder through a restart instead would put it, under an account made for the unit
    # alone, where no other account can look.
    script = ''
      while true; do
        ${lib.getExe pkgs.bash} ${./slice-tally-read.sh} ||
          echo "A read failed, so the last file stays as it was written." >&2
        sleep 30
      done
    '';
    environment = {
      SLICE_TALLY_GROUPS = "/run/slice-tally/groups";
      SLICE_TALLY_SAID = "${./said.jq}";
    };
    startLimitIntervalSec = 0;
    serviceConfig = {
      Restart = "on-failure";
      RestartSec = 10;
      RuntimeDirectory = "slice-tally";
      RuntimeDirectoryMode = "0755";
      UMask = "0022";
      # nft looks each group up under /sys/fs/cgroup, at a cost slice-tally-read.sh
      # tells, so nothing is there for it, and the groups are shown read-only where the
      # reader names them, in this unit's own view of the machine alone.
      TemporaryFileSystem = "/sys/fs/cgroup:ro";
      BindReadOnlyPaths = "/sys/fs/cgroup:/run/slice-tally/groups";
      CapabilityBoundingSet = "CAP_NET_ADMIN";
      AmbientCapabilities = "CAP_NET_ADMIN";
      RestrictAddressFamilies = "AF_NETLINK";
      IPAddressDeny = "any";
      ProtectSystem = "strict";
      ProtectProc = "invisible";
      SystemCallArchitectures = "native";
      SystemCallFilter = [ "@system-service" ];
      CPUWeight = 10;
    }
    # What is left is each thing systemd can take from a unit that reads the firewall and
    # writes one file, which is all of them but the control groups it is shown.
    // lib.genAttrs [
      "DynamicUser"
      "LockPersonality"
      "MemoryDenyWriteExecute"
      "NoNewPrivileges"
      "PrivateDevices"
      "PrivateTmp"
      "ProtectClock"
      "ProtectHome"
      "ProtectHostname"
      "ProtectKernelLogs"
      "ProtectKernelModules"
      "ProtectKernelTunables"
      "RestrictNamespaces"
      "RestrictRealtime"
      "RestrictSUIDSGID"
    ] (_: true);
  };
}
