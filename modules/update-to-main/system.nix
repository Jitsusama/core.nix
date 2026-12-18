# What update-to-main is told on either system: the repository and branch
# the machine follows, the system it builds from them, whose signatures
# count, who may ask, and how to tell the machine is whole after a switch.
# nixos.nix and darwin.nix add what differs between them and run it as
# root. src/lib.rs says what it does with an ask. Long because it's one
# set of options and the one config file they're written to, which the
# daemon reads whole and refuses on a key it doesn't know, so each option
# and the line it writes stay together.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.update-to-main;
  inherit (lib) mkOption types;

  # Whose signatures on a main's head let it be built: the machine's own
  # repository's, or a followed input's.
  signers = {
    ssh = mkOption {
      type = types.listOf types.singleLineStr;
      default = [ ];
      description = ''
        SSH signers whose signature on main's head lets it be built, as
        lines of git's allowed-signers file: a principal, then the key.
      '';
      example = [ ''someone namespaces="git" ssh-ed25519 AAAA...'' ];
    };
    openpgp = mkOption {
      type = types.listOf types.path;
      default = [ ];
      description = ''
        OpenPGP public keys, each an armoured file, whose signature on
        main's head lets it be built, such as the key a forge signs its
        merges with.
      '';
    };
  };
  signersFor = given: {
    ssh =
      if given.ssh == [ ] then
        null
      else
        pkgs.writeText "update-to-main-signers" (lib.concatLines given.ssh);
    inherit (given) openpgp;
  };
