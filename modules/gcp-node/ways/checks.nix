# The checks of a made machine's own way and of the ways its node
# holds, gathered by checks.nix with every other folder's; what each
# kind of check proves is said in that file's opening comment.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  self,
  ...
}:
let
  shared = import ../checks-machines.nix { inherit bareNixos self; };
  inherit (shared) asTaken once watched;
  inherit (shared.node) config pkgs;
  services = config.systemd.services;
in
onLinux {
  # The machine's way is the name node-said kept, the metadata's inner
  # address, the room bar's link key's public half and the host key,
  # written whole and open to read; before the bar's key it ends well,
  # asking nothing; and each refusal keeps the way before
  # (a-room-says-its-own-way.sh).
  a-room-says-its-own-way =
    pkgs.runCommandLocal "a-room-says-its-own-way" { nativeBuildInputs = [ pkgs.openssh ]; }
      ''
        ${lib.getExe pkgs.bash} ${./a-room-says-its-own-way.sh} ${./node-way.sh}
        touch $out
      '';

  # The ways the node holds become its links, the hosts it knows and
  # let-in lines, for each way but the machine's own that its maker's
  # word doesn't name; the keys' other lines kept in order, each file
  # written whole and only on a change, a way gone taken out and said,
  # and the bar's lock held (a-room-lets-its-siblings-ways-in.sh).
  a-room-lets-its-siblings-ways-in =
    let
      waysRead = import ./node-ways-read.nix {
        inherit pkgs;
        mycelium = "mycelium";
      };
    in
    pkgs.runCommandLocal "a-room-lets-its-siblings-ways-in"
      {
        nativeBuildInputs = [
          pkgs.openssh
          pkgs.util-linux
          pkgs.diffutils
        ];
      }
      ''
        ${lib.getExe pkgs.bash} ${./a-room-lets-its-siblings-ways-in.sh} ${./node-ways-read.sh} \
          ${lib.escapeShellArg (lib.removePrefix "/var/lib/room-bar/" waysRead.barHosts)}
        touch $out
      '';

  # The machine says its own way for its node and reads the ways the
  # node holds: root runs each file's program, and that alone, the way
  # at boot after node-said, the host key and the network and whenever
  # the room bar lays or changes its link key, the reader after
  # node-said and node-keys, given the system's mycelium, and whenever
  # the ways, the bar's links, its maker's hosts or the let-in keys
  # change, keeping what it said in a folder of root's alone; each
  # again 10 s after a failed run, with no start limit nor trigger
  # limit.
  a-made-machine-says-its-way-and-reads-its-nodes-ways =
    let
      before = [
        "node-said.service"
        "sshd-keygen.service"
        "network-online.target"
      ];
      keysFirst = [
        "node-said.service"
        "node-keys.service"
      ];
    in
    holds "a-made-machine-says-its-way-and-reads-its-nodes-ways"
      "A machine given gcp-node no longer says its own way for its node, or reads the ways its node holds into its links and keys, as it must, so the machines beside it would never hear of it or never be let in."
      (
        once "mycelium-way" (import ./node-way.nix { inherit pkgs; }) 10
        && services.mycelium-way.after == before
        && services.mycelium-way.wants == before
        && watched "mycelium-way" "/var/lib/room-bar/link/key"
        && once "mycelium-ways-read" (import ./node-ways-read.nix {
          inherit pkgs;
          mycelium = lib.getExe asTaken;
        }) 10
        && services.mycelium-ways-read.after == keysFirst
        && services.mycelium-ways-read.wants == keysFirst
        && services.mycelium-ways-read.serviceConfig.StateDirectory == "mycelium-ways-read"
        && services.mycelium-ways-read.serviceConfig.StateDirectoryMode == "0700"
        && watched "mycelium-ways-read" [
          "/var/lib/mycelium-ways/ways"
          "/var/lib/room-bar/link/ssh-file"
          "/var/lib/room-bar/root/known_hosts.home"
          "/var/lib/mycelium-keys/mycelium"
        ]
      );
}
