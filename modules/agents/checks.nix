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
  # order gives it, Return doing the harmless one; one not live never
  # looks live; Close says what stays; sessions sit under their
  # orchestrators, never more than two deep, an orchestration standing
  # where its most urgent row would and its waiting members folded; a row
  # says how it stands and what it spent, a tier 2 figure leading past
  # four fifths full; counts and times read as figures do; the drawer's
  # figures say today's only on its day; the sessions together say who
  # needs Joel, who works and the day's dollars; and every word comes from
  # the launcher's own vocabulary.
  agents-makes-the-launchers-rows = pkgs.callPackage ./package.nix { };
  # The kind of want the daemon and the shell leave to where a secret is
  # released is the kind the node core locks reads such asks by, each read
  # from the line of code that declares it (secret-ask-kind.nix), so a lock
  # moving to a mycelium that renamed it, or either rule's spelling
  # drifting, fails here, naming the file that fell short and how, rather
  # than the want quietly being listed in Needs You again, its item and
  # command drawn there whole. The same reading refuses a node that renamed
  # the kind, one naming it only in comments and one with no such file, and
  # passes one declaring it another way, so its patterns can be made
  # neither too loose nor too strict unseen. It holds core's own lock: a
  # harness that renamed the kind, or a machine running a mycelium ahead of
  # this lock, reaches a daemon with every check here green.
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
      standIn = name: ./tests/secret-ask-kinds + "/${name}.rs";
      locked = against "${self.inputs.mycelium}/src/node/secret_asks.rs";
      parts = why: lib.hasInfix "spells it \"secret-ask\" where the node spells it \"secret\"" why;
    in
    holds "a-secret-ask-is-spelt-as-its-node-spells-it"
      (
        if locked != [ ] then
          "The mycelium core locks, the agents daemon and the shell no longer spell a secret ask's kind as one, so a session asking for a secret would be listed in Needs You beside the ask itself: ${lib.concatStringsSep "; " locked}. Where a spelling parted, bring the daemon's and the shell's to the node's, and the cases' with them; where a file moved or its line was reshaped with the kind unchanged, change what secret-ask-kind.nix reads."
        else
          "secret-ask-kind.nix no longer reads the stand-ins in tests/secret-ask-kinds as it must: a node that renamed the kind parts from the daemon and the shell alone, one naming it only in comments has no line declaring it, one with no such file is missing, and one declaring it another way passes."
      )
      (
        locked == [ ]
        && against (standIn "reshaped") == [ ]
        && lib.length (against (standIn "renamed")) == 2
        && lib.all parts (against (standIn "renamed"))
        &&
          against (standIn "commented") == [
            "mycelium's src/node/secret_asks.rs has no line of code matching ${declares.node}"
          ]
        && against (standIn "none") == [ "mycelium's src/node/secret_asks.rs is missing" ]
      );
  # clippy finds nothing in the agents daemon, its tests included.
  agents-passes-clippy = passesClippy "agents-passes-clippy" (pkgs.callPackage ./package.nix { });
  # The daemon runs in each account of a machine in a realm, following
  # that realm's node and the to-do daemon and reading the launcher's own
  # words, its socket systemd's, and a switch restarts it; a machine in no
  # realm, with no sessions to show, follows no node, but still serves the
  # sessions there are to reopen. It reads what of core runs from
  # update-to-main's answer and cadence's clone, so a try waits for its
  # switch, and the integration's record of switches, so a landing says
  # since when the machine has had it.
  agents-runs-in-each-account =
    let
      home = account (bareNixos [
        self.nixosModules.workstation
        self.nixosModules.graphical
        { home-manager.users.someone.jitsusama.mycelium.realm = "harbour"; }
      ]);
      service = home.systemd.user.services.agents;
      socket = home.systemd.user.sockets.agents;
      # Home Manager keeps a unit's ExecStart as a list of its lines.
      started = lib.concatStringsSep " " (lib.toList service.Service.ExecStart);
      alone = lib.concatStringsSep " " (
        lib.toList (account graphical).systemd.user.services.agents.Service.ExecStart
      );
    in
    holds "agents-runs-in-each-account"
      "The agents daemon lacks a source or its socket, outlives a switch, or a realm's node."
      (
        lib.hasInfix "--node %t/mycelium/harbour.sock" started
        && lib.hasInfix "--to-do %t/daemons/to-do.sock" started
        && lib.hasInfix "--windows %t/daemons/windows.sock" started
        && lib.hasInfix "-words.json" started
        && lib.hasInfix "--socket %t/daemons/agents.sock" started
        && lib.hasInfix "/quickshell/by-shell --socket" started
        && lib.hasInfix "--switched /run/update-to-main/last.json --clone " started
        && lib.hasInfix "/cadence/core.git --harness " started
        && lib.hasInfix "/pi-packages/github.com/Jitsusama/agentic-harness.pi --switches " started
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
        && lib.hasInfix "--restore " alone
        && !lib.hasInfix "--node" alone
      );
}
