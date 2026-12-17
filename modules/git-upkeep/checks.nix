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
onLinux {
  # An account that names roots runs git-upkeep at night through
  # night-shift, at the hours and bounds home.nix gives, over those
  # roots and no other, asking first whether a call is on or the pool's
  # balance at work, and starting only where each disk it reads from is
  # there; one that names none gets the command on its path and no job,
  # as a Mac's does whatever it names. The module is read alone, on the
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
      mac = account (bareDarwin [ (alone roots) ]);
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
      "an account naming roots doesn't run git-upkeep at night through night-shift with a git and its state folder, or runs it without first asking git-upkeep-may-start whether a call is on, by a-call-is-on, or the pool's balance, chunks-given-back.service, at work; is told roots other than those it names, in the order kept then named, each with its depth; tries it other than at 9, 29 and 49 past from 01:00 to 05:59 or rests other than twenty hours after a run; gives it other than 2 GB before it is held back, 3 at most and no swap; reads other than as fast as it says from each disk it names; starts at other than 10% of the machine's memory wait, or stops at other than 1% of the apps' and the desktop's, 25% of the machine's and 50% of the disk's, or at agents'; waits other than ten minutes for the turn, or fails a try that waited them out; lets a run pass two hours; runs it outside jobs.slice; starts it where a disk it reads from is missing, or holds a start condition where it names none; runs it other than forty minutes of a night, its pauses aside; takes a root that is empty, a whole path, a dot's folder or one with nothing between two slashes, or a root to name that lies in one to keep; or an account naming no root gets a job, or no git-upkeep on its path, or a Mac's gets a job, or none on its path."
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

  # The program, over repositories git itself makes
  # (git-upkeep-keeps-every-repository.sh, whose opening says each case).
  # On Linux only until a Mac runs it, since lsof reads a Mac's processes
  # another way.
  git-upkeep-keeps-every-repository =
    let
      upkeep = lib.getExe (pkgs.callPackage ./package.nix { });
    in
    pkgs.runCommandLocal "git-upkeep-keeps-every-repository" { } ''
      "$BASH" ${./git-upkeep-keeps-every-repository.sh} ${upkeep} ${lib.getExe pkgs.git}
      touch $out
    '';

  # A night's run starts only while no call is on and the pool's balance
  # isn't at work, and a try that may not start runs nothing and leaves
  # with 75 (git-upkeep-waits-out-a-call-and-the-balance.sh).
  git-upkeep-waits-out-a-call-and-the-balance =
    let
      mayStart = lib.getExe (pkgs.callPackage ./package.nix { program = "may-start"; });
    in
    pkgs.runCommandLocal "git-upkeep-waits-out-a-call-and-the-balance" { } ''
      "$BASH" ${./git-upkeep-waits-out-a-call-and-the-balance.sh} ${mayStart}
      touch $out
    '';
}
