# The hypha backup. Every hour it commits the quest records, the rules and
# memory into a local git repository, then pushes what's new as one
# age-encrypted git bundle onto this machine's own branch, age/<machine>, of
# a remote repository. A module names the remote and who can open a bundle:
#
#   jitsusama.quest-backup = {
#     remote = "https://git.example/someone/quests.git";
#     recipients = [ "age1tag1..." "age1fido2-hmac1..." ];
#     identities = [ "${config.xdg.configHome}/age/tpm.txt" ];
#   };
#
# With no remote, nothing runs. Only the machine's home realm is backed up:
# the quests and memory the harness keeps for a further realm the machine
# joins, under realms/<name>, go nowhere, since a realm's records cross to
# another's remote by nobody's say here. Each machine backs itself up; work
# moving between them is a restore, which merges rather than replacing:
#
#   quest-backup restore --from <machine> --dry-run
#   quest-backup restore --from <machine> --quest QEST-... --replace
#
# Paths in the frontmatter of quest documents are written with $HOME,
# $XDG_*_HOME and $TMPDIR in the backup and expanded for the machine
# restoring it, so a Mac's quest opens on Linux; prose is left as written. A
# restore keeps the stores as they were in
# $XDG_STATE_HOME/quest-backup/before-restore-<time>.
#
# A run costs what moved in the hour, not what the stores hold. It keeps,
# in the repository's folder, how each hypha's files stood when it read
# them and what the secret scan has said, so the next run opens only the
# hyphae whose files moved and scans only what no scan has read
# (src/records/unmoved.rs, src/scanned.rs). On 18 December 2026 a laptop's
# run cost 25 to 29 s of processor an hour whatever had moved, over 61,618
# records of which the hour changed 663. Either file lost, or a new build
# of the program, costs one run that reads everything.
#
# It stays bounded on its own. The local repository is packed after every
# run that wrote history. Every 400 bundles, or whenever the recipients change, the chain
# starts again from one full bundle, so a restore opens that many bundles at
# most and a new recipient can open everything. Seldom, since the remote is
# taken to keep every bundle ever pushed (src/chain/mod.rs). A bundle too
# heavy for one push, as a checkpoint's is, lands ahead of it a piece a push
# on landing/age/<machine>, and the next run carries on from the pieces
# there, so the machine's branch moves only once all of it is up.
#
# Nothing heavy goes up while Joel is at a Linux machine: on 4 December a
# 940 MiB checkpoint went up his home line at 14:00, in his working day. A
# chain 400 bundles long keeps growing a small bundle an hour until he has
# been away an hour, as at night, and starts again then, though nothing is
# new, or at 800 whatever. The hour is one the machine was awake to watch
# (src/away.rs): rhythm stops while it sleeps, so the first run after a
# night asleep reads nine hours without a sign of him as he sits down, and
# that run counts him there, for the pieces of a bundle already waiting too.
# No piece of a heavy bundle goes up while he is there, whatever made it, so
# a run that finds him back ends with 77, which is a run that reached the
# remote and left something waiting, and the bundles sealed after it wait
# behind it until he is away. The run's line names the sign of him that held
# it, so a sign stuck on reads differently from a day at the desk, and
# minutes that can't be read hold as a sign of him does; a bundle 24 runs in
# a row have held goes up with him there, and says so. Runs, not hours,
# since a laptop sleeps: a bundle held on a Friday is not a day late as he
# sits down on Monday. In a row, since a run that finds him away and drops a
# piece hasn't held anything, a bundle past its 24 among them. Once nothing
# has landed for two hours a run that waits says so on the desktop, once
# (notice.sh). quest-backup back-up --now sends what waits whether he is
# there or not, at the pace every push keeps. A run waits for one already
# going to end, then backs up what it left, so no run exits well having done
# nothing: asked to send now for as long as that takes, and otherwise ten
# minutes, after which it leaves the hour to the other and ends with 75;
# once nothing has landed for two hours such a run says so on the desktop
# too.
# He is there by the signs the session-log backup paces by: swayidle's
# mark, rhythm's minutes and a call (src/presence.rs), each named only
# where the account keeps it. A Mac keeps none of them and sends whether he
# is there or not.
#
# Whoever is there, no minute of a machine's pushes carries more than 60 MB
# of bundles, three pieces, this run's and the last's together
# (src/publish/pace.rs): Joel's rule for his home line is that a laptop
# sends no more than 100 MB in any minute, and the program can't tell which
# line it is on, so it keeps the pace on every line and on a Mac too. A
# checkpoint of 940 MiB so takes about twenty minutes at the least, asked
# for by hand or not, and a run's line says how long its pushes waited. A
# run stopped in the middle of a push leaves that push for the next to wait
# out, and a kept count that can't be read costs the next run a minute's
# wait rather than a minute of two runs' pushes. What it can't see is a
# clock set ahead between two runs.
#
# Pushes replace only what this machine last pushed, so no machine
# overwrites another's branch. Commits are never signed: nothing could
# check the signatures, and an hourly job mustn't depend on an interactive
# signing key. age keeps a reader out of a bundle for as long as no
# recipient's key leaks, but it doesn't sign one, so on a remote others can
# push to nothing vouches for a bundle: a machine that finds another's
# commit on its branch stops and says so, and a restore takes whatever the
# branch it is pointed at holds, into the rules and memory too.
#
# When something changes:
#
# - A rebuilt machine carries on its own chain by itself, as long as its
#   identity can open it.
# - A machine whose own key is gone, or a new one: name its new recipient
#   and switch, restore with a YubiKey, quest-backup restore --from
#   <machine> --yubikey, then carry its chain on once with quest-backup
#   back-up --yubikey --now; until then each hourly run refuses and says
#   so. Without --now the chain is carried on and sealed, and its one heavy
#   bundle waits for him to be away, as he isn't while he touches the key.
#   Each asks for the PIN and a touch once: a chain has a key of its own,
#   sealed to every recipient, and its bundles are sealed to that. A chain
#   carried on starts again with a key the machine makes.
# - A new recipient: name it and switch. The next run seals everything
#   again for it, and what it sealed goes up once he is away, or whoever is
#   there with quest-backup back-up --now; until it is up the remote holds
#   the old chain, which the new recipient can't open.
# - A new remote, as when the backup repository moves: every run asks what
#   the remote holds of this machine's chain, sealing or not, so the next
#   one finds no branch there and sends the chain from its start, each
#   bundle a push of its own and the checkpoint a piece a push, 16 MiB at
#   most, since one push of a whole chain weighs a gigabyte and a remote may
#   take far less. Its line says the remote held less than was last pushed;
#   the runs after the first step lands only count the bundles left. The
#   checkpoint waits for him to be away as any heavy bundle does, and goes
#   whoever is there with quest-backup back-up --now; each run until then
#   asks again and carries on from the pieces landed. A remote holding an
#   older copy of the chain since it last started again is sent only what
#   it lacks, the same way; one holding a copy from before that reads as
#   another machine's, and deleting the branch there has the next run send
#   the chain from its start. A run that can't ask the new remote says so
#   in its line, and fails only when it has something to send, which it has
#   until a remote found holding less holds the chain again.
# - A retired machine: delete its age/<machine> branch once nothing will be
#   restored from it.
# - "The hypha backup failed": nothing has landed for two hours, and the
#   log says why (journalctl --user -u quest-backup, or
#   ~/Library/Logs/quest-backup.log on a Mac, which says so at every failed
#   run). A run that's refused or can't push leaves everything as it was,
#   keeps the bundles that did land, and the next one tries again.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (pkgs.stdenv.hostPlatform) isDarwin isLinux;
  inherit (config.xdg) dataHome stateHome;
  cfg = config.jitsusama.quest-backup;
  package = pkgs.callPackage ./package.nix { };

  # What a run is told (src/settings.rs). The stores are where the harness
  # keeps them, found by XDG as it finds them, so a move in the harness
  # can't leave the backup reading an abandoned copy: a Mac's read the old
  # memory path from 2026-08-29.
  settings = pkgs.writeText "quest-backup.json" (
    builtins.toJSON {
      quests = "${dataHome}/pi/agentic-harness.pi/quest-workflow/quests";
      rules = "${dataHome}/pi/agentic-harness.pi/governance/rules.json";
      memory = "${stateHome}/agentic-harness/memory/memory.db";
      # Record versions read by hand and judged safe, kept local because
      # their paths name quest material.
      cleared = "${dataHome}/quest-backup/cleared";
      inherit (cfg)
        repository
        remote
        machine
        recipients
        identities
        ;
      # The signs of Joel at the machine, as the session-log backup names
      # them: swayidle-away's mark in the account's runtime folder, rhythm's
      # minutes, and a-call-is-on by its store path, so no profile has to
      # hold it. Linux only, where they are kept, and the mark and the
      # minutes only in an account that keeps them: minutes named and never
      # written read as minutes lost, which hold a heavy bundle as a sign of
      # him does (src/presence.rs).
      here = lib.optionalAttrs isLinux (
        {
          call = [ (lib.getExe (pkgs.callPackage ../calls/package.nix { })) ];
        }
        // lib.optionalAttrs keepsMark { mark = "someone-at-the-machine"; }
        // lib.optionalAttrs keepsMinutes { seen = "${stateHome}/rhythm/seen"; }
      );
    }
  );
  keepsMark = config.systemd.user.services ? swayidle-away;
  keepsMinutes = config.systemd.user.services ? rhythm;

  # The command, told its settings, for the account to back up by hand and
  # to restore. They are named in the environment, where the program reads
  # them for a line that names none (src/cli/mod.rs), and never on the
  # line: a shell can't tell how the kit reads its words, a command cut
  # short among them, and a --config put after them took the place of one
  # typed by hand and of a value left off the line's end.
  configured = pkgs.writeShellScriptBin "quest-backup" ''
    QUEST_BACKUP_CONFIG=${settings} exec ${lib.getExe package} "$@"
  '';

  # Whether a remote's address carries a credential: a password after a
  # user's name, or any name before the host of an http address, where a
  # token is given as the user as often as a user is.
  carriesCredential =
    remote:
    builtins.match "[A-Za-z][A-Za-z0-9+.-]*://[^/@]*:[^/@]*@.*" remote != null
    || builtins.match "[Hh][Tt][Tt][Pp][Ss]?://[^/@]*@.*" remote != null;
  address = lib.mkOptionType {
    name = "address";
    description = "a git remote's address that carries no credential";
    descriptionClass = "noun";
    check = remote: lib.isString remote && remote != "" && !carriesCredential remote;
    merge = lib.mergeEqualOption;
  };

  # A machine that has just woken runs the hour it slept through before its
  # network is back, and a busy uplink drops a push for minutes at a time,
  # so a run that can't reach the remote tries again 2, 5, 15 and 30
  # minutes apart before it counts as failed. That ends within the hour,
  # or, where each try's push stalls and git gives it up ten minutes on
  # (src/publish/mod.rs), within two, and an hourly start that finds the
  # last run still waiting is skipped. A push that hangs with nothing
  # moving, as one whose answer the remote cut short does, is ended half an
  # hour on with what it started, and the run tries again as after any
  # push that dropped (src/chain/mod.rs). A Linux machine's unit ends a run
  # of such tries at its two hours; a Mac's job has no limit, so there each
  # try runs its time out.
  backUp = "${lib.getExe package} back-up --config ${settings} --retries 4";

  # A run that fails says so where Joel will see it, since a backup that
  # quietly stops is how a Mac's memory went months stale. On Linux it
  # says so once nothing has landed for two hours, and the next run to
  # succeed replaces that notice with when it backed up again (notice.sh),
  # as a Mac's notifications can't be replaced. A run that waits for him
  # to be away says so there too, once nothing has landed for two hours.
  failed = "The hypha backup failed";
  notice = pkgs.writeShellApplication {
    name = "quest-backup-notice";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.git
      pkgs.libnotify
    ];
    text = builtins.readFile ./notice.sh;
  };
  # 75 is a run that left the hour to another backup still running
  # (src/cli/mod.rs), which failed at nothing. A Mac keeps no count of
  # them, so one left at a prompt there holds the hourly runs unsaid.
  backUpOnMac = pkgs.writeShellScript "quest-backup-hourly" ''
    ${backUp} || [ $? -eq 75 ] || /usr/bin/osascript -e ${lib.escapeShellArg "display notification \"See ~/Library/Logs/quest-backup.log.\" with title \"${failed}\""}
  '';
