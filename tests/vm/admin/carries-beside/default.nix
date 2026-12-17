# A session on a made machine carries itself to the made machine beside
# it while the machine that made both is stopped, and that machine,
# started again, hears of it. Three machines boot: kestrel, a node of
# a person's account, and skiff and tern, each core's gcp-node as a
# provider makes one, their node the mycelium account's and their
# sessions the worker account's. A session on kestrel, in the agent
# fence, asks two starts no machine of the realm takes, and kestrel
# makes skiff for the one and tern for the other, through its
# provider's program. It links to both, passes each the other's way,
# gives skiff a quest to write and starts a session on skiff; then
# kestrel is shut down. The session, as worker, asks its own carry to
# tern at skiff's worker socket; skiff's node judges it on skiff's own
# word; tern lets it and starts the arrival as worker in its agent
# fence; the handover the session left is tern's; and skiff reads the
# session as running there, with kestrel still down. Then kestrel is
# started again: skiff tells it of the carry, kestrel gives tern a
# session on the quest, tern lets go of the mark that it held the quest
# on skiff's own word, and, with skiff shut down, what the session
# writes of the quest on tern reaches kestrel.
#
# The crate's own case of this (mycelium/tests/lands_beside.rs) stands
# both workers in one account, so its session asks its node's own
# socket and lands strict. Only machines with two accounts show the
# road a made machine's session takes: the worker socket, where the
# leaving node judges the carry before the other is asked anything,
# and an arrival kept in the agent fence, which a node keeps only
# where its sessions run as another account, through a launcher root
# declared.
#
# Which rig this is: kestrel is a third machine running a real node,
# stopped, by a shutdown, before the carry is asked, down until the
# session runs on tern, and then started again on the disk it kept.
# Nothing of kestrel's word about tern and the quest is laid on either
# worker, and no make is laid in kestrel's book: kestrel's node makes
# both itself, and all it says is what a maker's node says over its
# links. It makes them for a session and not for its person, since a
# node keeps what a machine tells of its own carries only where it
# made that machine as a worker, which one made for its person isn't.
#
# What stands in for what the VMs lack, each a machine repository's or
# a cloud's and none of it core's:
# - the metadata server of each worker (../made-node-metadata.py),
#   naming kestrel as its maker and the test key as the link's;
# - kestrel's provider (stand-in-provider.sh), which offers the two
#   machines the test boots, makes one by naming it, since no cloud is
#   here to boot one, and reaches it over SSH with that key, as a
#   provider's program does in the end;
# - pi on kestrel (stand-in-maker-pi.py), the session that asks the
#   starts the two machines are made for and the session's start, each
#   when the tests say;
# - the key a worker's own links present, which its maker's bar lays
#   once the machine runs (a unit here makes one at boot);
# - the node's share and scratch outside its home, where both accounts
#   write, and worker's home opened to the node's account, whose
#   holder stands where a session begins, as a machine repository lays
#   them;
# - the levels' programs and the session's (stand-in-session.sh), built
#   into launchers by core's own `worker.launcher`;
# - and pi (stand-in-pi.py), which presents a session at the worker
#   socket, asks its carry when the tests say, writes its handover when
#   steered and ends its hold, and on tern takes the handover up and
#   writes a note of the quest when the tests say.
#
# The tests are carries-beside-vm-test.py, which pytest runs inside the
# driver (tests/lib/vm_pytest.py); it bears the folder's name since mypy
# reads every test of the repository at once, and takes no two files of
# one name.
{ self, pkgs }:
let
  inherit (pkgs) lib;
  realm = "made";
  # The address every unit of a worker asks the metadata server at.
  metadata = "169.254.169.254";
  # Each machine's inner address: a way names only one of 10.0.0.0/8,
  # as a made machine's network gives.
  inner = {
    kestrel = "10.0.0.1";
    skiff = "10.0.0.2";
    tern = "10.0.0.3";
  };
  # The one key pair nixpkgs keeps for its tests, here kestrel's link
  # key, which opens nothing anywhere else.
  keys = import "${pkgs.path}/nixos/tests/ssh-keys.nix" pkgs;
  mycelium = self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  # Where each worker's node keeps the quests it is given and their
  # scratch, outside its home, which worker can't enter.
  share = "/srv/node/share";
  cache = "/srv/node/cache";
  # What the stand-ins and the tests share: the quest, the session and
  # where each thing is kept on a worker.
  told = {
    inherit realm;
    quest = "QEST-20261206-SKIFF1";
    session = "s-tideway";
    address = "SKIFF1";
    to = "tern";
    why = "its machine is wanted for other work";
    quests = "${share}/pi/agentic-harness.pi/quest-workflow/quests";
    scratch = "${cache}/pi/agentic-harness.pi/quest-workspace";
    steers = "/var/lib/mycelium-steer";
    # What the stand-ins keep of what they were given and did.
    records = "/run/carries-beside";
    state = "/home/mycelium/.local/state/mycelium";
    inherit inner;
    # The session on kestrel that asks for the machines, and the folder
    # the tests lay its asks in.
    maker = {
      session = "s-headland";
      address = "KESTR1";
      asks = "/run/maker-asks";
    };
    # What the session writes of the quest on tern, and where in the
    # quest's record.
    note = "attachments/notes.md";
    found = "What was found on tern.\n";
  };
  values = pkgs.writeText "carries-beside-values.json" (builtins.toJSON told);
  nodeUnit = lib.removeSuffix ".service" (import ../../../../modules/gcp-node/node-unit.nix);

  # A made machine named `name`: core's gcp-node, declaring what a
  # cloud worker does, with the launchers a machine repository builds.
  made =
    name:
    { config, pkgs, ... }:
    let
      inherit (config.jitsusama.gcp-node) worker said;
      guest = "/run/metadata-stands-in";
      # A level of runs: the program sudo lets the node's account run as
      # worker.
      level = pkgs.writeShellScript "carries-beside-level" ''
        ${worker.entered}
        exec "$@"
      '';
      # What starts a session as worker. Kept in Nix because each line
      # but the last names a store path or a folder the program reads.
      session = pkgs.writeShellScript "carries-beside-session" ''
        said=${lib.escapeShellArg said}
        records=${lib.escapeShellArg told.records}
        setpriv=${pkgs.util-linux}/bin/setpriv
        env=${pkgs.coreutils}/bin/env
        python=${lib.getExe pkgs.python3}
        pi=${./stand-in-pi.py}
        told=${values}
        ${builtins.readFile ./stand-in-session.sh}
      '';
      # One level's launcher, given its name and, where it starts
      # sessions, the session's program and the level it is asked.
      launcher =
        its:
        worker.launcher (
          {
            inherit level;
            cut = level;
            treeCut = "/no-cut";
            treeOwn = "/no-own";
          }
          // its
        );
      beside = launcher {
        name = "beside";
        besideOnly = true;
      };
      # How one kind of fence runs a command, as a cloud worker declares
      # it: no builder, forge or secret, the kind's launcher, and the one
      # launcher of runs sent from a machine beside.
      doors = runs: {
        builders = [ ];
        forges = [ ];
        secrets = [ ];
        runs = [
          "${launcher runs}"
          "--"
        ];
        runs_beside = [
          "${beside}"
          "--beside"
          "--"
        ];
      };
      more = pkgs.writeText "carries-beside-${name}-metadata.json" (
        builtins.toJSON {
          attributes = {
            mycelium-from = "kestrel";
            mycelium-carries = "takes";
            # Kept for good, as a provider says of a machine it lets go
            # only when asked: one that says when it leaves is let go by
            # its maker once the work it was made for has ended.
            mycelium-leaves-at = "9999-01-01T00:00:00Z";
            mycelium-link-key = keys.snakeOilEd25519PublicKey;
          };
          instance."network-interfaces/0/ip" = inner.${name};
        }
      );
    in
    {
      imports = [ self.nixosModules.gcp-node ];

      jitsusama.gcp-node = {
        declared = {
          agents.${realm} = "pi";
          # A network of its own, which a start names to have this
          # machine and no other made for it.
          reach = [ "${name}-net" ];
          outlives = [ ];
          costs_money = true;
          taints = [ ];
          arrives_fenced = true;
          fence = {
            strict = doors {
              name = "strict";
              inherit session;
              sessionLevel = "strict";
            };
            fence = doors {
              name = "fence";
              inherit session;
              sessionLevel = "fence";
            };
            none = doors { name = "none"; };
          };
        };
        inherit mycelium;
        kit = "/etc/mycelium/kits/made";
        senses = pkgs.writeText "senses.json" (builtins.toJSON { open = [ ]; });
        lend.budget = "made";
        worker = {
          trees = "/srv/trees";
          stops = "/var/lib/pineapple/stops";
        };
      };
      environment.etc."mycelium/kits/made".source = pkgs.buildEnv {
        name = "mycelium-kit-made";
        paths = [ pkgs.git ];
        pathsToLink = [ "/bin" ];
      };

      # The rules a launcher runs by, as its option says a machine's
      # repository lays them, and the one word of a start sudo keeps for
      # the session: the quest it loads.
      security.sudo.extraRules = [
        {
          users = [ "mycelium" ];
          runAs = "worker";
          commands = [
            {
              command = "${level}";
              options = [ "NOPASSWD" ];
            }
          ];
        }
        {
          users = [ "mycelium" ];
          runAs = "root";
          commands = [
            {
              command = "${session}";
              options = [ "NOPASSWD" ];
            }
          ];
        }
      ];
      security.sudo.extraConfig = ''
        Defaults:mycelium env_keep += "QUEST_WORKFLOW_AUTOLOAD_ID"
      '';

      # The node keeps its quests and their scratch where worker writes
      # a handover and reads one: the group's, as the steers' folder is.
      systemd.user.services.${nodeUnit}.environment = {
        XDG_DATA_HOME = share;
        XDG_CACHE_HOME = cache;
      };
      systemd.tmpfiles.rules = [
        "d ${dirOf share} 0755 root root -"
        "d ${share} 2770 root mesh -"
        "A+ ${share} - - - - group:mesh:rwx,mask::rwx,default:group:mesh:rwx,default:mask::rwx"
        "d ${cache} 2770 root mesh -"
        "A+ ${cache} - - - - group:mesh:rwx,mask::rwx,default:group:mesh:rwx,default:mask::rwx"
        "a+ /home/worker - - - - user:mycelium:--x"
        "d ${told.records} 0755 worker worker -"
      ];

      # The inner address the machine's way names, beside the one the
      # test's network gives it.
      networking.interfaces.eth1.ipv4.addresses = [
        {
          address = inner.${name};
          prefixLength = 24;
        }
      ];
      networking.interfaces.lo.ipv4.addresses = [
        {
          address = metadata;
          prefixLength = 32;
        }
      ];
      systemd.services.metadata-stands-in = {
        description = "Answers as the VM's metadata server";
        wantedBy = [ "multi-user.target" ];
        before = [
          "node-keys.service"
          "node-said.service"
          "host-key-published.service"
        ];
        serviceConfig = {
          ExecStart = lib.concatStringsSep " " [
            (lib.getExe pkgs.python3)
            "${../made-node-metadata.py}"
            metadata
            guest
            realm
            name
            "${more}"
          ];
          RuntimeDirectory = baseNameOf guest;
          # The address may not be the machine's yet when this starts.
          Restart = "on-failure";
          RestartSec = 1;
        };
      };
      # The key the machine's own links present, the node's to read:
      # the machine says its way, and dials the ways it hears, only once
      # it lies there.
      systemd.services.link-key-laid = {
        description = "Lays the key the machine's links present, as its maker's bar does";
        wantedBy = [ "multi-user.target" ];
        path = [ pkgs.openssh ];
        serviceConfig = {
          Type = "oneshot";
          RemainAfterExit = true;
        };
        script = ''
          install -d -m 0700 -o mycelium /var/lib/room-bar /var/lib/room-bar/link
          [[ -e /var/lib/room-bar/link/key ]] || {
            ssh-keygen -q -t ed25519 -N "" -C "${name}-links" -f /var/lib/room-bar/link/laying
            chown mycelium /var/lib/room-bar/link/laying
            mv /var/lib/room-bar/link/laying /var/lib/room-bar/link/key
          }
        '';
      };
    };
