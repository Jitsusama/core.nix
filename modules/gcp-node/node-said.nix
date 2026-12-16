# node-said as root runs it at a made machine's boot (nixos.nix), asking
# the VM's own metadata server and keeping the declaration the machine
# carries with its end (node-said.sh). A file of its own so the check
# holding the machine's unit to it, and the test running it, build the
# very same program (checks.nix); only the curl it asks with, the
# declaration it reads and how it starts the node again can be another,
# for the test's stand-ins, and the server it asks is metadata.nix's
# either way, by its address.
{
  pkgs,
  curl ? pkgs.curl,
  declared ? "/etc/mycelium/declared.json",
  # How a later end reaches a node already started on the earlier one:
  # started again in mycelium's own manager, only if it runs.
  restartsNode ? "${pkgs.systemd}/bin/systemctl --user --machine=mycelium@ try-restart ${import ./node-unit.nix}",
}:
pkgs.writeShellApplication {
  name = "node-said";
  runtimeInputs = [
    pkgs.coreutils
    curl
    pkgs.jq
  ];
  text = ''
    metadata=${import ./metadata.nix}
    declared=${declared}
    restarts_node() { ${restartsNode}; }
    ${builtins.readFile ./node-said.sh}
  '';
}
