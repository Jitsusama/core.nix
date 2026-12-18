# The checks of what a swap of the harness waits on and is read by,
# which pi's checks.nix gathers beside its own, kept apart since they
# change with home.nix and the scripts beside it.
{
  account,
  bareNixos,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  workstation,
  ...
}:
let
  # An account whose pi conversations run in one realm's hosts, saying
  # what it likes of the swap, at a pace between switches or none.
  hostedAt =
    every: said:
    account (bareNixos [
      self.nixosModules.workstation
      {
        home-manager.users.someone.jitsusama.pi-packages.every = every;
        home-manager.users.someone.jitsusama.pi = {
          hosts.one = {
            pi = "${pkgs.emptyDirectory}/pi";
            node = "${pkgs.emptyDirectory}/node";
            proof = import ../host-proof.nix {
              runtime = builtins.unsafeDiscardStringContext "${pkgs.emptyDirectory}";
            };
          };
          harnessSwap = said;
        };
      }
    ]);
  hosted = hostedAt "15min";
  guardOf = home: home.jitsusama.pi-packages.guards.${home.jitsusama.pi-packages.harness.source};
  sat = hosted {
    away = {
      mark = "shell-away";
      says = "away";
      seconds = 60;
    };
    stoppedBy = "refs/judged/not";
  };
  guard = guardOf sat;
  # The same account with no pace, which is refused as it is built.
  unpaced = hostedAt null {
    away = {
      mark = "shell-away";
      says = "away";
      seconds = 60;
    };
  };
  refused =
    home: words: lib.any (said: !said.assertion && lib.hasInfix words said.message) home.assertions;
  # The command among those a swap waits on that is said to wait for
  # this, or null.
  waitsFor =
    home: words: lib.findFirst (check: lib.hasInfix words check.why) null (guardOf home).waitsWhile;
  # What a host's own restart waits on for someone at the machine, as
  # its unit names it to the host, or null.
  launch = import ../host-launch.nix { inherit lib; };
  hostWaitsFor =
    home:
    lib.findFirst (probe: probe."while" == "someone is at the machine") null (
      builtins.fromJSON (launch.restartWaitsOn home)
    );
