# mycelium-ways-read as root runs it (nixos.nix): the ways the node holds
# read into the node's links, the hosts it knows and the let-in keys,
# home's word first (node-ways-read.sh). A file of its own so the check
# holding the machine's unit to it and the test running its script read
# the very same program (checks.nix).
{
  pkgs,
  mycelium,
  said ? "/var/lib/mycelium-said",
  ways ? "/var/lib/mycelium-ways/ways",
  out ? "/var/lib/mycelium-ways",
  barSsh ? "/var/lib/room-bar/link/ssh-file",
  # Home's hosts alone, as the bar's loop writes them: the bar's
  # known_hosts joins this reader's own to them, which read back as
  # home's would take each let-in out on the next run (PUR3W9 1ee94bc4).
  barHosts ? "/var/lib/room-bar/root/known_hosts.home",
  keys ? "/var/lib/mycelium-keys/mycelium",
  lock ? "/var/lib/mycelium-keys/.lock",
  state ? "/var/lib/mycelium-ways-read",
}:
pkgs.writeShellApplication {
  name = "mycelium-ways-read";
  runtimeInputs = [
    pkgs.coreutils
    pkgs.diffutils
    pkgs.util-linux
  ];
  text = ''
    mycelium=${mycelium}
    said=${said}
    ways=${ways}
    out=${out}
    barSsh=${barSsh}
    barHosts=${barHosts}
    keys=${keys}
    lock=${lock}
    state=${state}
    ${builtins.readFile ./node-ways-read.sh}
  '';
  # Which of the bar's files it reads as home's hosts, for the test that
  # lays the bar's folder as a machine's (checks.nix).
  passthru = { inherit barHosts; };
}
