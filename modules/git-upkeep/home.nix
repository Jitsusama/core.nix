# git's own clean-up, each night, for the repositories an account holds
# under the roots its machine names, with a line saying what the night
# found and did.
#
# Nothing else keeps them. git starts its clean-up after a commit or a
# fetch, behind a lock a killed run leaves for good, and every later run
# then does nothing and says nothing: on 16 December 2026 six
# repositories on one laptop stood behind such a lock, one with 1,101
# packs and 463,910 loose objects behind a lock of 9 November.
# git-upkeep removes a stale lock and runs that clean-up itself, one
# repository at a time (upkeep.sh says how, and what it leaves alone).
#
# A machine names its roots, each with how many folders down it is
# listed, never the home folder whole:
#
#   jitsusama.git-upkeep = {
#     keep = [ { under = "src"; down = 4; } ];
#     name = [ { under = ".local/state"; down = 2; } ];
#     reads."/dev/nvme0n1" = "50M";
#   };
#
# and one that names none gets the command and no job. `unless` names
# further programs git mustn't start beside, each asked as upkeep.sh
# says, for what only that machine knows is at work.
#
# Which roots are kept and which only named follows what an agent's
# fenced command can write, since git reads a repository's own config
# and such a command could change it between this job's read of it and
# git's: a root is kept only where the fence keeps a clone's config from
# it. Under a root that is only named nothing is run: each repository is
# counted in the night's line, and named there once it is past git's
# bars, for a hand to clean.
#
# On Linux it is a night-shift job: tried at 9, 29 and 49 past each hour
# from 01:00 to 05:59, resting twenty hours once it has run, so it is
# nightly, one heavy job at a time by night-shift's turn, which a try
# waits ten minutes for. It starts while the machine waits for memory
# under 10% of the last minute and its disk under 50%, and is stopped
# once Joel's apps or desktop wait for memory 1% of ten seconds, the
# machine 25% or the disk 50%. Agents' own slice doesn't stop it, since
# by night that is the load it runs beside, in jobs.slice rather than
# above it. Once it has the turn it starts only while no call of Joel's
# is on and the pool's balance, chunks-given-back.service, isn't at work
# (may-start.sh), and otherwise leaves that try with 75.
#
# It may hold 2 GB before the kernel makes it give some back, 3 at most
# and no swap, and reads no faster than the machine says from each disk
# it names. git's gc over a backlog of 7.5 GB ran at that 2 GB for 320 s
# by hand, so a store over 1 GiB is given git's geometric fold alone,
# which leaves its large pack be only while that outweighs the small
# ones and rewrites the whole store, as its gc does, once it doesn't;
# and git is stopped in a repository once this job's own
# memory pressure passes 1.00 (upkeep.sh says how). night-shift can lay
# no read limit on a disk that isn't there and fails the try, so the
# unit starts only where each disk named is: a stick or a test's VM that
# has none skips it, which fails nothing, and so does a machine whose
# disk is misnamed, where systemctl --user status of the unit is all
# that says so. It runs forty minutes of a night at most, its pauses
# aside, after which night-shift stops it and a later try goes on.
# The unit's two hours are only the backstop against a hang: with the
# ten minutes it may wait for the turn, they leave seventy for pauses
# before systemd would end it as failed, which a job Joel waits on may
# well hold the turn for. A night systemd so ended is the sign to
# look at them again.
#
# On a Mac it is a launchd agent, started once a night at 03:09 with
# everything the account runs ahead of it, at the lowest priority for
# the processor and the disk. A Mac has no night-shift, no slice of
# Joel's apps and no memory pressure of the job's own to stop git by,
# so the disk's owner ruled on 17 December 2026 what stands in for
# them: the night's run starts only once no call of Joel's is on and no
# build is (once-free.sh asks every twenty minutes until 05:49, nine
# times, and a-build-is-on.sh says what a build is), asks both again
# before git starts in each repository, and is stopped by TERM an hour
# after it started, which it says in its line. A run a bar ends part
# way is taken up again at the next of those tries. A night the bars held
# is passed by, and says so, and so is one launchd starts over twenty
# minutes late, as at the waking of a Mac that slept through 03:09. ~/Library/Logs/git-upkeep.log says how
# each night went, a failed one in a line that opens «failed run:».
#
# journalctl --user -u night-shift-git-upkeep says how each night went,
# and ~/.local/state/git-upkeep/lines keeps the last sixty runs' lines,
# in a folder an agent's fenced command can write, so the journal is the
# one to go by. A run that failed rests the tries of the next twenty
# hours, until ~/.local/state/git-upkeep/failed is removed. git-upkeep
# is on the account's path: what follows --then in the unit's own
# command, with --look put before its git, says what a run would do and
# changes nothing.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  settings = config.jitsusama.git-upkeep;
  upkeep = pkgs.callPackage ./package.nix { };
  mayStart = pkgs.callPackage ./package.nix { program = "may-start"; };
  aBuildIsOn = pkgs.callPackage ./package.nix { program = "a-build-is-on"; };
  onceFree = pkgs.callPackage ./package.nix { program = "once-free"; };
  unkept = pkgs.callPackage ./package.nix { program = "unkept"; };
  # What says a Mac's unkept nights into its own log, under the job's
  # name, where health follows a Mac's day.
  saysUnkept = pkgs.callPackage ./says-unkept.nix { };
  aCallIsOn = pkgs.callPackage ../calls/package.nix { };
  inherit (pkgs.stdenv.hostPlatform) isDarwin isLinux;
  named = settings.keep ++ settings.name != [ ];
  # What git doesn't start beside on a Mac: a call, a build, and what
  # the machine adds.
  macBars = [
    (lib.getExe aCallIsOn)
    (lib.getExe aBuildIsOn)
  ]
  ++ settings.unless;
  unless = lib.concatMap (bar: [
    "--unless"
    bar
  ]);
  # The roots as the program is told them, kept then named.
  roots =
    told "keep" settings.keep
    ++ lib.throwIf (keptToo != [ ]) ''
      jitsusama.git-upkeep.name: ${lib.concatStringsSep ", " keptToo} lies in a root to keep, whose
      listing reaches it first, so git would run in what was only to be named.
    '' (told "name" settings.name);
  # The roots to name that lie in one to keep. The kept root's listing
  # walks into such a root first and keeps what it holds, so one is
  # refused; a kept repository under a named root is the use, and stays.
  keptToo = lib.concatMap (
    named:
    lib.optional (lib.any (
      kept: named.under == kept.under || lib.hasPrefix "${kept.under}/" named.under
    ) settings.keep) named.under
  ) settings.name;
  # A folder's name as a pattern: any but none, a dot and two dots.
  folder = "([^/.][^/]*|[.][^/.][^/]*|[.][.][^/]+)";
  # A root under the home folder, with how many folders down it is
  # listed: none for a repository named by itself.
  root = lib.types.submodule {
    options = {
      under = lib.mkOption {
        # Each name between slashes is a folder's own: none empty and
        # none a dot or two, so no root is the home folder whole, lies
        # outside it or is read as reached through a link.
        type = lib.types.strMatching "${folder}(/${folder})*";
        description = "The root's path under the home folder, as src or .local/state.";
      };
      down = lib.mkOption {
        type = lib.types.ints.unsigned;
        description = "How many folders down the root is listed for repositories.";
      };
    };
  };
  # Roots as the program is told them: whether their repositories are
  # kept or only named.
  told =
    word:
    lib.concatMap (each: [
      "--${word}"
      "${config.home.homeDirectory}/${each.under}"
      (toString each.down)
    ]);