in
onLinux {
  # An account with pi hosts guards its harness: whether a swap restarts
  # them is asked of the node pi runs on, a hold's line is read from the
  # one file under the account's state whatever the swap, with the ref
  # the machine says stops a commit, the shell's mark and a call are
  # asked only of a swap that restarts and only where the machine names
  # the mark, and the reading after is given every host's unit and its
  # own seconds, with room past them before it is stopped. Where the
  # machine names the mark its hosts wait on it too, before a restart
  # onto other code alone, asked by the link the system keeps, and the
  # guard is told they do. A host left down asks whether its swap
  # felled it ahead of the saying that it is down, of the harness's own
  # install and by the account's own pi-packages, whatever it answers,
  # and no host's unit names it. An account with no hosts has nothing a
  # swap restarts, so guards none.
  where-pi-is-hosted-the-harness-is-guarded =
    let
      unsat = hosted { };
      held = waitsFor sat "a hold stands";
      away = waitsFor sat "someone at the machine";
      call = waitsFor sat "a call on";
      plain = account workstation;
      down = sat.systemd.user.services."pi-host-down@".Service;
      # What a host left down runs, word by word: the asking, then what
      # it asks first, then the saying.
      fell = lib.splitString " " (lib.head (lib.toList down.ExecStart));
    in
    holds "where-pi-is-hosted-the-harness-is-guarded"
      "An account with pi hosts doesn't ask whether a swap of its harness restarts them, doesn't read the holds under its state for every swap, with the ref the machine says stops a commit and no other, asks the shell's mark or a call of a swap that restarts nothing or where the machine names no mark, doesn't read each host's unit after, or stops that reading before its seconds are up; its hosts don't wait on the mark the machine names before a restart onto other code, wait on it for their heap too, wait on one where the machine names none, or the guard isn't told which; a host left down doesn't ask whether its swap felled it before it is said to be down, asks it of another install or another pi-packages, isn't said to be down where the asking fails, or a host's own unit names the asking; an account with no hosts guards its harness; or one that waits on the shell's mark is built with no pace between switches."
      (
        guard.restarts == [
          (lib.head guard.restarts)
          (lib.getExe sat.jitsusama.pi-packages.node)
          "hosts-wait"
        ]
        && lib.length (guardOf unsat).restarts == 2
        &&
          hostWaitsFor sat == {
            "while" = "someone is at the machine";
            run = [
              "/etc/profiles/per-user/someone/bin/someone-is-at-the-machine"
              "shell-away"
              "away"
              "60"
            ];
            holds = "code";
          }
        && hostWaitsFor unsat == null
        && lib.any (package: lib.getName package == "someone-is-at-the-machine") sat.home.packages
        && held != null
        && !held.restarting
        && lib.elemAt held.command 1 == "/home/someone/.local/state/pi/harness-holds"
        && lib.last held.command == "refs/judged/not"
        && lib.length (waitsFor unsat "a hold stands").command == 3
        && away != null
        && away.restarting
        &&
          lib.tail away.command == [
            "shell-away"
            "away"
            "60"
          ]
        && call != null
        && call.restarting
        && call.command == [ "/etc/profiles/per-user/someone/bin/a-call-is-on" ]
        && waitsFor unsat "someone at the machine" == null
        && waitsFor unsat "a call on" == null
        && waitsFor unsat "a hold stands" != null
        &&
          lib.sublist 2 3 guard.after.command == [
            "150"
            "pi-host-one-attended.service"
            "pi-host-one-background.service"
          ]
        && lib.hasSuffix "/bin/systemctl" (lib.elemAt guard.after.command 1)
        && guard.after.seconds == 330
        && lib.hasPrefix "/nix/store/" (lib.head fell)
        && lib.hasSuffix "-harness-swap-asks-first" (lib.head fell)
        && lib.hasSuffix "-harness-swap-fell" (lib.elemAt fell 1)
        &&
          lib.sublist 3 2 fell == [
            "/home/someone/.local/share/pi-packages/${lib.removePrefix "git:" sat.jitsusama.pi-packages.harness.source}"
            (lib.removePrefix "git:" sat.jitsusama.pi-packages.harness.source)
          ]
        && lib.elemAt fell 5 == lib.head guard.restarts
        && lib.elemAt fell 7 == "/etc/profiles/per-user/someone/bin/pi-packages"
        && lib.length fell == 10
        && lib.length (lib.toList down.ExecStart) == 1
        && lib.hasSuffix "/bin/pi-host-down" (lib.elemAt fell 8)
        && lib.last fell == "%i"
        && !(down ? ExecStartPre)
        && sat.systemd.user.services.pi-host-one-background.Unit.OnFailure == [ "pi-host-down@%N.service" ]
        && !(plain.systemd.user.services ? "pi-host-down@")
        && sat.systemd.user.services ? pi-host-one-attended
        && sat.systemd.user.services ? pi-host-one-background
        && !(plain.jitsusama.pi-packages.guards ? ${plain.jitsusama.pi-packages.harness.source})
        && refused unpaced "jitsusama.pi-packages.every"
        && !(refused sat "jitsusama.pi-packages.every")
      );

  # Each command the guard names is held to its cases in
  # harness-swap-test.sh, as the account would run it, with its own
  # tools and no others: two versions of a small harness walked by this
  # repository's own host-reach.ts, a mark, a file of holds over a real
  # git history, and a stand-in for systemd. What a host left down asks
  # is held there too, over the same versions and a stand-in for
  # pi-packages.
  the-harness-guards-commands-answer-each-case =
    let
      program = check: lib.head check.command;
      # What a host left down runs: the asking, then what it asks first.
      down = lib.splitString " " (
        lib.head (lib.toList sat.systemd.user.services."pi-host-down@".Service.ExecStart)
      );
    in
    pkgs.runCommandLocal "the-harness-guards-commands-answer-each-case"
      {
        nativeBuildInputs = [
          pkgs.git
          sat.jitsusama.pi-packages.node
        ];
      }
      ''
        export HOME=$PWD
        ${lib.getExe pkgs.bash} ${./harness-swap-test.sh} ${
          lib.escapeShellArgs [
            (lib.head guard.restarts)
            (program (waitsFor sat "someone at the machine"))
            (program (waitsFor sat "a hold stands"))
            (lib.head guard.after.command)
            "${../../../harness/scripts/host-reach.ts}"
            (lib.getExe (
              lib.findFirst (package: lib.getName package == "someone-is-at-the-machine") null sat.home.packages
            ))
            (lib.elemAt down 1)
            (lib.head down)
          ]
        }
        touch $out
      '';
}
