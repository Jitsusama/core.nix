# The machines gcp-node's checks read, here once so the checks of the
# folders beside this file (checks.nix in each) hold the same two: one
# naming every setting, built as nixpkgs' Compute Engine image, and one
# naming nothing it may leave unnamed. With them, what more than one
# folder's checks ask of the first: the system's mycelium as it builds
# it, and how a unit and a watch of root's are held.
{ bareNixos, self }:
let
  inherit (node) config pkgs;
  inherit (pkgs) lib;
  # The system's mycelium as the machine builds it
  # (taken/mycelium-as-taken.nix).
  asTaken = import ./taken/mycelium-as-taken.nix { inherit pkgs mycelium; };
  services = config.systemd.services;
  paths = config.systemd.paths;
  # A unit root runs once, again some seconds after it fails, with no
  # start limit, by the very program given.
  once =
    name: program: again:
    services.${name}.wantedBy == [ "multi-user.target" ]
    && services.${name}.unitConfig.StartLimitIntervalSec == 0
    && services.${name}.serviceConfig.Type == "oneshot"
    && services.${name}.serviceConfig.ExecStart == lib.getExe program
    && services.${name}.serviceConfig.Restart == "on-failure"
    && services.${name}.serviceConfig.RestartSec == again;
  # A watch of root's with no trigger limit.
  watched =
    name: changed:
    paths.${name}.wantedBy == [ "multi-user.target" ]
    &&
      paths.${name}.pathConfig == {
        PathChanged = changed;
        TriggerLimitIntervalSec = 0;
      };
  mycelium = self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  # What the checks' machine declares: no agents, and the three fences
  # a made machine declares, so a word node-said wrote under one shows.
  declared = {
    agents = [ ];
    fence = {
      strict = { };
      fence = { };
      none = { };
    };
  };
  # The keys the first machine's list is signed by, as a repository
  # names them.
  signers = [
    "made-signer-1:0123456789abcdefghijklmnopqrstuvwxyzABCDEFG="
    "made-signer-2:ABCDEFG0123456789abcdefghijklmnopqrstuvwxyz="
  ];
  # The module beside nixpkgs' own Compute Engine image, which a made
  # machine is built as and which turns on what the module turns off:
  # alone, a machine has no OS Login or guest agent for it to force off.
  node = bareNixos [
    self.nixosModules.gcp-node
    ../gcp-image/as-compute-image.nix
    {
      jitsusama.gcp-node = {
        inherit declared mycelium;
        kit = "/etc/mycelium/kits/made";
        senses = ./checks-machines.nix;
        guards = "made-up-network";
        feeds = [ "first=/run/first-feed" ];
        takeKey = "made-up-key";
        taints = "/var/lib/mycelium-taints/vias-taints";
        lend.budget = "made";
        lend.port = 7429;
        lend.gateway = {
          address = "192.0.2.7";
          port = 7428;
        };
        worker = {
          trees = "/srv/trees";
          stops = "/var/lib/pineapple/stops";
        };
        signer = ./checks.nix;
        builders = {
          keys = [
            "ssh-ed25519 AAAAmade first-builder"
            "ssh-ed25519 AAAAalso second-builder"
          ];
          from = "192.0.2.0/24";
        };
        ownKey = {
          mark = "/run/made-mark/signs";
          trusted = "/run/made-list/keys";
          dropped = "/run/made-list/dropped";
          signed = "/run/made-list/signed";
          inherit signers;
          only = "/run/made-mark/believes";
        };
      };
      # A line of the machine's repository's own for sshd, which no
      # block the module lays may take in.
      services.openssh.extraConfig = "LogLevel VERBOSE";
    }
  ];
  # The same machine naming nothing it may leave unnamed.
  least = bareNixos [
    self.nixosModules.gcp-node
    {
      jitsusama.gcp-node = {
        inherit declared mycelium;
        kit = "/etc/mycelium/kits/made";
        senses = ./checks-machines.nix;
        lend.budget = "made";
      };
    }
  ];
in
{
  inherit
    asTaken
    declared
    least
    mycelium
    node
    once
    signers
    watched
    ;
}
