# The checks of cadence, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves. Long because it's
# one set, each of cadence's checks beside the comment saying why it holds,
# and the root gathers a folder's checks from its one checks.nix.
{
  exampleLaptop,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  ...
}:
let
  # The files the keys check reads: cadence's copies of spend-watch's keys,
  # then spend-watch's own, then the main.rs that hands cadence its runtime
  # folder, in the order reads-the-keys.sh takes them.
  keysRead = builtins.concatStringsSep " " [
    "${./src/hour/measures/unbilled.rs}"
    "${./src/hour/measures/unresolved.rs}"
    "${./src/watch/budgets.rs}"
    "${../spend-watch/src/collection.rs}"
    "${../spend-watch/src/detect/billing.rs}"
    "${../spend-watch/src/standing.rs}"
    "${../spend-watch/src/status.rs}"
    "${../spend-watch/src/config.rs}"
    "${../spend-watch/src/daemon.rs}"
    "${./src/main.rs}"
    "${./src/hour/measures/listed.rs}"
    "${../spend-watch/src/rent_kept.rs}"
  ];
  runs = import ../home-manager/timed.nix { inherit lib; };
  # cadence's options, read from its module evaluated alone, since a
  # home-manager user's options are those of the shared modules only, and
  # cadence is imported per machine. Only their declarations are read, so
  # what the module sets for options declared elsewhere goes unchecked.
  alone = lib.evalModules {
    modules = [
      (import ./home.nix { quickshell = { }; })
      {
        _module.check = false;
        _module.args = { inherit pkgs; };
      }
    ];
  };
