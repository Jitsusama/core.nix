# mycelium-taken-publish as root runs it (nixos.nix): the build the node's
# committed take led to, published for every account but root and the
# node's own once root's own readings of it hold, the take's key among
# them, `key`, which nixos.nix gives as the image's (mycelium-taken-publish.sh).
# A file of its own so the check holding the machine's unit to it and the
# test running its script read the very same program (checks.nix). It
# looks a second time `look` seconds after the first, and publishes a
# build only once the node's unit has run it `settle` seconds
# (mycelium-taken-publish.sh; HBZALA 38f0e344).
{
  pkgs,
  key,
  links ? "/home/mycelium/.local/state/mycelium/links",
  published ? "/run/mycelium-taken/build",
  look ? 2,
  settle ? 600,
}:
pkgs.writeShellApplication {
  name = "mycelium-taken-publish";
  runtimeInputs = [
    pkgs.coreutils
    pkgs.gnused
  ];
  # Kept in Nix because these lines give the program only what Nix
  # knows, its settings and its tools' store paths; the program itself
  # is mycelium-taken-publish.sh, read whole after them.
  text = ''
    links=${links}
    published=${published}
    look=${toString look}
    settle=${toString settle}
    key=${key}
    nix=${pkgs.lib.getExe pkgs.nix}
    systemctl=${pkgs.lib.getExe' pkgs.systemd "systemctl"}
    account=mycelium
    unit=mycelium-node.service
    proc=/proc
    say=${pkgs.lib.getExe' pkgs.util-linux "logger"}
    ${builtins.readFile ./mycelium-taken-publish.sh}
  '';
}
