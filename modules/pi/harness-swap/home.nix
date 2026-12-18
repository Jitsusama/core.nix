# What a swap of the harness waits on and is read by where an account's
# pi conversations run in shared hosts: the harness's guard, as
# pi-packages asks one (../../pi-packages/src/guard.rs). Each part is a
# script here, which opens by saying what it answers.
#
# A swap that changes the hosts' own code restarts them, with every
# session they hold. So the guard says whether a swap does
# (restarts-hosts.sh), holds it while a line somebody wrote, or a ref
# of the harness's repository the machine names, holds its version
# (held.sh), holds one that restarts until the account's shell has said
# its person is away and no call is on, on a machine that names the
# shell's mark (away.sh; someone on a call types nothing, so the mark
# alone would read them as gone), and reads how the hosts stand once it
# is made, turning it back where one fell (read.sh). What else a
# machine's swaps wait on is the machine's to add to the same guard, in
# `jitsusama.pi-packages.guards`: the lists join.
#
# On such a machine most swaps waited for its person to leave, since
# most change host code: at 10:32Z on 18 December one stood 53 merges
# behind. So there the hosts hold their own restart on the same mark
# (away.sh again, as a probe of `jitsusama.pi.hostRestartWaitsWhile`),
# and a swap that changes host code restarts nothing its person meets:
# it goes in at once, each conversation follows it, and each host
# restarts once its person has left. Only a swap onto a version that
# says its conversations can't run in the host before it (the harness's
# host/generation) still waits, as every such swap did.
#
# Such a swap is read while no host has restarted, and a host that
# falls when it does restart, hours on, is past every reading. So a
# host left down asks whether it fell starting on other host code than
# it last came back on, and where it did the swap is turned back to
# that version and the host started on it (fell.sh). It is asked by
# the unit that says a host is down (../host.nix), ahead of the saying
# and as one command with it (asks-first.sh), so a host brought back is
# not said to be down, and so that no host's own unit changes, which
# would restart every host once to add it.
#
# Linux alone, where the hosts are units of systemd's, and only where
# pi-packages installs the harness: a machine that takes its harness
# some other way has no swap of it to guard. A Mac's swaps go unasked,
# as before.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.pi.harnessSwap;
  packages = config.jitsusama.pi-packages;
  hosts = config.jitsusama.pi.hosts;
  launch = import ../host-launch.nix { inherit lib; };
  callIsOn = pkgs.callPackage ../../calls/package.nix { };
  # Where the system links the account's packages.
  linked = "/etc/profiles/per-user/${config.home.username}/bin";
  swapped = pkgs.stdenv.hostPlatform.isLinux && lib.elem packages.harness.source packages.sources;
  # Each host's unit, as host.nix names it.
  units = lib.concatMap (
    realm: map (kind: "pi-host-${realm}-${kind}.service") (lib.attrNames launch.kinds)
  ) (lib.attrNames hosts);
  # One of the scripts here, run with the tools it calls and nothing a
  # unit's own PATH holds.
  script =
    name: tools:
    pkgs.writeShellScript "harness-swap-${name}" ''
      export PATH=${lib.makeBinPath ([ pkgs.coreutils ] ++ tools)}
      exec ${lib.getExe pkgs.bash} ${./. + "/${name}.sh"} "$@"
    '';
  restartsHosts = script "restarts-hosts" [
    pkgs.diffutils
    pkgs.gnugrep
    pkgs.gnused
  ];
  away = script "away" [ ];
  # The same answer for a host's own restart, asked by the link the
  # system keeps to it (../host-calls.nix says why a link): a change to
  # away.sh would otherwise move every host's unit, and restart them.
  someoneIsHere = pkgs.writeShellScriptBin "someone-is-at-the-machine" ''
    exec ${lib.getExe pkgs.bash} ${./someone-is-at-the-machine.sh} ${away} "$@"
  '';
  held = script "held" [ ];
  read = import ./read.nix { inherit lib pkgs; };
  fell = script "fell" [
    pkgs.gnused
    pkgs.jq
  ];
  asksFirst = script "asks-first" [ ];
  # What says a host is down, as host.nix's unit runs it.
  saysDown = import ../host-down.nix { inherit pkgs; };
  # The harness as `pi-packages status` names it.
  key = lib.removePrefix "git:" packages.harness.source;