in
# cadence reads Linux's pressure files and systemd's journal, and builds
# only there.
onLinux {
  # cadence's tests run as it builds: a merge reads its pull request and
  # parents, docs alone are tests only and the kernel or the lock is boot;
  # the follower's look names the core it built over the one it asked at,
  # a switch by hand counts as the follower's do and ends a hold, an ask
  # with no end is under way and a switch put off for a call waits;
  # runs, pressure, memory, a machine-wide kill and the net's round are read
  # from their records; a merge off the machine past twenty minutes, slow
  # VM waits, high pressure, a fresh kill and the net's lag at each doubling
  # are each asked about once; an overdue card is asked for; a question
  # unanswered twenty minutes, or a watcher gone ten, goes to the orchestrator
  # once; a question lands whole and wakes a parked session; the card says
  # the hour's merges, switches and runs; a failed fetch of core is tried
  # again, and a second failure leaves the tick to go on; of the
  # orchestrators and their sessions, one that crashed is revived, one a
  # live pi host holds runs, and one ended or done is left, once per
  # address, not twice in ten minutes nor past three an hour; and of the
  # day, crashes, failed units, kills, pressure and switches are read from
  # their records and each repository's figures from code-health's file, a
  # figure past its bar or worse than the days before by a fifth and its
  # floor, a repository's by any rise past its floor, and a crash or
  # failure not seen before are found, too few days before judge nothing,
  # the note keeps to ten lines and says a late finding first, pieces the
  # laptop built for want of the builders are counted apart from the light
  # ones, the launcher's openings, keys and changes are read from its
  # lines, each key weighed alike, and a day without them has none; of the
  # ledger, a finding goes to the longest prefix's owner, is kept once and
  # closes two days after its last, each owner is told once in one message,
  # and a finding its owner isn't on is said once; of the units, a loop of three
  # restarts in fifteen minutes, other than retries on a status the unit
  # names for them (13 November's slack-unreads, replayed), is told at the
  # tick after its third, once a spell, a failed unit from when it
  # failed, a daemon signed out at once and one silent or unreachable once it
  # holds, each with its last error and owner; and of the axes, each reading
  # is parsed from the card, the measure, the mesh, the notices and niri, a
  # figure past its bar marks its axis with its owner, a reading nothing
  # measures says so, and an axis is found by the start of its name; and of
  # its code, a JSON record it keeps is named in one of its files outside
  # its tests, or waits on a list with the files naming it now.
  cadence-asks-when-a-target-slips = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in cadence, its tests included.
  cadence-passes-clippy = passesClippy "cadence-passes-clippy" (pkgs.callPackage ./package.nix { });
  # The hour's unit holds a high mark of 512 MiB, so the journals and
  # history it reads give their pages back there, no hard limit, whose kill
  # would lose the card, and a timeout, so a throttled hour can't hold back
  # the next; what the mark bought was measured on 19 November, as home.nix
  # says.
  cadence-hour-gives-back-the-pages-it-reads =
    let
      services = exampleLaptop.config.home-manager.users.joel.systemd.user.services;
      service = services.cadence-hour.Service;
    in
    holds "cadence-hour-gives-back-the-pages-it-reads"
      "cadence-hour has no high mark at 512 MiB, so its reads grow the page cache by gigabytes unchecked, or it has a hard limit, whose kill would lose the card, or no timeout, so a throttled hour can hold back the next."
      (
        (service.MemoryHigh or null) == "512M"
        && !(service ? MemoryMax)
        && (service.TimeoutStartSec or null) == "30min"
      );
  # The hour's timer starts in a minute of its own, to the second: one
  # minute of each hour, which is not ten past and which no other timer
  # the account installs ever starts in, with no more than a second for
  # systemd to move the start in and no delay drawn at random. At ten past
  # the account's five- and ten-minute timers and the list of open work
  # start with it: on 18 December at 19:10 UTC ten other units started
  # within 15 ms of the hour, the hour ran at its 512 MiB high mark, and
  # Joel's apps stalled 13 ms in that minute, against under a quarter of
  # a millisecond in the ten-pasts read before it. The start is held to
  # the second so the laptop's memory rows compare from one hour to the
  # next. A timer that starts in every minute is left out, since no minute
  # is free of it, as is one with no calendar, which starts by the boot's
  # clock. A calendar is read as systemd reads its minute, whatever its
  # hour or day, so a timer that starts in that minute once a day counts;
  # one this can't read is said, never passed over. It reads the example
  # laptop's timers, so one a machine's own repository adds goes unread.
  # Stand-in timers, each wrong one way, must each be refused in its own
  # words, and ones right in each way allowed must each pass.
  cadence-hour-starts-in-a-minute-of-its-own =
    let
      # The calendars systemd reads as a time on the hour.
      onTheHour = [
        "hourly"
        "daily"
        "weekly"
        "monthly"
        "quarterly"
        "semiannually"
        "yearly"
        "annually"
      ];
      whole = lib.range 0 59;
      # A minute as written, or null for what is none.
      minute =
        text:
        let
          read = if builtins.match "[0-9]{1,2}" text == null then null else lib.toIntBase10 text;
        in
        if read != null && read > 59 then null else read;
      # The minutes one entry of a minute's list names: a minute, or a
      # range of them, alone or with a step, which repeats a lone minute
      # to the hour's end and a range to its own. Null for one systemd
      # wouldn't read, a star with a step among them.
      entry =
        item:
        let
          stepped = lib.splitString "/" item;
          span = lib.splitString ".." (lib.head stepped);
          steps = lib.length stepped == 2;
          first = minute (lib.head span);
          step = if steps then minute (lib.last stepped) else 1;
          last =
            if lib.length span == 2 then
              minute (lib.last span)
            else if steps then
              59
            else
              first;
        in
        if item == "*" then
          whole
        else if
          lib.length stepped > 2
          || lib.length span > 2
          || lib.elem null [
            first
            step
            last
          ]
          || step == 0
        then
          null
        else
          lib.filter (one: lib.mod (one - first) step == 0) (lib.range first last);
      # The minutes of the hour one calendar starts a timer in, or null
      # for one this can't read: its time is the word holding a colon,
      # and its minute the second part of that.
      minutes =
        calendar:
        let
          times = lib.filter (lib.hasInfix ":") (lib.splitString " " calendar);
          parts = lib.splitString ":" (lib.last times);
          entries = map entry (lib.splitString "," (lib.elemAt parts 1));
        in
        if lib.elem calendar onTheHour then
          [ 0 ]
        else if calendar == "minutely" then
          whole
        else if lib.length times != 1 || lib.elem null entries then
          null
        else
          lib.unique (lib.concatLists entries);
      # Every minute a timer's calendars start it in, none for a timer
      # with no calendar, or null where one of them can't be read.
      startsIn =
        timer:
        let
          each = map minutes (lib.toList (timer.Timer.OnCalendar or [ ]));
        in
        if lib.elem null each then null else lib.unique (lib.concatLists each);
      # The spans that leave systemd a second or less to move a start in,
      # as core writes them.
      toTheSecond = [
        "1us"
        "1ms"
        "1s"
      ];
      problemsOf =
        timers:
        let
          # A target given as one name, not a list, installs it as well.
          installed = lib.filterAttrs (
            _: timer:
            lib.concatMap (key: lib.toList (timer.Install.${key} or [ ])) [
              "WantedBy"
              "RequiredBy"
            ] != [ ]
          ) timers;
          hour = installed.cadence-hour;
          own = startsIn hour;
          others = lib.mapAttrs (_: startsIn) (lib.removeAttrs installed [ "cadence-hour" ]);
          said = timer: builtins.toJSON (timer.Timer.OnCalendar or null);
          shared = lib.filterAttrs (
            _: theirs: theirs != null && theirs != whole && lib.any (one: lib.elem one own) theirs
          ) others;
          moved = lib.filter (key: hour.Timer ? ${key}) [
            "RandomizedDelaySec"
            "RandomizedOffsetSec"
            "FixedRandomDelay"
          ];
        in
        if !(installed ? cadence-hour) then
          [ "no installed timer starts cadence-hour, so the hour is never measured" ]
        else if own == null then
          [ "cadence-hour's calendar ${said hour} is one this check can't read" ]
        else
          lib.optional (lib.length own != 1) (
            "cadence-hour starts in ${toString (lib.length own)} minutes of the hour, not one, "
            + "so the hour is measured more than once or never"
          )
          ++ lib.optional (lib.elem 10 own) (
            "cadence-hour starts at ten past, with the crowd of five- and ten-minute timers that "
            + "stalled Joel's apps 13 ms in one minute on 18 December"
          )
          ++ lib.mapAttrsToList (
            name: _:
            "cadence-hour starts in a minute ${name} starts in too (${said installed.${name}}), "
            + "so the two take memory at once while Joel works"
          ) shared
          ++ lib.mapAttrsToList (
            name: _:
            "${name}'s calendar ${said installed.${name}} is one this check can't read, "
            + "so it may start with cadence-hour unseen"
          ) (lib.filterAttrs (_: theirs: theirs == null) others)
          ++ lib.optional (!lib.elem (hour.Timer.AccuracySec or null) toTheSecond) (
            "cadence-hour's AccuracySec ${builtins.toJSON (hour.Timer.AccuracySec or null)} lets "
            + "systemd move its start by more than a second, so the laptop's memory rows no "
            + "longer compare from one hour to the next"
          )
          ++ map (
            key: "cadence-hour's ${key} moves its start at random, so no two hours' rows compare"
          ) moved;
      at = calendar: {
        Timer.OnCalendar = calendar;
        Install.WantedBy = [ "timers.target" ];
      };
      hourAt =
        calendar:
        lib.recursiveUpdate (at calendar) {
          Timer.AccuracySec = "1s";
        };
      # The hour at thirteen past, its Timer section holding `timer` too.
      hourWith = timer: lib.recursiveUpdate (hourAt "*:13") { Timer = timer; };
      timers = {
        cadence-hour = hourAt "*-*-* *:13:00";
        cadence = at "*:02/5";
        cadence-day = at "*-*-* 18:00:00";
        every-minute = at "*:*:10";
      };
      # Each stand-in, wrong one way, and words its refusal must hold.
      refused = {
        "the hour at ten past" = {
          timers = timers // {
            cadence-hour = hourAt "*-*-* *:10:00";
          };
          says = "cadence-hour starts at ten past";
        };
        "the hour in a minute the tick's step reaches" = {
          timers = timers // {
            cadence-hour = hourAt "*:12";
          };
          says = "a minute cadence starts in too (\"*:02/5\")";
        };
        "the hour in a minute another module's timer starts in" = {
          timers = timers // {
            open-work = at "*:13";
          };
          says = "a minute open-work starts in too";
        };
        "a timer that starts in its minute once a day, in another zone" = {
          timers = timers // {
            daily-read = at "Mon..Fri *-*-* 06:13 UTC";
          };
          says = "a minute daily-read starts in too";
        };
        "a range with a step, and a list, that each reach its minute" = {
          timers = timers // {
            ranged = at "*:01..20/6";
            listed = at "*-*-* 05,11:03,13:00";
            missing = at "*:01..12/6";
          };
          says = "a minute ranged starts in too";
          also = [ "a minute listed starts in too" ];
          unsaid = [ "missing" ];
        };
        "one of a timer's two calendars in its minute" = {
          timers = timers // {
            twice = at [
              "*:40"
              "*:13"
            ];
          };
          says = "a minute twice starts in too";
        };
        "the hour on the hour by a shorthand, with the day's read" = {
          timers = timers // {
            cadence-hour = hourAt "hourly";
          };
          says = "a minute cadence-day starts in too";
        };
        "the hour in two minutes" = {
          timers = timers // {
            cadence-hour = hourAt "*:13,43";
          };
          says = "starts in 2 minutes of the hour";
        };
        "the hour in every minute" = {
          timers = timers // {
            cadence-hour = hourAt "*:*:00";
          };
          says = "starts in 60 minutes of the hour";
        };
        "the hour with no calendar" = {
          timers = timers // {
            cadence-hour = hourWith {
              OnCalendar = [ ];
              OnBootSec = "1h";
            };
          };
          says = "starts in 0 minutes of the hour";
        };
        "the hour's calendar one systemd wouldn't read" = {
          timers = timers // {
            cadence-hour = hourAt "*:*/13";
          };
          says = "cadence-hour's calendar \"*:*/13\" is one this check can't read";
        };
        "another's calendar no reading takes" = {
          timers = timers // {
            odd = at "*:61";
            odder = at "thirteen past";
          };
          says = "odd's calendar \"*:61\" is one this check can't read";
          also = [ "odder's calendar \"thirteen past\" is one this check can't read" ];
        };
        "half a minute for systemd to move the start in" = {
          timers = timers // {
            cadence-hour = hourWith { AccuracySec = "30s"; };
          };
          says = "cadence-hour's AccuracySec \"30s\" lets systemd move its start";
        };
        "systemd's own minute to move the start in" = {
          timers = timers // {
            cadence-hour = at "*:13";
          };
          says = "cadence-hour's AccuracySec null lets systemd move its start";
        };
        "a start delayed at random" = {
          timers = timers // {
            cadence-hour = hourWith { RandomizedDelaySec = "5min"; };
          };
          says = "cadence-hour's RandomizedDelaySec moves its start at random";
        };
        "no installed timer for the hour" = {
          timers = timers // {
            cadence-hour = lib.removeAttrs (hourAt "*:13") [ "Install" ];
          };
          says = "no installed timer starts cadence-hour";
        };
      };
      # Each stand-in right in a way the check allows, which it must pass.
      accepted = {
        "timers as they should be" = timers;
        "a timer in its minute that nothing installs" = timers // {
          resting = lib.removeAttrs (at "*:13") [ "Install" ];
        };
        "timers in every minute, by a star and by a shorthand" = timers // {
          starred = at "*:*:00";
          short = at "minutely";
        };
        "a timer with no calendar" = timers // {
          booted = lib.recursiveUpdate (at [ ]) { Timer.OnBootSec = "13min"; };
        };
        "timers at its hour and its second, in other minutes" = timers // {
          hourly = at "13:00";
          seconds = at "*:14:13";
          ranged = at "*:14..59";
          stepped = at "*:03/20";
        };
        "the hour held to a microsecond, in another minute of its own" = timers // {
          cadence-hour = hourWith {
            OnCalendar = "*:11";
            AccuracySec = "1us";
          };
        };
      };
      unrefused = lib.attrNames (
        lib.filterAttrs (
          _: case:
          let
            said = problemsOf case.timers;
          in
          !lib.all (says: lib.any (lib.hasInfix says) said) ([ case.says ] ++ case.also or [ ])
          || lib.any (unsaid: lib.any (lib.hasInfix unsaid) said) (case.unsaid or [ ])
        ) refused
      );
      overrefused = lib.attrNames (lib.filterAttrs (_: timers: problemsOf timers != [ ]) accepted);
      problems =
        problemsOf exampleLaptop.config.home-manager.users.joel.systemd.user.timers
        ++ map (name: "the check no longer refuses ${name}") unrefused
        ++ map (name: "the check refuses ${name}, which it should pass") overrefused;
    in
    holds "cadence-hour-starts-in-a-minute-of-its-own" (lib.concatStringsSep "; " problems) (
      problems == [ ]
    );
  # The hour's unit is told of the file of work named for sessions, which
  # holds each session's address and its work's words as the account
  # names them, and names none until one is named: without the line the
  # hour names none, and a session doing a long piece of work asked of it
  # has the orchestrator asked each hour to steer it. The example laptop
  # names none, so the same machine naming one proves the account's words
  # reach the unit, where a unit handed the empty file whatever was named
  # passed. And a line that could name nobody, an address the hour would
  # match no landing to or words it would drop, is refused where it's
  # set. Each is set as an account sets it, through the module system,
  # so a line under `lib.mkIf` or at a priority is read as its words: a
  # check on the raw definitions refused those, naming no line.
  cadence-hour-is-told-the-named-work =
    let
      named = import ./named-work.nix { inherit lib pkgs; };
      # What the option holds once `definition` is set for it.
      set =
        definition:
        (lib.evalModules {
          modules = [
            { options.named = named.option; }
            { named = definition; }
          ];
        }).config.named;
      takes = definition: (builtins.tryEval (builtins.deepSeq (set definition) true)).success;
      work = {
        ABC123 = "a split of words";
      };
      naming = exampleLaptop.extendModules {
        modules = [ { home-manager.users.joel.jitsusama.cadence.namedWork = work; } ];
      };
      # What the hour's unit names the file as on a machine: the words
      # alone, since a check's condition may not name a derivation.
      told =
        machine:
        let
          user = machine.config.home-manager.users.joel;
          environment = user.systemd.user.services.cadence-hour.Service.Environment or [ ];
        in
        map builtins.unsafeDiscardStringContext (
          lib.filter (lib.hasPrefix "CADENCE_NAMED_WORK=") environment
        );
      handed = set: builtins.unsafeDiscardStringContext (named.environment set);
      taken = [
        { }
        work
        { ABCDEF12 = " words with blanks round them "; }
        { WCJQSG = "capitals alone"; }
        { ABC1234 = "seven of them"; }
        { ABC123 = lib.mkIf true "set on a condition"; }
        { ABC123 = lib.mkDefault "set as a default"; }
        { ABC123 = lib.mkForce "set over the others"; }
        { ABC123 = "words a line end closes\n"; }
      ];
      refused = [
        { abc123 = "small letters"; }
        { "ABC123 " = "a blank beside it"; }
        { ABCDEFGH9 = "nine of them"; }
        { ABC12 = "five of them"; }
        { "123456" = "digits alone"; }
        {
          ABC123 = "a good line";
          abc123 = "beside a bad one";
        }
        {
          ABC123 = "a good line";
          ABC124 = " ";
        }
        { ABC123 = lib.mkForce ""; }
        { ABC123 = ""; }
        { ABC123 = "  "; }
        { ABC123 = "a\tb"; }
        { ABC123 = "a\nb"; }
        { ABC123 = 3; }
      ];
    in
    holds "cadence-hour-is-told-the-named-work"
      "cadence-hour isn't told of the file of named work, once and by the name the hour reads, the file doesn't hold each session and its work's words as the account names them, work is named where the account names none, the option takes a name that is no address or words no line can hold, or it refuses a line set on a condition or at a priority, so a session on a long piece of work asked of it is counted with the rest and the orchestrator is asked to steer it."
      (
        lib.hasPrefix "CADENCE_NAMED_WORK=/nix/store/" (handed { })
        && told exampleLaptop == [ (handed { }) ]
        && told naming == [ (handed work) ]
        && handed work != handed { }
        && alone.options.jitsusama.cadence.namedWork.default == { }
        && (named.file work).text == ''{"ABC123":"a split of words"}''
        && lib.all takes taken
        && !lib.any takes refused
        && set { ABC123 = lib.mkForce "a split of words"; } == work
        && set { ABC123 = lib.mkIf false "taken out"; } == { }
      );
  # The hour asks nix-store for the closure of the build each service's unit
  # names, so its PATH holds the account's Nix: without it every service
  # would read as one cadence can't judge, and every merge reaching one
  # would wait.
  cadence-hour-finds-nix-store =
    let
      user = exampleLaptop.config.home-manager.users.joel;
      nix = if user.nix.package != null then user.nix.package else pkgs.nix;
      # The path alone, since a check's condition may not name a derivation.
      bin = builtins.unsafeDiscardStringContext "${pkgs.lib.getBin nix}/bin";
      environment = user.systemd.user.services.cadence-hour.Service.Environment or [ ];
    in
    holds "cadence-hour-finds-nix-store"
      "cadence-hour's PATH holds no Nix, so it can't list the closure of the build any service's unit names, and every service reads as unread."
      (
        pkgs.lib.any (
          entry:
          pkgs.lib.hasPrefix "PATH=" entry
          && pkgs.lib.hasInfix bin (builtins.unsafeDiscardStringContext entry)
        ) environment
      );
  # `askRulings = false` writes the file ruled.rs reads as the asks about
  # claims of his rule switched off, under the name ruled.rs gives it, and
  # left on writes none: a name the two didn't share would leave the asks
  # on whatever the option said. It's forced, so a switch made by hand first
  # can't stop the activation that declares it.
  cadence-asks-about-his-rulings-switch-off =
    let
      name = "cadence/rulings-asks-off";
      named = "pub const SWITCHED_OFF: &str = \"${name}\";";
      source = builtins.readFile ./src/hour/measures/ruled.rs;
      files = laptop: laptop.config.home-manager.users.joel.xdg.configFile or { };
      off = exampleLaptop.extendModules {
        modules = [ { home-manager.users.joel.jitsusama.cadence.askRulings = false; } ];
      };
    in
    holds "cadence-asks-about-his-rulings-switch-off"
      "askRulings = false doesn't write, forced, the file ruled.rs reads as the asks switched off, or left on writes it, so the option doesn't reach the hour."
      (
        lib.hasInfix named source
        && (files off) ? "${name}"
        && ((files off).${name}.force or false)
        && !((files exampleLaptop) ? "${name}")
      );
  # The misses' owners, and the orchestrator its cites, are spared by default, so the example
  # laptop, which leaves `askMisses` and `askDates` unset, writes each file
  # spared.rs reads, forced, and each option set true writes its own none:
  # a name the two didn't share, or a default left on, would ask the owners
  # whatever was meant.
  cadence-spares-the-misses-and-dates-owners-by-default =
    let
      source = builtins.readFile ./src/hour/measures/misses/spared.rs;
      files = laptop: laptop.config.home-manager.users.joel.xdg.configFile or { };
      spares =
        option: constant: name:
        let
          on = exampleLaptop.extendModules {
            modules = [ { home-manager.users.joel.jitsusama.cadence.${option} = true; } ];
          };
        in
        lib.hasInfix "pub const ${constant}: &str = \"${name}\";" source
        && (files exampleLaptop) ? "${name}"
        && ((files exampleLaptop).${name}.force or false)
        && !((files on) ? "${name}");
    in
    holds "cadence-spares-the-misses-and-dates-owners-by-default"
      "askMisses or askDates left unset doesn't write, forced, the file spared.rs reads as its asks switched off, or set true writes it, so the option doesn't reach the hour."
      (
        spares "askMisses" "SWITCHED_OFF" "cadence/misses-asks-off"
        && spares "askDates" "DATES_OFF" "cadence/dates-asks-off"
      );
  # An owner line goes whole into each unit's command, which no shell
  # reads, and to owners.txt, a line each: a bare `hour:` would name every
  # measure of the hour's, systemd reads a `%` as a specifier, may take a
  # `$` for a variable and unescapes a backslash, and an `=` in a prefix,
  # a newline or a return would split one line into what was never typed.
  # Each is refused, by its own line's assertion, each mark tried in a
  # prefix and in an address, and plain lines, one with no address and
  # the reader of a None among them, are not. The reader of a None is
  # held to an address's form besides, as the hour holds it, each way
  # one misses it refused and one set in spaces, or left blank, taken:
  # two such words are tried on a machine, a lower-case one and one all
  # digits, which the rule refuses by a clause each, to show it is that
  # rule the machine asks, and the rest on the rule itself (owners.nix),
  # from the list a test of the hour's own reads (tests/readers.json,
  # src/hour/measures/owner.rs).
  # Given an orchestrator, the tick's, the day's and the hour's units each
  # carry a plain line whole, as one argument after `--owner`. The same
  # machine names the file of open-work counts, which the hour's unit
  # carries after `--open-work`: dropped from the unit, the card's lines
  # for it never showed and nothing said so. A machine that names no
  # file hands its hour `--open-work none`: handed no flag at all, the
  # timer's hour read as one typed by hand, which closes no ask as a
  # file no longer named.
  cadence-refuses-owners-it-would-misread =
    let
      account =
        settings:
        (exampleLaptop.extendModules {
          modules = [ { home-manager.users.joel.jitsusama.cadence = settings; } ];
        }).config.home-manager.users.joel;
      refused =
        owners:
        lib.length (
          lib.filter (check: !check.assertion && lib.hasPrefix "jitsusama.cadence.owners:" check.message)
            (account { inherit owners; }).assertions
        );
      inherit (import ./owners.nix { inherit lib; }) reader;
      words = lib.importJSON ./tests/readers.json;
      asked = account {
        orchestrator = "ABOVE";
        owners."hour:apps:launcher" = "ADDRESS";
        openWork = "/kept/open-work-counts.json";
      };
      unnamed = account {
        orchestrator = "ABOVE";
        openWork = null;
      };
      carries =
        unit:
        lib.hasInfix " --owner 'hour:apps:launcher=ADDRESS'" (
          toString asked.systemd.user.services.${unit}.Service.ExecStart
        );
    in
    holds "cadence-refuses-owners-it-would-misread"
      "An owner line that is a bare `hour:`, or holds a `%`, a `$`, a backslash, a return or a newline in its prefix or its address, or an `=` in its prefix, isn't refused, or a plain one is, or a `nones` line naming what is no address is taken or one naming an address isn't, or the tick's, the day's or the hour's unit doesn't carry a plain one as one argument, or the hour's unit doesn't carry the open-work counts' file, or doesn't end `--open-work none` where no file is named."
      (
        lib.all carries [
          "cadence"
          "cadence-day"
          "cadence-hour"
        ]
        && lib.hasInfix " --open-work /kept/open-work-counts.json" (
          toString asked.systemd.user.services.cadence-hour.Service.ExecStart
        )
        && lib.hasSuffix " --open-work none" (
          toString unnamed.systemd.user.services.cadence-hour.Service.ExecStart
        )
        &&
          refused {
            "hour:" = "ADDRESS";
            "hour:apps:100%" = "ADDRESS";
            "crashes" = "$ADDRESS";
            "unit:a=b" = "ADDRESS";
            "switch." = "ADDRESS\n";
            "failed:$x" = "ADDRESS";
            "review" = "100%";
            "oom.\n" = "ADDRESS";
            "unit:a\\b" = "ADDRESS";
            "pressure." = "ADD\\RESS";
            "down:\r" = "ADDRESS";
            "nones" = "ADDRESS\r";
          } == 12
        &&
          refused {
            "hour:apps:launcher" = "ADDRESS";
            "hour:apps:call" = "";
            "crashes" = "A=B";
            "nones" = "READER";
          } == 0
        && refused { "nones" = "reader"; } == 1
        && refused { "nones" = "123456"; } == 1
        && words.refused != [ ]
        && !lib.any reader words.refused
        && lib.all reader (words.reader ++ words.none)
      );
  # Reviving needs someone to tell. The tick is given its orchestrator
  # only beside a watcher, so a machine set `revive.restart` with either
  # missing revived nothing and nothing said so. One with no watcher
  # and one with no orchestrator are each refused, by the assertion of
  # reviving's own, and one set all three is not; a machine each, since
  # each costs the check a whole account. The one taken is held to what
  # the refusal promises: its tick carries the words it was set to
  # start a session with and its orchestrator's address, the two the
  # tick revives on, so the rule that refuses and the rules that hand
  # the tick its words can't part unseen. An address set as empty words
  # is set, and names nobody, so reviving's rule takes a machine set
  # all three with one of the two so: two more machines, one whose
  # orchestrator is no words and one whose watcher is a space, are each
  # refused by the addresses' own assertion and by that one alone, and
  # the machine taken is not.
  cadence-refuses-reviving-with-nobody-to-tell =
    let
      account =
        settings:
        (exampleLaptop.extendModules {
          modules = [ { home-manager.users.joel.jitsusama.cadence = settings; } ];
        }).config.home-manager.users.joel;
      refusedBy =
        rule: machine:
        lib.any (
          check: !check.assertion && lib.hasPrefix "jitsusama.cadence.${rule}:" check.message
        ) machine.assertions;
      noWatcher = account {
        orchestrator = "ABOVE";
        revive.restart = "pi";
      };
      noOrchestrator = account {
        watcher = "BESIDE";
        revive.restart = "pi";
      };
      noWords = account {
        orchestrator = "";
        watcher = "BESIDE";
        revive.restart = "pi";
      };
      aSpace = account {
        orchestrator = "ABOVE";
        watcher = " ";
        revive.restart = "pi";
      };
      taken = account {
        orchestrator = "ABOVE";
        watcher = "BESIDE";
        revive.restart = "pi";
      };
      tick = toString taken.systemd.user.services.cadence.Service.ExecStart;
    in
    holds "cadence-refuses-reviving-with-nobody-to-tell"
      "A machine set to revive sessions with an orchestrator and no watcher, or a watcher and no orchestrator, which revives none, isn't refused, or one set an orchestrator and a watcher as well is, or its tick isn't given the words it was set to start a session with and its orchestrator's address; or a machine set all three whose orchestrator is no words, or whose watcher is a space, isn't refused by the addresses' rule alone, or one naming both is refused by it."
      (
        refusedBy "revive" noWatcher
        && refusedBy "revive" noOrchestrator
        && !refusedBy "revive" taken
        && lib.hasInfix " --restart pi" tick
        && lib.hasInfix " --orchestrator ABOVE" tick
        && refusedBy "addresses" noWords
        && refusedBy "addresses" aSpace
        && !refusedBy "revive" noWords
        && !refusedBy "revive" aSpace
        && !refusedBy "addresses" taken
      );
  # A machine's tick and hour are handed its home realm alone, never a
  # realm it only also joins. Realms are kept apart: handed each realm the
  # machine was in, cadence read the other realm's machines and sessions
  # and said them into its home realm's mesh, where on 18 December a
  # session was asked about a failed update on a machine no session of
  # its realm reaches. Each realm is watched by cadence on a machine whose
  # home it is. A machine in one realm is handed it as before, so a check
  # that handed none would fail too, and one in no realm is handed none.
  cadence-watches-its-home-realm-alone =
    let
      account =
        mycelium:
        (exampleLaptop.extendModules {
          modules = [ { home-manager.users.joel.jitsusama.mycelium = mycelium; } ];
        }).config.home-manager.users.joel;
      # The realms a unit's run is handed, in the order it names them: the
      # words alone, since a check's condition may not name a derivation.
      handed =
        unit: account:
        let
          started = toString account.systemd.user.services.${unit}.Service.ExecStart;
          words = lib.splitString " " (builtins.unsafeDiscardStringContext started);
        in
        lib.concatLists (
          lib.zipListsWith (word: next: lib.optional (word == "--realm") next) words (lib.tail words)
        );
      # Each run that reads a realm's node, as each machine hands it.
      each =
        account:
        map (unit: handed unit account) [
          "cadence"
          "cadence-hour"
        ];
      inTwoMore = account {
        realm = "harbour";
        alsoJoins.strand = { };
        alsoJoins.shoal = { };
      };
      inOne = account { realm = "harbour"; };
      inNone = account { };
    in
    holds "cadence-watches-its-home-realm-alone"
      "cadence's tick or hour is handed a realm its machine only also joins, so it reads that realm's machines and sessions and says them into its home realm's mesh, or a machine isn't handed its home realm, once, or one in no realm is handed one."
      (
        each inTwoMore == [
          [ "harbour" ]
          [ "harbour" ]
        ]
        && each inOne == each inTwoMore
        &&
          each inNone == [
            [ ]
            [ ]
          ]
      );
  # A switch leaves each cadence run an installed timer starts be, the
  # tick, day, review and hour and any added, since waiting on its start
  # would outlast home-manager's patience under load and send the whole
  # switch back; each timer starts the new unit next, so a changed unit
  # reaches the next run, not one under way. With no switch to end one,
  # each is a oneshot, whose start timeout bounds the whole run, and sets
  # one of its own that ends a hang, rather than leaving it to the bound
  # core's base module gives every timed run that sets none, which no
  # cadence run is sized to: zero or infinity ends nothing. A key systemd
  # can't read is refused as such: systemd drops it, so a readable other
  # one then bounds the start, and when both are readable TimeoutStartSec
  # does. A timer's runs and each one's timeout are read by timed.nix, as
  # the base module reads them, so the two never disagree. The seven known
  # runs must each be among those found, and no cadence run may be named
  # unwritten, which would leave it unchecked. Stand-in units, each wrong
  # one way, must each be refused, so a check that stopped refusing fails
  # too, and stand-ins right in each way allowed must each pass, so one
  # that refused too much fails as well. It reads the units as declared; that sd-switch
  # keeps an old run it is told to rests on sd-switch.
  cadence-outlasts-a-switch =
    let
      known = [
        "cadence"
        "cadence-day"
        "cadence-review"
        "cadence-hour"
        "cadence-path"
        "cadence-site"
        "cadence-fan-out"
      ];
      cadence = name: name == "cadence" || lib.hasPrefix "cadence-" name;
      problemsOf =
        {
          user,
          unwritten ? [ ],
        }:
        let
          # A target given as one name, not a list, installs it as well.
          installed = lib.filterAttrs (_: t: targets t != [ ]) user.timers;
          targets =
            t:
            lib.concatMap (key: lib.toList (t.Install.${key} or [ ])) [
              "WantedBy"
              "RequiredBy"
            ];
          started = lib.filter cadence (
            runs.timed {
              timers = installed;
              inherit unwritten;
            }
          );
          wrong =
            name:
            let
              service = user.services.${name};
              inherit (runs.timeout service.Service)
                given
                read
                dropped
                value
                ;
              unread = key: builtins.toJSON service.Service.${key};
            in
            if runs.bare user.services name then
              [ "${name} has a timer but no unit" ]
            else
              lib.optional (
                (service.Unit.X-SwitchMethod or null) != "keep-old"
              ) "a switch restarts ${name} and waits on it"
              ++ lib.optional (
                (service.Service.Type or null) != "oneshot"
              ) "${name} isn't a oneshot, so no start timeout ends its hang"
              ++ map (key: "${name}'s ${key} ${unread key} is one systemd can't read") (
                lib.subtractLists read given
              )
              ++ map (
                key:
                "${name}'s ${key} ends in ${builtins.toJSON (runs.late service.Service.${key})}, "
                + "which systemd drops for the line before"
              ) dropped
              ++ lib.optional (read == [ ]) "${name} sets no timeout of its own that systemd reads"
              ++ lib.optional (
                value != null && !runs.ends value
              ) "${name}'s timeout ${builtins.toJSON value} ends no hang";
        in
        lib.concatMap wrong started
        ++ map (name: "${name} is named unwritten, so its run went unchecked") (
          lib.filter cadence unwritten
        )
        ++ map (name: "no installed timer starts ${name}, so it went unchecked") (
          lib.subtractLists started known
        );
      run = timeout: {
        Unit.X-SwitchMethod = "keep-old";
        Service = {
          ExecStart = "cadence";
          Type = "oneshot";
          TimeoutStartSec = timeout;
        };
      };
      # A run as written, its Service section `service` alone.
      unit = service: {
        Unit.X-SwitchMethod = "keep-old";
        Service = {
          ExecStart = "cadence";
        }
        // service;
      };
      timer = {
        Install.WantedBy = [ "timers.target" ];
      };
      timers = lib.genAttrs known (_: timer);
      services = lib.genAttrs known (_: run "1h");
      # Each stand-in, wrong one way, and words its refusal must hold.
      refused = {
        "a timeout of infinity" = {
          user = {
            inherit timers;
            services = services // {
              cadence-day = run "infinity";
            };
          };
          says = "cadence-day's timeout \"infinity\" ends no hang";
        };
        # systemd counts a span down to the microsecond, so these are zero.
        "a timeout under a microsecond" = {
          user = {
            inherit timers;
            services = services // {
              cadence-day = run "0.5us";
            };
          };
          says = "cadence-day's timeout \"0.5us\" ends no hang";
        };
        "a float home-manager writes as zero" = {
          user = {
            inherit timers;
            services = services // {
              cadence-day = run 1.0e-7;
            };
          };
          says = "cadence-day's timeout 1e-07 ends no hang";
        };
        "a timeout systemd can't read" = {
          user = {
            inherit timers;
            services = services // {
              cadence-day = run "10 minuets";
            };
          };
          says = "cadence-day's TimeoutStartSec \"10 minuets\" is one systemd can't read";
        };
        "spans systemd's parse_time refuses" = {
          user = {
            inherit timers;
            services = services // {
              cadence = run "1.h";
              cadence-day = run "+.5h";
              cadence-hour = run "1.5.0h";
              cadence-review = run "10+5min";
            };
          };
          says = "cadence-review's TimeoutStartSec \"10+5min\" is one systemd can't read";
          also = [
            "cadence's TimeoutStartSec \"1.h\" is one systemd can't read"
            "cadence-day's TimeoutStartSec \"+.5h\" is one systemd can't read"
            "cadence-hour's TimeoutStartSec \"1.5.0h\" is one systemd can't read"
          ];
        };
        "a list whose every line systemd can't read" = {
          user = {
            inherit timers;
            services = services // {
              cadence-day = run [
                "10 minuets"
                ""
              ];
            };
          };
          says = "cadence-day's TimeoutStartSec [\"10 minuets\",\"\"] is one systemd can't read";
        };
        "a start timeout systemd can't read over a TimeoutSec it can" = {
          user = {
            inherit timers;
            services = services // {
              cadence-day = lib.recursiveUpdate (run "10 minuets") { Service.TimeoutSec = "30min"; };
            };
          };
          says = "cadence-day's TimeoutStartSec \"10 minuets\" is one systemd can't read";
          # The readable TimeoutSec bounds the start, so nothing hangs.
          unsaid = [
            "hang"
            "sets no timeout"
          ];
        };
        "a TimeoutSec systemd can't read under a start timeout it can" = {
          user = {
            inherit timers;
            services = services // {
              cadence-day = lib.recursiveUpdate (run "1h") { Service.TimeoutSec = "half an hour"; };
            };
          };
          says = "cadence-day's TimeoutSec \"half an hour\" is one systemd can't read";
          unsaid = [
            "hang"
            "sets no timeout"
            "TimeoutStartSec"
          ];
        };
        "an ExecStart of one empty line" = {
          user = {
            inherit timers;
            services = services // {
              cadence = lib.recursiveUpdate (run "1h") { Service.ExecStart = [ "" ]; };
            };
          };
          says = "cadence has a timer but no unit";
        };
        "an ExecStart whose last line clears the lines before it" = {
          user = {
            inherit timers;
            services = services // {
              cadence = lib.recursiveUpdate (run "1h") {
                Service.ExecStart = [
                  "cadence"
                  ""
                ];
              };
            };
          };
          says = "cadence has a timer but no unit";
        };
        "an ExecStart of blanks" = {
          user = {
            inherit timers;
            services = services // {
              cadence = lib.recursiveUpdate (run "1h") { Service.ExecStart = "  "; };
            };
          };
          says = "cadence has a timer but no unit";
        };
        "a timer whose unit has no ExecStart" = {
          user = {
            inherit timers;
            services = services // {
              cadence-day = (run "1h") // {
                Service = lib.removeAttrs (run "1h").Service [ "ExecStart" ];
              };
            };
          };
          says = "cadence-day has a timer but no unit";
        };
        "an empty ExecStart as a null" = {
          user = {
            inherit timers;
            services = services // {
              cadence = lib.recursiveUpdate (run "1h") { Service.ExecStart = null; };
            };
          };
          says = "cadence has a timer but no unit";
        };
        "an empty ExecStart as an empty string" = {
          user = {
            inherit timers;
            services = services // {
              cadence-hour = lib.recursiveUpdate (run "1h") { Service.ExecStart = ""; };
            };
          };
          says = "cadence-hour has a timer but no unit";
        };
        "an instance's timer, its template's run wrong" = {
          user = {
            timers = timers // {
              "cadence-repo@core" = timer;
            };
            services = services // {
              "cadence-repo@" = run "0";
            };
          };
          says = "cadence-repo@'s timeout \"0\" ends no hang";
        };
        "a zero timeout as a number" = {
          user = {
            inherit timers;
            services = services // {
              cadence = run 0;
            };
          };
          says = "cadence's timeout 0 ends no hang";
        };
        "a run with no timeout" = {
          user = {
            inherit timers;
            services = services // {
              cadence-hour = unit { Type = "oneshot"; };
            };
          };
          says = "cadence-hour sets no timeout of its own";
        };
        "a run with no type, so systemd's default" = {
          user = {
            inherit timers;
            services = services // {
              cadence-review = unit { TimeoutStartSec = "1h"; };
            };
          };
          says = "cadence-review isn't a oneshot";
        };
        "a timer not installed" = {
          user = {
            inherit services;
            timers = timers // {
              cadence-review = { };
            };
          };
          says = "no installed timer starts cadence-review";
        };
        "a zero timeout spelled 0min" = {
          user = {
            inherit timers;
            services = services // {
              cadence-day = run "0min";
            };
          };
          says = "cadence-day's timeout \"0min\"";
        };
        "a run a switch restarts" = {
          user = {
            inherit timers;
            services = services // {
              cadence-hour = lib.removeAttrs (run "1h") [ "Unit" ];
            };
          };
          says = "a switch restarts cadence-hour";
        };
        "a run told to restart at a switch" = {
          user = {
            inherit timers;
            services = services // {
              cadence-hour = lib.recursiveUpdate (run "1h") { Unit.X-SwitchMethod = "restart"; };
            };
          };
          says = "a switch restarts cadence-hour";
        };
        "a start timeout that ends nothing over a TimeoutSec that would" = {
          user = {
            inherit timers;
            services = services // {
              cadence-day = lib.recursiveUpdate (run "infinity") { Service.TimeoutSec = "30min"; };
            };
          };
          says = "cadence-day's timeout \"infinity\"";
        };
        "a timer whose unit the account writes empty" = {
          user = {
            timers = timers // {
              cadence-new = timer;
            };
            services = services // {
              cadence-new = lib.recursiveUpdate (run "1h") { Service.ExecStart = [ ]; };
            };
          };
          says = "cadence-new has a timer but no unit";
        };
        "a run that isn't a oneshot" = {
          user = {
            inherit timers;
            services = services // {
              cadence = lib.recursiveUpdate (run "1h") { Service.Type = "simple"; };
            };
          };
          says = "cadence isn't a oneshot";
        };
        "a timer with no unit" = {
          user = {
            inherit services;
            timers = timers // {
              cadence-new = timer;
            };
          };
          says = "cadence-new has a timer but no unit";
        };
        "a list whose last line systemd drops for the one before" = {
          user = {
            inherit timers;
            services = services // {
              cadence = run [
                "1h"
                "10 minuets"
              ];
            };
          };
          says = "cadence's TimeoutStartSec ends in [\"10 minuets\"]";
        };
        # An empty list writes no line, so it is no key given, and not one
        # systemd can't read.
        "a timeout given as an empty list" = {
          user = {
            inherit timers;
            services = services // {
              cadence-day = run [ ];
            };
          };
          says = "cadence-day sets no timeout of its own that systemd reads";
          unsaid = [ "cadence-day's TimeoutStartSec" ];
        };
        "a known run no timer starts" = {
          user = {
            inherit services;
            timers = lib.removeAttrs timers [ "cadence-review" ];
          };
          says = "no installed timer starts cadence-review";
        };
        "a timer named otherwise starting a wrong run" = {
          user = {
            timers = timers // {
              tick.Timer.Unit = "cadence-extra.service";
              tick.Install = timer.Install;
            };
            services = services // {
              cadence-extra = run "0";
            };
          };
          says = "cadence-extra's timeout \"0\"";
        };
      };
      # Each stand-in right in a way the check allows, which it must pass.
      accepted = {
        "units as they should be" = { inherit timers services; };
        "a timeout given as TimeoutSec alone" = {
          inherit timers;
          services = services // {
            cadence-day = unit {
              Type = "oneshot";
              TimeoutSec = "30min";
            };
          };
        };
        "a timeout as a number or in parts" = {
          inherit timers;
          services = services // {
            cadence = run 600;
            cadence-hour = run "1h 30min";
          };
        };
        "timeouts systemd reads in its looser spellings" = {
          inherit timers;
          services = services // {
            cadence = run "12.34s.56";
            cadence-day = run ".5h";
            cadence-hour = run " +1.5h\t";
            cadence-review = run 1.5;
          };
        };
        # The micro sign and the Greek mu are each a unit of their own.
        "timeouts with units side by side, or in micro signs" = {
          inherit timers;
          services = services // {
            cadence = run "1h30m";
            cadence-day = run "5000000µs";
            cadence-hour = run "5000000μs";
          };
        };
        "timeouts of a microsecond, spelt in a larger unit" = {
          inherit timers;
          services = services // {
            cadence = run "0.001ms";
            cadence-day = run 0.000001;
          };
        };
        "a list whose unreadable line comes before the one systemd reads" = {
          inherit timers;
          services = services // {
            cadence = run [
              "10 minuets"
              "1h"
            ];
          };
        };
        "an ExecStart cleared, then given again" = {
          inherit timers;
          services = services // {
            cadence = lib.recursiveUpdate (run "1h") {
              Service.ExecStart = [
                ""
                "cadence"
              ];
            };
          };
        };
        "a timer installed as required" = {
          inherit services;
          timers = timers // {
            cadence-review.Install.RequiredBy = [ "timers.target" ];
          };
        };
        "a timer installed by one target named alone" = {
          inherit services;
          timers = timers // {
            cadence-review.Install.WantedBy = "timers.target";
          };
        };
        "a start timeout that ends a hang over a TimeoutSec that wouldn't" = {
          inherit timers;
          services = services // {
            cadence-day = lib.recursiveUpdate (run "1h") { Service.TimeoutSec = "infinity"; };
          };
        };
        "an instance's timer, its run written as its template" = {
          timers = timers // {
            "cadence-repo@core" = timer;
          };
          services = services // {
            "cadence-repo@" = run "1h";
          };
        };
        "a cadence timer starting what isn't a service" = {
          inherit services;
          timers = timers // {
            cadence-watch = timer // {
              Timer.Unit = "cadence-watch.path";
            };
          };
        };
        "a cadence unit no timer starts" = {
          inherit timers;
          services = services // {
            cadence-spec = { };
          };
        };
      };
      # A cadence run named unwritten, which the check would no longer see.
      refusedNamed = {
        "a cadence run named unwritten" = {
          user = {
            services = services // {
              cadence-pkg.Service.ExecStart = [ ];
            };
            timers = timers // {
              cadence-pkg = timer;
            };
          };
          unwritten = [ "cadence-pkg" ];
          says = "cadence-pkg is named unwritten, so its run went unchecked";
        };
      };
      # A package's own run named unwritten, which the check must let be.
      acceptedNamed = {
        "a package's run named unwritten" = {
          user = {
            services = services // {
              pkg-run.Service.ExecStart = [ ];
            };
            timers = timers // {
              pkg-run = timer;
            };
          };
          unwritten = [ "pkg-run" ];
        };
      };
      unrefused = lib.attrNames (
        lib.filterAttrs (
          _: case:
          let
            said = problemsOf (
              lib.removeAttrs case [
                "says"
                "also"
                "unsaid"
              ]
            );
          in
          # Each of `also` must be said too, so a case of several stand-ins
          # proves each is refused, not only the first.
          !lib.all (says: lib.any (lib.hasInfix says) said) ([ case.says ] ++ case.also or [ ])
          || lib.any (unsaid: lib.any (lib.hasInfix unsaid) said) (case.unsaid or [ ])
        ) (refused // refusedNamed)
      );
      overrefused = lib.attrNames (
        lib.filterAttrs (_: args: problemsOf args != [ ]) (
          lib.mapAttrs (_: user: { inherit user; }) accepted // acceptedNamed
        )
      );
      home = exampleLaptop.config.home-manager.users.joel;
      problems =
        problemsOf {
          user = home.systemd.user;
          inherit (home.jitsusama.timedRuns) unwritten;
        }
        ++ map (name: "the check no longer refuses ${name}") unrefused
        ++ map (name: "the check refuses ${name}, which it should pass") overrefused;
    in
    holds "cadence-outlasts-a-switch" (lib.concatStringsSep "; " problems) (problems == [ ]);
  # cadence's budget measures match spend-watch's findings by keys copied
  # from it, and its budget alarm reads budgets.json by spend-watch's field
  # names, so one renamed there would read as no budget unbilled, missed or
  # near its allowance rather than as an error, and its measure of the
  # machines' list reads rent's keys, so one renamed would read as no rent
  # kept: reads-the-keys.sh finds
  # each copy on both sides. It passes only by finding each line, so one
  # whose parser broke would pass while proving nothing:
  # reads-the-keys-catches.sh runs it on the files as they are, then on
  # copies renamed as each guard means, and each must be refused by its
  # own guard. It reads the files alone, so neither package rebuilds for
  # the other.
  # site.sh reads each order the sites' server can send a watch's lines in
  # as the page would, through a stand-in websocat, as
  # site-reads-each-order.sh says; a reader that read records then broken
  # as answered, or stopped at a quick restart, fails it.
  cadence-site-reads-each-order =
    pkgs.runCommand "cadence-site-reads-each-order" { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        bash ${./site-reads-each-order.sh} ${./site.sh}
        touch "$out"
      '';
  # The site option refuses at evaluation each feed the sites' door would
  # refuse, read from the option's own type, and takes the ones it opens,
  # so a type that stopped refusing, or refused too much, fails. The hour's
  # unit names CADENCE_SITE every time, empty where nothing is sampled,
  # since an hour with no such variable is one run by hand, which measures
  # whatever was sampled instead.
  cadence-site-takes-only-a-feed-it-opens =
    let
      inherit (alone.options.jitsusama.cadence.site) type;
      taken = [
        null
        "ws://sites.localhost:8484/feed/node"
        "ws://127.0.0.1:8484"
      ];
      refused = [
        "wss://sites.localhost:8484/feed/node"
        "ws://sites.localhost/feed/node"
        "ws://joel@sites.localhost:8484/feed/node"
        "ws://[::1]:8484/feed/node"
        "http://sites.localhost:8484/feed/node"
      ];
      # What the hour's unit names CADENCE_SITE as on a machine, against
      # what it should: the feed it samples, or nothing.
      namesItsFeed =
        machine:
        let
          user = machine.config.home-manager.users.joel;
          sampled = user.jitsusama.cadence.site;
          environment = user.systemd.user.services.cadence-hour.Service.Environment or [ ];
          site = lib.filter (lib.hasPrefix "CADENCE_SITE=") environment;
        in
        map builtins.unsafeDiscardStringContext site
        == [ "CADENCE_SITE=${if sampled == null then "" else sampled}" ];
      # The example laptop names a feed, so the same machine with none
      # proves the empty half.
      unsampled = exampleLaptop.extendModules {
        modules = [ { home-manager.users.joel.jitsusama.cadence.site = lib.mkForce null; } ];
      };
    in
    holds "cadence-site-takes-only-a-feed-it-opens"
      "The site option takes a feed the sites' door refuses, or refuses one it opens, or the hour's unit leaves CADENCE_SITE out, with a feed or with none, so a timed hour reads as one run by hand."
      (
        lib.all type.check taken
        && !lib.any type.check refused
        && exampleLaptop.config.home-manager.users.joel.jitsusama.cadence.site != null
        && namesItsFeed exampleLaptop
        && unsampled.config.home-manager.users.joel.jitsusama.cadence.site == null
        && namesItsFeed unsampled
      );
  # Joel's order reaches the day as the option took it. What the day would
  # read as no rank, or systemd as its own in a unit's command line, is
  # refused where it's set, read from the types of a rank's name and of
  # each cover, so a pattern that stopped refusing, or refused too much,
  # fails. The order is set in one place: given twice it is refused rather
  # than joined, read by evaluating it so, not from the type's name.
  # And each rank is a `--rank` and its word in the day's unit, as the
  # shell would quote them, in the order given, which isn't the order of
  # their names, its covers joined by commas, read off the example laptop
  # given an orchestrator and an order. Asked For's daemon ends its command
  # with the same ranks, each one word quoted the same way, with no flag.
  cadence-order-takes-only-ranks-the-day-reads =
    let
      rank = alone.options.jitsusama.cadence.order.type.getSubOptions [ ];
      names = rank.name.type.check;
      covers = rank.covers.type.check;
      cover = rank.covers.type.nestedTypes.elemType.check;
      # Each as a name and as a cover: blank, of blanks alone, a no-break
      # space and an em space among them, which Rust trims as it does a
      # space, of marks alone, or holding what systemd reads or a line
      # break.
      refused = [
        ""
        " "
        "\t"
        (builtins.fromJSON ''"\u00a0"'')
        (builtins.fromJSON ''" \u2003"'')
        "..."
        "%h"
        "$HOME"
        "a%b"
        "a$b"
        "a\\b"
        "a\rb"
        "a\nb"
      ];
      given = [
        {
          name = "receptors";
          covers = [ "RECEPT" ];
        }
        {
          name = "keep what he's typing in working";
          covers = [
            "switch."
            "launcher."
          ];
        }
      ];
      ranked = exampleLaptop.extendModules {
        modules = [
          {
            home-manager.users.joel.jitsusama.cadence = {
              orchestrator = "O";
              order = given;
            };
          }
        ];
      };
      services = ranked.config.home-manager.users.joel.systemd.user.services;
      # The order as cadence's module alone takes it, each list a
      # definition of its own.
      taken =
        lists:
        builtins.tryEval (
          builtins.length
            (alone.extendModules {
              modules = map (order: { jitsusama.cadence.order = order; }) lists;
            }).config.jitsusama.cadence.order
        );
      # The unit keeps its command as a list of one line.
      day = builtins.unsafeDiscardStringContext (
        lib.concatStringsSep "\n" (lib.toList services.cadence-day.Service.ExecStart)
      );
      words = lib.escapeShellArgs [
        "--rank"
        "receptors=RECEPT"
        "--rank"
        "keep what he's typing in working=switch.,launcher."
      ];
      spec = builtins.unsafeDiscardStringContext (
        lib.concatStringsSep "\n" (lib.toList services.cadence-spec.Service.ExecStart)
      );
      ranks = lib.escapeShellArgs [
        "receptors=RECEPT"
        "keep what he's typing in working=switch.,launcher."
      ];
    in
    holds "cadence-order-takes-only-ranks-the-day-reads"
      "The order option takes a name or a cover the day reads as no rank or systemd as its own, refuses one it should take, or takes a rank covering nothing; or the order may be set in two places and joined; or the day's unit, or Asked For's daemon, doesn't name each rank, as the shell would quote it, in the order given."
      (
        taken [ given ] == {
          success = true;
          value = 2;
        }
        && !(taken [
          given
          given
        ]).success
        && !lib.any names refused
        && !lib.any cover refused
        && !names "a=b"
        && !cover "a,b"
        && !covers [ ]
        && lib.all names (map (r: r.name) given ++ [ "a,b" ])
        && lib.all cover (lib.concatMap (r: r.covers) given ++ [ "a=b" ])
        && lib.hasInfix words day
        && lib.hasSuffix " ${ranks}" spec
      );
  cadence-reads-the-keys-spend-watch-writes =
    pkgs.runCommand "cadence-reads-the-keys-spend-watch-writes" { }
      ''
        bash ${./reads-the-keys-catches.sh} ${./reads-the-keys.sh} ${keysRead}
        touch "$out"
      '';
  # The two words that end what a machine is said stopped by while it
  # runs still are copied from mycelium, which cadence doesn't build
  # against: a machine stopped on any other word is off and unjudged, so
  # one reworded there would read as no machine crowded. It holds this
  # tree's two sides to each other and no more: the words a machine
  # holds a node off by are written by that machine's build, so from a
  # rewording until every machine runs it, one on the older build reads
  # as off here, which no check of one tree can see (round 000446, F17).
  # It holds as well the two keys a stop's last time is read by, which
  # speak of a machine that is off: renamed in mycelium, every stop
  # would read as saying no time, one whose own row crowds standing
  # over every link and any other under each link whose time reads,
  # or none would read as off.
  cadence-knows-a-machine-that-runs-still =
    pkgs.runCommand "cadence-knows-a-machine-that-runs-still" { }
      ''
        bash ${./runs-still-catches.sh} ${./runs-still.sh} ${./src/elsewhere.rs} \
          ${../../mycelium/src/link/membership/held_off.rs} \
          ${../../mycelium/src/link/at_rest.rs} \
          ${../../mycelium/src/facts/stopped.rs} \
          ${../../mycelium/src/facts.rs}
        touch "$out"
      '';
  # cadence-spec's tests run as it builds: a watch of Spec is served the
  # rows a stand-in cadence prints, and one that fails heads Spec unread
  # with no row, is tried once more in half a minute, and leaves the
  # daemon answering.
  cadence-spec-serves-the-axes = pkgs.callPackage ./spec/package.nix { };
  # clippy finds nothing in cadence-spec, its tests included.
  cadence-spec-passes-clippy = passesClippy "cadence-spec-passes-clippy" (
    pkgs.callPackage ./spec/package.nix { }
  );
}
