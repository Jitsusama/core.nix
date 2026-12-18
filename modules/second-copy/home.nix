# second-copy keeps a sealed copy of what lives on one machine alone on
# another machine of its person's, its keeper: the folders at the top of
# the home, and whatever else the account names, as one stream of tar,
# zstd and age that is never written on the machine copied. Nothing of it
# goes anywhere but the keeper. The keeper fetches: it asks the machine
# copied over ssh, by a key of its own that the machine's sshd pins to the
# one command that answers, so neither has a shell on the other, and a
# keeper nothing may sign in to still keeps the copy (second-copy.sh says
# how an ask is answered, second-copy-keep.sh how the keeper goes). The
# machine copied names its keeper and who can open a copy:
#
#   jitsusama.second-copy = {
#     machine = "<this machine>";
#     keptBy = {
#       machine = "<the keeper>";
#       key = "ssh-ed25519 AAAA...";
#     };
#     recipients = [ "age1tag1..." "age1fido2-hmac1..." ];
#     sign = { key = "..."; signer = "..."; };
#   };
#
# and its system lays `keptBy.line`, the keeper's key pinned to the
# answer, among the keys its sshd takes for the account. The keeper names
# the machine, how ssh reaches it and the key it signs with:
#
#   jitsusama.second-copy.keeps.<the machine> = {
#     from = "<the machine, as ssh reaches it>";
#     hostKey = "ssh-ed25519 AAAA...";
#     signer = "...";
#   };
#
# With neither, nothing runs. The keeper can open a copy only where one
# of the recipients' keys is its own, so leave its key out and it holds
# what it can't read. It could still lay a copy of its own making beside
# the true ones, sealed to the same public recipients, which a restore
# after the machine is lost would unpack as that machine's: the machine
# signs each copy's name and sum, the keeper takes none whose signature
# is wrong, and neither does a restore.
#
# The keeper asks each hour, and a copy is made only where the newest is
# a day old, so a laptop that sleeps costs the copy its age and nothing
# else; one `staleDays` old fails the unit on the machine copied, where
# what the keeper says it holds is set against the machine's own list at
# every ask. A full copy each `fullEveryDays`, and between them a
# differential against it, which holds all that moved since that full.
# The keeper holds one full and the newest differential, removes an older
# copy only once the machine counts a newer one whose sum the keeper read
# for itself, and takes nothing that would put its folder past `most`.
#
# No command of it is on the path. On the machine copied,
# `systemctl --user cat second-copy` names the program and its settings,
# and with them:
#
#   <program> status <settings>
#   <program> restore <settings> Documents/a-file /tmp/read-back
#
# A restore there is read when the keeper next asks, since the machine
# dials nothing. With the machine lost, a copy is opened on any machine
# holding one of the recipients' keys, as HOW-TO-OPEN.txt beside the
# copies says.
#
# The machine copied is Linux, where an answer is made in a unit of
# systemd's; the keeper is a launchd agent on a Mac and a timer on Linux.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.second-copy;
  inherit (pkgs.stdenv.hostPlatform) isDarwin isLinux;
  package = pkgs.callPackage ./package.nix { };
  keeper = pkgs.callPackage ./package.nix { program = "second-copy-keep"; };
  gibibyte = 1024 * 1024 * 1024;
  home = config.home.homeDirectory;
  fromHome = path: if lib.hasPrefix "/" path then path else "${home}/${path}";
  copied = cfg.keptBy.key != null && isLinux;
  settings = pkgs.writeText "second-copy.json" (
    builtins.toJSON {
      inherit home;
      state = "${config.xdg.stateHome}/second-copy";
      keeper = cfg.keptBy.machine;
      inherit (cfg)
        machine
        roots
        plain
        leaveOut
        without
        recipients
        identities
        fullMost
        rootMost
        writesMost
        everyHours
        fullEveryDays
        staleDays
        fetchesMost
        rate
        sign
        ;
      bounds = lib.mapAttrsToList (name: value: "--property=${name}=${value}") cfg.bounds;
      standDownWhile =
        lib.optional cfg.standsDownForCalls [ (lib.getExe (pkgs.callPackage ../calls/package.nix { })) ]
        ++ cfg.standDownWhile;
      # Off the charger a copy waits, until the newest is past the hours
      # named: the list of what is kept is written as each copy is
      # counted, so its age is the newest copy's.
      startOnlyWhile = lib.optional (cfg.restsOffChargerHours != null) [
        (lib.getExe (pkgs.callPackage ../rests-on-battery/package.nix { }))
        "second-copy"
        (toString (cfg.restsOffChargerHours * 3600))
        "--ran"
        "${config.xdg.stateHome}/second-copy/kept.jsonl"
      ];
    }
  );
  keeps = lib.mapAttrs (
    machine: keep:
    pkgs.writeText "second-copy-keeps-${machine}.json" (
      builtins.toJSON {
        inherit machine;
        inherit (keep) from most signer;
        folder = fromHome (
          if keep.folder != null then keep.folder else ".local/state/second-copy/${machine}"
        );
        key = fromHome (if keep.key != null then keep.key else ".ssh/second-copy-${machine}");
        # The one host key the machine is taken by, so the keeper asks it
        # or nothing.
        ssh = keep.ssh ++ [
          "-o"
          "UserKnownHostsFile=${pkgs.writeText "second-copy-${machine}-host-key" "${keep.from} ${keep.hostKey}\n"}"
          "-o"
          "GlobalKnownHostsFile=/dev/null"
          "-o"
          "StrictHostKeyChecking=yes"
        ];
      }
    )
  ) cfg.keeps;
  plainName = lib.types.strMatching "[A-Za-z0-9._-]+";
  publicKey = lib.types.strMatching "[a-z0-9@.-]+ [A-Za-z0-9+/=]+( [A-Za-z0-9@. -]+)?";
  # What a machine that sent its copies over ssh said, read by nothing
  # since the keeper fetches; each goes once no machine says it.
  retired =
    type:
    lib.mkOption {
      type = lib.types.nullOr type;
      default = null;
      visible = false;
    };
