# The checks of google, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  graphical,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  shellFolderLint,
  ...
}:
# google serves the Linux desktop's shell, and builds only on Linux.
onLinux {
  # A switch restarts google after it reloads the units, so the program the
  # shell reads is never the one from before the switch.
  google-switches-to-the-new-one =
    holds "google-switches-to-the-new-one"
      "A switch stops google before reloading, so its socket starts the old one again."
      (((account graphical).systemd.user.services.google.Unit.X-SwitchMethod or null) == "restart");

  # google serves the daemon interface on a socket systemd holds, and both
  # start at login whether or not the file pi kept its sign-in in before
  # the keyring is there, reading the keyring's through a reader of pi's
  # own item, so a sign-in moved into the keyring is still read.
  google-answers-on-systemds-socket =
    let
      user = (account graphical).systemd.user;
      socket = user.sockets.google;
      unit = user.services.google;
    in
    holds "google-answers-on-systemds-socket"
      "google's socket isn't systemd's or google's, waits on a file, or misses the keyring."
      (
        socket.Socket.ListenStream == "%t/daemons/google.sock"
        && !(socket.Unit ? ConditionPathExists)
        && !(user.paths ? google)
        && lib.elem "default.target" unit.Install.WantedBy
        && lib.any (
          setting:
          lib.hasPrefix "SIGN_IN_KEYRING=/nix/store/" setting && lib.hasSuffix "-google-sign-in" setting
        ) (lib.toList unit.Service.Environment)
        && lib.elem "google.socket" unit.Unit.Requires
        && lib.any (lib.hasInfix " %t/daemons/google.sock") (lib.toList unit.Service.ExecStart)
      );

  # google's tests run as it builds: the harness's file is read for its
  # default or first account and never written, pi's fresh token is used
  # and a stale one refreshed in memory, a refused sign-in is signed out
  # and not offered again until a new one, a revoked token is refreshed
  # past once, an unreachable Google keeps what was heard, every page of
  # meetings is joined, each meeting's times, answer and the one link it's
  # joined by are read, an invitation is answered by changing only Joel's
  # own answer, and held at once, one Google refuses changing nothing, the
  # mail that wants Joel is told newest first, each asked for once and kept
  # while Gmail fails, mail marked read or archived takes one label off and
  # wants Joel no more, mail read here and marked unread again wants him
  # again at once, the documents of each kind are told, Drive asked again
  # only after a while and kept while it fails, Drive's own places each
  # asked by its own search with every figure a row shows, told in Drive's
  # order with whether there's more, asked again with the documents, a
  # shared drive he hid left out and one place failing costing the rest
  # nothing, the shell asks only what's
  # read strictly, it hears the state on connecting and each change once,
  # the same served in the daemon interface, a watch hearing its records
  # and then only those a change touched and those gone, of the kinds it
  # watches, an act handed on as the socket's asks are, on the socket
  # systemd hands it,
  # a Drive file to open or pick is kept in the cache, readable only, and
  # fetched again only once Drive changes it, the longest unused let go,
  # and a save staged by the picker goes up once it settles, as a new file
  # and then new versions of it, never a second file for one it may not
  # replace. A stand-in on the machine answers for Google. Its rows are
  # said in the account's own vocabulary, every word of them its, so a
  # word the vocabulary lacks or one written into the program fails here
  # rather than leaving the launcher with no rows. And google-senses says
  # each unit of the calendar cells want from the meetings the daemon
  # holds: the calendar whole as its counts and when it last moved, one
  # meeting as its times, how it stands, its people and Joel's answer,
  # one said before and held no longer as gone or over, an id of
  # Google's spelt as a unit's path and back, time passing moving
  # nothing, and of an account the machine didn't declare, or one
  # unheard, nothing; no word of a meeting or the account is in what it
  # says, writes or keeps (src/sense/tests.rs, tests/senses.rs).
  google-reads-the-calendar = pkgs.callPackage ./package.nix {
    words =
      pkgs.writeText "words.json"
        (account graphical).xdg.configFile."quickshell/launcher/words.json".text;
  };
  # clippy finds nothing in google, its tests included.
  google-passes-clippy = passesClippy "google-passes-clippy" (pkgs.callPackage ./package.nix { });

  # The calendar is read for cells only where the machine says a realm,
  # the account and the account's word, and opens a unit of that word: its
  # table of senses then says the calendar as a source beneath the word
  # (senses.nix), its shapes and fields those of senses.json, which
  # google-senses' own cases hold it to, and a reader makes rounds each
  # minute for that realm alone, told the account, with google-senses its
  # one program. The reader says nothing of itself as the calendar's
  # receptor, which is the daemon's to say with its counts: it isn't told
  # how often its rounds come and has no unit to say it off. A machine
  # that opens no unit has the source and no reader; one without the
  # word, the account or a realm has neither; and the machine is warned
  # while it says the word and opens no unit of it, opens a unit of the
  # calendar nothing here reads, or says the word with no realm or no
  # account. Each thing held is named by what is wrong where it doesn't,
  # and the check says every one that failed.
  google-senses-only-a-calendar-the-machine-says =
    let
      home =
        settings:
        account (bareNixos [
          self.nixosModules.workstation
          {
            home-manager.sharedModules = [ self.homeModules.google ];
            home-manager.users.someone.jitsusama = settings;
          }
        ]);
      warned =
        at:
        lib.filter (
          said:
          lib.any (words: lib.hasInfix words said) [
            "opens no unit of calendar/"
            "the calendar is read for cells only beneath"
            "so nothing of the calendar or the mail is read for a cell"
          ]
        ) at.warnings;
      source = at: at.jitsusama.mycelium.senses.sources.calendar or null;
      services = at: at.systemd.user.services;
      reads = at: services at ? sense-reader-calendar;
      declared = {
        receptorAccount = "someone@work.example";
        senseAccount = "work";
      };
      opening = units: {
        realm = "harbour";
        senses.fenced = units;
      };
      sensing = home {
        mycelium = opening [ "calendar/work" ];
        google = declared;
      };
      shut = home {
        mycelium.realm = "harbour";
        google = declared;
      };
      strayed = home {
        mycelium = opening [
          "calendar/work/events"
          "calendar/home"
          "calendar/works"
        ];
        google = declared;
      };
      wordless = home {
        mycelium = opening [ "calendar/work" ];
        google.receptorAccount = "someone@work.example";
      };
      accountless = home {
        mycelium = opening [ "calendar/work" ];
        google.senseAccount = "work";
      };
      realmless = home { google = declared; };
      grammar = builtins.fromJSON (builtins.readFile ./senses.json);
      said = {
        units = map (shape: [ [ "work" ] ] ++ shape) grammar.units;
        inherit (grammar) fields;
      };
      round = (services sensing).sense-reader-calendar;
      started = lib.splitString " " (toString round.Service.ExecStart);
      timer = sensing.systemd.user.timers.sense-reader-calendar;
      held = {
        "a machine that senses doesn't say the calendar in its table as the reader reads it" =
          source sensing == said && source strayed == said;
        "one opening no unit of the word doesn't say the source, or has a reader" =
          source shut == said && !(reads shut);
        "one without the word, the account or a realm says the calendar, or has a reader" =
          source wordless == null
          && source accountless == null
          && source realmless == null
          && !(reads wordless)
          && !(reads accountless)
          && !(reads realmless);
        "a machine that senses has no reader of the calendar for its realm alone" =
          lib.hasInfix "/bin/sense-reader calendar --hosts /nix/store/" (toString round.Service.ExecStart)
          && lib.hasInfix "-sense-reader-calendar.json --mycelium /nix/store/" (
            toString round.Service.ExecStart
          )
          && lib.count (word: word == "--realm") started == 1
          && lib.elem "harbour" started;
        "its reader is told how often its rounds come, so it would say itself the receptor" =
          !(lib.elem "--every" started);
        "its reader has a unit to say it off, or its rounds are part of one" =
          !(services sensing ? sense-reader-calendar-stands)
          && !(round.Unit ? PartOf)
          && !(timer.Unit ? PartOf);
        "its reader isn't told the account alone, or keeps no state of its own" =
          round.Service.Environment == [ "MYCELIUM_ACCOUNT=someone@work.example" ]
          && round.Service.StateDirectory == "sense-reader/calendar"
          && round.Service.Slice == "background.slice";
        "its rounds don't come a minute after the last ended" =
          timer.Timer.OnUnitInactiveSec == "60s" && lib.elem "timers.target" timer.Install.WantedBy;
        "one opening a unit of its word, or the word whole, is warned" = warned sensing == [ ];
        "one saying the word and opening no unit of it isn't warned of it once" =
          map (lib.hasInfix "opens no unit of calendar/work,") (warned shut) == [ true ];
        "one opening units of the calendar outside its word isn't warned of exactly those" =
          map (lib.hasInfix "opens calendar/home, calendar/works, which nothing on") (warned strayed)
          == [ true ];
        "one opening a unit of the calendar with no word isn't warned of it once" =
          map (lib.hasInfix "opens calendar/work, which nothing on") (warned wordless) == [ true ];
        "one saying the word and no account isn't warned that nothing is read" =
          lib.any (lib.hasInfix "senseAccount is work, and this machine says no jitsusama.google.receptorAccount") (
            warned accountless
          );
        "one saying the word and no realm isn't warned that nothing is read" =
          map (lib.hasInfix "senseAccount is work, and this machine says no jitsusama.mycelium.realm") (
            warned realmless
          ) == [ true ];
      };
      wrong = lib.attrNames (lib.filterAttrs (_: holding: !holding) held);
    in
    holds "google-senses-only-a-calendar-the-machine-says"
      "Of what a machine says of sensing the calendar: ${lib.concatStringsSep "; " wrong}."
      (wrong == [ ]);

  # The table a machine that senses the calendar gives its node, handed
  # to the node of the mycelium locked here, started on it, with each
  # line as google-senses hands one (the calendar's counts and when it
  # moved, a meeting's times, how it stands, its people and Joel's
  # answer, a meeting of a series, and one gone; src/sense.rs) and a line
  # of every shape with every field senses.json says, plain and at the
  # longest id and stamp and the largest count written here. The
  # reader's own cases hold it to those bounds, and its stand-in for the
  # daemon says nothing of a node, so this is where the grammar meets
  # the mycelium a machine runs: a table the locked node won't start on,
  # or a shape, a field or a word it refuses, fails here and not on a
  # machine, where a node refusing its table shuts every unit. Nothing
  # but a time, a count, an id or a word of the table's leaves for a
  # cell by the node's own hand too: a line of a field the table
  # doesn't say, of words where a time or a state belongs or of a shape
  # of no unit must be refused, and the node still take a sound line
  # after (../slack/tests/locked-node-takes-senses.sh says how it is
  # run, and what the build's sandbox must allow).
  google-says-the-calendar-as-the-locked-node-takes-it =
    let
      machine = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.sharedModules = [ self.homeModules.google ];
          home-manager.users.someone.jitsusama = {
            mycelium = {
              realm = "harbour";
              senses.fenced = [ "calendar/work" ];
            };
            google = {
              receptorAccount = "someone@work.example";
              senseAccount = "work";
            };
          };
        }
      ]);
      # The table the machine's node is started on, by its store path.
      started = lib.splitString " " (toString machine.systemd.user.services.mycelium.Service.ExecStart);
      table = lib.elemAt started (lib.lists.findFirstIndex (word: word == "--senses") null started + 1);
      mycelium = lib.getExe self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
      grammar = builtins.fromJSON (builtins.readFile ./senses.json);
      # A value of a kind, plain or the reader's longest and largest.
      plain = {
        id = "ABC123DEF";
        stamp = "20261216.150000";
        count = 4;
        time = "2026-12-16T15:00:00Z";
      };
      longest = {
        id = lib.concatStrings (lib.genList (_: "A") 32);
        stamp = "99991231.235959";
        count = 999999999;
        # As late as the node's clock goes: it ends on 30 December 9999,
        # short of the year's end, and a time past it is refused.
        time = "9999-12-30T21:59:59Z";
      };
      # What a level or a field of `kind` holds, from `of`: a word of a
      # list its first.
      value = of: kind: if lib.isList kind then lib.head kind else of.${kind};
      # A line of `shape` with every field, its values taken from `of`.
      line =
        of: shape:
        builtins.toJSON {
          unit = lib.concatStringsSep "/" (
            [
              "calendar"
              "work"
            ]
            ++ map (value of) shape
          );
          fields = lib.mapAttrs (_: value of) grammar.fields;
        };
      # A line of UNIT with FIELDS alone, as the reader hands one.
      said =
        unit: fields:
        builtins.toJSON {
          inherit fields;
          unit = "calendar/work/${unit}";
        };
      meeting = state: answer: {
        inherit state answer;
        starts = plain.time;
        ends = "2026-12-16T16:00:00Z";
        guests = plain.count;
      };
      handed = [
        (said "events" {
          events = plain.count;
          underway = 0;
          soon = 1;
          moved = plain.time;
        })
        (said "events/ABC123DEG" (meeting "coming" "waiting"))
        (said "events/ABC123DEH" (meeting "on" "yes"))
        (said "events/ABC123DEI" (meeting "over" "none"))
        (said "events/ABC123DEJ/20261216.0" (meeting "coming" "maybe"))
        (said "events/ABC123DEK/20261216.150000" (meeting "on" "no"))
        (said "events/ABC123DEL" { state = "gone"; })
      ];
      sound = handed ++ map (line plain) grammar.units ++ map (line longest) grammar.units;
      one =
        fields:
        builtins.toJSON {
          inherit fields;
          unit = "calendar/work/events/ABC123DEF";
        };
      # Lines no reader may hand on, each alone.
      unsound = [
        (one { title = "planted-words"; })
        (one { starts = "planted words"; })
        (one { state = "planted"; })
        (one { answer = "planted words"; })
        (one { guests = "many"; })
        (builtins.toJSON {
          unit = "calendar/work/people/ABC123DEF";
          fields.guests = 1;
        })
        (builtins.toJSON {
          unit = "calendar/work/events/abc123def";
          fields.guests = 1;
        })
      ];
      lines = pkgs.writeText "sound" (lib.concatLines sound);
      refused = pkgs.writeText "unsound" (lib.concatLines unsound);
    in
    pkgs.runCommandLocal "google-says-the-calendar-as-the-locked-node-takes-it"
      {
        nativeBuildInputs = [
          pkgs.bubblewrap
          pkgs.coreutils
        ];
      }
      ''
        bash ${../slack/tests/locked-node-takes-senses.sh} ${mycelium} ${table} ${lines} ${refused} \
          calendar "the calendar"
        touch "$out"
      '';

  # The mail is read for cells only where a machine that says a realm,
  # the account and the account's word opens a unit of that word's mail:
  # its table of senses says the mail as a source beneath the word
  # wherever it says the calendar (senses.nix), its shapes and fields
  # those of senses-mail.json, which google-senses' own cases hold it
  # to, and a reader of its own makes rounds each minute for that realm
  # alone, told the account, and says nothing of itself as the mail's
  # receptor, which is the daemon's. A machine that opens only the
  # calendar has no reader of the mail and is told nothing of it, since
  # whoever may write to Joel can cause a cell sensing his mail to be
  # woken and the mail is opened only for a cell that acts on it; one
  # that opens only the mail has no reader of the calendar and isn't
  # warned that the calendar is shut. A unit of the mail opened outside
  # the word is warned of, and a machine without the word, the account
  # or a realm says no source and has no reader. Each thing held is
  # named by what is wrong where it doesn't, and the check says every
  # one that failed.
  google-senses-the-mail-only-where-the-machine-opens-it =
    let
      home =
        settings:
        account (bareNixos [
          self.nixosModules.workstation
          {
            home-manager.sharedModules = [ self.homeModules.google ];
            home-manager.users.someone.jitsusama = settings;
          }
        ]);
      warned =
        at:
        lib.filter (
          said:
          lib.any (words: lib.hasInfix words said) [
            "opens no unit of calendar/"
            "is read for cells only beneath"
            "so nothing of the calendar or the mail is read for a cell"
          ]
        ) at.warnings;
      source = at: at.jitsusama.mycelium.senses.sources.mail or null;
      services = at: at.systemd.user.services;
      reads = of: at: services at ? "sense-reader-${of}";
      declared = {
        receptorAccount = "someone@work.example";
        senseAccount = "work";
      };
      opening = units: {
        realm = "harbour";
        senses.fenced = units;
      };
      sensing = home {
        mycelium = opening [ "mail/work" ];
        google = declared;
      };
      both = home {
        mycelium = opening [
          "calendar/work"
          "mail/work/inbox"
        ];
        google = declared;
      };
      calendarOnly = home {
        mycelium = opening [ "calendar/work" ];
        google = declared;
      };
      strayed = home {
        mycelium = opening [
          "mail/work/threads"
          "mail/home"
          "mail/works"
        ];
        google = declared;
      };
      wordless = home {
        mycelium = opening [ "mail/work" ];
        google.receptorAccount = "someone@work.example";
      };
      realmless = home { google = declared; };
      grammar = builtins.fromJSON (builtins.readFile ./senses-mail.json);
      said = {
        units = map (shape: [ [ "work" ] ] ++ shape) grammar.units;
        inherit (grammar) fields;
      };
      round = (services sensing).sense-reader-mail;
      started = lib.splitString " " (toString round.Service.ExecStart);
      timer = sensing.systemd.user.timers.sense-reader-mail;
      held = {
        "a machine that says the calendar doesn't say the mail in its table as the reader reads it" =
          source sensing == said && source calendarOnly == said && source strayed == said;
        "one opening only the calendar has a reader of the mail, or is warned of the mail" =
          !(reads "mail" calendarOnly) && reads "calendar" calendarOnly && warned calendarOnly == [ ];
        "one opening only the mail has a reader of the calendar, or is warned the calendar is shut" =
          reads "mail" sensing && !(reads "calendar" sensing) && warned sensing == [ ];
        "one opening a unit of each has no reader of each" =
          reads "mail" both && reads "calendar" both && warned both == [ ];
        "one without the word or a realm says the mail, or has a reader of it" =
          source wordless == null
          && source realmless == null
          && !(reads "mail" wordless)
          && !(reads "mail" realmless);
        "a machine that senses has no reader of the mail for its realm alone" =
          lib.hasInfix "/bin/sense-reader mail --hosts /nix/store/" (toString round.Service.ExecStart)
          && lib.hasInfix "-sense-reader-mail.json --mycelium /nix/store/" (toString round.Service.ExecStart)
          && lib.count (word: word == "--realm") started == 1
          && lib.elem "harbour" started;
        "its reader is told how often its rounds come, so it would say itself the receptor" =
          !(lib.elem "--every" started);
        "its reader has a unit to say it off, or its rounds are part of one" =
          !(services sensing ? sense-reader-mail-stands) && !(round.Unit ? PartOf) && !(timer.Unit ? PartOf);
        "its reader isn't told the account alone, or runs outside the daemons' slice" =
          round.Service.Environment == [ "MYCELIUM_ACCOUNT=someone@work.example" ]
          && round.Service.Slice == "background.slice";
        "its rounds don't come a minute after the last ended" =
          timer.Timer.OnUnitInactiveSec == "60s" && lib.elem "timers.target" timer.Install.WantedBy;
        "one opening units of the mail outside its word isn't warned of exactly those" =
          map (lib.hasInfix "opens mail/home, mail/works, which nothing on") (warned strayed) == [ true ];
        "one opening a unit of the mail with no word isn't warned of it once" =
          map (lib.hasInfix "opens mail/work, which nothing on") (warned wordless) == [ true ];
      };
      wrong = lib.attrNames (lib.filterAttrs (_: holding: !holding) held);
    in
    holds "google-senses-the-mail-only-where-the-machine-opens-it"
      "Of what a machine says of sensing the mail: ${lib.concatStringsSep "; " wrong}."
      (wrong == [ ]);

  # The table a machine that senses the mail gives its node, handed to
  # the node of the mycelium locked here, started on it, with each line
  # as google-senses hands one (the inbox with mail waiting and with
  # none, a conversation waiting, quiet and not held; src/sense/mail.rs)
  # and a line of every shape with every field senses-mail.json says,
  # plain and at the longest id and time and the largest count written
  # here, as the calendar's are handed above and for its reasons. A line
  # of a field the table doesn't say, of words where a time, a count, a
  # state or who sent it belongs, or of a shape of no unit must be
  # refused, and the node still take a sound line after.
  google-says-the-mail-as-the-locked-node-takes-it =
    let
      machine = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.sharedModules = [ self.homeModules.google ];
          home-manager.users.someone.jitsusama = {
            mycelium = {
              realm = "harbour";
              senses.fenced = [ "mail/work" ];
            };
            google = {
              receptorAccount = "someone@work.example";
              senseAccount = "work";
            };
          };
        }
      ]);
      # The table the machine's node is started on, by its store path.
      started = lib.splitString " " (toString machine.systemd.user.services.mycelium.Service.ExecStart);
      table = lib.elemAt started (lib.lists.findFirstIndex (word: word == "--senses") null started + 1);
      mycelium = lib.getExe self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
      grammar = builtins.fromJSON (builtins.readFile ./senses-mail.json);
      # A value of a kind, plain or the reader's longest and largest.
      plain = {
        id = "19B2C3D4E5F60718";
        count = 4;
        time = "2026-12-16T15:00:00Z";
      };
      longest = {
        id = lib.concatStrings (lib.genList (_: "A") 32);
        count = 999999999;
        # As late as the node's clock goes, as the calendar's above.
        time = "9999-12-30T21:59:59Z";
      };
      # What a level or a field of `kind` holds, from `of`: a word of a
      # list its first.
      value = of: kind: if lib.isList kind then lib.head kind else of.${kind};
      # A line of `shape` with every field, its values taken from `of`.
      line =
        of: shape:
        builtins.toJSON {
          unit = lib.concatStringsSep "/" (
            [
              "mail"
              "work"
            ]
            ++ map (value of) shape
          );
          fields = lib.mapAttrs (_: value of) grammar.fields;
        };
      # A line of UNIT with FIELDS alone, as the reader hands one.
      said =
        unit: fields:
        builtins.toJSON {
          inherit fields;
          unit = "mail/work/${unit}";
        };
      conversation = state: from: {
        inherit state from;
        messages = plain.count;
        latest = plain.time;
      };
      handed = [
        (said "inbox" { waiting = 0; })
        (said "inbox" {
          waiting = plain.count;
          latest = plain.time;
          thread = plain.id;
        })
        (said "inbox" {
          waiting = 1;
          latest = plain.time;
        })
        (said "threads/19B2C3D4E5F60719" (conversation "waiting" "other"))
        (said "threads/19B2C3D4E5F6071A" (conversation "quiet" "him"))
        (said "threads/19B2C3D4E5F6071B" { state = "none"; })
      ];
      sound = handed ++ map (line plain) grammar.units ++ map (line longest) grammar.units;
      one =
        fields:
        builtins.toJSON {
          inherit fields;
          unit = "mail/work/threads/19B2C3D4E5F60718";
        };
      # Lines no reader may hand on, each alone.
      unsound = [
        (one { subject = "planted-words"; })
        (one { latest = "planted words"; })
        (one { state = "planted"; })
        (one { from = "sender@planted.example"; })
        (one { messages = "many"; })
        (builtins.toJSON {
          unit = "mail/work/senders/19B2C3D4E5F60718";
          fields.messages = 1;
        })
        (builtins.toJSON {
          unit = "mail/work/threads/19b2c3d4e5f60718";
          fields.messages = 1;
        })
      ];
      lines = pkgs.writeText "sound" (lib.concatLines sound);
      refused = pkgs.writeText "unsound" (lib.concatLines unsound);
    in
    pkgs.runCommandLocal "google-says-the-mail-as-the-locked-node-takes-it"
      {
        nativeBuildInputs = [
          pkgs.bubblewrap
          pkgs.coreutils
        ];
      }
      ''
        bash ${../slack/tests/locked-node-takes-senses.sh} ${mycelium} ${table} ${lines} ${refused} \
          mail "the mail"
        touch "$out"
      '';

  # Which meeting is next, when it is in words, or was once it's over, and
  # whether it's about to start are Calendar.js's, and which Meet call a
  # window is, which held meetings Meet's Recent lists and who each was with
  # Meet.js's, and which calls the program follows Following.js's, run in
  # Qt's own engine over meetings like the program's (tests/calendar.qml).
  the-desktop-tells-the-next-meeting =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    # Kept in Nix because each line copies a file Nix gives it or sets the
    # engine's surroundings, and what it proves is in tests/calendar.qml.
    pkgs.runCommandLocal "the-desktop-tells-the-next-meeting" { } ''
      cp ${./tests/calendar.qml} calendar.qml
      cp ${./Calendar.js} Calendar.js
      cp ${./Repeats.js} Repeats.js
      cp ${./Meet.js} Meet.js
      cp ${./Following.js} Following.js
      cp ${../quickshell/When.js} When.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml calendar.qml
      touch $out
    '';

  # The documents read from the program's state, which program opens each
  # kind, what a document's row says and its details are Drive.js's, which
  # of Drive's own places its program lists, what each counts and what
  # more a Drive file's drawer says are DrivePlaces.js's, and which saves
  # into Drive are told and how is Saves.js's, run in Qt's own engine
  # (tests/drive.qml).
  the-desktop-reads-the-documents =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "the-desktop-reads-the-documents" { } ''
      cp ${./tests/drive.qml} drive.qml
      cp ${./Drive.js} Drive.js
      cp ${./DrivePlaces.js} DrivePlaces.js
      cp ${../quickshell/FileFacts.js} FileFacts.js
      cp ${./Mail.js} Mail.js
      cp ${../quickshell/When.js} When.js
      cp ${./Google.js} Google.js
      cp ${./Saves.js} Saves.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml drive.qml
      touch $out
    '';

  # Reading the daemon's records and which meetings were held lately are
  # Google.js's, and when mail came, which mail Mail's Recent lists and the
  # lines marking it read or archiving it Mail.js's, run in Qt's own engine
  # (tests/mail.qml).
  the-desktop-reads-the-mail =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "the-desktop-reads-the-mail" { } ''
      cp ${./tests/mail.qml} mail.qml
      cp ${./Google.js} Google.js
      cp ${./Mail.js} Mail.js
      cp ${../quickshell/When.js} When.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml mail.qml
      touch $out
    '';

  # A meeting's link is opened as it's meant to be, by opens.sh with
  # stand-ins for Tuple, the window and the browser
  # (tests/google-opens-its-links.sh).
  google-opens-its-links = pkgs.runCommandLocal "google-opens-its-links" { } ''
    ${lib.getExe pkgs.bash} ${./tests/google-opens-its-links.sh} ${./opens.sh}
    touch $out
  '';
}