in
import ../../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "a-made-machines-session-carries-itself-beside-while-its-maker-is-stopped";

  nodes.kestrel =
    { pkgs, nodes, ... }:
    let
      # What kestrel's provider offers: skiff and tern, a shape each,
      # each said to be what that machine's own configuration declares,
      # at no cost, so a start that never said it may cost has one made.
      offers = pkgs.writeText "carries-beside-offers.jsonl" (
        lib.concatMapStrings
          (
            name:
            builtins.toJSON {
              shape = name;
              facts.declared = nodes.${name}.jitsusama.gcp-node.declared;
              costs = {
                hourly = "0.000";
                currency = "USD";
              };
              lasts = 86400;
            }
            + "\n"
          )
          [
            "skiff"
            "tern"
          ]
      );
      # Kestrel's provider. Kept in Nix because each line but the last
      # names a store path or a file the program reads.
      provider = pkgs.writeShellScript "stand-in-provider" ''
        ssh=${lib.getExe pkgs.openssh}
        date=${pkgs.coreutils}/bin/date
        key=/etc/maker-link-key
        offers=${offers}
        ${builtins.readFile ./stand-in-provider.sh}
      '';
      # What kestrel declares: every fence shut, as the two it makes
      # shut theirs, since a machine is made for an agent's start only
      # where it would land on ground as firm as its asker's.
      shut = {
        builders = [ ];
        forges = [ ];
        secrets = [ ];
      };
      declared = pkgs.writeText "carries-beside-kestrel-declared.json" (
        builtins.toJSON {
          reach = [ ];
          outlives = [ ];
          costs_money = false;
          taints = [ ];
          fence = {
            none = shut;
            fence = shut;
            strict = shut;
          };
        }
      );
      # Pi's stand-in under pi's own name, which a node proves a
      # session's process by.
      pi = pkgs.writeTextFile {
        name = "carries-beside-maker-pi";
        destination = "/bin/pi";
        executable = true;
        text = ''
          #!${lib.getExe pkgs.python3}
          ${builtins.readFile ./stand-in-maker-pi.py}
        '';
      };
    in
    {
      # The account kestrel's node is, its units started at boot with
      # nobody logged in.
      users.users.maker = {
        isNormalUser = true;
        uid = 1000;
        linger = true;
      };
      environment.systemPackages = [ mycelium ];
      environment.etc."maker-link-key" = {
        source = keys.snakeOilEd25519PrivateKey;
        user = "maker";
        mode = "0400";
      };
      networking.interfaces.eth1.ipv4.addresses = [
        {
          address = inner.kestrel;
          prefixLength = 24;
        }
      ];
      systemd.user.services.mycelium-node = {
        description = "mycelium's node, which makes the two machines and links to them";
        wantedBy = [ "default.target" ];
        unitConfig.ConditionUser = "maker";
        serviceConfig = {
          ExecStart = lib.concatStringsSep " " [
            (lib.getExe mycelium)
            "--realm ${realm}"
            "node --machine kestrel"
            "--provider ${provider}"
            "--declared ${declared}"
          ];
          Restart = "on-failure";
          RestartSec = 5;
        };
      };
      # The session on kestrel, told the agent fence as a harness tells
      # pi, and the folder the tests lay its asks in.
      systemd.user.services.maker-pi = {
        description = "Stands in for pi, as the session that asks for the two machines";
        wantedBy = [ "default.target" ];
        unitConfig.ConditionUser = "maker";
        path = [ mycelium ];
        environment.PI_SANDBOX = "fence";
        serviceConfig.ExecStart = "${pi}/bin/pi ${values}";
      };
      systemd.tmpfiles.rules = [ "d ${told.maker.asks} 0755 maker users -" ];
    };
  nodes.skiff = made "skiff";
  nodes.tern = made "tern";

  inherit values;
  tests = ./carries-beside-vm-test.py;
}