in
{
  options.jitsusama.update-to-main = {
    repository = mkOption {
      type = types.str;
      description = "The repository the machine follows, as git fetches it.";
      example = "https://github.com/someone/machines";
    };
    branch = mkOption {
      type = types.str;
      default = "main";
      description = "The branch whose head the machine runs.";
    };
    output = mkOption {
      type = types.str;
      description = "The flake attribute of the machine's system in that repository.";
      example = "nixosConfigurations.laptop.config.system.build.toplevel";
    };
    inherit signers;
    follows = mkOption {
      type = types.attrsOf (
        types.submodule {
          options = {
            repository = mkOption {
              type = types.str;
              description = "The input's own repository, as git fetches it.";
            };
            branch = mkOption {
              type = types.str;
              default = "main";
              description = "The branch whose head the input follows.";
            };
            inherit signers;
            asked = mkOption {
              type = types.bool;
              default = false;
              description = ''
                Whether the input never follows its own main, moving only
                when an ask names a commit of it or as its lock moves,
                and staying there while it is ahead of its pin: for an
                input whose every move restarts something people are told
                of first. A merge to a followed parent that bumps its pin
                still moves it.
              '';
            };
          };
        }
      );
      default = { };
      description = ''
        The flake's inputs, by their names in it, that follow their own
        repository's main rather than where the flake's lock pins them:
        each built at its main once one of its signers signed it and it
        descends from the lock's commit and from what the machine last
        followed. Main counts as moved when any of them moved, save one
        moved only when asked. An input of an input is named by its path,
        as `"core/mycelium"`, and its pin is read from the lock of the
        nearest input above it that is followed.
      '';
    };
    elsewhere = mkOption {
      type = types.bool;
      default = false;
      description = ''
        Whether the machine builds only the light pieces of its system
        itself, those nixpkgs marks to build where they're asked for,
        leaving every other to `builders` and failing rather than building
        one here when none takes it, unless `here` lets it.
      '';
    };
    builders = mkOption {
      type = types.nullOr types.str;
      default = null;
      example = "@/run/builders-for-anything";
      description = ''
        The builders the pieces built elsewhere go to, as Nix's `builders`
        setting takes them; none for the Nix daemon's own. A builder takes
        only pieces that ask for what it must have, so one kept for big
        builds leaves the rest to `here`.
      '';
    };
    here = mkOption {
      type = types.nullOr (
        types.submodule {
          options = {
            maxJobs = mkOption {
              type = types.ints.positive;
              default = 1;
              description = "How many pieces build here at once.";
            };
            cores = mkOption {
              type = types.ints.positive;
              default = 4;
              description = "How many cores each may use.";
            };
            busyAt = mkOption {
              type = types.numbers.positive;
              default = 15;
              description = ''
                The share of the last minute, in percent, that some runnable
                task waited for a CPU, at or above which they wait: the
                update fails and the machine stays as it is. Where that
                can't be read, as on a Mac, they always wait.
              '';
            };
            belowLoad = mkOption {
              type = types.nullOr types.numbers.positive;
              default = null;
              description = ''
                Read no longer: `busyAt` gates on CPU pressure instead of the
                load average, which with many sessions open stayed over any
                useful bound. Taken away once no machine sets it.
              '';
            };
          };
        }
      );
      default = null;
      example = {
        busyAt = 15;
      };
      description = ''
        When set, pieces built elsewhere that their builders don't build,
        because none takes them or none answers, are built here instead,
        small and only while the machine is quiet, rather than the update
        failing. Kept pieces built here go to no builder at all; the rest
        still go to theirs when they can.
      '';
    };
    kept = {
      names = mkOption {
        type = types.listOf types.str;
        default = [ ];
        example = [ "secret-tool*" ];
        description = ''
          Pieces of the system, built elsewhere, that go only to `builders`
          and never to the Nix daemon's own, by patterns over each piece's
          derivation name or its `pname`, where `*` stands for any run of
          characters. Every piece built from one is kept too, since it
          would carry that one to whichever builder took it.
        '';
      };
      builders = mkOption {
        type = types.nullOr types.str;
        default = null;
        example = "@/run/kept-builders";
        description = ''
          The builders the kept pieces go to, as Nix's `builders` setting
          takes them. None builds none of them, so an update needing a kept
          piece fails and the machine stays as it is.
        '';
      };
    };
    batches = mkOption {
      type = types.nullOr (
        types.submodule {
          options = {
            pieces = mkOption {
              type = types.ints.positive;
              default = 100;
              description = "How many pieces one build is given at most.";
            };
            roomMiB = mkOption {
              type = types.ints.positive;
              default = 6144;
              description = ''
                How much memory available and swap free together, in MiB,
                Linux has to say there is before a batch, or the build
                after them, starts.
              '';
            };
            within = mkOption {
              type = types.ints.positive;
              default = 1800;
              description = ''
                How many seconds an update waits for that room before it
                fails, leaving the machine as it is.
              '';
            };
          };
        }
      );
      default = null;
      example = { };
      description = ''
        When set, a system built here, on NixOS, that needs more pieces
        built than a batch holds is built a batch at a time, the pieces
        built from none of the others first, each batch once the machine
        has the room for it. The Nix daemon's worker serving one build
        grows with what it's given, so a small machine's one big build can
        run out of memory where its batches don't. Building `elsewhere`, what
        isn't light goes to the builders a batch at a time, with no wait for
        room, and what's left builds here in batches after.
      '';
    };
    refuseWhile = mkOption {
      type = types.listOf (
        types.submodule {
          options = {
            command = mkOption {
              type = types.nonEmptyListOf types.str;
              description = ''
                Run as root, it succeeds while the machine is busy and exits 1
                while it isn't, within 30 seconds. Anything else counts as
                busy, since it couldn't tell.
              '';
            };
            why = mkOption {
              type = types.str;
              example = "a call is on";
              description = "What the machine is busy with, as the refusal says it.";
            };
            followerWaits = mkOption {
              type = types.bool;
              default = false;
              description = ''
                Whether it refuses nothing, and only a switch the follower
                asked for waits on it once built, for an hour at most, or
                the longest followerWaitsAtMost when that's longer, such
                as someone at the machine: that's no reason to refuse an ask
                they made themselves, nor to build nothing ahead.
              '';
            };
            followerWaitsAtMost = mkOption {
              type = types.nullOr types.ints.positive;
              default = null;
              example = 2700;
              description = ''
                How many seconds at most a switch the follower asked for
                waits on it, after which it holds the switch no longer,
                though what else the follower waits on still does. With
                none, it waits the whole hour, or as long as the longest
                another check sets. A switch a person asked for
                waits on it as long, when every ask waits on it.
              '';
            };
            everyAskWaits = mkOption {
              type = types.bool;
              default = false;
              description = ''
                Whether a switch a person asked for waits on it too, as one
                the follower asked for does, when the follower waits on it,
                such as the launcher being typed into: a person's ask is no
                reason to restart what someone is typing into.
              '';
            };
            refusesTheAskAlone = mkOption {
              type = types.bool;
              default = false;
              description = ''
                Whether it refuses only an ask the follower alone made,
                before anything is fetched, and never the switch of what
                that ask built, such as a load too high to build in: by then
                the load is the build's own. A person's ask builds anyway,
                as theirs to make.
              '';
            };
            refusesAtMost = mkOption {
              type = types.nullOr types.ints.positive;
              default = null;
              example = 7200;
              description = ''
                How many seconds at most it refuses asks in a row, after
                which one goes ahead, saying so in the log, and the count
                starts again. With none, it refuses for as long as it says
                busy, though a command that can never tell then refuses the
                very update that would mend it. It needs refusesTheAskAlone,
                since any other would refuse the switch of the ask it let
                through. Refusals more than half an hour apart are two
                stretches, each counted from its own start.
              '';
            };
            saysWhy = mkOption {
              type = types.bool;
              default = false;
              description = ''
                Whether the last line it says on standard error while busy
                says why, such as the readings a Mac's memory was judged
                by, so a refusal ends with it. Another's is left out, since
                a caution said beside, as a call check's that a peer went
                unheard, is no reason it's busy. What a check that can't
                tell says is kept either way.
              '';
            };
          };
        }
      );
      default = [ ];
      description = ''
        What the machine may be busy with when an update mustn't start or
        switch, such as a call a switch would cut. Each is asked before the
        update starts and, unless it refuses the ask alone, again before it
        switches; while one is busy the ask is refused, and what was built
        stays for the next one.
      '';
    };
    holdAccountRestarts = mkOption {
      type = types.attrsOf (types.listOf types.str);
      default = { };
      example = {
        joel = [ "sessions-kitty.service" ];
      };
      description = ''
        Units of an account's own systemd, by the account, that a switch
        mustn't restart through home-manager until an asker grants it, as
        holdRestarts' daemons wait, such as one a person's windows run
        under. A unit sd-switch keeps isn't restarted, so it needs no
        grant: one whose new [Unit] section, drop-ins included, says
        `X-SwitchMethod=keep-old`, or names no method and says
        `X-RestartIfChanged=false` without `X-ReloadIfChanged=true`, and
        doesn't refuse a manual start. The running unit stays as it was
        until it next starts. Such a unit, as the example is while it keeps
        old, is held only once it stops saying so. NixOS only.
      '';
    };
    holdChanges = mkOption {
      type = types.listOf types.str;
      default = [ ];
      example = [ "kernel" ];
      description = ''
        Paths in the system whose changing waits for an asker's grant, as
        holdRestarts' daemons do, such as `kernel` on NixOS for a machine
        whose kernel should change only with someone there.
      '';
    };
    holdRestarts = mkOption {
      type = types.listOf types.str;
      default = [ ];
      example = [ "nix-daemon.service" ];
      description = ''
        Daemons a switch mustn't restart until an asker grants it, having
        held the machine's other work first: systemd units on NixOS. A
        switch that would restart one is refused, what was built stays for
        the next ask, and an asker grants the next switch by making
        `/run/update-to-main-hold/given`, which that switch takes away.
      '';
    };
    hosted = mkOption {
      type = types.nullOr (
        types.submodule (
          { config, ... }:
          {
            options = {
              user = mkOption {
                type = types.str;
                description = ''
                  The account whose logins reach the host and the flake's
                  private inputs, and whose checkout holds the repository's
                  objects.
                '';
              };
              checkout = mkOption {
                type = types.str;
                description = ''
                  That account's checkout of the repository. Root reads its
                  objects, which git checks against the commit the host
                  names, and none of its configuration.
                '';
              };
              directory = mkOption {
                type = types.str;
                default = "";
                description = "The folder in the repository the flake is in, empty for its top.";
              };
              token = mkOption {
                type = types.nonEmptyListOf types.str;
                description = ''
                  A command, run as the account in its checkout, that prints a
                  short-lived token the host takes as a bearer.
                '';
              };
              changed = mkOption {
                type = types.nullOr (types.nonEmptyListOf types.str);
                default = null;
                description = ''
                  A command, run as the account in its checkout, that prints
                  the newest commit on main that changed the folder. When
                  main's head isn't in the checkout but that commit is, and
                  its folder is the one last built, the ask fetches and
                  builds nothing. The account's word only spares a fetch:
                  what's built is always a commit the host named. When it
                  fails, or names a commit the checkout lacks, main is
                  fetched as it would be without it.
                '';
              };
              api = mkOption {
                type = types.nullOr types.str;
                default = null;
                example = "https://github.example.com/api/v3/repos/owner/repo";
                description = ''
                  The host's REST API for the repository, which root asks
                  with the token for the folder's trees and blobs at main's
                  head, each checked against the id the tree above it
                  names, so main needn't be fetched into the checkout: a
                  fetch that moves a large repository's main checks the
                  new head's whole tree is there, which took minutes. Only
                  the commit's tree, and whether main descends from what
                  the machine runs, are the host's word, as main's head
                  is. When the API fails, main is fetched.
                '';
              };
              mayFetch = mkOption {
                type = types.nullOr (types.nonEmptyListOf types.str);
                default = null;
                example = [
                  "sh"
                  "-c"
                  "h=$(date +%H); [ \"$h\" -ge 2 ] && [ \"$h\" -lt 7 ]"
                ];
                description = ''
                  A command, run as the account in its checkout, that
                  succeeds when main may be fetched into the checkout now:
                  a fetch that moves a large repository's main can take
                  minutes and gigabytes. When it fails, a head the checkout
                  lacks and the API couldn't read is left for a later ask,
                  and the machine takes `fetched`'s commit or stays where it
                  is, with only its followed inputs moved on. When null,
                  main is fetched whenever it's needed.
                '';
              };
              fetched = mkOption {
                type = types.nullOr (types.nonEmptyListOf types.str);
                default = null;
                example = [
                  "git"
                  "rev-parse"
                  "refs/prefetch/remotes/origin/main"
                ];
                description = ''
                  A command, run as the account in its checkout, that
                  prints a commit of main the checkout already holds, such
                  as a ref another fetch keeps. While main mayn't be
                  fetched, the machine takes it when the host says main
                  holds it and it descends from what the machine last
                  switched to, so the account's word can at most keep the
                  machine behind main's head. It's taken only while the
                  host's API answers: on a day the API is down, the machine
                  stays where it is and only what it follows moves on.
                '';
              };
              path = mkOption {
                type = types.listOf types.str;
                default = [
                  "/etc/profiles/per-user/${config.user}/bin"
                  "/run/current-system/sw/bin"
                  "/usr/bin"
                  "/bin"
                ];
                description = "The folders the account's commands find their programs in.";
              };
              inputs = mkOption {
                type = types.listOf types.str;
                default = [ ];
                description = ''
                  The flake's inputs only the account can fetch, which it
                  fetches by their locks before each build, so root finds
                  them in the store at the hashes the locks name. On a Mac
                  they're fetched in the account's login session while one
                  is open, since the keychain its logins are kept in answers
                  nothing else.
                '';
              };
            };
          }
        )
      );
      default = null;
      description = ''
        When set, main's head is the commit the repository's host names,
        asked over TLS with the account's token, rather than one a signature
        vouches for: for a host whose merges aren't signed. The machine then
        trusts the host, and takes no signers.
      '';
    };
    askers = mkOption {
      type = types.listOf types.str;
      default = [ ];
      description = ''
        The accounts that may ask for an update, through the socket only
        their group writes. An agent asks as one of them, through the node.
      '';
    };
    follower = mkOption {
      type = types.nullOr types.str;
      default = null;
      example = "someone";
      description = ''
        The account, one of the askers, whose service (a launchd agent on
        a Mac) asks for an update whenever main or a followed input moves,
        and at least every ten minutes; none to ask only when someone does.
      '';
    };
    followerTells = mkOption {
      type = types.nullOr (types.nonEmptyListOf types.str);
      default = null;
      description = ''
        The command the follower runs, as its account, to tell its person
        the machine can't update: once for heads that fail, for a refusal
        only a person's ask gets past, never for being busy, and for a
        pause once it's a day old and the machine hasn't switched for a
        day, whoever asked for the switch, or at once when the file
        keeping what's held can't be read, then again each week it stands
        so and afresh after an update the follower asked for goes
        through, the pause told being kept for a follower started again
        once this command gave its notice; and once, when for an hour
        every system built elsewhere was refused for itself and none was
        taken, a notice opening "this machine has taken no system built
        elsewhere for". Why is given after its own arguments, and is to
        name no command, no file to make and no way to ask: a daemon's
        why stops where it turns to what its asker does next or to a
        line of Nix's, and leaves out any command it names, which the
        follower's log keeps. NixOS sends a desktop notice, a Mac its
        own; none to only log it.
      '';
    };
    trustedBuilders = mkOption {
      # An ed25519 public key, as Nix writes one, so a mistyped key fails
      # here rather than refusing every ask as an unsigned system would.
      type = types.listOf (types.strMatching "[^:[:space:]]+:[A-Za-z0-9+/]{43}=");
      default = [ ];
      example = [ "systems-1:6Ux3vGtMbb0Kc+/Lp5Vb0Q2uQfPBRp1aDhGcPI9lPvw=" ];
      description = ''
        Public keys, as Nix writes them (name:base64), a verified
        signature by one of which on a system built elsewhere lets
        `update-to-main ask --at self=COMMIT --at system=PATH` switch to
        it without evaluating or building anything here. That
        the system is this machine's main is the key holder's word, so
        name only a key made for this door and this one machine, that
        signs nothing but systems its holder built from this machine's
        main: never a builder daemon's key, which signs every path it
        builds for anyone who asks, nor one the machine takes paths by.
        Only the system's own path is verified against these keys; what
        it refers to is trusted as the store trusts it. The system must
        also name this machine in its etc/hostname and, in files
        built-from and built-with at its top, the commits of main and of
        the followed inputs it was built from, newer than what the
        machine runs (docs/machines.md). None to build every system here.
      '';
    };
    builtElsewhere = mkOption {
      type = types.nullOr (types.nonEmptyListOf types.str);
      default = null;
      example = [
        "/run/current-system/sw/bin/door-build"
        "--door"
        "door-room"
      ];
      description = ''
        The command the follower runs, as its account, at heads it would
        ask at, each given as NAME=COMMIT after its own arguments (main as
        `self`). It brings into the store a system built elsewhere at those
        heads and signed by one of `trustedBuilders`, and prints its store
        path, or prints nothing while none is built there yet. It may
        print one built at older heads, which the follower asks for at the
        heads its built-from and built-with say, and at the newer heads
        again after; one it already runs it doesn't ask for, and one whose
        ask behind them failed or was refused waits by its path as one at
        the heads waits at them. The daemon judges such a system as any:
        one older than what runs is refused, never taken, so how far
        behind main is acceptable is the command's to say. A follower from
        before this asks for it at the newer heads and is refused, so the
        command prints one only once the machine runs this follower. Set, the
        follower asks only for a system the command names and never has one
        built here; a command that fails asks nothing at those heads, and
        says why. The follower waits on it, so after fifteen minutes it is
        sent SIGTERM, then SIGKILL five seconds on, with all it started;
        what it leaves running once it ends is ended the same way. So the
        command must be safe to end at any moment, and a copy cut short is
        taken up at the next look only where it resumes path by path. A
        system the daemon refuses is held back at those heads for five
        minutes, with the command not run meanwhile. Its environment's
        UPDATE_TO_MAIN_LOOK says `ask` when the follower asks at once for
        what it names, and `ahead` while the spacing after a switch holds
        the ask: ahead, once it has the system built and signed elsewhere,
        it may print `held` rather than its path, bringing it in only at
        the ask, so a system a newer one overtakes is never copied; that
        counts the heads as had ahead, said once, and the command isn't
        run again at them until the ask. Printing nothing still says none
        is built yet, so it's run again at the next look, ahead or at the
        ask; `held` at the ask names nothing, and nothing is asked, though
        the follower counts each such look whose last line on the error
        stream names a check it waits on a while at most, from the first
        of a stretch to the last, and its next ask names that many seconds
        as `held`, which root counts toward each such check's longest
        wait. Only
        `ahead` may hold a copy back: none, or
        any other word, is the ask, since a follower from before this sets
        none and a command run by hand hears none. None to have the
        follower's asks built as any other.
      '';
    };
    health = mkOption {
      type = types.listOf (types.nonEmptyListOf types.str);
      description = ''
        Commands that each have to succeed after a live switch, or the
        machine goes back to the system it left. The Nix daemon answering
        is always one.
      '';
    };
    healthWithin = mkOption {
      type = types.ints.positive;
      default = 120;
      description = "How many seconds the health commands have to succeed.";
    };
    bootCheck = mkOption {
      type = types.nullOr (types.nonEmptyListOf types.str);
      default = null;
      description = ''
        On NixOS, a command that has to pass, given the new system's path
        after its own arguments, before a system whose kernel, initrd or
        kernel parameters differ from the booted one's becomes what the
        machine boots, such as one that boots it in a VM and unlocks its
        disk. Until then the new system runs and the machine boots what it
        did, and a failure is said in the update's ending. Going back to
        such a system, from a later switch that made itself the boot
        default and failed, makes the boot default again the one
        update-to-main last left, unless the profile moved since by some
        other hand. None to make it the boot default at once. It is told what the system was built
        from in its environment: UPDATE_TO_MAIN_COMMIT, main's commit;
        UPDATE_TO_MAIN_FLAKE, the flake reference without its output,
        root's copy locked at the commit, or on a hosted machine a path:
        folder holding it that the next update replaces (an update that
        can't unpack it again fails rather than run the check); and
        UPDATE_TO_MAIN_OVERRIDES, the override-input words for the
        followed inputs, a line each, to pass to any build of it. Its PATH
        is root's git, then update-to-main's own, whose
        /run/current-system is by then the system being checked; a nix it
        runs passes its own experimental features.
      '';
    };
    batteryFloor = mkOption {
      type = types.ints.between 0 100;
      default = 20;
      description = "Below this charge, on battery, an update isn't started.";
    };

    # What nixos.nix and darwin.nix fill in, and what they read back.
    system = mkOption {
      type = types.attrs;
      internal = true;
      description = "The config's fields particular to the machine's system.";
    };
    package = mkOption {
      type = types.package;
      readOnly = true;
      internal = true;
      default = pkgs.callPackage ./package.nix { };
    };
    planWith = mkOption {
      type = types.attrs;
      readOnly = true;
      internal = true;
      description = ''
        The part of the config a build is planned by, where its pieces build,
        which update-to-main reads from the commit it builds rather than from
        the system it replaces, so a commit that moves its builders is built
        the way it says.
      '';
    };
    configFile = mkOption {
      type = types.path;
      readOnly = true;
      internal = true;
      description = "The config update-to-main serves by.";
    };
  };

  config = {
    warnings = lib.optional (cfg.here != null && cfg.here.belowLoad != null) ''
      jitsusama.update-to-main.here.belowLoad is read no longer; here.busyAt
      gates on CPU pressure instead, so drop it.
    '';
    assertions = [
      {
        assertion = cfg.follower == null || lib.elem cfg.follower cfg.askers;
        message = "jitsusama.update-to-main.follower has to be one of its askers.";
      }
      {
        assertion = cfg.builtElsewhere == null || (cfg.follower != null && cfg.trustedBuilders != [ ]);
        message = "jitsusama.update-to-main.builtElsewhere is the follower's, and its systems need a trustedBuilders key.";
      }
      {
        assertion = cfg.hosted == null || (cfg.signers.ssh == [ ] && cfg.signers.openpgp == [ ]);
        message = "jitsusama.update-to-main.hosted trusts the host, so it takes no signers.";
      }
      {
        assertion = cfg.kept.names == [ ] || cfg.elsewhere;
        message = "jitsusama.update-to-main.kept needs elsewhere, or kept pieces build here.";
      }
      {
        assertion =
          cfg.holdRestarts ++ cfg.holdChanges == [ ] && cfg.holdAccountRestarts == { }
          || cfg.system ? hold_given;
        message = "jitsusama.update-to-main's holds are for NixOS, where an asker can grant one.";
      }
      {
        assertion = !(cfg.follows ? system);
        message = "jitsusama.update-to-main.follows can't name an input system: an ask names a built system by it.";
      }
      {
        assertion = (cfg.builders == null && cfg.here == null) || cfg.elsewhere;
        message = "jitsusama.update-to-main.builders and here are for building elsewhere.";
      }
      {
        assertion = lib.all (busy: busy.refusesAtMost == null || busy.refusesTheAskAlone) cfg.refuseWhile;
        message = "jitsusama.update-to-main.refuseWhile's refusesAtMost needs refusesTheAskAlone.";
      }
      {
        assertion = lib.all (busy: !(busy.followerWaits && busy.refusesTheAskAlone)) cfg.refuseWhile;
        message = "jitsusama.update-to-main.refuseWhile's refusesTheAskAlone refuses nothing with followerWaits, which never refuses.";
      }
      {
        assertion = cfg.batches == null || cfg.system.kind == "nixos";
        message = "jitsusama.update-to-main.batches are for NixOS, whose memory Linux reports.";
      }
    ]
    ++ lib.mapAttrsToList (name: follow: {
      assertion = follow.signers.ssh != [ ] || follow.signers.openpgp != [ ];
      message = "jitsusama.update-to-main.follows.${name} needs a signer, or nothing it follows is built.";
    }) cfg.follows;
    jitsusama.update-to-main = {
      health = lib.mkBefore [
        [
          cfg.system.tools.nix
          "--extra-experimental-features"
          "nix-command"
          "store"
          "info"
          # The daemon itself, which root would otherwise go round.
          "--store"
          "daemon"
        ]
      ];
      planWith = {
        inherit (cfg) elsewhere builders;
        kept = { inherit (cfg.kept) names builders; };
        here =
          if cfg.here == null then
            null
          else
            {
              max_jobs = cfg.here.maxJobs;
              inherit (cfg.here) cores;
              busy_at = cfg.here.busyAt;
            };
        batches =
          if cfg.batches == null then
            null
          else
            {
              inherit (cfg.batches) pieces within;
              room_mib = cfg.batches.roomMiB;
            };
      };
      configFile = pkgs.writeText "update-to-main.json" (
        builtins.toJSON (
          # Named one by one, not the whole of planWith, so a field a later
          # change adds at its top never reaches a config older binaries
          # refuse. One added inside kept, here or batches does, and an older
          # binary then plans by the installed settings, saying so.
          {
            inherit (cfg.planWith)
              elsewhere
              builders
              kept
              here
              batches
              ;
          }
          // {
            inherit (cfg)
              repository
              branch
              output
              health
              ;
            health_within = cfg.healthWithin;
            boot_check = cfg.bootCheck;
            battery_floor = cfg.batteryFloor;
            group = "update-ask";
            signers = signersFor cfg.signers;
            follows = lib.mapAttrs (_: follow: {
              inherit (follow) repository branch asked;
              signers = signersFor follow.signers;
            }) cfg.follows;
            inherit (cfg) hosted;
            refuse_while = map (busy: {
              inherit (busy) command why;
              follower_waits = busy.followerWaits;
              follower_waits_at_most = busy.followerWaitsAtMost;
              every_ask_waits = busy.everyAskWaits;
              refuses_the_ask_alone = busy.refusesTheAskAlone;
              refuses_at_most = busy.refusesAtMost;
              says = if busy.saysWhy then "why" else "beside";
            }) cfg.refuseWhile;
            follower_tells = cfg.followerTells;
            holds =
              if cfg.holdRestarts ++ cfg.holdChanges == [ ] && cfg.holdAccountRestarts == { } then
                null
              else
                {
                  units = cfg.holdRestarts;
                  paths = cfg.holdChanges;
                  account_units = cfg.holdAccountRestarts;
                  given = cfg.system.hold_given;
                };
            # The running system's path, so once it has switched the newest
            # update-to-main serves.
            program = "/run/current-system/sw/bin/update-to-main";
            tools = {
              git = lib.getExe pkgs.git;
              gpg = lib.getExe' pkgs.gnupg "gpg";
              ssh_keygen = lib.getExe' pkgs.openssh "ssh-keygen";
              tar = lib.getExe pkgs.gnutar;
              curl = lib.getExe pkgs.curl;
            }
            // cfg.system.tools;
          }
          # Only when named, so a binary from before it never meets it.
          // lib.optionalAttrs (cfg.trustedBuilders != [ ]) {
            trusted_builders = cfg.trustedBuilders;
          }
          // lib.optionalAttrs (cfg.builtElsewhere != null) {
            built_elsewhere = cfg.builtElsewhere;
          }
          // removeAttrs cfg.system [
            "tools"
            "hold_given"
          ]
        )
      );
    };

    environment.systemPackages = [ cfg.package ];
    environment.etc."update-to-main/config.json".source = cfg.configFile;
  };
}
