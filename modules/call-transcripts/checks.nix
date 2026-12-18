# The checks of call-transcripts' shell half, which checks.nix gathers with
# every other folder's; its opening comment says what each kind of check
# proves. The program itself is dictation's, checked with it; its people
# source, transcripts-people, is this folder's crate.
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
# The transcripts serve the Linux desktop's shell, and build only on Linux.
onLinux {
  # transcripts-people's tests run as it builds: each call with someone is
  # said as the thing they met at, named by the meeting, by who Tuple said
  # was on it, by their address or by when it began; its note says when
  # and how long, or that it's being written down; its acts open its
  # transcript or folder and copy a path; and its drawer sets its summary
  # or its opening from markdown, nothing it said read as markup. An
  # address is answered at once, in any case, and again as a call with it
  # changes or goes, over a stand-in of call-transcripts' socket. And
  # calls-senses, built beside it, says each unit of the calls cells want
  # from the calls the daemon holds: the calls whole as how many are on
  # and which was written down and summed up last, one call as its times
  # and how it stands, one the daemon doesn't hold as gone, a call's
  # stamp spelt from its start and back, and no word of a call in what
  # it says (src/bin/calls-senses/sense/tests.rs, tests/senses.rs).
  transcripts-people-says-each-call = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in transcripts-people, its tests included.
  transcripts-people-passes-clippy = passesClippy "transcripts-people-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );

  # Only a machine whose hardware names a device for the summarizer sums
  # calls up, on that device; any other graphical machine is given no
  # summarizer, so never fetches its 6 GB model.
  calls-are-summed-up-only-where-the-model-runs =
    let
      service = machine: (account machine).systemd.user.services.call-transcripts.Service;
      xps = bareNixos [
        self.nixosModules.graphical
        self.nixosModules.dell-xps-14-da14260
      ];
      # Home Manager keeps ExecStart as a list of its lines.
      sums = machine: lib.hasInfix "call-summarizer" (toString (service machine).ExecStart);
    in
    holds "calls-are-summed-up-only-where-the-model-runs"
      "call-transcripts is given a summarizer on a machine whose hardware names no device for it, or none on the XPS 14."
      (sums xps && lib.elem "SUMMARIZER_DEVICE=GPU" (service xps).Environment && !sums graphical);

  # The summarizer the XPS 14's service is given is barred.nix's own, the
  # model's command inside it: the VM test of a call shows what that
  # program does around a stand-in, and this that the service runs the
  # model through it. Read as the program's name in the store, which is
  # made of its every word, so nothing of the model is fetched. That
  # model is Gemma 4 E4B and the service is given no second program:
  # the 26B it was first given died every time it loaded there
  # (nixos.nix), so nothing may name it to the XPS 14 by default.
  # Where a machine names a larger model and a smaller beside it, the
  # smaller's program follows the larger's, as the daemon takes the
  # two, and is barred-smaller.nix's around that model's command, which
  # the VM test of calls summed up runs around a stand-in; it ends
  # where it's named no cache folder, and a load lets go of whatever
  # else its folder holds, so the service must name each model its own.
  # And the least memory free a room's making begins with, the share
  # of the idle cache it's counted on to free, what a load must be
  # covered by and the most a round of asks may cost what the user
  # touches in waiting are each the machine's one figure, told to
  # root's unit and to the account's service alike, as they stand and
  # where a machine names others.
  the-model-is-run-held-to-its-bar =
    let
      xps = [
        self.nixosModules.graphical
        self.nixosModules.dell-xps-14-da14260
      ];
      larger = pkgs.callPackage ./summarizer.nix { };
      smallerModel = pkgs.callPackage ./summarizer-smaller.nix { };
      both = {
        jitsusama.call-transcripts.summarizerModel = larger;
        jitsusama.call-transcripts.summarizerSmallerModel = smallerModel;
      };
      serviceOf = modules: (account (bareNixos modules)).systemd.user.services.call-transcripts.Service;
      service = serviceOf xps;
      given = modules: toString (serviceOf modules).ExecStart;
      # The room root makes is sized by the model its unit names, so
      # that one follows the model the account's service asks.
      room =
        modules: (bareNixos modules).config.systemd.services."summarizer-room@".serviceConfig.ExecStart;
      asks = model: "${pkgs.callPackage ../dictation/package.nix { }}/bin/call-transcripts ask ${model}";
      barred = model: pkgs.callPackage ./barred.nix { } (asks model);
      smaller = pkgs.callPackage ./barred-smaller.nix { } (asks smallerModel);
      has = words: lib.hasInfix (builtins.unsafeDiscardStringContext words);
      another = {
        jitsusama.call-transcripts.summarizerLeastFree = 2048;
        jitsusama.call-transcripts.summarizerIdleCounted = 90;
        jitsusama.call-transcripts.summarizerLoadCovered = 9000;
        jitsusama.call-transcripts.summarizerMostWaited = 500;
      };
      # What each program is told of the least free, of the idle cache
      # counted on, of what a load must be covered by and of the most
      # a room's asks may cost what the user touches, on a machine of
      # `modules`: root's unit names the four alone, the service among
      # others.
      toldTheLeast =
        modules:
        let
          machine = bareNixos modules;
          figure = machine.config.jitsusama.call-transcripts.summarizerLeastFree;
          least = "SUMMARIZER_LEAST_FREE=${toString figure}";
          share = machine.config.jitsusama.call-transcripts.summarizerIdleCounted;
          counted = "SUMMARIZER_IDLE_COUNTED=${toString share}";
          cover = machine.config.jitsusama.call-transcripts.summarizerLoadCovered;
          covered = "SUMMARIZER_LOAD_COVERED=${toString cover}";
          most = machine.config.jitsusama.call-transcripts.summarizerMostWaited;
          waited = "SUMMARIZER_MOST_WAITED=${toString most}";
        in
        machine.config.systemd.services."summarizer-room@".serviceConfig.Environment == [
          least
          counted
          covered
          waited
        ]
        && lib.elem least (serviceOf modules).Environment
        && lib.elem counted (serviceOf modules).Environment
        && lib.elem covered (serviceOf modules).Environment
        && lib.elem waited (serviceOf modules).Environment;
    in
    holds "the-model-is-run-held-to-its-bar"
      "The XPS 14's call-transcripts isn't given barred.nix's program around Gemma 4 E4B's command and no other, or a machine that names a larger model and a smaller isn't given the larger's and then barred-smaller.nix's around the smaller's, or the service doesn't name each a cache folder of its own, or the room the machine makes isn't sized by the model the service asks first, or root's unit and the service aren't told the machine's one least memory free to begin a room with, its one share of the idle cache to count on, its one figure a load must be covered by and its one most that a room's asks may cost what the user touches."
      (
        has "${barred smallerModel} %h/" (given xps)
        && has "${barred larger} ${smaller} %h/" (given (xps ++ [ both ]))
        && has " room ${smallerModel} " (room xps)
        && has " room ${larger} " (room (xps ++ [ both ]))
        && lib.elem "SUMMARIZER_CACHE=%C/call-transcripts/gemma" service.Environment
        && lib.elem "SUMMARIZER_SMALLER_CACHE=%C/call-transcripts/gemma-smaller" service.Environment
        && toldTheLeast xps
        && toldTheLeast (xps ++ [ another ])
        && lib.elem "SUMMARIZER_LEAST_FREE=2048" (serviceOf (xps ++ [ another ])).Environment
        && lib.elem "SUMMARIZER_IDLE_COUNTED=80" service.Environment
        && lib.elem "SUMMARIZER_IDLE_COUNTED=90" (serviceOf (xps ++ [ another ])).Environment
        && lib.elem "SUMMARIZER_LOAD_COVERED=8282" service.Environment
        && lib.elem "SUMMARIZER_LOAD_COVERED=9000" (serviceOf (xps ++ [ another ])).Environment
        && lib.elem "SUMMARIZER_MOST_WAITED=2000" service.Environment
        && lib.elem "SUMMARIZER_MOST_WAITED=500" (serviceOf (xps ++ [ another ])).Environment
      );

  # The calls are read for cells only where the machine says a realm and
  # its calls' word, and opens a unit of that word: its table of senses
  # then says the calls as a source beneath the word (senses.nix), its
  # shapes and fields those of senses.json, which calls-senses' own cases
  # hold it to, and a reader makes rounds each minute for that realm
  # alone, with calls-senses its one program. The reader says nothing of
  # itself as the calls' receptor, which is the daemon's to say with its
  # counts: it is told how far apart its rounds come by the word that
  # makes it say nothing, so the daemon starting fails no round, and has
  # no unit to say it off. A machine that opens no unit has the source and no
  # reader; one without the word or a realm has neither; and the machine
  # is warned while it says the word and opens no unit of it, opens a
  # unit of the calls nothing here reads, or says the word with no realm.
  # Each thing held is named by what is wrong where it doesn't, and the
  # check says every one that failed.
  calls-are-sensed-only-where-the-machine-says =
    let
      home =
        settings:
        account (bareNixos [
          self.nixosModules.workstation
          self.nixosModules.graphical
          { home-manager.users.someone.jitsusama = settings; }
        ]);
      warned =
        at:
        lib.filter (
          said:
          lib.any (words: lib.hasInfix words said) [
            "opens no unit of calls/"
            "the calls are read for cells only beneath"
            "so nothing of the calls is read for a cell"
          ]
        ) at.warnings;
      source = at: at.jitsusama.mycelium.senses.sources.calls or null;
      services = at: at.systemd.user.services;
      reads = at: services at ? sense-reader-calls;
      opening = units: {
        realm = "harbour";
        senses.fenced = units;
      };
      sensing = home {
        mycelium = opening [ "calls/desk" ];
        call-transcripts.senseWord = "desk";
      };
      shut = home {
        mycelium.realm = "harbour";
        call-transcripts.senseWord = "desk";
      };
      strayed = home {
        mycelium = opening [
          "calls/desk/calls"
          "calls/den"
          "calls/desks"
        ];
        call-transcripts.senseWord = "desk";
      };
      wordless = home { mycelium = opening [ "calls/desk" ]; };
      realmless = home { call-transcripts.senseWord = "desk"; };
      grammar = builtins.fromJSON (builtins.readFile ./senses.json);
      said = {
        units = map (shape: [ [ "desk" ] ] ++ shape) grammar.units;
        inherit (grammar) fields about means;
      };
      round = (services sensing).sense-reader-calls;
      started = lib.splitString " " (toString round.Service.ExecStart);
      timer = sensing.systemd.user.timers.sense-reader-calls;
      held = {
        "a machine that senses doesn't say the calls in its table as the reader reads them" =
          source sensing == said && source strayed == said;
        "one opening no unit of the word doesn't say the source, or has a reader" =
          source shut == said && !(reads shut);
        "a machine says a word of the calls stays on it, which would shut them to the realm's cells on a machine it made" =
          sensing.jitsusama.mycelium.stays == { }
          && shut.jitsusama.mycelium.stays == { }
          && wordless.jitsusama.mycelium.stays == { }
          && realmless.jitsusama.mycelium.stays == { };
        "one without the word or a realm says the calls, or has a reader" =
          source wordless == null && source realmless == null && !(reads wordless) && !(reads realmless);
        "a machine that senses has no reader of the calls for its realm alone" =
          lib.hasInfix "/bin/sense-reader calls --hosts /nix/store/" (toString round.Service.ExecStart)
          && lib.hasInfix "-sense-reader-calls.json --mycelium /nix/store/" (toString round.Service.ExecStart)
          && lib.count (word: word == "--realm") started == 1
          && lib.elem "harbour" started;
        "its reader is told how often its rounds come, so it would say itself the receptor" =
          !(lib.elem "--every" started);
        "its reader isn't told how far apart its rounds come, so a daemon starting would fail a round" =
          lib.hasInfix " --apart 60" (toString round.Service.ExecStart);
        "its reader has a unit to say it off, or its rounds are part of one" =
          !(services sensing ? sense-reader-calls-stands) && !(round.Unit ? PartOf) && !(timer.Unit ? PartOf);
        "its reader is told something of the account, or runs outside the daemons' slice" =
          round.Service.Environment == [ ] && round.Service.Slice == "background.slice";
        "its rounds don't come a minute after the last ended" =
          timer.Timer.OnUnitInactiveSec == "60s" && lib.elem "timers.target" timer.Install.WantedBy;
        "one opening a unit of its word, or the word whole, is warned" = warned sensing == [ ];
        "one saying the word and opening no unit of it isn't warned of it once" =
          map (lib.hasInfix "opens no unit of calls/desk,") (warned shut) == [ true ];
        "one opening units of the calls outside its word isn't warned of exactly those" =
          map (lib.hasInfix "opens calls/den, calls/desks, which nothing on") (warned strayed) == [ true ];
        "one opening a unit of the calls with no word isn't warned of it once" =
          map (lib.hasInfix "opens calls/desk, which nothing on") (warned wordless) == [ true ];
        "one saying the word and no realm isn't warned that nothing is read" =
          map (lib.hasInfix "senseWord is desk, and this machine says no jitsusama.mycelium.realm") (
            warned realmless
          ) == [ true ];
      };
      wrong = lib.attrNames (lib.filterAttrs (_: holding: !holding) held);
    in
    holds "calls-are-sensed-only-where-the-machine-says"
      "Of what a machine says of sensing the calls: ${lib.concatStringsSep "; " wrong}."
      (wrong == [ ]);

  # The table a machine that senses the calls gives its node, handed to
  # the node of the mycelium locked here, started on it, with each line
  # as calls-senses hands one (the calls whole, a call on, being written,
  # written, summed up and gone, of each sort; src/bin/calls-senses/sense.rs) and a
  # line of every shape with every field senses.json says, plain and at
  # the longest stamp and time and the largest count written here. The
  # reader's own cases hold it to those bounds, and its stand-in for the
  # daemon says nothing of a node, so this is where the grammar meets
  # the mycelium a machine runs: a table the locked node won't start on,
  # or a shape, a field or a word it refuses, fails here and not on a
  # machine, where a node refusing its table shuts every unit. Nothing
  # but a time, a count, a stamp or a word of the table's leaves for a
  # cell by the node's own hand too: a line of a field the table
  # doesn't say, of words where a time, a stamp or a state belongs or of
  # a shape of no unit must be refused, and the node still take a sound
  # line after (../slack/tests/locked-node-takes-senses.sh says how it
  # is run, and what the build's sandbox must allow).
  calls-are-said-as-the-locked-node-takes-them =
    let
      machine = account (bareNixos [
        self.nixosModules.workstation
        self.nixosModules.graphical
        {
          home-manager.users.someone.jitsusama = {
            mycelium = {
              realm = "harbour";
              senses.fenced = [ "calls/desk" ];
            };
            call-transcripts.senseWord = "desk";
          };
        }
      ]);
      plain = {
        stamp = "1797422400.000";
        count = 1;
        time = "2026-12-16T12:00:00Z";
      };
      # A line as the reader hands one, and every shape and field the
      # grammar says, plain and at the longest.
      inherit
        (import ../mycelium/readers/lines.nix { inherit lib; } {
          beneath = [
            "calls"
            "desk"
          ];
          grammar = builtins.fromJSON (builtins.readFile ./senses.json);
          inherit plain;
          longest.stamp = "253402300799.999";
        })
        said
        whole
        ;
      call = state: {
        inherit state;
        sort = "meet";
        starts = plain.time;
        ends = "2026-12-16T12:30:00Z";
      };
      handed = [
        (said "calls" { underway = 0; })
        (said "calls" {
          underway = 1;
          latest = plain.stamp;
          sort = "tuple";
          ended = "2026-12-16T12:30:00Z";
          summed = plain.stamp;
        })
        (said "calls/1797422401.000" {
          state = "on";
          sort = "other";
          starts = plain.time;
        })
        (said "calls/1797422402.000" (call "writing"))
        (said "calls/1797422403.000" (call "written"))
        (said "calls/1797422404.000" (call "summed"))
        (said "calls/1.000" { state = "gone"; })
      ];
      sound = handed ++ whole;
      one = said "calls/1797422400.000";
      # Lines no reader may hand on, each alone.
      unsound = [
        (one { title = "planted-words"; })
        (one { starts = "planted words"; })
        (one { state = "planted"; })
        (one { sort = "planted"; })
        (one { latest = "planted words"; })
        (one { underway = "many"; })
        (builtins.toJSON {
          unit = "calls/desk/rings/1797422400.000";
          fields.underway = 1;
        })
        (builtins.toJSON {
          unit = "calls/desk/calls/planted";
          fields.underway = 1;
        })
      ];
    in
    import ../mycelium/readers/taken.nix { inherit lib pkgs self; } {
      name = "calls-are-said-as-the-locked-node-takes-them";
      inherit (machine.systemd.user) services;
      source = "calls";
      reads = "the calls";
      inherit sound unsound;
    };

  # How the shell says each call written down, when it was and for how
  # long, its drawer's words set from the markdown they're written in, and
  # which calls are with someone or of a meeting (tests/transcripts.qml,
  # over Transcripts.js and the When.js it reads).
  the-desktop-reads-the-transcripts =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "the-desktop-reads-the-transcripts" { } ''
      cp ${./tests/transcripts.qml} transcripts.qml
      cp ${./Transcripts.js} Transcripts.js
      cp ${../quickshell/When.js} When.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml transcripts.qml
      touch $out
    '';
}
