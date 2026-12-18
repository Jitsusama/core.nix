# The checks of the hypha backup, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareDarwin,
  bareNixos,
  compilesForMacos,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
let
  # An account that names a remote and all beside it, on a machine that
  # keeps every sign of Joel at it and on a Mac; and one that names only a
  # remote and a recipient, on a machine that keeps no sign.
  named = {
    imports = [ self.homeModules.quest-backup ];
    jitsusama.quest-backup = {
      remote = "https://git.example/someone/quests.git";
      machine = "a-machine";
      recipients = [ "age1someone" ];
      identities = [ "/nowhere/age/tpm.txt" ];
    };
  };
  watched = account (bareNixos [
    self.nixosModules.workstation
    self.nixosModules.graphical
    { home-manager.users.someone = named; }
  ]);
  unwatched = account (bareNixos [
    self.nixosModules.workstation
    {
      home-manager.users.someone = {
        imports = [ self.homeModules.quest-backup ];
        jitsusama.quest-backup = {
          remote = "https://git.example/someone/quests.git";
          recipients = [ "age1someone" ];
        };
      };
    }
  ]);
  mac = account (bareDarwin [
    self.darwinModules.workstation
    { home-manager.users.someone = named; }
  ]);
  unnamed = account (bareNixos [
    self.nixosModules.workstation
    { home-manager.users.someone.imports = [ self.homeModules.quest-backup ]; }
  ]);
  # Two accounts the module refuses: a Mac's that names no machine, and
  # one that names a remote and nobody to open a bundle.
  namelessMac = account (bareDarwin [
    self.darwinModules.workstation
    {
      home-manager.users.someone = {
        imports = [ named ];
        jitsusama.quest-backup.machine = lib.mkForce null;
      };
    }
  ]);
  unopened = account (bareNixos [
    self.nixosModules.workstation
    {
      home-manager.users.someone = {
        imports = [ named ];
        jitsusama.quest-backup.recipients = lib.mkForce [ ];
      };
    }
  ]);
  # Whether an account is refused in words holding these.
  refusedFor =
    words: home:
    lib.any (
      check:
      !check.assertion
      && lib.hasPrefix "jitsusama.quest-backup" check.message
      && lib.hasInfix words check.message
    ) home.assertions;
  # The module by itself, for the types of its options: only their
  # declarations are read, so nothing it sets is.
  alone = lib.evalModules {
    modules = [
      ./home.nix
      {
        _module.check = false;
        _module.args = { inherit pkgs; };
      }
    ];
  };
  wrapperOf =
    home:
    lib.findFirst (
      package: package.name == "quest-backup"
    ) (throw "the account has no quest-backup") home.home.packages;
