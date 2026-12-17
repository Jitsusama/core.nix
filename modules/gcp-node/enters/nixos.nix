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
        its name. With none, sshd takes no certificate. The block that
        names whom a certificate opens is laid after everything else
        sshd is given, at order 2000, so a line the machine's
        repository gives sshd for every account goes before that.
      '';
    };
    builders = {
      keys = lib.mkOption {
        # One line each, since a key holding a line's end would lay a
        # second line that nothing holds to the daemon or the range.
        type = lib.types.listOf lib.types.singleLineStr;
        default = [ ];
        example = [ "ssh-ed25519 AAAA... builds-here" ];
        description = ''
          The public keys that may build on the machine, as the
          account builder, a line each: each reaches the Nix daemon
          alone, with no terminal or forwarding. With none, there is
          no such account.
        '';
      };
      from = lib.mkOption {
        # Only what an address, a name or sshd's own patterns are
        # spelt with: a quote or a space would end the range early in
        # the line sshd reads, and a backslash would keep its closing
        # quote from closing it.
        type = lib.types.strMatching "[0-9A-Za-z.:/,*?!_-]+";
        example = "192.0.2.0/24";
        description = ''
          The range of addresses sshd takes a builder's key from, as
          sshd's own `from` reads one. Read only where a key is named.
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
      # After every line the machine's repository adds, since sshd
      # reads each line under a Match as part of it until the next:
      # later than mkAfter, so a repository's own line laid there
      # still comes first.
      services.openssh.extraConfig = lib.mkOrder 2000 ''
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
      # A file of its own rather than a link into the store, as
      # nixpkgs lays each account's keys: sshd's StrictModes refuses a
      # keys file under a folder its group may write, which the store
      # is.
      environment.etc."ssh/builder-keys" = {
        mode = "0444";
        text = lib.concatMapStrings (key: ''
          restrict,command="${config.nix.package}/bin/nix-daemon --stdio",from="${cfg.builders.from}" ${key}
        '') cfg.builders.keys;
      };
      # After every line the machine's repository adds, as above.
      services.openssh.extraConfig = lib.mkOrder 2000 ''
        Match User builder
          AuthorizedKeysFile /etc/ssh/builder-keys
      '';
    })
  ];
}