in
{
  options.jitsusama.quest-backup = {
    remote = lib.mkOption {
      description = ''
        The address of the git repository every machine pushes its chain
        to, each on a branch of its own. Null runs nothing. It carries no
        credential, since it is written to the store and handed to git on
        its command line: no password after a user's name, and no name at
        all before an http address's host, where a token goes as often as
        a user. The hourly run never asks, so the account's git signs in,
        by a credential helper or a key. Whoever else can push
        there can't open or forge a bundle, but can hold a machine's
        branch, which that machine's run then stops at and says.
      '';
      type = lib.types.nullOr address;
      default = null;
      example = "https://git.example/someone/quests.git";
    };
    recipients = lib.mkOption {
      description = ''
        Who can open a bundle: age recipients, a plugin's such as a TPM's
        age1tag1 or a YubiKey's age1fido2-hmac1 among them. A change to
        them seals the whole chain again at the next run.
      '';
      type = lib.types.listOf lib.types.str;
      default = [ ];
    };
    identities = lib.mkOption {
      description = ''
        The age identity files that open this machine's own chain, which
        every run carries on, and a chain restored from. Those a machine
        doesn't hold are passed over, so one list serves every machine.
      '';
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = lib.literalExpression ''[ "''${config.xdg.configHome}/age/tpm.txt" ]'';
    };
    machine = lib.mkOption {
      description = ''
        The machine, as its branch is named. Null asks the machine its
        host name at each run. A Mac's can change with the network, and a
        run under a new name sends the whole chain again to a branch of
        that name, so a Mac has to name itself. Letters, digits, `-`, `_`
        and single dots between them, which git takes in a branch's name.
      '';
      type = lib.types.nullOr (lib.types.strMatching "[A-Za-z0-9]([A-Za-z0-9_-]|\\.[A-Za-z0-9_-])*");
      default = null;
    };
    repository = lib.mkOption {
      description = ''
        The local repository the backup keeps its history and its chain
        in. A machine that moves it starts a new chain, and sends the
        remote all of it again. A path systemd hands on as one word: no
        space, quote, backslash, `%`, `$` or `;`.
      '';
      type = lib.types.strMatching "/[^[:space:]%$;'\"\\\\]+";
      default = "${dataHome}/quest-backup/quests.git";
      defaultText = lib.literalExpression ''"''${config.xdg.dataHome}/quest-backup/quests.git"'';
    };
    calendar = lib.mkOption {
      description = ''
        When a Linux machine's hourly run starts, as a systemd calendar of
        one minute of every hour. On the minute, with no delay drawn, since
        one machine runs it and has nobody to spread out from, and off the
        hour's turn, when most hourly timers start: on 7 December 2026 a run
        took 39 s of processor as the hour turned, on top of another hourly
        job's 68 s, and Joel's apps waited past their bar. The default is a
        minute no timer of core's starts on. A machine repository that
        knows its other timers names a minute none of them starts on.
      '';
      type = lib.types.strMatching ''\*-\*-\* \*:[0-5][0-9]:00'';
      default = "*-*-* *:26:00";
    };
  };

  config = lib.mkIf (cfg.remote != null) {
    assertions = [
      {
        assertion = cfg.recipients != [ ];
        message = "jitsusama.quest-backup names a remote but no recipient, so nothing could open a bundle.";
      }
      {
        assertion = isLinux || cfg.machine != null;
        message = "jitsusama.quest-backup names no machine on a Mac, whose host name can change with the network: a run under a new name would send the whole chain again to another branch.";
      }
    ];
    # Without both signs only a call says Joel is there, so a checkpoint
    # goes up in his day otherwise. A machine may mean that, as one nobody
    # sits at does, so it's said rather than refused.
    warnings =
      lib.optional (isLinux && !(keepsMark && keepsMinutes))
        "jitsusama.quest-backup holds a heavy bundle while Joel is at the machine, but this account keeps no swayidle-away mark or no rhythm minutes, so only a call says he's there and a checkpoint otherwise goes up whoever is at the machine: import core's swayidle and rhythm modules.";

    home.packages = [ configured ];

    # Hourly, since the records change a few files at a time and an hour is
    # the most work a lost laptop should cost. Its log is where a Mac keeps
    # an account's logs, a folder there before the job is: launchd makes no
    # folder for a log, and a job whose log it can't open never starts.
    launchd.agents.quest-backup = lib.mkIf isDarwin {
      enable = true;
      config =
        let
          log = "${config.home.homeDirectory}/Library/Logs/quest-backup.log";
        in
        {
          ProgramArguments = [ "${backUpOnMac}" ];
          StartInterval = 3600;
          ProcessType = "Background";
          LowPriorityIO = true;
          StandardOutPath = log;
          StandardErrorPath = log;
        };
    };

    systemd.user.services.quest-backup = lib.mkIf isLinux {
      Unit = {
        Description = "Back up the hyphae's records";
        OnFailure = [ "quest-backup-failed.service" ];
        # A switch leaves a run going, and the next hour's starts on the new
        # program: one restarted part way drops the piece it was sending and
        # begins its tries again.
        X-RestartIfChanged = false;
      };
      Service = {
        # Started once it runs, rather than once it ends as a oneshot is: on
        # 17 November a run whose pushes kept failing held its start job
        # open for over an hour after boot, which kept the user manager
        # "starting", and home-manager skips reloading user services then,
        # so a switch's user side was skipped. A run still going is bounded
        # by its limit.
        Type = "exec";
        ExecStart = backUp;
        # Its tries end within the hour, or just inside two where every
        # try's push stalls (backUp), and a checkpoint landing piece by
        # piece keeps every piece that got through, so a run past two hours
        # is stuck, and the next one carries on from where it was. It waits
        # ten minutes of them at most for another backup to end. One stopped
        # at the limit is logged as "Service reached runtime time limit" and
        # fails, so the failure notice counts it; git takes its lock files
        # away as SIGTERM ends it, a push or an ask of the remote is ended
        # outright and writes nothing in the repository, and the run's own
        # lock goes with the process.
        RuntimeMaxSec = "2h";
        # 77 is a run that left a heavy bundle waiting for Joel to be away:
        # not a failure, so no failure notice, and not 0, so notice.sh's
        # stopped says what waits rather than that it backed up. 75 is a run
        # that did nothing, since another backup was still running after ten
        # minutes: not a failure either, and notice.sh says so only once
        # nothing has landed for two hours.
        SuccessExitStatus = "75 77";
        # After every run, as systemd says to what runs once a service stops
        # how it ended; notice.sh's stopped counts only a run that exited 0,
        # 75 or 77 by itself. Never failing the run: a desktop that can't be
        # told is no reason to call a good backup failed.
        ExecStopPost = "-${lib.getExe notice} stopped %S/quest-backup ${cfg.repository}";
        StateDirectory = "quest-backup";
        # Batch work, so Joel's apps come first: its gitleaks run once took
        # 13.9 s of CPU in a second from app.slice and stalled them 184 ms.
        Slice = "background.slice";
        Nice = 19;
        IOSchedulingClass = "idle";
        # One core at most, and half a neighbour's weight in its slice, as
        # code-health has: on 7 December a run took 39.0 s of CPU in 54.7 s
        # as the hour turned, on top of code-health's 67.6 s, and Joel's
        # apps waited on the CPU past their bar. Nice orders only what
        # shares a group with it, which his apps don't.
        CPUQuota = "100%";
        CPUWeight = 50;
        # A run reads the records and its repository through this unit as
        # file pages, which came out of everyone's free memory: at 13:28Z on
        # 17 December one grew background.slice's file pages by 895 MiB in a
        # minute, of a peak of 1.3 GiB, free memory fell to 501 MiB, kswapd
        # took 490,482 pages, and Joel's apps waited 5.9 ms on memory in
        # that minute with nothing else to name it. Past this mark the
        # kernel takes those pages back from the run instead, as it does
        # from cadence's hour. What the run holds of its own that hour is
        # not on record: one that needs more is slowed and swaps, and shows
        # as a run twice as long or one ended at its two hours. No hard
        # limit: a kill gives git no chance to take its lock files away.
        MemoryHigh = "512M";
      };
    };

    systemd.user.services.quest-backup-failed = lib.mkIf isLinux {
      Unit.Description = "Say that the hypha backup failed";
      Service = {
        Type = "oneshot";
        Slice = "background.slice";
        ExecStart = "${lib.getExe notice} failed %S/quest-backup ${cfg.repository}";
        StateDirectory = "quest-backup";
      };
    };

    # Persistent, so an hour slept through runs on waking. A run owed on
    # waking starts as the machine wakes, and a try again after a dropped
    # push when its wait ends, so either can still meet another timer's
    # start, whatever minute the calendar names.
    systemd.user.timers.quest-backup = lib.mkIf isLinux {
      Unit.Description = "Back up the hyphae's records every hour";
      Timer = {
        OnCalendar = cfg.calendar;
        Persistent = true;
      };
      Install.WantedBy = [ "timers.target" ];
    };
  };
}