in
{
  options.jitsusama.second-copy = {
    machine = lib.mkOption {
      description = "This machine's name, which each copy's name opens with.";
      type = plainName;
    };
    keptBy = {
      machine = lib.mkOption {
        description = "The machine that keeps the copies, one of the person's own, as it is said of.";
        type = lib.types.nullOr plainName;
        default = null;
      };
      key = lib.mkOption {
        description = ''
          The public key the keeper asks with, which opens nothing here but
          the answer to its asks. Left out, nothing is copied.
        '';
        type = lib.types.nullOr publicKey;
        default = null;
      };
      line = lib.mkOption {
        description = ''
          The line this machine's sshd takes the keeper's key by, pinned to
          the answer and to no shell, for the system to lay among the
          account's keys; null where no keeper is named.
        '';
        type = lib.types.nullOr lib.types.str;
        readOnly = true;
      };
    };
    roots = lib.mkOption {
      description = "Folders and files to copy, from the home down, beside the plain ones.";
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [
        ".ssh"
        ".gnupg"
      ];
    };
    plain = lib.mkOption {
      description = ''
        Whether every folder and file at the top of the home whose name
        opens with no dot is copied too, by that rule and not by name, so no
        name of the person's is written in a repository.
      '';
      type = lib.types.bool;
      default = true;
    };
    leaveOut = lib.mkOption {
      description = "Names at the top of the home the plain rule passes by, as checkouts a remote holds.";
      type = lib.types.listOf lib.types.str;
      default = [ ];
    };
    without = lib.mkOption {
      description = ''
        What is left out beneath a root, as tar's patterns from the home
        down: what a program fetches or makes again.
      '';
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [ ".config/google-chrome/*/Cache" ];
    };
    recipients = lib.mkOption {
      description = ''
        Who can open a copy: age recipients, a plugin's such as a TPM's
        age1tag1 or a YubiKey's age1fido2-hmac1 among them.
      '';
      type = lib.types.listOf lib.types.str;
      default = [ ];
    };
    identities = lib.mkOption {
      description = "The age identity files a restore here opens a copy with; a missing one is passed by.";
      type = lib.types.listOf lib.types.str;
      default = [ ];
    };
    sign = lib.mkOption {
      description = ''
        The ssh key this machine signs each copy's name and sum with: `key`
        is its file, the public half where an agent holds the private one,
        `agent` that agent's socket, a path or a name in the account's
        runtime folder, and `signer` its public half, kind and key, as the
        keeper and a restore check it.
      '';
      type = lib.types.nullOr (
        lib.types.submodule {
          options = {
            key = lib.mkOption { type = lib.types.str; };
            agent = lib.mkOption {
              type = lib.types.nullOr lib.types.str;
              default = null;
            };
            signer = lib.mkOption { type = lib.types.str; };
          };
        }
      );
      default = null;
    };
    fullMost = lib.mkOption {
      description = ''
        The most bytes the roots may hold for a copy to be made. A quarter
        of the keeper's `most` leaves room for a full, its differential and
        the copy that replaces either, each of which can be as large as a
        full.
      '';
      type = lib.types.ints.positive;
      default = 2 * gibibyte;
    };
    rootMost = lib.mkOption {
      description = "The most bytes one root may hold; one past it is left out, and status names it.";
      type = lib.types.ints.positive;
      default = gibibyte;
    };
    writesMost = lib.mkOption {
      description = "The bytes a copy's making may write to this machine's drive before it stops itself.";
      type = lib.types.ints.positive;
      default = 256 * 1024 * 1024;
    };
    everyHours = lib.mkOption {
      description = "How old the newest copy is before another is made.";
      type = lib.types.ints.positive;
      default = 24;
    };
    fullEveryDays = lib.mkOption {
      description = "How old the full copy is before a new full replaces it.";
      type = lib.types.ints.positive;
      default = 30;
    };
    staleDays = lib.mkOption {
      description = "How old the newest copy may grow, the keeper fetching none, before the unit fails.";
      type = lib.types.ints.positive;
      default = 7;
    };
    fetchesMost = lib.mkOption {
      description = ''
        The most copies begun in a day, whoever holds the keeper's key
        asking: each reads every root, and one the keeper didn't keep is
        made anew at its next ask.
      '';
      type = lib.types.ints.positive;
      default = 4;
    };
    rate = lib.mkOption {
      description = "The most bytes a second a copy is sent at, or null for as fast as the line takes.";
      type = lib.types.nullOr lib.types.ints.positive;
      default = null;
    };
    bounds = lib.mkOption {
      description = ''
        What the unit an ask is answered in is held to, as systemd's
        properties. Batch work, so the person's apps come first: one core
        at most, the disk's idle class, and the pages its reading fills
        held to its own group, where the kernel takes them back from it
        before it takes anyone else's.
      '';
      type = lib.types.attrsOf lib.types.str;
      default = {
        Slice = "background.slice";
        Nice = "19";
        IOSchedulingClass = "idle";
        CPUQuota = "100%";
        CPUWeight = "50";
        MemoryHigh = "2G";
        MemoryMax = "3G";
        RuntimeMaxSec = "2h";
      };
    };
    standsDownForCalls = lib.mkOption {
      description = ''
        Whether no copy is made while a call is on, on this machine or
        another of the person's, as the calls module says: a copy shares
        the home's line and this machine's processor with it.
      '';
      type = lib.types.bool;
      default = true;
    };
    standDownWhile = lib.mkOption {
      description = ''
        Commands that each end 0 while a copy shouldn't start: an ask that
        finds one so is answered that the copy waits, and the keeper asks
        again the next hour.
      '';
      type = lib.types.listOf (lib.types.listOf lib.types.str);
      default = [ ];
    };
    restsOffChargerHours = lib.mkOption {
      description = ''
        How old the newest copy grows before one is made off the charger,
        on a battery over half, as rests-on-battery's look judges it; null
        makes a copy on a battery as on the charger.
      '';
      type = lib.types.nullOr lib.types.ints.positive;
      default = null;
    };
    calendar = lib.mkOption {
      description = ''
        When this machine looks at what the asks found, as a systemd
        calendar of one minute of every hour: a read of its own list,
        which fails the unit where something is wrong.
      '';
      type = lib.types.strMatching ''\*-\*-\* \*:[0-5][0-9]:00'';
      default = "*-*-* *:43:00";
    };
    keeps = lib.mkOption {
      description = "The machines this one keeps the copies of, each by its name.";
      default = { };
      type = lib.types.attrsOf (
        lib.types.submodule {
          options = {
            from = lib.mkOption {
              description = "The machine, as this account's ssh reaches it.";
              type = plainName;
            };
            hostKey = lib.mkOption {
              description = "The machine's sshd's host key, kind and key: the keeper asks no other.";
              type = publicKey;
            };
            signer = lib.mkOption {
              description = "The key the machine signs each copy with, kind and key, as it names its `sign.signer`.";
              type = publicKey;
            };
            key = lib.mkOption {
              description = ''
                The file of the key this machine asks with, from the home
                down, which a run makes where it is missing and says the
                public half of. Left out, it is .ssh/second-copy-<machine>.
              '';
              type = lib.types.nullOr lib.types.str;
              default = null;
            };
            folder = lib.mkOption {
              description = ''
                The folder the copies are kept in, from the home down: one
                nothing syncs elsewhere and no keeper of the disk clears.
                Left out, it is .local/state/second-copy/<machine>.
              '';
              type = lib.types.nullOr (lib.types.strMatching "[A-Za-z0-9._/-]+");
              default = null;
            };
            most = lib.mkOption {
              description = "The most bytes that folder may hold: a copy that would pass it is not kept.";
              type = lib.types.ints.positive;
              default = 8 * gibibyte;
            };
            minute = lib.mkOption {
              description = "The minute of each hour this machine asks at.";
              type = lib.types.ints.between 0 59;
              default = 43;
            };
            ssh = lib.mkOption {
              description = "The ssh a run asks the machine with, and what it is asked with.";
              type = lib.types.listOf lib.types.str;
              default = [
                "ssh"
                "-o"
                "BatchMode=yes"
                "-o"
                "ConnectTimeout=10"
                "-o"
                "ServerAliveInterval=30"
                "-o"
                "ServerAliveCountMax=4"
              ];
            };
          };
        }
      );
    };
    to = {
      host = retired lib.types.str;
      folder = retired lib.types.str;
      sum = retired lib.types.str;
    };
    most = retired lib.types.ints.positive;
    ssh = retired (lib.types.listOf lib.types.str);
  };

  config = lib.mkMerge [
    {
      jitsusama.second-copy.keptBy.line =
        if cfg.keptBy.key == null then
          null
        else
          ''restrict,command="${lib.getExe package} serve ${settings}" ${cfg.keptBy.key}'';
    }
    (lib.mkIf copied {
      assertions = [
        {
          assertion = cfg.recipients != [ ];
          message = "jitsusama.second-copy names a keeper but no recipient, so nothing could open a copy.";
        }
        {
          assertion = cfg.sign != null && cfg.keptBy.machine != null;
          message = "jitsusama.second-copy names a keeper's key but not the keeper, in keptBy.machine, or no key to sign each copy with, in sign: the keeper takes no copy unsigned.";
        }
      ];

      systemd.user.services.second-copy = {
        Unit.Description = "Says whether ${toString cfg.keptBy.machine} keeps this machine's sealed copy as it was sent";
        Service = {
          Type = "exec";
          ExecStart = "${lib.getExe package} check ${settings}";
          Slice = "background.slice";
          Nice = 19;
        };
      };

      # Persistent, so an hour slept through is looked at on waking.
      systemd.user.timers.second-copy = {
        Unit.Description = "Looks each hour at this machine's sealed copy on its keeper";
        Timer = {
          OnCalendar = cfg.calendar;
          Persistent = true;
        };
        Install.WantedBy = [ "timers.target" ];
      };
    })
    (lib.mkIf isDarwin {
      launchd.agents = lib.mapAttrs' (
        machine: file:
        lib.nameValuePair "second-copy-keeps-${machine}" {
          enable = true;
          config = {
            ProgramArguments = [
              (lib.getExe keeper)
              "run"
              "${file}"
            ];
            StartCalendarInterval = [ { Minute = cfg.keeps.${machine}.minute; } ];
            # Batch work, behind everything the account runs, at the
            # lowest priority for the processor and the disk.
            ProcessType = "Background";
            LowPriorityIO = true;
            Nice = 19;
            # Where a Mac keeps an account's logs, there before the job is.
            StandardOutPath = "${home}/Library/Logs/second-copy-keeps-${machine}.log";
            StandardErrorPath = "${home}/Library/Logs/second-copy-keeps-${machine}.log";
          };
        }
      ) keeps;
    })
    (lib.mkIf isLinux {
      systemd.user.services = lib.mapAttrs' (
        machine: file:
        lib.nameValuePair "second-copy-keeps-${machine}" {
          Unit = {
            Description = "Keeps the sealed copy of ${machine}'s own files";
            # A switch leaves a run going: one restarted part way fetches
            # its copy again from the start.
            X-RestartIfChanged = false;
          };
          Service = {
            Type = "exec";
            ExecStart = "${lib.getExe keeper} run ${file}";
            # 75 is a run that stood down: the machine silent or resting,
            # or another run going. Not a failure, and the next hour asks.
            SuccessExitStatus = "75";
            RuntimeMaxSec = "2h";
            Slice = "background.slice";
            Nice = 19;
            IOSchedulingClass = "idle";
          };
        }
      ) keeps;
      # Persistent, so an hour slept through asks on waking.
      systemd.user.timers = lib.mapAttrs' (
        machine: _:
        lib.nameValuePair "second-copy-keeps-${machine}" {
          Unit.Description = "Asks ${machine} each hour whether it owes a sealed copy";
          Timer = {
            OnCalendar = "*-*-* *:${lib.fixedWidthNumber 2 cfg.keeps.${machine}.minute}:00";
            Persistent = true;
          };
          Install.WantedBy = [ "timers.target" ];
        }
      ) keeps;
    })
  ];
}
