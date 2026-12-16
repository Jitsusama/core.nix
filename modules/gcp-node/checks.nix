# The checks of gcp-node, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  self,
  ...
}:
let
  # The module beside nixpkgs' own Compute Engine image, which a made
  # machine is built as and which turns on what the module turns off:
  # alone, a machine has no OS Login or guest agent for it to force off.
  node = bareNixos [
    self.nixosModules.gcp-node
    ../gcp-image/as-compute-image.nix
  ];
  inherit (node) config pkgs;
  unit = config.systemd.services.node-keys;
  # What node-keys asks the metadata with, written here word for word
  # rather than built from attribute.nix, so attribute.nix losing -q,
  # --noproxy or its time limit, or asking elsewhere, fails the hold.
  attribute = pkgs.writeShellScript "attribute" ''
    exec ${lib.getExe pkgs.curl} -q --noproxy '*' -fsS --max-time 5 \
      -H 'Metadata-Flavor: Google' \
      "http://169.254.169.254/computeMetadata/v1/instance/attributes/$1"
  '';
  # The rule that leaves the metadata server to root, written here again,
  # so a line lost from the module's fails the hold.
  toRoot = ''
    chain output {
      type filter hook output priority 0; policy accept;
      ip daddr 169.254.169.254 udp dport 123 accept
      ip daddr 169.254.169.254 meta l4proto { tcp, udp } th dport != 53 meta skuid != 0 drop
      ip6 daddr fd20:ce::254 meta l4proto { tcp, udp } th dport != 53 meta skuid != 0 drop
    }
  '';
in
onLinux {
  # A machine given the module takes no account from its metadata: its
  # accounts are its configuration's alone, with OS Login, Google's guest
  # agent and the metadata's shutdown scripts off.
  a-made-machine-takes-no-account-from-its-metadata =
    holds "a-made-machine-takes-no-account-from-its-metadata"
      "A machine given gcp-node lets its accounts change once made, or runs OS Login, Google's guest agent or the metadata's shutdown scripts, so whoever holds the project's account could add an account or run as root by metadata."
      (
        !config.users.mutableUsers
        && !config.security.googleOsLogin.enable
        && !(config.systemd.services.google-guest-agent.enable or true)
        && !(config.systemd.services.google-shutdown-scripts.enable or true)
      );

  # And only root reaches its metadata server, at either address, but
  # for the names and the time every account's programs ask there.
  only-root-asks-a-made-machines-metadata =
    holds "only-root-asks-a-made-machines-metadata"
      "A machine given gcp-node lets an account other than root ask its metadata server, so what a node runs could read the project's metadata or write the attributes a host key is published in."
      (
        config.networking.nftables.enable
        && (config.networking.nftables.tables.metadata-to-root.enable or false)
        && config.networking.nftables.tables.metadata-to-root.family == "inet"
        && config.networking.nftables.tables.metadata-to-root.content == toRoot
      );

  # A machine given the module lets in by sshd only the keys node-keys
  # kept: sshd reads the kept folder's file for an account and no file in
  # a home, and node-keys runs once before sshd, asking the metadata by
  # its address with no proxy and no .curlrc, each ask ended in 5 s, the
  # run in 150 s, five starts at most in fifteen minutes, saying on the
  # console why it failed.
  a-made-machine-lets-in-only-the-keys-it-kept =
    holds "a-made-machine-lets-in-only-the-keys-it-kept"
      "A machine given gcp-node lets in a key node-keys didn't keep at its first boot, or its node-keys unit no longer runs once before sshd as it must, so whoever writes the VM's metadata later could be let in."
      (
        config.services.openssh.enable
        && !config.services.openssh.authorizedKeysInHomedir
        && config.services.openssh.authorizedKeysFiles == [ "/var/lib/mycelium-keys/%u" ]
        && unit.wantedBy == [ "sshd.service" ]
        && unit.before == [ "sshd.service" ]
        && unit.after == [ "network-online.target" ]
        && unit.wants == [ "network-online.target" ]
        && unit.unitConfig.StartLimitIntervalSec == 900
        && unit.unitConfig.StartLimitBurst == 5
        &&
          unit.serviceConfig == {
            Type = "oneshot";
            RemainAfterExit = true;
            ExecStart = lib.concatStringsSep " " [
              (lib.getExe (pkgs.callPackage ../node-keys/package.nix { }))
              "${attribute}"
              "/var/lib/mycelium-keys"
              "/run/current-system/sw/bin/mycelium"
              "120"
            ];
            Restart = "on-failure";
            RestartSec = 10;
            TimeoutStartSec = 150;
            StandardError = "journal+console";
          }
      );
}
