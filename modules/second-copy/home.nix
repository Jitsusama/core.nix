# second-copy keeps a sealed copy of what lives on this machine alone on
# another machine of its person's, reached over ssh: the folders at the top
# of the home, and whatever else the account names, as one stream of tar,
# zstd and age that is never written here (second-copy.sh says how a run
# goes). Nothing of it goes anywhere but that machine. A module names the
# machine and who can open a copy:
#
#   jitsusama.second-copy = {
#     machine = "<this machine>";
#     to.host = "<the other machine, as ssh knows it>";
#     recipients = [ "age1tag1..." "age1fido2-hmac1..." ];
#   };
#
# With no `to.host`, nothing runs. The other machine can open a copy only
# where one of the recipients' keys is its own, so leave its key out and it
# holds what it can't read. It could still lay a copy of its own making
# beside the true ones, sealed to the same public recipients, which a
# restore after this machine is lost would unpack as this machine's: `sign`
# names a key this machine signs each copy's name and sum with, and a
# restore unpacks nothing whose signature is wrong.
#
# A run starts each hour and sends a copy only where the newest is a day
# old and the other machine answers, so a laptop that sleeps costs the copy
# its age and nothing else; one `staleDays` old with the other machine
# still silent fails the unit. A full copy each `fullEveryDays`, and
# between them a differential against it, which holds all that moved since
# that full. The other machine keeps one full and the newest differential,
# and an older copy goes only once a newer one's sum is read back equal.
# A run sends nothing that would take the folder there past `most`, and
# nothing where the roots hold more than `fullMost`.
#
# No command of it is on the path. `systemctl --user cat second-copy` names
# the program and its settings, and with them:
#
#   <program> status <settings>
#   <program> restore <settings> Documents/a-file /tmp/read-back
#
# With this machine lost, a copy is opened on any machine holding one of
# the recipients' keys, as HOW-TO-OPEN.txt beside the copies says.
#
# Linux only: it runs under systemd.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.second-copy;
  package = pkgs.callPackage ./package.nix { };
  gibibyte = 1024 * 1024 * 1024;
  settings = pkgs.writeText "second-copy.json" (
    builtins.toJSON {
      home = config.home.homeDirectory;
      state = "${config.xdg.stateHome}/second-copy";
      inherit (cfg)
        machine
        roots
        plain
        leaveOut
        without
        recipients
        identities
        most
        fullMost
        rootMost
        writesMost
        everyHours
        fullEveryDays
        staleDays
        ssh
        rate
        sign
        ;
      standDownWhile =
        lib.optional cfg.standsDownForCalls [ (lib.getExe (pkgs.callPackage ../calls/package.nix { })) ]
        ++ cfg.standDownWhile;
      to = {
        inherit (cfg.to) host sum;
        folder = if cfg.to.folder != null then cfg.to.folder else ".local/state/second-copy/${cfg.machine}";
      };
    }
  );
  plainName = lib.types.strMatching "[A-Za-z0-9._-]+";