in
{
  options.jitsusama.pi.harnessSwap = {
    away = lib.mkOption {
      description = ''
        The mark the account's shell writes of whether its person is at
        the machine, which a swap of the harness that restarts the pi
        hosts waits on: null, or the file's name in the account's
        runtime folder, the word it says once nothing is typed or moved,
        and how long it must have said it. Such a swap then waits out a
        call too. Left null, it waits on neither, which is right only
        for a machine nobody sits at.

        Where it is said the hosts wait on the mark too, before they
        restart onto other code, so a swap that changes their code goes
        in with its person there and restarts nothing until they leave.
        Only a swap onto a version of another host generation still
        waits on the mark and the call itself.
      '';
      type = lib.types.nullOr (
        lib.types.submodule {
          options = {
            mark = lib.mkOption {
              description = "The file's name in the account's runtime folder.";
              type = lib.types.strMatching "[A-Za-z0-9._-]+";
              example = "quickshell-away";
            };
            says = lib.mkOption {
              description = "The word the file holds once nothing is typed or moved.";
              type = lib.types.strMatching "[A-Za-z0-9._-]+";
              example = "away";
            };
            seconds = lib.mkOption {
              description = "How long the file must have said it.";
              type = lib.types.ints.positive;
              example = 60;
            };
          };
        }
      );
      default = null;
    };
    holds = lib.mkOption {
      description = ''
        The file of holds on the harness's versions, a line each: a
        commit or `every`, the commit that lifts it or `-`, who holds
        it, and why. A swap waits while a line holds its version; a file
        that isn't there holds nothing, and one that can't be read holds
        everything.
      '';
      type = lib.types.str;
      readOnly = true;
      default = "${config.xdg.stateHome}/pi/harness-holds";
      defaultText = lib.literalExpression ''"''${config.xdg.stateHome}/pi/harness-holds"'';
    };
    stoppedBy = lib.mkOption {
      description = ''
        A ref of the harness's repository that stops a commit for every
        machine at once: while it names one, a swap waits where its
        version holds that commit. Left null, no ref is read.
      '';
      type = lib.types.nullOr (lib.types.strMatching "refs/[A-Za-z0-9._/-]+");
      default = null;
      example = "refs/judged/not";
    };
    readsFor = lib.mkOption {
      description = ''
        How long the reading after a swap waits for the hosts to be back
        on a process each, in seconds, before it says some have not
        restarted yet. It waits as long again for a host that is on its
        way down or up, and then turns back a swap that left one down.
      '';
      type = lib.types.ints.between 30 3600;
      default = 150;
    };
  };

  config = lib.mkIf (swapped && hosts != { }) {
    # A restart for the heap isn't held: a host whose heap runs short
    # drains itself until it restarts, and would stay drained for as
    # long as its person sat there.
    jitsusama.pi.hostRestartWaitsWhile = lib.optional (cfg.away != null) {
      command = [
        "${linked}/${someoneIsHere.meta.mainProgram}"
        cfg.away.mark
        cfg.away.says
        (toString cfg.away.seconds)
      ];
      why = "someone is at the machine";
      holds = "code";
    };
    home.packages = lib.optional (cfg.away != null) someoneIsHere;

    assertions = [
      {
        # Without a pace the only update is a switch's own, when its
        # person is most likely at the machine: a swap that restarts
        # would wait from switch to switch, and nothing would say so.
        assertion = cfg.away == null || packages.every != null;
        message = "jitsusama.pi.harnessSwap.away makes a swap of the harness that restarts the pi hosts wait until nobody is at the machine, and nothing updates then: say how often in jitsusama.pi-packages.every.";
      }
    ];
    # Ahead of the saying that a host is down, and never in its way: a
    # fall this can't mend, or can't read, is said as before. It is one
    # command with the saying and not one before it, since the saying is
    # handed what the failure was only as it starts (asks-first.sh), and
    # so takes the place of host.nix's own. Each % is doubled but the
    # host's own, so systemd reads no other as a specifier.
    systemd.user.services."pi-host-down@".Service.ExecStart = lib.mkForce "${
      lib.replaceStrings [ "%" ] [ "%%" ] (
        lib.escapeShellArgs [
          "${asksFirst}"
          "${fell}"
          config.systemd.user.systemctlPath
          packages.harness.install
          key
          "${restartsHosts}"
          (lib.getExe packages.node)
          # The account's own, told its settings (../../pi-packages/home.nix).
          "${config.home.profileDirectory}/bin/pi-packages"
          (lib.getExe saysDown)
        ]
      )
    } %i";

    jitsusama.pi-packages.guards.${packages.harness.source} = {
      restarts = [
        "${restartsHosts}"
        (lib.getExe packages.node)
      ]
      # The hosts hold their own restart for their person here.
      ++ lib.optional (cfg.away != null) "hosts-wait";
      waitsWhile = [
        {
          command = [
            "${held}"
            cfg.holds
            (lib.getExe pkgs.git)
          ]
          ++ lib.optional (cfg.stoppedBy != null) cfg.stoppedBy;
          why = "a hold stands on this version";
        }
      ]
      ++ lib.optionals (cfg.away != null) [
        {
          command = [
            "${away}"
            cfg.away.mark
            cfg.away.says
            (toString cfg.away.seconds)
          ];
          why = "the pi hosts would restart with someone at the machine";
          restarting = true;
        }
        # The program a host's own restart asks, by the link it asks it
        # at (../host-calls.nix says why a link), which answers as a
        # wait is asked: 0 while a call is on, 1 with none.
        {
          command = [ "${linked}/${callIsOn.meta.mainProgram}" ];
          why = "the pi hosts would restart with a call on";
          restarting = true;
        }
      ];
      after = {
        command = [
          "${read}"
          config.systemd.user.systemctlPath
          (toString cfg.readsFor)
        ]
        ++ units;
        # The reading's own seconds, as long again for a host caught
        # between its stop and its start, and room to make its last look.
        seconds = cfg.readsFor * 2 + 30;
      };
    };
  };
}
