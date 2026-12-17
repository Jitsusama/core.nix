# node-said as root runs it at a made machine's boot (nixos.nix), asking
# the VM's own metadata server and keeping the declaration the machine
# carries with its end (node-said.sh). A file of its own so the check
# holding the machine's unit to it, and the tests running it, build the
# very same program (checks.nix); only the curl it asks with, the
# declaration it reads, the machines it says a word of by name, how it
# starts the node again, the setpriv it drops to worker with, the
# pi-carry it asks there and how long it gives it can be another, for
# the tests' stand-ins, and the server it asks is metadata.nix's either
# way, by its address.
{
  pkgs,
  curl ? pkgs.curl,
  declared ? "/etc/mycelium/declared.json",
  # The machines said kept and those set aside from new work, each by
  # the full name its maker gave it. Every made machine runs the one
  # system, so a word can't be said of one machine in what the system
  # declares: the lists ride here instead, and a switch that brings a
  # list changed brings another node-said, which starts its unit again
  # (nixos.nix's restartTriggers).
  named ? {
    kept = [ ];
    setAside = [ ];
  },
  # How a later end reaches a node already started on the earlier one:
  # started again in mycelium's own manager, only if it runs.
  restartsNode ? "${pkgs.systemd}/bin/systemctl --user --machine=mycelium@ try-restart ${import ./node-unit.nix}",
  # What root becomes worker with, to ask the machine's pi-carry what
  # its arrival takes, as the account its sessions run as.
  setpriv ? pkgs.util-linux,
  # The pi-carry the machine's sessions and its node run, or none, and
  # then the line said before any was asked is the one kept.
  piCarry ? null,
  # The seconds that pi-carry is given to say it, a boot waiting on it.
  takesWithin ? 30,
}:
let
  inherit (pkgs) lib;
  listed = named.kept ++ named.setAside;
  unnamed = lib.filter (
    name: !(builtins.isString name && builtins.match "[a-z0-9][a-z0-9-]*" name != null)
  ) listed;
  twice = lib.unique (lib.filter (name: lib.count (other: other == name) listed > 1) listed);
in
# A name of another shape is no machine's, so its word would be said by
# none; one on both lists would be kept and never set aside, and one
# twice on a list would be taken off once and left.
assert lib.assertMsg (unnamed == [ ])
  "gcp-node's named lists hold ${builtins.toJSON unnamed}, not each a machine's full name of small letters, digits and hyphens";
assert lib.assertMsg (twice == [ ])
  "gcp-node's named lists hold ${builtins.toJSON twice} more than once, between those kept and those set aside";
pkgs.writeShellApplication {
  name = "node-said";
  # The setpriv given comes before util-linux's own, which is there for
  # flock.
  runtimeInputs = [
    pkgs.coreutils
    curl
    pkgs.jq
    setpriv
    pkgs.util-linux
  ];
  text = ''
    metadata=${import ./metadata.nix}
    declared=${declared}
    carry=${if piCarry == null then "" else lib.getExe piCarry}
    takes_within=${toString takesWithin}
    restarts_node() { ${restartsNode}; }
    namedKept=${lib.escapeShellArg (lib.concatStringsSep " " named.kept)}
    namedAside=${lib.escapeShellArg (lib.concatStringsSep " " named.setAside)}
    ${builtins.readFile ./node-said.sh}
  '';
}
