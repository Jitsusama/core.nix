# mycelium-way as root runs it (nixos.nix): the room's own way, the line
# the node's --way reads, of the name node-said keeps, the metadata's
# inner address, the room bar's link key and the host key (node-way.sh).
# A file of its own so the check holding the machine's unit to it and the
# test running its script read the very same program (checks.nix); it
# asks metadata.nix's server by its address.
{
  pkgs,
  said ? "/var/lib/mycelium-said",
  linkKey ? "/var/lib/room-bar/link/key",
  hostKey ? "/etc/ssh/ssh_host_ed25519_key.pub",
  way ? "/run/mycelium-way/way",
}:
pkgs.writeShellApplication {
  name = "mycelium-way";
  runtimeInputs = [
    pkgs.coreutils
    pkgs.curl
    pkgs.openssh
  ];
  text = ''
    metadata=${import ../metadata.nix}
    said=${said}
    linkKey=${linkKey}
    hostKey=${hostKey}
    way=${way}
    ${builtins.readFile ./node-way.sh}
  '';
}
