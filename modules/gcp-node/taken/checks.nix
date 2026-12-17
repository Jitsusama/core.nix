# The checks of the build a made machine's node took and every account
# runs. checks.nix gathers them with every other folder's, and its
# opening comment says what each kind of check proves.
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
  inherit (shared)
    asTaken
    least
    mycelium
    once
    watched
    ;
  inherit (shared.node) config pkgs;
  # What the system's mycelium's test and the publisher's run them
  # against: a build the take led to, saying what it was given; a store
  # path holding no mycelium; a links' folder another account owns, in
  # the store, leading to that build; store paths whose mycelium is a
  # file that can't be run, and a folder; and a build whose mycelium
  # runs the program under test again. The build the take led to says
  # when it isn't first on its own PATH.
  asTakenStandIns =
    let
      taken = pkgs.writeShellScriptBin "mycelium" (builtins.readFile ./taken-stands-in.sh);
      theirs = pkgs.runCommandLocal "links-of-another" { } ''
        mkdir $out
        ln -s ${taken} $out/mycelium
      '';
      unrunnable = pkgs.runCommandLocal "mycelium-unrunnable" { } ''
        mkdir -p $out/bin
        cp ${taken}/bin/mycelium $out/bin/mycelium
        chmod 0444 $out/bin/mycelium
      '';
      folder = pkgs.runCommandLocal "mycelium-a-folder" { } ''
        mkdir -p $out/bin/mycelium
      '';
      again = pkgs.writeShellScriptBin "mycelium" ''
        exec ${lib.getExe pkgs.bash} -o errexit -o nounset -o pipefail "$under" "$@"
      '';
    in
    "${taken} ${pkgs.hello} ${theirs} ${unrunnable} ${folder} ${again}";
in
onLinux {
  # The system's mycelium, run as it ships over stand-ins, runs the
  # build the node's committed take led to for the account that owns
  # the node's links, the build root published for every other account
  # but root, and the image's own wherever either can't be trusted,
  # saying why to the journal (a-dialled-end-runs-the-nodes-build.sh).
  a-dialled-end-runs-the-nodes-build =
    pkgs.runCommandLocal "a-dialled-end-runs-the-nodes-build" { }
      ''
        ${lib.getExe pkgs.bash} ${./a-dialled-end-runs-the-nodes-build.sh} \
          ${./mycelium-as-taken.sh} ${asTakenStandIns}
        touch $out
      '';

  # The take's publisher, run as it ships over stand-ins for root's
  # nix, systemctl and the processes' folder, publishes only a build
  # every one of root's own readings holds, and takes the file away
  # otherwise (a-room-publishes-only-a-committed-take.sh).
  a-room-publishes-only-a-committed-take =
    pkgs.runCommandLocal "a-room-publishes-only-a-committed-take" { }
      ''
        ${lib.getExe pkgs.bash} ${./a-room-publishes-only-a-committed-take.sh} \
          ${./mycelium-taken-publish.sh} ${asTakenStandIns}
        touch $out
      '';

  # The machine's profile names as mycelium the build the node's take
  # led to, ahead of the image's own beside it, so every link dialled
  # in runs what the node runs; root publishes that build for the
  # other accounts, by the publisher given the key the machine names,
  # at boot, again 5 s after each failed run, whenever an entry of the
  # node's links' folder changes and a minute after each run, with no
  # start limit nor trigger limit, and not at all where the machine
  # names no key; and the system's mycelium, the node's start, the
  # publisher and the machine name one links' folder, one hand's
  # folder and one published folder of root's, so a path mistyped in
  # any one fails here rather than leaving every dialled end on the
  # image's own, unsaid.
  a-made-machine-runs-the-build-its-node-took =
    let
      links = "/home/mycelium/.local/state/mycelium/links";
      hand = "/var/lib/mycelium-hand";
      published = "/run/mycelium-taken";
      priority = package: package.meta.priority or lib.meta.defaultPriority;
    in
    holds "a-made-machine-runs-the-build-its-node-took"
      "A machine given gcp-node no longer names the build its node's take led to as its mycelium, publishes it for its other accounts as it must, or names one folder for it to all that read it, so a link dialled in or a session would run another build than its node."
      (
        lib.any (
          package: package.outPath == asTaken.outPath && priority package < priority mycelium
        ) config.environment.systemPackages
        && config.jitsusama.gcp-node.asTaken.outPath == asTaken.outPath
        && once "mycelium-taken-publish" (import ./mycelium-taken-publish.nix {
          inherit pkgs;
          key = "made-up-key";
        }) 5
        && watched "mycelium-taken-publish" links
        && config.systemd.timers.mycelium-taken-publish.wantedBy == [ "timers.target" ]
        &&
          config.systemd.timers.mycelium-taken-publish.timerConfig == {
            OnBootSec = "1min";
            OnUnitInactiveSec = "1min";
            AccuracySec = "10s";
          }
        && !(least.config.systemd.services ? mycelium-taken-publish)
        && !(least.config.systemd.paths ? mycelium-taken-publish)
        && !(least.config.systemd.timers ? mycelium-taken-publish)
        && lib.all (rule: lib.elem rule config.systemd.tmpfiles.rules) [
          "d ${links} 0700 mycelium users -"
          "d ${hand} 0755 worker worker -"
          "d ${published} 0755 root root -"
        ]
        && lib.hasInfix "\nlinks=${links}\n" (builtins.readFile ../node-starts.sh)
        && lib.hasInfix "\n    links=${links}\n" (builtins.readFile ./mycelium-as-taken.nix)
        && lib.hasInfix "\n    hand=${hand}/own-end\n" (builtins.readFile ./mycelium-as-taken.nix)
        && lib.hasInfix "\n    published=${published}/build\n    publisher=0\n    root=0\n" (
          builtins.readFile ./mycelium-as-taken.nix
        )
        && lib.hasInfix "\n  links ? \"${links}\",\n  published ? \"${published}/build\",\n  look ? 2,\n" (
          builtins.readFile ./mycelium-taken-publish.nix
        )
      );
}
