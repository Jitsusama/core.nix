# Who sshd lets into a made machine (../nixos.nix says what the
# machine is) beyond the keys its metadata says: another made
# machine's worker, by a certificate, and a builder, by a key of the
# image's own. Both are the image's, never the metadata's, so no one
# who writes a VM's metadata names who enters or who builds.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.gcp-node;
in
{
  options.jitsusama.gcp-node = {
    signer = lib.mkOption {
      type = lib.types.nullOr lib.types.path;
      default = null;
      description = ''
        The public half of the key that signs the certificates one made
        machine enters another by, each naming the machine it opens by
        its name. With none, sshd takes no certificate.
      '';
    };
    builders = {
      keys = lib.mkOption {
        type = lib.types.listOf lib.types.str;
        default = [ ];
        example = [ "ssh-ed25519 AAAA... builds-here" ];
        description = ''
          The public keys that may build on the machine, as the
          account builder: each reaches the Nix daemon alone, with no
          terminal or forwarding. With none, there is no such account.
        '';
      };
      from = lib.mkOption {
        type = lib.types.str;
        example = "192.0.2.0/24";
        description = ''
          The range of addresses sshd takes a builder's key from. Read
          only where a key is named.
        '';
      };
    };
  };

  config = lib.mkMerge [
    (lib.mkIf (cfg.signer != null) {
      # A machine enters a machine it didn't make with a certificate
      # the signer signs for a short while, naming each machine it
      # opens by its name (PUR3W9 d2ab0343). No account takes a
      # certificate by its own name: only worker's block names whom one
      # may open, by the name node-said kept at the first boot, root's
      # and open to nobody to write.
      services.openssh.settings = {
        TrustedUserCAKeys = "${cfg.signer}";
        AuthorizedPrincipalsFile = "/etc/ssh/no-principals";
      };
      services.openssh.extraConfig = ''
        Match User worker
          AuthorizedPrincipalsFile ${cfg.said}/name
      '';
    })
    (lib.mkIf (cfg.builders.keys != [ ]) {
      # Another machine's Nix builds here as an account owning nothing
      # anyone else can write: no home but /var/empty, a group of its
      # own, and a shell from the store, which sshd runs only the
      # daemon with (ISXEG8 7aa69150).
      users.groups.builder = { };
      users.users.builder = {
        isSystemUser = true;
        group = "builder";
        home = "/var/empty";
        createHome = false;
        shell = pkgs.bashInteractive;
      };
      # Each key runs the daemon alone, and only from the range named.
      environment.etc."ssh/builder-keys".text = lib.concatMapStrings (key: ''
        restrict,command="${config.nix.package}/bin/nix-daemon --stdio",from="${cfg.builders.from}" ${key}
      '') cfg.builders.keys;
      services.openssh.extraConfig = ''
        Match User builder
          AuthorizedKeysFile /etc/ssh/builder-keys
      '';
    })
  ];
}