in
onLinux {
  # The hypha backup's own tests, which run as it builds: a run commits the
  # records, reading again only the hyphae whose files moved and scanning
  # only what no scan has read, with the same records committed and held
  # back as a run that read everything, a record gitleaks passed over held
  # back unless it reads it at a second look, and one held back whose
  # secret lies where gitleaks would cut a long file or on a line asking
  # gitleaks to allow it; it seals what's new as a bundle
  # only its recipients open and pushes it, a piece a push where it is
  # heavy and never while Joel is at the machine; a restore merges a chain
  # into the stores, and refuses one that would write outside them; and it
  # reads a dump and a chain the Python backup before it made.
  quest-backup-keeps-a-chain-it-opens-again = pkgs.callPackage ./package.nix { };

  # clippy finds nothing in the hypha backup, its tests included.
  quest-backup-passes-clippy = passesClippy "quest-backup-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );

  # A Mac runs the same crate, with clocks and signs of its own, and no
  # check runs on one, so clippy reads it as macOS would compile it.
  quest-backup-compiles-for-macos = compilesForMacos "quest-backup-compiles-for-macos" (
    pkgs.callPackage ./package.nix { }
  );

  # A failed backup says so only once nothing has landed for two hours,
  # and its notice is replaced by a later failure's and then by the next
  # success's, never left in front of a good backup; a run counts as a
  # success only when it exited 0 by itself, never when systemd stopped it,
  # and one that exited 77, with a heavy bundle waiting for Joel to be
  # away, starts a failure's two hours again, leaves when a backup last
  # landed as it was, and says what waits once nothing has landed for two
  # hours, over a failure's notice where one is shown; one that exited 75,
  # with another backup still running, starts the two hours again too and
  # says so once nothing has landed for two, never over a failure's
  # notice. Waits of the two kinds turn about say both once, as a failure
  # after hours left to another backup does, and the first run to find
  # bundles landed says so over a notice that says none had, where a
  # clock started with none kept, or nothing git could read of what was
  # pushed, is no landing in that run or a later one
  # (a-backup-that-works-again-says-so.sh).
  a-backup-that-works-again-says-so =
    pkgs.runCommandLocal "a-backup-that-works-again-says-so" { nativeBuildInputs = [ pkgs.git ]; }
      ''
        ${lib.getExe pkgs.bash} ${./a-backup-that-works-again-says-so.sh} ${./notice.sh}
        touch $out
      '';

  # An account that names a remote backs up every hour and leaves the
  # processor to Joel's apps: one core at most and less than a unit that
  # names no weight, in background.slice, started on one minute of the hour
  # with no delay drawn to carry it onto another timer's, and catching up
  # on an hour slept through. On 7 December it took 39.0 s of CPU in 54.7 s
  # as the hour turned, uncapped, and his apps waited past their bar
  # (home.nix). The timer is one the account's timers start, and what it
  # starts is the program's back-up, told its settings and four tries more,
  # whose waits the unit's two hours hold (src/cli/tests.rs counts them
  # against those two numbers); a switch leaves a run going. An account
  # that names no remote gets nothing. That the cap takes hold only a run
  # on a machine shows.
  quest-backup-yields-the-processor =
    let
      unit = watched.systemd.user.services.quest-backup.Service;
      timer = watched.systemd.user.timers.quest-backup.Timer;
    in
    holds "quest-backup-yields-the-processor"
      "The hypha backup may take more than one core, weighs as much as a unit that names no weight, runs outside background.slice, is timed for other than one minute of every hour or with a delay drawn at random, misses an hour slept through, has a timer nothing starts, runs other than a back-up told its settings with four tries more inside two hours, is restarted by a switch, or runs for an account that names no remote."
      (
        unit.CPUQuota or null == "100%"
        && unit.CPUWeight or 100 < 100
        && unit.Slice or null == "background.slice"
        && builtins.match ''\*-\*-\* \*:[0-5][0-9]:00'' timer.OnCalendar != null
        && !timer ? RandomizedDelaySec
        && timer.Persistent
        && watched.systemd.user.timers.quest-backup.Install.WantedBy == [ "timers.target" ]
        && lib.hasInfix "/bin/quest-backup back-up --config /nix/store/" (toString unit.ExecStart)
        && lib.hasSuffix "-quest-backup.json --retries 4" (toString unit.ExecStart)
        && toString unit.RuntimeMaxSec == "2h"
        && !watched.systemd.user.services.quest-backup.Unit.X-RestartIfChanged
        && !(unnamed.systemd.user.services ? quest-backup)
        && !(unnamed.systemd.user.timers ? quest-backup)
      );

  # The hourly run holds a high mark of 512 MiB, so the records and the
  # repository it reads give their pages back there, rather than out of
  # what Joel's apps hold, and no hard limit, whose kill would end a run
  # with no chance for git to take its lock files away. On 17 December a
  # run's reads grew background.slice's file pages by 895 MiB in a minute
  # and his apps waited 5.9 ms on memory in it (home.nix). That the mark
  # takes hold, and what a run costs under it, only a run on a machine
  # shows.
  the-hypha-backup-gives-back-the-pages-it-reads =
    let
      unit = watched.systemd.user.services.quest-backup.Service;
    in
    holds "the-hypha-backup-gives-back-the-pages-it-reads"
      "The hypha backup has no high mark at 512 MiB, so an hourly run's reads grow the page cache out of everyone's free memory, or it has a hard limit, whose kill would end a run with git's lock files left behind."
      ((unit.MemoryHigh or null) == "512M" && !(unit ? MemoryMax));

  # The unit, the program, the notice and a Mac's hourly script agree on
  # the two statuses that are neither a backup nor a failure. The unit
  # counts as no failure the status the program exits with when a heavy
  # bundle waits (src/cli/mod.rs), so a run that waits rings nothing, and
  # notice.sh reads the same status as a wait: with another number there a
  # run that waits would count as neither failed nor reached, and the
  # desktop would never say a bundle has waited two hours. The unit counts
  # as no failure the status of a run that left the hour to another backup
  # too, and the notice reads it as that: read as a failure it rings while a
  # checkpoint sent by hand goes up, and as a success it says the backup
  # works again when nothing has landed. A Mac's hourly script is held to
  # the same status, since it rings for any other (home.nix), and a Mac's
  # account is evaluated to see that its job runs that script and logs
  # where a Mac keeps logs, with no unit of Linux's beside it.
  #
  # The unit is tied to its notice: a failure starts the unit that says so,
  # every stop runs the notice with the state folder and then the
  # repository, and neither can fail the run.
  #
  # The signs of Joel at the machine are held to what their own modules
  # keep: the mark to the file swayidle-away makes and the minutes to the
  # file rhythm keeps, so a name changed there fails here, rather than
  # leaving the backup reading a file nothing writes. An account that keeps
  # neither is warned that only a call says he is there.
  #
  # It reads names, not a running machine: that rhythm's minutes parse and
  # that a-call-is-on answers from the unit's slice only a run on a machine
  # shows, in the sign its line names.
  nothing-heavy-backs-up-in-joels-day =
    let
      mark = "someone-at-the-machine";
      swayidleAway = builtins.readFile ../swayidle/away.sh;
      rhythm = builtins.readFile ../rhythm/src/keep.rs;
      program = builtins.readFile ./src/cli/mod.rs;
      pinned = builtins.readFile ./src/cli/tests.rs;
      notice = builtins.readFile ./notice.sh;
      home = builtins.readFile ./home.nix;
      waits = "77";
      left = "75";
      unit = watched.systemd.user.services.quest-backup.Service;
      says = watched.systemd.user.services.quest-backup-failed.Service;
      job = mac.launchd.agents.quest-backup.config;
      kept = "%S/quest-backup ${watched.jitsusama.quest-backup.repository}";
    in
    holds "nothing-heavy-backs-up-in-joels-day"
      "swayidle-away or rhythm no longer keep the mark and the minutes where the hypha backup is told they are; or an account that keeps both is warned it keeps none, or one that keeps neither isn't; or its unit calls a failure the status a run that waits for Joel to be away exits with, or the one a run that left the hour to another backup does, or its notice reads another status as either, or a Mac's hourly script rings for the second; or a failure or a stop no longer runs the notice with the state folder and the repository; or a Mac's job runs other than its hourly script, isn't started each hour, logs outside ~/Library/Logs, or has a unit of Linux's."
      (
        watched.systemd.user.services.quest-backup.Unit.OnFailure == [ "quest-backup-failed.service" ]
        && lib.hasPrefix "-/nix/store/" (toString unit.ExecStopPost)
        && lib.hasSuffix "/bin/quest-backup-notice stopped ${kept}" (toString unit.ExecStopPost)
        && lib.hasSuffix "/bin/quest-backup-notice failed ${kept}" (toString says.ExecStart)
        && lib.length job.ProgramArguments == 1
        && lib.hasSuffix "-quest-backup-hourly" (lib.head job.ProgramArguments)
        && lib.hasSuffix "/Library/Logs/quest-backup.log" job.StandardOutPath
        && job.StandardErrorPath == job.StandardOutPath
        && mac.launchd.agents.quest-backup.enable
        && job.StartInterval == 3600
        && !(mac.systemd.user.services ? quest-backup)
        && lib.hasInfix "here=\${XDG_RUNTIME_DIR:?}/${mark}\n" swayidleAway
        && lib.hasInfix ''.join("rhythm")'' rhythm
        && lib.hasInfix ''seen: state.join("seen")'' rhythm
        && lib.hasInfix ''mark: runtime.join("${mark}")'' rhythm
        && lib.hasInfix ''mark = "${mark}";'' home
        && lib.hasInfix ''seen = "''${stateHome}/rhythm/seen";'' home
        && watched.systemd.user.services ? swayidle-away
        && watched.systemd.user.services ? rhythm
        && !lib.any (lib.hasInfix "jitsusama.quest-backup") watched.warnings
        && lib.any (lib.hasInfix "jitsusama.quest-backup") unwatched.warnings
        && toString unit.SuccessExitStatus == "${left} ${waits}"
        && lib.hasInfix "pub const WAITS_FOR_AWAY: Exit = Exit::Refused;" program
        && lib.hasInfix "pub const LEFT_TO_ANOTHER: Exit = Exit::TryAgain;" program
        && lib.hasInfix "WAITS_FOR_AWAY.code(), LEFT_TO_ANOTHER.code()), (${waits}, ${left})" pinned
        && lib.hasInfix "\n    ${waits}) mode=waited ;;\n" notice
        && lib.hasInfix "\n    ${left}) mode=left ;;\n" notice
        && lib.hasInfix "\n    \${backUp} || [ $? -eq ${left} ] || /usr/bin/osascript " home
      );

  # What the hourly run couldn't use is refused where it's set, read from
  # each option's own type, so a type that stopped refusing, or refused too
  # much, fails: a remote that is empty or carries a credential, a machine
  # git couldn't name a branch by, a repository systemd would split or
  # expand, and a calendar other than one minute of every hour. Two
  # accounts are evaluated to see their refusals said: a Mac's naming no
  # machine, and one naming a remote and no recipient; the accounts the
  # other checks read are refused for neither.
  quest-backup-takes-only-what-it-can-run-with =
    let
      inherit (alone.options.jitsusama.quest-backup)
        remote
        machine
        repository
        calendar
        ;
      takes = option: lib.all option.type.check;
      refuses = option: values: !lib.any option.type.check values;
    in
    holds "quest-backup-takes-only-what-it-can-run-with"
      "The hypha backup's module takes a remote that is empty or carries a credential, a machine git can't name a branch by, a repository systemd would split, or a calendar other than one minute of every hour; refuses one of those it should take; or no longer refuses a Mac that names no machine or an account with no recipient, or refuses one that names both."
      (
        takes remote [
          null
          "https://git.example/someone/quests.git"
          "https://git.example:8443/some@one/quests.git"
          "ssh://git@git.example/someone/quests.git"
          "git@git.example:someone/quests.git"
          "/srv/git/quests.git"
        ]
        && refuses remote [
          ""
          "https://someone:word@git.example/quests.git"
          "HTTPS://someone:word@git.example/quests.git"
          "https://token@git.example/quests.git"
          "http://token@git.example/quests.git"
          "ssh://git:word@git.example/quests.git"
        ]
        && takes machine [
          null
          "a-machine"
          "Someones-MacBook-Pro"
          "machine.example"
        ]
        && refuses machine [
          ""
          "a machine"
          "-machine"
          ".."
          "a..b"
          "machine."
          "a/b"
          "a~1"
        ]
        && takes repository [ "/home/someone/.local/share/quest-backup/quests.git" ]
        && refuses repository [
          ""
          "quests.git"
          "/some one/quests.git"
          "/some%one/quests.git"
          "/some$one/quests.git"
          "/some;one/quests.git"
          "/some'one/quests.git"
          "/some\"one/quests.git"
          "/some\\one/quests.git"
        ]
        && takes calendar [
          "*-*-* *:26:00"
          "*-*-* *:00:00"
        ]
        && refuses calendar [
          "hourly"
          "*:26"
          "*-*-* *:60:00"
          "*-*-* *:0/15:00"
          "*-*-* 03:26:00"
        ]
        && refusedFor "names no machine on a Mac" namelessMac
        && refusedFor "no recipient" unopened
        && !refusedFor "" mac
        && !refusedFor "" watched
        && !refusedFor "" unwatched
      );

  # The program reads the settings the module writes, so a setting renamed
  # on one side alone fails here rather than at the next hourly run, and
  # the file holds what two accounts were told: the remote, the recipient
  # and the call program for both; the machine and an identity for the one
  # that names them and neither for the one that doesn't, whose file is the
  # one most accounts get; and the mark and the minutes only for the one
  # whose machine keeps them. Each account's own command reads its file,
  # the first with a shared flag before the command; a file typed by hand
  # is read in its place, and a line asking for help needs none
  # (reads-the-settings-it-is-given.sh).
  quest-backup-reads-the-settings-it-is-given =
    pkgs.runCommandLocal "quest-backup-reads-the-settings-it-is-given"
      { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        ${lib.getExe pkgs.bash} ${./reads-the-settings-it-is-given.sh} ${
          lib.escapeShellArgs [
            (wrapperOf watched)
            (wrapperOf unwatched)
          ]
        }
        touch $out
      '';
}