in
{
  imports = [ ../night-shift/home.nix ];

  options.jitsusama.git-upkeep = {
    keep = lib.mkOption {
      type = lib.types.listOf root;
      default = [ ];
      description = ''
        The roots whose repositories git's clean-up is run in: only those
        an agent's fenced command can't write a clone's config under.
      '';
    };
    name = lib.mkOption {
      type = lib.types.listOf root;
      default = [ ];
      description = ''
        The roots whose repositories are counted and named in the night's
        line, and never run in.
      '';
    };
    reads = lib.mkOption {
      type = lib.types.attrsOf lib.types.str;
      default = { };
      example = {
        "/dev/nvme0n1" = "50M";
      };
      description = ''
        Each disk the job reads from, by its device's path, with the most
        it reads from it a second. The job starts only where each is there.
      '';
    };
    unless = lib.mkOption {
      type = lib.types.listOf lib.types.path;
      default = [ ];
      description = ''
        Further programs git mustn't start beside, each by its whole path
        and taking no word: asked before git starts in a repository, and
        on a Mac before the night's run starts, one lets it only by
        ending 1, as a-call-is-on does where no call is on.
      '';
    };
  };

  config = lib.mkMerge [
    { home.packages = [ upkeep ]; }
    (lib.mkIf (isDarwin && named) {
      launchd.agents.git-upkeep = {
        enable = true;
        config =
          let
            # Where a Mac keeps an account's logs, there before the job is.
            log = "${config.home.homeDirectory}/Library/Logs/git-upkeep.log";
          in
          {
            ProgramArguments = [
              (lib.getExe onceFree)
              # When the agent below is due, which once-free holds a
              # late start to.
              "03:09"
              "9"
              "1200"
            ]
            ++ macBars
            ++ [
              "--then"
              "${pkgs.coreutils}/bin/timeout"
              "--kill-after=2m"
              "1h"
              (lib.getExe upkeep)
            ]
            ++ unless macBars
            ++ [
              (lib.getExe pkgs.git)
              "${config.xdg.stateHome}/git-upkeep"
            ]
            ++ roots;
            StartCalendarInterval = [
              {
                Hour = 3;
                Minute = 9;
              }
            ];
            ProcessType = "Background";
            LowPriorityIO = true;
            Nice = 19;
            StandardOutPath = log;
            StandardErrorPath = log;
          };
      };

      # Nothing else reads that log, so a job that failed or was barred
      # night after night would go unsaid: each morning, once the night
      # is over (its last try starts at 05:49 and runs an hour at most),
      # the log is read, and the last three nights the job ran with
      # none finished are said as an error in the Mac's own log, where
      # health keeps the day. unkept.sh says what counts as a night and why one a sleep
      # passed by counts for nothing.
      launchd.agents.git-upkeep-unkept = {
        enable = true;
        config = {
          # Five minutes at most, for a read of seconds: a reader that
          # hung, as on a pipe laid where the log lies, would keep
          # launchd from starting the next morning's.
          ProgramArguments = [
            "${pkgs.coreutils}/bin/timeout"
            "--kill-after=30s"
            "5m"
            (lib.getExe unkept)
            "${config.home.homeDirectory}/Library/Logs/git-upkeep.log"
            "${saysUnkept}/libexec/git-upkeep"
          ];
          StartCalendarInterval = [
            {
              Hour = 7;
              Minute = 39;
            }
          ];
          ProcessType = "Background";
          LowPriorityIO = true;
          Nice = 19;
          StandardOutPath = "${config.home.homeDirectory}/Library/Logs/git-upkeep-unkept.log";
          StandardErrorPath = "${config.home.homeDirectory}/Library/Logs/git-upkeep-unkept.log";
        };
      };
    })
    (lib.mkIf (isLinux && named) {
      jitsusama.night-shift.jobs.git-upkeep = {
        description = "Run git's own clean-up in the account's repositories";
        command = [
          (lib.getExe mayStart)
          (lib.getExe aCallIsOn)
          "chunks-given-back.service"
          "--then"
          (lib.getExe upkeep)
        ]
        ++ unless settings.unless
        ++ [
          (lib.getExe pkgs.git)
          "${config.xdg.stateHome}/git-upkeep"
        ]
        ++ roots;
        # Minutes a machine moves where another of its timers starts on
        # one of them.
        hours = lib.mkDefault "01:00-05:59";
        tries = lib.mkDefault [ "*-*-* 01..05:09/20" ];
        restsHours = 20;
        startUnder = 10;
        stops = {
          "app.slice" = 1;
          "session.slice" = 1;
        };
        stopMachine = 25;
        stopIo = 50;
        memoryHigh = "2G";
        memoryMax = "3G";
        swapMax = "0";
        readsAtMost = settings.reads;
        waitsAtMost = 600;
        runsAtMost = 2400;
        longest = "2h";
      };

      systemd.user.services.night-shift-git-upkeep = {
        Service.Slice = lib.mkForce "jobs.slice";
        Unit.ConditionPathExists = lib.mkIf (settings.reads != { }) (builtins.attrNames settings.reads);
      };
    })
  ];
}
