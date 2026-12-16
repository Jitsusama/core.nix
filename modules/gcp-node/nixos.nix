# The NixOS machine gcp-provider makes (modules/gcp-provider), as far as
# core holds it: its accounts fixed, who its sshd lets in, and its
# metadata server left to root.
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
# A repository that makes machines imports this into the machine its
# image is built from, and says the rest of that machine itself: its
# accounts, what else its sshd holds to, and what the node runs.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.gcp-node;
  nodeKeys = pkgs.callPackage ../node-keys/package.nix { };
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
  };

  config = {
    users.mutableUsers = false;
    # Nobody logs in as root or a sudoer: the machine is never changed
    # once made, only made again from a new image.
    users.allowNoPasswordLogin = true;
    security.googleOsLogin.enable = lib.mkForce false;
    systemd.services.google-guest-agent.enable = false;
    systemd.services.google-shutdown-scripts.enable = false;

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
  };
}