in
{
  options.jitsusama.second-copy = {
    machine = lib.mkOption {
      description = "This machine's name, which each copy's name opens with.";
      type = plainName;
    };
    to = {
      host = lib.mkOption {
        description = ''
          The machine the copies are kept on, as this account's ssh names it:
          one of the person's own, which ssh reaches with no question asked.
        '';
        type = lib.types.nullOr plainName;
        default = null;
      };
      folder = lib.mkOption {
        description = ''
          The folder there the copies are kept in, from that account's home:
          one nothing syncs elsewhere and no keeper clears. Left out, it is
          .local/state/second-copy/<machine>.
        '';
        type = lib.types.nullOr (lib.types.strMatching "[A-Za-z0-9._/-]+");
        default = null;
      };
      sum = lib.mkOption {
        description = "The command there that reads a file's SHA-256 from its input.";
        type = lib.types.str;
        default = "sha256sum";
        example = "shasum -a 256";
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
        is its file, the public half where an agent at `agent` holds the
        private one, and `signer` its public half as a restore checks it.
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
    most = lib.mkOption {
      description = "The most bytes the folder on the other machine may hold.";
      type = lib.types.ints.positive;
      default = 8 * gibibyte;
    };
    fullMost = lib.mkOption {
      description = ''
        The most bytes the roots may hold for a copy to be sent. A quarter
        of `most` leaves room for a full, its differential and the copy
        that replaces either, each of which can be as large as a full.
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
      description = "The bytes a run may write to this machine's drive before it stops itself.";
      type = lib.types.ints.positive;
      default = 256 * 1024 * 1024;
    };
    everyHours = lib.mkOption {
      description = "How old the newest copy is before another is sent.";
      type = lib.types.ints.positive;
      default = 24;
    };
    fullEveryDays = lib.mkOption {
      description = "How old the full copy is before a new full replaces it.";
      type = lib.types.ints.positive;
      default = 30;
    };
    staleDays = lib.mkOption {
      description = "How old the newest copy may grow, the other machine silent, before the unit fails.";
      type = lib.types.ints.positive;
      default = 7;
    };
    rate = lib.mkOption {
      description = "The most bytes a second a copy is sent at, or null for as fast as the line takes.";
      type = lib.types.nullOr lib.types.ints.positive;
      default = null;
    };
    ssh = lib.mkOption {
      description = "The ssh a run reaches the other machine with, and what it is asked with.";
      type = lib.types.listOf lib.types.str;
      default = [
        "ssh"
        "-o"
        "BatchMode=yes"
        "-o"
        "ConnectTimeout=10"
      ];
    };
    standsDownForCalls = lib.mkOption {
      description = ''
        Whether a run sends nothing while a call is on, on this machine or
        another of the person's, as the calls module says: a copy shares
        the home's line and this machine's processor with it.
      '';
      type = lib.types.bool;
      default = true;
    };
    standDownWhile = lib.mkOption {
      description = ''
        Commands that each end 0 while a copy shouldn't start: a run that
        finds one so sends nothing and tries the next hour.
      '';
      type = lib.types.listOf (lib.types.listOf lib.types.str);
      default = [ ];
    };
    calendar = lib.mkOption {
      description = ''
        When a run starts, as a systemd calendar of one minute of every
        hour. A machine repository that knows its other timers names a
        minute none of them starts on.
      '';
      type = lib.types.strMatching ''\*-\*-\* \*:[0-5][0-9]:00'';
      default = "*-*-* *:43:00";
    };
  };

  config = lib.mkIf (cfg.to.host != null && pkgs.stdenv.hostPlatform.isLinux) {
    assertions = [
      {
        assertion = cfg.recipients != [ ];
        message = "jitsusama.second-copy names a machine to copy to but no recipient, so nothing could open a copy.";
      }
    ];

    systemd.user.services.second-copy = {
      Unit = {
        Description = "Keeps a sealed copy of this machine's own files on ${cfg.to.host}";
        # A switch leaves a run going: one restarted part way sends its
        # copy again from the start.
        X-RestartIfChanged = false;
      };
      Service = {
        # Started once it runs, as the other backups are, so a long run
        # never keeps the account's manager starting.
        Type = "exec";
        ExecStart = "${lib.getExe package} run ${settings}";
        # 75 is a run that stood down: the other machine silent, a call on
        # or another run going. Not a failure, and the next hour tries.
        SuccessExitStatus = "75";
        RuntimeMaxSec = "2h";
        # Batch work, so the person's apps come first: one core at most,
        # the disk's idle class, and the pages its reading fills held to
        # its own group, where the kernel takes them back from the run
        # before it takes anyone else's.
        Slice = "background.slice";
        Nice = 19;
        IOSchedulingClass = "idle";
        CPUQuota = "100%";
        CPUWeight = 50;
        MemoryHigh = "2G";
        MemoryMax = "3G";
      };
    };

    # Persistent, so an hour slept through runs on waking; the run itself
    # sends nothing until a copy is owed.
    systemd.user.timers.second-copy = {
      Unit.Description = "Keeps a sealed copy of this machine's own files, asked each hour";
      Timer = {
        OnCalendar = cfg.calendar;
        Persistent = true;
      };
      Install.WantedBy = [ "timers.target" ];
    };
  };
}
