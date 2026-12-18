# The checks of git-upkeep, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareDarwin,
  bareNixos,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
let
  program = name: lib.getExe (pkgs.callPackage ./package.nix { program = name; });
in
{
  # The program, over repositories git itself makes
  # (git-upkeep-keeps-every-repository.sh, whose opening says each case),
  # on a Mac as on Linux, since lsof reads a Mac's processes another way.
  # The check's own output is a folder on another disk for a Mac's case
  # of one, where the Mac builds outside its store's volume; the test
  # says where else it looks.
  git-upkeep-keeps-every-repository = pkgs.runCommandLocal "git-upkeep-keeps-every-repository" { } ''
    mkdir $out
    "$BASH" ${./git-upkeep-keeps-every-repository.sh} ${program "upkeep"} ${lib.getExe pkgs.git} $out
  '';

  # A Mac's night starts once no bar holds it, and a build is told by
  # its processes and by the lock of the one that keeps the Mac up
  # (git-upkeep-waits-for-a-free-machine.sh). The test asks the
  # machine's own pgrep one thing itself, which a Mac has of its own
  # and Linux takes from procps, as the command does.
  git-upkeep-waits-for-a-free-machine =
    pkgs.runCommandLocal "git-upkeep-waits-for-a-free-machine"
      { nativeBuildInputs = lib.optional pkgs.stdenv.hostPlatform.isLinux pkgs.procps; }
      ''
        "$BASH" ${./git-upkeep-waits-for-a-free-machine.sh} ${program "a-build-is-on"} ${program "once-free"}
        touch $out
      '';

  # A Mac's nights are read for ones that went unfinished, and three
  # the job ran with none finished are said in one line
  # (git-upkeep-says-unkept-nights.sh), over nights the starter and
  # the job say themselves, on a Mac as on Linux, since the reader
  # asks GNU's date of a night's opening. A Mac builds the program that
  # says the line as well, and asks it for each wrong call, which says
  # nothing into the Mac's log.
  git-upkeep-says-unkept-nights = pkgs.runCommandLocal "git-upkeep-says-unkept-nights" { } ''
    "$BASH" ${./git-upkeep-says-unkept-nights.sh} ${program "unkept"} ${program "once-free"} \
      ${program "upkeep"} ${lib.getExe pkgs.git} ${lib.optionalString pkgs.stdenv.hostPlatform.isDarwin "${pkgs.callPackage ./says-unkept.nix { }}/libexec/git-upkeep"}
    touch $out
  '';
}
// onLinux {
  # A Mac's account that names roots reads its night's log each
  # morning, after the night's last try can have ended, and says three
  # unfinished nights through the program built to say an error into
  # the Mac's own log under the job's name; one that names none, and a
  # Linux account, gets no such agent. That program and the reader say
  # the same words, the first with the count it is handed, which is
  # held here since no Linux check builds the program.
  a-mac-says-its-unkept-nights =
    let
      alone = settings: {
        home-manager.users.someone.imports = [
          self.homeModules.git-upkeep
          settings
        ];
      };
      roots.jitsusama.git-upkeep.keep = [
        {
          under = "src";
          down = 4;
        }
      ];
      mac = account (bareDarwin [ (alone roots) ]);
      unnamedMac = account (bareDarwin [ (alone { }) ]);
      linux = account (bareNixos [ (alone roots) ]);
      agent = mac.launchd.agents.git-upkeep-unkept;
      reads = agent.config.ProgramArguments;
      night = mac.launchd.agents.git-upkeep.config;
    in
    holds "a-mac-says-its-unkept-nights"
      "a Mac's account that names roots doesn't read its night's log each morning at 07:39 with git-upkeep-unkept, under five minutes' timeout and at the lowest priority, or reads another log than the night's agent writes, or isn't given the program that says an error under the name git-upkeep, or logs elsewhere than ~/Library/Logs/git-upkeep-unkept.log; or that program and the reader no longer say the same words; or an account that names no root, or a Linux one, gets the agent"
      (
        agent.enable
        && lib.length reads == 6
        && lib.hasSuffix "/bin/timeout" (lib.head reads)
        &&
          lib.take 2 (lib.tail reads) == [
            "--kill-after=30s"
            "5m"
          ]
        && lib.hasSuffix "/bin/git-upkeep-unkept" (lib.elemAt reads 3)
        && lib.elemAt reads 4 == night.StandardOutPath
        && lib.elemAt reads 4 == "/Users/someone/Library/Logs/git-upkeep.log"
        && lib.hasSuffix "-git-upkeep-says-unkept-1/libexec/git-upkeep" (lib.elemAt reads 5)
        && lib.all (words: lib.hasInfix words (builtins.readFile ./says-unkept.c)) [
          "\"git upkeep: the log of its nights can't be read\""
          "\"unread\""
        ]
        && lib.all (words: lib.hasInfix words (builtins.readFile ./unkept.sh)) [
          ": git upkeep: the log of its nights can't be read\""
          "tells unread"
        ]
        && lib.hasInfix "\"git upkeep: no finished run in the last %ld nights it ran\"" (
          builtins.readFile ./says-unkept.c
        )
        && lib.hasInfix ": git upkeep: no finished run in the last \${nights} nights it ran\"" (
          builtins.readFile ./unkept.sh
        )
        && lib.length agent.config.StartCalendarInterval == 1
        && (lib.head agent.config.StartCalendarInterval).Hour == 7
        && (lib.head agent.config.StartCalendarInterval).Minute == 39
        && agent.config.ProcessType == "Background"
        && agent.config.LowPriorityIO
        && agent.config.Nice == 19
        && agent.config.StandardOutPath == "/Users/someone/Library/Logs/git-upkeep-unkept.log"
        && agent.config.StandardErrorPath == agent.config.StandardOutPath
        && !(unnamedMac.launchd.agents ? git-upkeep-unkept)
        && !(linux.launchd.agents ? git-upkeep-unkept)
      );

  # An account that names roots runs git-upkeep at night through
  # night-shift, at the hours and bounds home.nix gives, over those
  # roots and no other, asking first whether a call is on or the pool's
  # balance at work, and starting only where each disk it reads from is
  # there; one that names none gets the command on its path and no job.
  # A Mac's that names roots runs it from a launchd agent once a night,
  # behind a call and a build, which git is kept from starting beside as
  # well, at the lowest priority and for an hour at most; any program a
  # machine adds to those is asked on both. The module is read alone, on the
  # least machine of each kind, so the night-shift it sets is the one
  # it brings itself. A root that is the home folder whole, lies outside
  # it or holds a dot's folder is refused, and so is a root to name that
  # lies in one to keep, where git would run in it.
  git-upkeep-runs-at-night =
    let
      alone = settings: {
        home-manager.users.someone.imports = [
          self.homeModules.git-upkeep
          settings
        ];
      };
      importing = settings: account (bareNixos [ (alone settings) ]);
      roots = {
        jitsusama.git-upkeep.keep = [
          {
            under = "src";
            down = 4;
          }
        ];
      };
      bar = "/run/current-system/sw/bin/something-at-work";
      mac = account (bareDarwin [
        (alone {
          imports = [ roots ];
          jitsusama.git-upkeep = {
            unless = [ bar ];
            name = [
              {
                under = ".cache/scratch";
                down = 1;
              }
            ];
          };
        })
      ]);
      unnamedMac = account (bareDarwin [ (alone { }) ]);
      agent = mac.launchd.agents.git-upkeep;
      starts = agent.config.ProgramArguments;
      barred = importing {
        imports = [ roots ];
        jitsusama.git-upkeep.unless = [ bar ];
      };
      refusedIn =
        keep: under:
        !(builtins.tryEval (
          toString
            (importing {
              jitsusama.git-upkeep = {
                inherit keep;
                name = [
                  {
                    inherit under;
                    down = 1;
                  }
                ];
              };
            }).jitsusama.night-shift.jobs.git-upkeep.command
        )).success;
      refused = refusedIn [ ];
      refusedUnderSrc = refusedIn roots.jitsusama.git-upkeep.keep;
      kept = importing {
        jitsusama.git-upkeep = {
          keep = [
            {
              under = "src";
              down = 4;
            }
            {
              under = "one/by/itself.git";
              down = 0;
            }
          ];
          name = [
            {
              under = ".local/state";
              down = 2;
            }
          ];
          reads = {
            "/dev/some-disk" = "50M";
            "/dev/mapper/another" = "50M";
          };
        };
      };
      diskless = importing {
        jitsusama.git-upkeep.name = [
          {
            under = ".cache";
            down = 1;
          }
        ];
      };
      unnamed = importing { };
      job = kept.jitsusama.night-shift.jobs.git-upkeep;
      inherit (job) command;
      service = kept.systemd.user.services.night-shift-git-upkeep.Service;
      unit = kept.systemd.user.services.night-shift-git-upkeep.Unit;
      started = toString service.ExecStart;
      onPath = lib.any (each: lib.getName each == "git-upkeep");
    in
    holds "git-upkeep-runs-at-night"
      "an account naming roots doesn't run git-upkeep at night through night-shift with a git and its state folder, or runs it without first asking git-upkeep-may-start whether a call is on, by a-call-is-on, or the pool's balance, chunks-given-back.service, at work; is told roots other than those it names, in the order kept then named, each with its depth; tries it other than at 9, 29 and 49 past from 01:00 to 05:59 or rests other than twenty hours after a run; gives it other than 2 GB before it is held back, 3 at most and no swap; reads other than as fast as it says from each disk it names; starts at other than 10% of the machine's memory wait, or stops at other than 1% of the apps' and the desktop's, 25% of the machine's and 50% of the disk's, or at agents'; waits other than ten minutes for the turn, or fails a try that waited them out; lets a run pass two hours; runs it outside jobs.slice; starts it where a disk it reads from is missing, or holds a start condition where it names none; runs it other than forty minutes of a night, its pauses aside; takes a root that is empty, a whole path, a dot's folder or one with nothing between two slashes, or a root to name that lies in one to keep; or an account naming no root gets a job, or no git-upkeep on its path, on a Mac as on Linux; or a program a machine names with unless isn't given to git-upkeep before its git; or a Mac's account naming roots gets a night-shift job or a unit, or no launchd agent that starts once a night at 03:09 at the lowest priority, logs to ~/Library/Logs/git-upkeep.log and runs git-upkeep-once-free with nine tries twenty minutes apart behind a-call-is-on, git-upkeep-a-build-is-on and what the machine names, then git-upkeep under an hour's timeout with each of the three given to --unless, a git, its state folder and the roots; or a Linux account gets that agent."
      (
        lib.take 7 command == [
          (lib.head command)
          (lib.elemAt command 1)
          "chunks-given-back.service"
          "--then"
          (lib.elemAt command 4)
          (lib.elemAt command 5)
          "/home/someone/.local/state/git-upkeep"
        ]
        && lib.hasSuffix "/bin/git-upkeep-may-start" (lib.head command)
        && lib.hasSuffix "/bin/a-call-is-on" (lib.elemAt command 1)
        && lib.hasSuffix "/bin/git-upkeep" (lib.elemAt command 4)
        && lib.hasSuffix "/bin/git" (lib.elemAt command 5)
        &&
          lib.drop 7 command == [
            "--keep"
            "/home/someone/src"
            "4"
            "--keep"
            "/home/someone/one/by/itself.git"
            "0"
            "--name"
            "/home/someone/.local/state"
            "2"
          ]
        && kept.systemd.user.timers.night-shift-git-upkeep.Timer.OnCalendar == [ "*-*-* 01..05:09/20" ]
        && lib.hasInfix " --hours 01:00-05:59 " started
        && job.restsHours == 20
        && job.memoryHigh == "2G"
        && job.memoryMax == "3G"
        && job.swapMax == "0"
        &&
          job.readsAtMost == {
            "/dev/some-disk" = "50M";
            "/dev/mapper/another" = "50M";
          }
        && job.startUnder == 10
        &&
          job.stops == {
            "app.slice" = 1;
            "session.slice" = 1;
          }
        && job.stopMachine == 25
        && job.stopIo == 50
        && lib.hasInfix " --wait-at-most 600 " started
        && service.SuccessExitStatus == 75
        && service.RuntimeMaxSec == "2h"
        && job.runsAtMost == 2400
        && lib.hasInfix " --runs-at-most 2400 " started
        && service.Slice == "jobs.slice"
        &&
          lib.sort lib.lessThan (lib.toList unit.ConditionPathExists) == [
            "/dev/mapper/another"
            "/dev/some-disk"
          ]
        && !(diskless.systemd.user.services.night-shift-git-upkeep.Unit ? ConditionPathExists)
        && diskless.jitsusama.night-shift.jobs.git-upkeep.readsAtMost == { }
        && !(unnamed.jitsusama.night-shift.jobs ? git-upkeep)
        && !(unnamed.systemd.user.services ? night-shift-git-upkeep)
        && onPath unnamed.home.packages
        && onPath kept.home.packages
        && onPath mac.home.packages
        && !(mac.jitsusama.night-shift.jobs ? git-upkeep)
        && !(kept.launchd.agents ? git-upkeep)
        && !(unnamedMac.launchd.agents ? git-upkeep)
        && onPath unnamedMac.home.packages
        &&
          lib.take 6 (lib.drop 5 barred.jitsusama.night-shift.jobs.git-upkeep.command) == [
            "--unless"
            bar
            (lib.elemAt command 5)
            "/home/someone/.local/state/git-upkeep"
            "--keep"
            "/home/someone/src"
          ]
        && agent.enable
        && lib.hasSuffix "/bin/git-upkeep-once-free" (lib.head starts)
        &&
          lib.take 3 (lib.tail starts) == [
            "03:09"
            "9"
            "1200"
          ]
        && lib.hasSuffix "/bin/a-call-is-on" (lib.elemAt starts 4)
        && lib.hasSuffix "/bin/git-upkeep-a-build-is-on" (lib.elemAt starts 5)
        &&
          lib.take 2 (lib.drop 6 starts) == [
            bar
            "--then"
          ]
        && lib.hasSuffix "/bin/timeout" (lib.elemAt starts 8)
        &&
          lib.take 2 (lib.drop 9 starts) == [
            "--kill-after=2m"
            "1h"
          ]
        && lib.hasSuffix "/bin/git-upkeep" (lib.elemAt starts 11)
        &&
          lib.take 6 (lib.drop 12 starts) == [
            "--unless"
            (lib.elemAt starts 4)
            "--unless"
            (lib.elemAt starts 5)
            "--unless"
            bar
          ]
        && lib.hasSuffix "/bin/git" (lib.elemAt starts 18)
        &&
          lib.drop 19 starts == [
            "/Users/someone/.local/state/git-upkeep"
            "--keep"
            "/Users/someone/src"
            "4"
            "--name"
            "/Users/someone/.cache/scratch"
            "1"
          ]
        && lib.length agent.config.StartCalendarInterval == 1
        && (lib.head agent.config.StartCalendarInterval).Hour == 3
        && (lib.head agent.config.StartCalendarInterval).Minute == 9
        && agent.config.ProcessType == "Background"
        && agent.config.LowPriorityIO
        && agent.config.Nice == 19
        && agent.config.StandardOutPath == "/Users/someone/Library/Logs/git-upkeep.log"
        && agent.config.StandardErrorPath == agent.config.StandardOutPath
        && !(mac.systemd.user.services ? night-shift-git-upkeep)
        && lib.all refused [
          ""
          "/srv/git"
          "./src"
          "src/../.."
          "src//deep"
          "src/"
        ]
        && !(refused ".local/state")
        && !(refused "..a/...")
        && refusedUnderSrc "src"
        && refusedUnderSrc "src/scratch"
        && !(refusedUnderSrc "srcs")
      );

  # A night's run starts only while no call is on and the pool's balance
  # isn't at work, and a try that may not start runs nothing and leaves
  # with 75 (git-upkeep-waits-out-a-call-and-the-balance.sh).
  git-upkeep-waits-out-a-call-and-the-balance =
    pkgs.runCommandLocal "git-upkeep-waits-out-a-call-and-the-balance" { }
      ''
        "$BASH" ${./git-upkeep-waits-out-a-call-and-the-balance.sh} ${program "may-start"}
        touch $out
      '';
}
