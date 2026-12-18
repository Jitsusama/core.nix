# The check of where pi's hosts point their conversations' Nix, which
# host-checks.nix gathers: kept apart from the hosts' checks since it changes
# with nix-offload's agents' door and the hosts' NIX_REMOTE alone.
{
  account,
  bareNixos,
  holds,
  lib,
  pkgs,
  proofOf,
  self,
  ...
}:
{
  # Where the machine lends builders, every host and conversation of
  # nix-offload's own account names the agents' door as its Nix's store,
  # so an agent's build goes to a lent builder, whether the machine names
  # a key the builders sign with or has root bring their work back, and a
  # realm's own NIX_REMOTE still wins. None names it where none are lent,
  # or for an account the door, open to nix-offload's account alone, would
  # refuse.
  pi-hosts-build-through-the-agents-door =
    let
      runtime = builtins.unsafeDiscardStringContext "${pkgs.emptyDirectory}";
      realm = environment: {
        pi = "${runtime}/pi";
        node = "${runtime}/node";
        proof = proofOf { inherit runtime; };
        inherit environment;
      };
      lines = {
        project = "a-lab";
        prefix = "a-builder-";
        zones = [ "a-zone" ];
        startupScript = pkgs.writeText "startup-script" "echo a builder\n";
        lent = [
          {
            uri = "ssh-ng://nix-offload?compress=true";
            folder = "/run/nix-offload";
          }
        ];
      };
      machine =
        settings:
        bareNixos [
          self.nixosModules.workstation
          self.nixosModules.nix-offload
          {
            jitsusama.nix-offload = {
              account = "someone";
              builderKeys = [ "builders-1:AAAA" ];
              inherit lines;
            }
            // settings;
            home-manager.users.someone.jitsusama.pi.hosts = {
              one = realm { };
              own = realm { NIX_REMOTE = "daemon"; };
            };
          }
        ];
      lent = machine { };
      door = lent.config.systemd.sockets.nix-offload-agents.socketConfig.ListenStream;
      environmentOf = unit: lib.toList (unit.Service.Environment or [ ]);
      remotes = unit: lib.filter (lib.hasPrefix "\"NIX_REMOTE=") (environmentOf unit);
      # Each unit holding a realm's host or conversations, by what it says it
      # holds, with the NIX_REMOTE entries its Environment names.
      named =
        built: of:
        lib.mapAttrs (_: remotes) (
          lib.filterAttrs (
            _: unit:
            let
              description = lib.head (lib.toList (unit.Unit.Description or ""));
            in
            lib.hasPrefix "Holds " description && lib.hasInfix " in the ${of} realm" description
          ) (account built).systemd.user.services
        );
      every = entries: units: units != { } && lib.all (got: got == entries) (lib.attrValues units);
    in
    holds "pi-hosts-build-through-the-agents-door"
      (
        "Where builders are lent, a pi host or conversation of nix-offload's account doesn't "
        + "name the agents' door, ${door}, as its Nix's store, whether or not the machine names "
        + "a key they sign with, or names it over the realm's own NIX_REMOTE; or one names a "
        + "door where none are lent, or for another account."
      )
      (
        lent.config.jitsusama.nix-offload.agentsDoor == door
        && every [ ''"NIX_REMOTE=unix://${door}"'' ] (named lent "one")
        && every [ ''"NIX_REMOTE=daemon"'' ] (named lent "own")
        && every [ ] (named (machine { lines = null; }) "one")
        # A machine that trusts no builder's key has root bring back what
        # `there` built, so its agents' builds still leave it: on 18
        # December the door hung on a key being named, and a machine
        # about to untrust its builders' key would have built here again.
        && every [ ''"NIX_REMOTE=unix://${door}"'' ] (named (machine { builderKeys = [ ]; }) "one")
        && every [ ] (named (machine { account = "another"; }) "one")
      );
}
