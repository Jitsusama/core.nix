# The checks of the agents daemon, which checks.nix gathers with every
# other folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  graphical,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
# It serves the shell, which runs only on Linux.
onLinux {
  # The daemon's tests run as it builds: a session stands as its presence
  # says, in the one order every list keeps, and offers the acts that
  # order gives it, Return doing the harmless one, its place on the
  # realm's map among them only where the daemon was told of a map, as a
  # link said whole that asks the daemon nothing; one not live never
  # looks live; Close says what stays;
  # sessions sit under their
  # orchestrators, never more than two deep, an orchestration standing
  # where its most urgent row would and its waiting members folded; a row
  # says how it stands and what it spent, a tier 2 figure leading past
  # four fifths full; counts and times read as figures do; the drawer's
  # figures say today's only on its day; the places of Networks,
  # Machines, Health and Footprint, with a network's and a machine's page,
  # are made from the realm as the contract writes them, no answer past
  # fifty rows; and every word comes from the launcher's own vocabulary.
  agents-makes-the-launchers-rows = pkgs.callPackage ./package.nix { };
  # The kind of want the daemon and the shell leave to where a secret is
  # released is the kind the node core locks reads such asks by, each read
  # from the line of code that declares it (secret-ask-kind.nix), so a lock
  # moving to a mycelium that renamed it, or either rule's spelling
  # drifting, fails here, naming the file that fell short and how, rather
  # than the want quietly being listed in Needs You again, its item and
  # command drawn there whole. The same reading is shown on stand-ins for
  # all three places (tests/secret-ask-kinds), which spell a kind of their
  # own and are read only against each other, so a real rename moves none
  # of them: each case below names the place it must and no other, so its
  # patterns can be made neither too loose nor too strict unseen, and a
  # case that reads wrongly is said by name with what it gave. It holds
  # core's own lock: a harness that renamed the kind, or a machine running
  # a mycelium ahead of this lock, reaches a daemon with every check here
  # green.
  a-secret-ask-is-spelt-as-its-node-spells-it =
    let
      inherit (import ./secret-ask-kind.nix { inherit lib; }) declares shorts;
      against =
        node:
        shorts {
          inherit node;
          daemon = ./src/joels.rs;
          shell = ../quickshell/Waiting.js;
        };
      standIn = name: ./tests/secret-ask-kinds + "/${name}";
      locked = against "${self.lib.mycelium}/src/node/secret_asks.rs";
      # The stand-ins that agree, with one of them changed for each case.
      stood =
        changed:
        shorts (
          {
            node = standIn "reshaped.rs";
            daemon = standIn "daemon.rs";
            shell = standIn "shell.txt";
          }
          // lib.mapAttrs (_: standIn) changed
        );
      node = "mycelium's src/node/secret_asks.rs";
      daemon = "modules/agents/src/joels.rs";
      shell = "modules/quickshell/Waiting.js";
      # Each case: the stand-in changed, and every line the reading must give.
      cases = {
        "all three agreeing" = {
          gave = stood { };
          must = [ ];
        };
        "a node that renamed the kind" = {
          gave = stood { node = "renamed.rs"; };
          must = [
            "${daemon} spells it \"stood-in\" where the node spells it \"renamed\""
            "${shell} spells it \"stood-in\" where the node spells it \"renamed\""
          ];
        };
        "a node naming it only in comments" = {
          gave = stood { node = "commented.rs"; };
          must = [ "${node} has no line of code matching ${declares.node}" ];
        };
        "a node declaring it twice" = {
          gave = stood { node = "twice.rs"; };
          must = [ "${node} declares it as more than one of stood-in, other" ];
        };
        "a node with no such file" = {
          gave = stood { node = "none.rs"; };
          must = [ "${node} is missing" ];
        };
        "a daemon that alone parted" = {
          gave = stood { daemon = "daemon-renamed.rs"; };
          must = [ "${daemon} spells it \"other\" where the node spells it \"stood-in\"" ];
        };
        "a shell naming it only in a comment" = {
          gave = stood { shell = "shell-commented.txt"; };
          must = [ "${shell} has no line of code matching ${declares.shell}" ];
        };
        "a shell declaring it again in its function" = {
          gave = stood { shell = "shell-shadowed.txt"; };
          must = [ "${shell} declares it as more than one of stood-in, other" ];
        };
      };
      misread = lib.filterAttrs (_: case: case.gave != case.must) cases;
    in
    holds "a-secret-ask-is-spelt-as-its-node-spells-it" (
      if locked != [ ] then
        "The mycelium core locks, the agents daemon and the shell no longer spell a secret ask's kind as one, so a session asking for a secret would be listed in Needs You beside the ask itself: ${lib.concatStringsSep "; " locked}. Where a spelling parted, bring the daemon's and the shell's to the node's, and the cases' with them; where a file moved or its line was reshaped with the kind unchanged, change what secret-ask-kind.nix reads."
      else
        "secret-ask-kind.nix no longer reads the stand-ins in tests/secret-ask-kinds as it must, the tree's own three agreeing: ${
          lib.concatStringsSep "; " (
            lib.mapAttrsToList (
              name: case: "${name} gave ${builtins.toJSON case.gave}, not ${builtins.toJSON case.must}"
            ) misread
          )
        }. The stand-ins spell a kind of their own, so the reading changed, not the kind."
    ) (locked == [ ] && misread == { });
  # clippy finds nothing in the agents daemon, its tests included.
  agents-passes-clippy = passesClippy "agents-passes-clippy" (pkgs.callPackage ./package.nix { });
  # The daemon runs in each account of a machine in a realm, following
  # that realm's node and the to-do daemon and reading the launcher's own
  # words, its socket systemd's, and a switch restarts it; a machine in no
  # realm, with no sessions to show, follows no node, but still serves the
  # sessions there are to reopen. It reads what of core runs from
  # update-to-main's answer and cadence's clone, so a try waits for its
  # switch, and the integration's record of switches, so a landing says
  # since when the machine has had it. It's told of the realm's map only
  # where the account serves one, so no session offers a place on a map
  # that isn't there. It reads the harness where pi-packages installs it,
  # so an account told another source for it is followed there. Its
  # manager keeps what it hands it of his answers past a start of its
  # own, taken from its main process alone (src/wants/kept/owed.rs).
  agents-runs-in-each-account =
    let
      home = account (bareNixos [
        self.nixosModules.workstation
        self.nixosModules.graphical
        { home-manager.users.someone.jitsusama.mycelium.realm = "harbour"; }
      ]);
      service = home.systemd.user.services.agents;
      socket = home.systemd.user.sockets.agents;
      # What the realm's node proves the daemon by: its unit, and its
      # program by the link only root writes, which leads to what the unit
      # runs only where the very package the unit starts is among the
      # account's.
      proved = home.jitsusama.mycelium.provesSurfaces;
      linked = lib.any (one: lib.hasPrefix "@${one}/bin/agents " started) home.home.packages;
      # The same account on a machine that declares itself, which is where
      # the node reads it.
      declaring = account (bareNixos [
        self.nixosModules.workstation
        self.nixosModules.graphical
        {
          home-manager.users.someone.jitsusama.mycelium = {
            realm = "harbour";
            declares.reach = [ "internet" ];
          };
        }
      ]);
      # Read with its store paths forgotten, as fromJSON takes no text
      # built from one and a declaration may name some.
      declared = builtins.fromJSON (
        builtins.unsafeDiscardStringContext declaring.xdg.configFile."mycelium/declared.json".text
      );
      # And an account told nothing of how its system links packages, as a
      # home that no system holds is, so no link only root writes is known
      # to name the program.
      untold = account (bareNixos [
        self.nixosModules.workstation
        self.nixosModules.graphical
        (
          { config, ... }:
          {
            home-manager.extraSpecialArgs.osConfig = removeAttrs config [ "home-manager" ];
            home-manager.users.someone.jitsusama.mycelium.realm = "harbour";
          }
        )
      ]);
      # Home Manager keeps a unit's ExecStart as a list of its lines.
      started = lib.concatStringsSep " " (lib.toList service.Service.ExecStart);
      asker = builtins.readFile ./src/asker.rs;
      alone = lib.concatStringsSep " " (
        lib.toList (account graphical).systemd.user.services.agents.Service.ExecStart
      );
      elsewhere = lib.concatStringsSep " " (
        lib.toList
          (account (
            graphical.extendModules {
              modules = [
                {
                  home-manager.users.someone.jitsusama.pi-packages.harness.source =
                    "git:example.org/someone/elsewhere";
                }
              ];
            }
          )).systemd.user.services.agents.Service.ExecStart
      );
      # The same account serving the local sites, the realm's map among
      # them.
      siting = account (bareNixos [
        self.nixosModules.workstation
        self.nixosModules.graphical
        {
          home-manager.users.someone = {
            imports = [ self.homeModules.local-sites ];
            jitsusama.mycelium.realm = "harbour";
          };
        }
      ]);
      mapped = lib.concatStringsSep " " (
        lib.toList siting.systemd.user.services.agents.Service.ExecStart
      );
      # The sites' server as that account runs it, which asker.rs takes a
      # page's words from.
      sites = siting.systemd.user.services.local-sites.Service;
      sited = lib.concatStringsSep " " (lib.toList sites.ExecStart);
    in
    holds "agents-runs-in-each-account"
      "The agents daemon lacks a source, its socket, a realm's node or map, the quests' folder, the store's own door for a line said into the void with its places in a realm (or is told one in none), takes a read of a landing from any program as only a check's daemon may, reads the harness where it isn't installed, outlives a switch, isn't declared for its node to prove by its unit and the system's link to its program, or asks systemd of a unit the account doesn't run, for the shell or for the sessions' terminal, or takes the sites' server for another unit, slice or program than the account runs it as."
      (
        lib.hasInfix "--node %t/mycelium/harbour.sock --void-with " started
        && lib.hasInfix "/scripts/void-line.ts\",\"--record\",\"" started
        && lib.hasInfix "/void\",\"--messages\",\"" started
        && lib.hasInfix "/mesh-workflow/messages\",\"--quests\",\"" started
        && lib.hasInfix "/quest-workflow/quests\",\"--node\",\"%t/mycelium/harbour.sock\"]" started
        && !lib.hasInfix "--void-with" alone
        # What the person read is taken from the launcher alone (src/read.rs).
        && !lib.hasInfix "--reads-from-any" started
        && !lib.hasInfix "--reads-from-any" alone
        && lib.hasInfix "--map http://sites.localhost:8484/mycelium/ --to-do" mapped
        && !lib.hasInfix "--map" started
        && !lib.hasInfix "--map" alone
        && lib.hasInfix "--to-do %t/daemons/to-do.sock" started
        && lib.hasInfix "--windows %t/daemons/windows.sock" started
        && lib.hasInfix "/pi/agentic-harness.pi/quest-workflow/quests --restore " started
        && lib.hasInfix "-words.json" started
        && lib.hasInfix "--socket %t/daemons/agents.sock" started
        && lib.hasInfix "/quickshell/by-shell --socket" started
        && lib.hasInfix "--switched /run/update-to-main/last.json --clone " started
        && lib.hasInfix "/cadence/core.git --harness " started
        && lib.hasInfix "/pi-packages/github.com/Jitsusama/agentic-harness.pi --switches " started
        && lib.hasInfix "/pi-packages/example.org/someone/elsewhere --switches " elsewhere
        && lib.hasInfix "/integration/switches.jsonl --shells" started
        && lib.elem "PATH=${
          lib.makeBinPath [
            pkgs.git
            pkgs.systemd
          ]
        }" (lib.toList service.Service.Environment)
        && socket.Socket.ListenStream == "%t/daemons/agents.sock"
        && service.Unit.Requires == [ "agents.socket" ]
        && service.Unit.X-SwitchMethod == "restart"
        && service.Service.NotifyAccess == "main"
        && service.Service.FileDescriptorStoreMax == 2
        && service.Service.FileDescriptorStorePreserve == "yes"
        && lib.hasInfix "--restore " alone
        && !lib.hasInfix "--node" alone
        && proved.unit == "${service.Service.Slice}/agents.service"
        && proved.program == "/etc/profiles/per-user/someone/bin/agents"
        && !lib.hasPrefix builtins.storeDir proved.program
        && linked
        && declared.proves_surfaces == { inherit (proved) unit program; }
        && untold.jitsusama.mycelium.provesSurfaces == null
        # The units asker.rs asks the manager of, to tell the shell and a
        # window the shell opened a portal in, are ones the account runs.
        && lib.hasInfix "SHELL_UNIT: &str = \"quickshell.service\";" asker
        && home.systemd.user.services ? quickshell
        && lib.hasInfix "SESSIONS_TERMINAL: &str = \"sessions-kitty.service\";" asker
        && home.systemd.user.services ? sessions-kitty
        # The sites' server asker.rs takes a page's words from is the unit
        # an account serving the sites runs, in the slice it runs it in,
        # started as the program asker.rs names.
        && lib.hasInfix "SITES_UNIT: &str = \"local-sites.service\";" asker
        && lib.hasInfix "SITES_SLICE: &str = \"${sites.Slice}\";" asker
        && lib.hasInfix "SITES_PROGRAM: &str = \"local-sites\";" asker
        && lib.hasInfix "/bin/local-sites local-sites " sited
      );
}
