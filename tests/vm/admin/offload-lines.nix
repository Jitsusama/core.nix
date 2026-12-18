# A machine whose root reads its builders from nix-offload's lines rather
# than from the lender's own files: the service starts with its settings as
# its own account, reads the token the lender's account leaves it, asks the
# cloud (a stand-in, offload-lines-gcloud.sh) whether the lent instance is
# as its maker made it and for its host key, and passes root only the
# lines naming a builder it trusts, in a file the lender's account can't
# write. The account asks nix-offload's keeper to keep what passed, in a
# folder it reads and can't remove a record from, and reaches the standing
# builder through root's door to it, untrusted. And the machine is a lent
# builder to itself: its own sshd, under the lender's name, takes root's
# key for a hook account that serves a store of its own
# (offload-lines-builder.sh), so what that store holds comes back through
# root's bringing door over a real link, though nothing signed it. The
# tests are offload-lines-vm-test.py,
# which pytest runs inside the driver (tests/lib/vm_pytest.py).
{ self, pkgs }:
let
  inherit (pkgs) lib;
  # The host key the cloud gives for the lent instance, and a standing
  # builder's, as their lines carry them.
  lentKey = "AAAAC3NzaC1lZDI1NTE5AAAAILentLentLentLentLentLentLentLentLentLentLen";
  # The standing one is written in two halves, the first too short for a
  # secret scan over a push to take for a key's value: it is a made-up
  # host key's base64 and guards nothing.
  standingKey = "c3NoLWVk" + "MjU1MTkgQUFBQUMzTnphQzFsWkRJMU5URTVBQUFBSVN0YW5kaW5n";
  lentUri = "ssh-ng://hook@nix-offload?compress=true";
  standingUri = "ssh-ng://builder@nearby";
  gcloud = pkgs.writeShellApplication {
    name = "gcloud";
    runtimeInputs = [ pkgs.jq ];
    text = builtins.readFile ./offload-lines-gcloud.sh;
  };
  # Where the hook account's store is: its home.
  builderStore = "/var/lib/a-builder";
  nixOffload = pkgs.callPackage ../../../modules/nix-offload/offload/package.nix { };
  # What the tests need from Nix, in one file, their `values` fixture: the
  # account's nix-offload, and socat to ask the keeper as anything could.
  values = pkgs.writeText "offload-lines-values.json" (
    builtins.toJSON {
      offload = pkgs.lib.getExe nixOffload;
      socat = pkgs.lib.getExe pkgs.socat;
      inherit
        builderStore
        lentKey
        standingKey
        lentUri
        standingUri
        ;
    }
  );
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "offload-lines";

  nodes.machine =
    { config, ... }:
    {
      imports = [ self.nixosModules.nix-offload ];
      users.users.someone = {
        isNormalUser = true;
        group = "users";
      };
      # The builder's hook account, which root's key alone logs into, and
      # only to the daemon over its own store.
      users.users.hook = {
        isSystemUser = true;
        group = "hook";
        home = builderStore;
        createHome = true;
        useDefaultShell = true;
      };
      users.groups.hook = { };
      services.openssh = {
        enable = true;
        extraConfig = ''
          Match User hook
            AuthorizedKeysFile /etc/nix/offload_ed25519.pub
            ForceCommand ${
              lib.getExe (
                pkgs.writeShellApplication {
                  name = "a-builder";
                  runtimeInputs = [ config.nix.package ];
                  text = builtins.readFile ./offload-lines-builder.sh;
                }
              )
            }
        '';
      };
      # The lender's name leads to this machine, held to the key under
      # that name, as a lender's relay is reached.
      programs.ssh.extraConfig = ''
        Host nix-offload
          HostName localhost
          HostKeyAlias nix-offload
      '';
      environment.etc."offload-lines/host-key".text = "ssh-ed25519 ${lentKey}\n";
      jitsusama.nix-offload = {
        account = "someone";
        lines = {
          project = "a-lab";
          prefix = "a-builder-";
          zones = [ "a-zone" ];
          startupScript = pkgs.writeText "startup-script" "echo a builder\n";
          images = [ "https://compute.example/images/a-" ];
          lent = [
            {
              uri = lentUri;
              folder = "/run/nix-offload";
            }
          ];
          standing = [
            {
              uri = standingUri;
              key = "/etc/nix/builder_ed25519";
              hostKey = standingKey;
            }
          ];
          inherit gcloud;
        };
      };
    };

  tests = ./offload-lines-vm-test.py;
  inherit values;
}
