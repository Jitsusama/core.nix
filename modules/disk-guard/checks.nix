# The checks of disk-guard, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  account,
  bareDarwin,
  bareNixos,
  compilesForMacos,
  holds,
  lib,
  macWorkstation,
  onLinux,
  passesClippy,
  pkgs,
  self,
  workstation,
  ...
}:
let
  # A machine that counts its disks and runs no guard (count.nix), as one
  # made for a realm's work says its own.
  counting = bareNixos [
    self.nixosModules.disk-guard-count
    {
      jitsusama.disk-guard.count = {
        disks = [
          "/"
          "/work of ours"
        ];
        at = "*-*-* 06:30 UTC";
        within = "12h";
      };
      jitsusama.disk-guard.settings.account = {
        classes.runs = {
          roots = [ "/work of ours/runs" ];
          each = true;
          part = "runs";
        };
        rests_while_locked = [ "/work of ours/runs in hand" ];
      };
    }
  ];
in
{
  # The disk guard's own memory ceiling never stops it, and both guards
  # yield: the account's to whatever the account runs, the machine's to what
  # every account runs, at the builds' weight. Past the ceiling the kernel
  # kills in the unit, and systemd's default then stops the whole unit, a
  # guard that was only waiting on a command among it. The account's marks
  # are held at no less than they are, 256M and 512M, and the ceiling above
  # the high mark, so a raise that keeps that order passes and a lowering
  # or a lost mark fails, which nothing else would see: at 128M its walks
  # pushed the guard's own heap out to swap, the ceiling is the room its
  # producers have, which nothing has measured them needing less of, and a
  # high mark at the ceiling never reclaims before the kernel kills.
  disk-guard-stays-in-the-background =
    let
      inherit (workstation.config) systemd;
      system = systemd.services.disk-guard.serviceConfig;
      user = (account workstation).systemd.user.services.disk-guard.Service;
      # A mark in MiB, as systemd takes one given in whole M or G, or null,
      # a leading zero included, which lib.toInt would refuse.
      mib =
        mark:
        let
          whole = "([1-9][0-9]*)([MG])";
          parts = if builtins.isString mark then builtins.match whole mark else null;
          scale = if builtins.elemAt parts 1 == "G" then 1024 else 1;
        in
        if parts == null then null else lib.toInt (builtins.head parts) * scale;
      high = mib (user.MemoryHigh or null);
      ceiling = mib (user.MemoryMax or null);
    in
    holds "disk-guard-stays-in-the-background"
      "A command overrunning the disk guard's memory would stop the guard, the account's guard's high mark is under 256M, its ceiling under 512M or not above the high mark, either lost or not given in whole M or G, or a guard runs outside a background.slice at the builds' weight."
      (
        system.OOMPolicy == "continue"
        && user.OOMPolicy == "continue"
        && user.Slice == "background.slice"
        && high != null
        && high >= 256
        && ceiling != null
        && ceiling >= 512
        && ceiling > high
        && (system.Slice or null) == "background.slice"
        && (systemd.slices.background.sliceConfig.CPUWeight or null) == 10
      );

  # A Mac's guards run under launchd, the machine's as a daemon and the
  # account's as an agent in the background, with a Mac's own paths and
  # nothing to confine a linking run to, since a Mac has no scopes. Both
  # run the machine's own Nix, which on a Mac whose Nix nix-darwin doesn't
  # manage isn't where the guard looks by default; Linux's account keeps
  # that default, where NixOS always puts Nix. A Mac's guards measure
  # what holds the disk at any hour, a Mac sleeping through the night's,
  # and Linux's keep the guard's own hours by naming none.
  the-mac-guards-its-disk =
    let
      daemon = macWorkstation.config.launchd.daemons.disk-guard.serviceConfig;
      agent = (account macWorkstation).launchd.agents.disk-guard;
      # The machine's job: sh waits for the store and becomes the
      # guard, in three words. home-manager puts the same wait before
      # the account's, whose own words are the guard's alone.
      waited = builtins.match "/bin/wait4path /nix/store && exec [^ ]+/bin/disk-guard system --config [^ ]+" (
        lib.last daemon.ProgramArguments
      );
      system = macWorkstation.config.jitsusama.disk-guard.settings;
      user = (account macWorkstation).jitsusama.disk-guard.settings;
      # A Mac whose Nix the installer manages rather than nix-darwin.
      installer = bareDarwin [
        self.darwinModules.workstation
        { nix.enable = false; }
      ];
      installers = (account installer).jitsusama.disk-guard.settings;
      # Homebrew comes with the graphical role.
      brewing =
        (account (bareDarwin [
          self.darwinModules.workstation
          self.darwinModules.graphical
        ])).jitsusama.disk-guard.settings.sources;
      # Xcode's own removal of simulators no installed runtime has.
      simulatorsGo = [
        "/usr/bin/xcrun"
        "simctl"
        "delete"
        "unavailable"
      ];
    in
    holds "the-mac-guards-its-disk"
      "A Mac's guards don't run under launchd or aren't started again when they stop, one starts before its store's volume is there or under launchd's 256 open files, their config names Linux's paths or systemd-run, a Mac's guard links its store's files unasked, a cache is looked for where a Mac's programs don't keep it, a Mac's own sources are missing, a keep holds off its snapshot thinning, the account's guard runs a Nix the machine's doesn't, or a Mac's guard measures what holds its disk only by night or Linux's at hours the modules name."
      (
        lib.length daemon.ProgramArguments == 3
        &&
          lib.take 2 daemon.ProgramArguments == [
            "/bin/sh"
            "-c"
          ]
        && waited != null
        && (user.nix.bin or null) == system.nix.bin
        && (installers.nix.bin or null) == "/nix/var/nix/profiles/default/bin/nix"
        && !((account workstation).jitsusama.disk-guard.settings.nix ? bin)
        && daemon.KeepAlive
        && daemon.RunAtLoad
        && (daemon.SoftResourceLimits.NumberOfFiles or 0) >= 8192
        && agent.enable
        && agent.waitForNixStore
        && agent.config.KeepAlive
        && agent.config.RunAtLoad
        && (agent.config.SoftResourceLimits.NumberOfFiles or 0) >= 8192
        && builtins.elemAt agent.config.ProgramArguments 1 == "user"
        && agent.config.ProcessType == "Background"
        && system.dedupe.systemd_run == null
        && system.dedupe.every == null
        && system.sources.tmp.path == "/private/tmp"
        &&
          system.sources.nix-builds == {
            kind = "nix-builds";
            path = "/nix/var/nix/builds";
          }
        && !(user.sources ? nix-builds)
        && installer.config.jitsusama.disk-guard.settings.sources.nix-builds.path == "/nix/var/nix/builds"
        && system.sources.time-machine.leaves_files
        && user.sources.trash.path == "/Users/someone/.Trash"
        && user.sources.derived-data.kind == "cache"
        && user.sources.simulators.command == simulatorsGo
        && user.sources.simulators.path == "/Users/someone/Library/Developer/CoreSimulator"
        && !((account workstation).jitsusama.disk-guard.settings.sources ? simulators)
        && user.sources.go-build.path == "/Users/someone/Library/Caches/go-build"
        && user.sources.sccache.path == "/Users/someone/Library/Caches/Mozilla.sccache"
        && user.sources.pnpm.path == "/Users/someone/Library/pnpm/store"
        && user.sources.go-mod.path == "/Users/someone/go/pkg/mod"
        && user.sources.lima.path == "/Users/someone/Library/Caches/lima"
        && user.sources.jetbrains.path == "/Users/someone/Library/Caches/JetBrains"
        && user.sources.account-tmp == { kind = "temp"; }
        && !((account workstation).jitsusama.disk-guard.settings.sources ? account-tmp)
        && !(user.sources ? homebrew)
        && builtins.elemAt brewing.homebrew.command 1 == "cleanup"
        && !((account macWorkstation).systemd.user.services ? disk-guard)
        && system.holders.hours == null
        && user.holders.hours == null
        && !(((account workstation).jitsusama.disk-guard.settings.holders or { }) ? hours)
        && !((workstation.config.jitsusama.disk-guard.settings.holders or { }) ? hours)
      );

  # A machine's own programs, which its own sources run, come first on the
  # guard's PATH, under systemd and launchd alike, with core's git after.
  disk-guard-finds-a-machines-programs-first =
    let
      # A package, and a profile kept outside the store, whose bin is searched.
      first = [
        pkgs.hello
        "/home/someone/.local/state/tools/profile"
      ];
      given =
        machine:
        account (machine [
          { home-manager.sharedModules = [ { jitsusama.disk-guard.path = first; } ]; }
        ]);
      linux = given (modules: bareNixos ([ self.nixosModules.workstation ] ++ modules));
      mac = given (modules: bareDarwin ([ self.darwinModules.workstation ] ++ modules));
      # The machine's programs, then the account's git, and nothing else,
      # written out rather than built as the module builds it.
      wanted =
        home:
        "${pkgs.hello}/bin:/home/someone/.local/state/tools/profile/bin:${home.programs.git.package}/bin";
    in
    holds "disk-guard-finds-a-machines-programs-first"
      "A machine's programs for the disk guard aren't first on its PATH, or core's git is gone from it."
      (
        builtins.head linux.systemd.user.services.disk-guard.Service.Environment == "PATH=${wanted linux}"
        && mac.launchd.agents.disk-guard.config.EnvironmentVariables.PATH == wanted mac
      );

  # The account's guard says a disk past its bound into the count the
  # agents' harness keeps of a machine's own pains, by the harness's script
  # in the account's own install. Where no file is at the path it is told,
  # the guard says nothing and nothing is wrong (src/pain.rs), so a guard
  # told of the harness where it isn't would say no disk, with nothing to
  # show it. So the setting is held to the install the account says once
  # (../pi-packages/home.nix), as it stands and again with the account told
  # another source for the harness, and to a node of the name the module
  # gives the one it starts in a scope of its own in background.slice. A
  # Mac's account is given none: nothing has run the script from a Mac's
  # guard.
  disk-guard-says-its-pain-by-the-accounts-own-harness =
    let
      elsewhere = bareNixos [
        self.nixosModules.workstation
        {
          home-manager.users.someone.jitsusama.pi-packages.harness.source =
            "git:example.org/someone/elsewhere";
        }
      ];
      told = machine: (account machine).jitsusama.disk-guard.settings.pain or null;
      follows =
        machine:
        let
          pain = told machine;
          inherit ((account machine).jitsusama.pi-packages.harness) install;
        in
        pain != null
        && pain.script == "${install}/current/scripts/own-pain.ts"
        && lib.hasSuffix "-own-pain-in-the-background" pain.node;
    in
    holds "disk-guard-says-its-pain-by-the-accounts-own-harness"
      "The account's disk guard isn't told to say a disk past its bound by the harness's own-pain script in the account's own install, so it would say none and nothing would show it; or an account told another source for the harness isn't followed there; or the node isn't the one the module starts in a scope in background.slice; or a Mac's guard is told to say one, which nothing has run."
      (
        follows workstation
        && follows elsewhere
        && lib.hasInfix "/pi-packages/example.org/someone/elsewhere/current/" (told elsewhere).script
        && told macWorkstation == null
      );
}
// onLinux {
  # The disk guard reads the configs a workstation and its account get,
  # and the one a machine that only counts its disks gets: each is refused
  # at build by the guard's own check-config, which builds the guard on
  # the way.
  disk-guard-accepts-its-configuration =
    pkgs.runCommandLocal "disk-guard-accepts-its-configuration"
      {
        system = workstation.config.environment.etc."disk-guard/config.json".source;
        user = (account workstation).xdg.configFile."disk-guard/config.json".source;
        count = counting.config.environment.etc."disk-guard/config.json".source;
      }
      ''
        touch $out
      '';

  # A machine holds the classes core declares to budgets of its own and
  # names none of them again: the budgets are said apart from the
  # classes, so the two merge, and the guard's own check-config takes
  # the result at build. One on a name no module declares is refused
  # there, so a class renamed doesn't leave its budget holding nothing.
  disk-account-is-held-to-a-machines-budgets =
    let
      name = "disk-account-is-held-to-a-machines-budgets";
      budgets = {
        uncounted = "5%";
        classes."agents' work trees" = "40GiB";
        classes."in no class" = "1GiB";
        each."quests' scratch" = "2GiB";
      };
      given =
        budgets:
        (bareNixos [
          self.nixosModules.workstation
          { jitsusama.disk-guard.settings.account = { inherit budgets; }; }
        ]).config.jitsusama.disk-guard.configFile;
      # One set to null is dropped, as a class is, so a budget another
      # module set on a class this machine drops goes with it.
      held = given (
        lib.recursiveUpdate budgets {
          shared_between_classes = null;
          classes.caches = null;
        }
      );
      # The text names store paths, which reading it as JSON refuses.
      said = (builtins.fromJSON (builtins.unsafeDiscardStringContext held.text)).account;
      refused = pkgs.testers.testBuildFailure (given {
        classes."a class of no module's" = "1GiB";
      });
    in
    if
      (said.budgets or null) == budgets
      && said.classes."agents' work trees".each
      && said.classes."quests' scratch".each
      && said.classes ? caches
    then
      pkgs.runCommandLocal name { inherit held; } ''
        grep -F 'which is no class of the account' ${refused}/testBuildFailure.log
        touch $out
      ''
    else
      holds name "A machine's budgets on core's classes no longer reach the guard beside those classes."
        false;

  # A workstation's account of its disks names what an account working
  # with agents fills its home with, each a class of its own, so a home
  # past its owner's line says which of them grew. Each folder is read
  # from whatever owns it, so one that moves there moves here: the work
  # trees, the quests' scratch, the checkouts, the package stores and
  # the containers from where the account's guard reclaims, the caches
  # and the agents' packages from the account's own settings, pi's
  # session logs from the folder pi's module makes and closes. The call
  # transcriber's is the graphical role's, which a workstation needn't
  # have, so it is held as written. Where the machine gives cargo's
  # builds a filesystem of their own, the file behind it is a class too.
  # What programs keep beside their caches is named as well: pi's state
  # folder by its five largest keepers and then folder by folder, the
  # folder its code is compiled into read from where pi's module has
  # node compile, which is also the folder the account's guard empties
  # as the first of its caches; every other
  # program's state and data by its folder; and an account's toolchains.
  disk-account-names-what-a-home-holds =
    let
      inherit (workstation.config.jitsusama.disk-guard.settings.account) classes;
      home = account workstation;
      reclaimed = home.jitsusama.disk-guard.settings.sources;
      each = name: roots: classes.${name}.roots == roots && classes.${name}.each;
      whole = name: roots: classes.${name}.roots == roots && !(classes.${name}.each or false);
      at = folder: "${home.home.homeDirectory}/${folder}";
      logs = at ".pi/agent/sessions";
      pi = "${home.xdg.stateHome}/pi/agentic-harness.pi";
      compiled = home.home.sessionVariables.NODE_COMPILE_CACHE;
      made = home.home.activation.piKeepsItsFolderPrivate.data;
      parts = lib.filterAttrs (_: part: part != null) (
        lib.mapAttrs (_: class: if class == null then null else class.part or null) classes
      );
    in
    holds "disk-account-names-what-a-home-holds"
      "A workstation's account of its disks no longer says which part of the disk its work trees, its quests' scratch, pi's session logs and the Nix store are, or says one of another class; or it no longer names the agents' work trees, the quests' scratch, the checkouts, the caches, the agents' packages, pi's session logs, the package stores, the containers, the call transcriber's models or cargo's builds as classes of their own, the first five folder by folder, or names one where its owner doesn't keep it; or it no longer names pi's state by its keepers and then by folder, programs' state and data by folder, or an account's toolchains; or the account's guard no longer empties, as the first of its caches, the folder pi's module has node compile into."
      (
        reclaimed.installs.roots == (
          classes.checkouts.roots ++ classes."agents' work trees".roots ++ classes."quests' scratch".roots
        )
        && each "checkouts" [ (at "src") ]
        && each "agents' work trees" [ "${home.xdg.stateHome}/pi/agentic-harness.pi/work/trees" ]
        && each "quests' scratch" [ reclaimed.workspaces.path ]
        && each "caches" [ home.xdg.cacheHome ]
        && each "agents' packages" [ home.jitsusama.pi-packages.root ]
        && whole "pi's session logs" [ logs ]
        && lib.hasInfix "mkdir -p ${lib.escapeShellArg logs}" made
        && whole "call transcriber's models" [ "${home.xdg.cacheHome}/call-transcripts" ]
        && whole "package stores" [
          reclaimed.go-mod.path
          reclaimed.npm.path
          reclaimed.pnpm.path
        ]
        && whole "accounts' containers" [ (dirOf reclaimed.podman.path) ]
        && whole "cargo's builds" [ workstation.config.jitsusama.cargo.builds.image ]
        && whole "pi's tool results" [ "${pi}/tool-results" ]
        && whole "pi's hosted conversations" [ "${pi}/host-engine" ]
        && whole "pi's review rounds" [ "${pi}/review" ]
        && whole "pi's compiled code" [ compiled ]
        &&
          reclaimed.pi-compiled == {
            kind = "cache";
            path = compiled;
            rank = 5;
          }
        && whole "pi's mesh records" [ "${pi}/mesh-workflow" ]
        && each "pi's other state" [ pi ]
        && each "programs' state" [ home.xdg.stateHome ]
        && each "programs' data" [ home.xdg.dataHome ]
        && whole "toolchains" [
          (at ".rustup")
          (at ".debug")
        ]
        &&
          parts == {
            "agents' work trees" = "trees";
            "quests' scratch" = "scratch";
            "pi's session logs" = "logs";
            "Nix store" = "store";
          }
      );

  # What a home holds is declared to fit the machine. One without
  # cargo's module has no class for cargo's builds, rather than a null
  # one, which a guard given its settings raw refuses. One with two
  # ordinary accounts counts each class whole over both homes, since a
  # name counted folder by folder is any account's to read. One with no
  # ordinary account declares none of a home's classes.
  disk-account-fits-the-machine =
    let
      classes =
        modules:
        (bareNixos ([ self.nixosModules.disk-guard ] ++ modules))
        .config.jitsusama.disk-guard.settings.account.classes;
      alone = classes [ ];
      shared = classes [ { users.users.another.isNormalUser = true; } ];
      none = classes [ { users.users.someone.isNormalUser = lib.mkForce false; } ];
      unset = lib.filterAttrs (_: class: class == null);
    in
    holds "disk-account-fits-the-machine"
      "A machine without cargo's module is given a class for cargo's builds or a null class, one with two ordinary accounts names a home's folders one by one or leaves a home out, or one with no ordinary account still declares a home's classes."
      (
        !(alone ? "cargo's builds")
        && unset alone == { }
        && alone.checkouts.each
        && builtins.length shared.checkouts.roots == 2
        && lib.all (class: !(class.each or false)) (builtins.attrValues shared)
        && !(none ? checkouts)
        && alone ? "pi's session logs"
        && builtins.length shared."pi's session logs".roots == 2
        && !(none ? "pi's session logs")
        # Nor any other class of a home's, whichever are added: none
        # with a root in one, and none left with no root at all.
        && lib.all (class: class.roots != [ ] && !(lib.any (lib.hasPrefix "/home/") class.roots)) (
          builtins.attrValues none
        )
        && none ? "Nix store"
      );

  # A machine that balances its disk by night gives its guard the file
  # that night keeps its word in while the disk is short of room in no
  # chunk, and the disk: read from the module that declares the night's
  # unit, so the account looks where the night writes, of the disk it
  # balances, and a machine with no such night is given no word to
  # look for. Each is read from the config as the guard is given it.
  disk-account-says-the-disk-a-night-left-short =
    let
      given =
        modules:
        let
          machine = bareNixos ([ self.nixosModules.disk-guard ] ++ modules);
          inherit (machine.config.jitsusama.disk-guard) configFile;
          # The text names store paths, which reading it as JSON refuses.
          text = builtins.unsafeDiscardStringContext configFile.text;
        in
        {
          inherit ((builtins.fromJSON text)) account;
          night = machine.config.systemd.services.chunks-given-back or null;
        };
      balanced = given [
        self.nixosModules.disko
        {
          jitsusama.disk = {
            device = "/dev/disk/by-id/nvme-example";
            swapSize = "4G";
          };
        }
      ];
      short = balanced.account.chunks_short or { };
      runs = balanced.night.serviceConfig.ExecStart;
    in
    holds "disk-account-says-the-disk-a-night-left-short"
      "A machine that balances its disk by night no longer gives its guard, as the word of a disk left short of room in no chunk, the file that night's unit keeps in its state folder and the file system it balances; or a machine with no such night is given a word to look for."
      (
        (short.file or "") == "${balanced.night.environment.CHUNKS_GIVEN_BACK_STATE}/short"
        && lib.hasSuffix "/bin/chunks-given-back ${short.of or "nowhere"}" runs
        && !((given [ ]).account ? chunks_short)
      );

  # The two ways the README gives a machine out of core's classes: all of
  # them forced to none, which turns its nightly count off, and one set
  # to null, which the guard then never reads. Each is read from the
  # config as the guard is given it.
  disk-account-is-turned-off-as-the-guide-says =
    let
      # The text names store paths, which reading it as JSON refuses.
      given =
        machine: builtins.unsafeDiscardStringContext machine.config.jitsusama.disk-guard.configFile.text;
      read =
        account:
        (builtins.fromJSON (
          given (bareNixos [
            self.nixosModules.workstation
            { jitsusama.disk-guard.settings.account = account; }
          ])
        )).account;
      classes = account: (read account).classes;
      off = classes { classes = lib.mkForce { }; };
      less = classes { classes.caches = null; };
      # The store's holders are let go the same two ways.
      holders = account: (read account).store.holders;
      unread = holders { store.holders = lib.mkForce { }; };
      fewer = holders { store.holders."build results" = null; };
    in
    holds "disk-account-is-turned-off-as-the-guide-says"
      "Forcing a machine's account classes, or its store's holders, to none no longer leaves it none, or a class or a kind of holder set to null is still given to the guard."
      (
        off == { }
        && !(less ? caches)
        && less ? checkouts
        && unread == { }
        && !(fewer ? "build results")
        && fewer ? "the system's generations"
      );

  # A machine that takes count.nix runs no guard: nothing of it clears,
  # collects or links, and no daemon stays. A timer starts one count a
  # night, of each disk the machine names in its order, behind everything
  # else the machine runs and for no longer than the machine says; a
  # switch neither starts one nor ends one under way. The guard is given
  # the files a count rests for and no source to clear.
  a-machine-that-runs-no-guard-counts-its-disks =
    let
      inherit (counting.config) systemd;
      service = systemd.services.disk-guard-count;
      inherit (service) serviceConfig;
      timer = systemd.timers.disk-guard-count;
      given = builtins.fromJSON (
        builtins.unsafeDiscardStringContext counting.config.jitsusama.disk-guard.configFile.text
      );
    in
    holds "a-machine-that-runs-no-guard-counts-its-disks"
      "A machine that only counts its disks runs the guard's daemon, isn't counted once a night by a timer, counts ahead of what else it runs or with no end, is started or ended by a switch, doesn't count each disk it names in order, or its guard isn't told the files a count rests for or is given something to clear."
      (
        !(systemd.services ? disk-guard)
        && timer.wantedBy == [ "timers.target" ]
        && timer.timerConfig == { OnCalendar = "*-*-* 06:30 UTC"; }
        && serviceConfig.Type == "oneshot"
        && lib.hasSuffix ''-disk-guard-count" "/" "/work of ours"'' serviceConfig.ExecStart
        && serviceConfig.TimeoutStartSec == "12h"
        && serviceConfig.Nice == 19
        && serviceConfig.CPUSchedulingPolicy == "idle"
        && serviceConfig.IOSchedulingClass == "idle"
        && !service.restartIfChanged
        && service.wantedBy == [ ]
        && given.scope == "system"
        && given.sources == { }
        && given.account.rests_while_locked == [ "/work of ours/runs in hand" ]
        && given.account.classes.runs.part == "runs"
      );

  # The guard reads each realm's ledgers where that realm's node keeps
  # them: the home realm's in mycelium's own state, a further realm's in
  # the state its node is started with. A ledger read elsewhere reads as a
  # quest sharing nothing, and what it shares goes by age. The home node
  # is given no --state, so it keeps its state where the service manager's
  # %S says, ~/.local/state under the account's default state home, which
  # is the folder the guard's literal names; one given a --state, as two
  # words or as --state=dir, would fail here. That a node keeps its
  # ledgers in its state's shared/ is mycelium's own, which only its tests
  # can show. The name the home node goes by is read from that same state,
  # where it records it for every command on the machine: read where no
  # record is, the hostname alone names the machine, and a session's done
  # file in the folder its record names holds nothing where the two differ.
  disk-guard-reads-every-realms-ledgers =
    let
      words = unit: lib.splitString " " (toString unit.Service.ExecStart);
      stateOf =
        unit:
        let
          said = words unit;
          at = lib.lists.findFirstIndex (word: word == "--state") null said;
        in
        if at == null then null else builtins.elemAt said (at + 1);
      # The start is shell-quoted, and a word holding `=` arrives quoted,
      # so the whole start is searched rather than each word's head.
      givenInOne = unit: lib.hasInfix "--state=" (toString unit.Service.ExecStart);
      # A start quoted as the node's is, for givenInOne to be seen finding
      # a state, since no real node gives it one: a reading that could
      # never find one passed here before. stateOf is seen finding the
      # further realm's below.
      started = said: { Service.ExecStart = lib.escapeShellArgs said; };
      joined = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.users.someone.jitsusama.mycelium = {
            realm = "near";
            alsoJoins.other.kit = [ ];
          };
        }
      ]);
      inherit (joined.jitsusama.disk-guard.settings.sources.workspaces) shared machine;
      alone = (account workstation).jitsusama.disk-guard.settings.sources.workspaces.shared;
      home = joined.systemd.user.services.mycelium;
      further = stateOf joined.systemd.user.services.mycelium-other;
    in
    holds "disk-guard-reads-every-realms-ledgers"
      "The disk guard doesn't read the home realm's ledgers or its node's record of the machine's name in mycelium's state, or a further realm's ledgers in the state its node is started with."
      (
        builtins.length shared == 2
        && machine == "/home/someone/.local/state/mycelium/machine"
        && builtins.head shared == "/home/someone/.local/state/mycelium/shared"
        && stateOf home == null
        && builtins.elem "%S/mycelium" (words home)
        && !(givenInOne home)
        && givenInOne (started [
          "node"
          "--state=/elsewhere"
        ])
        && further != null
        && builtins.elemAt shared 1 == "${further}/shared"
        && alone == [ (builtins.head shared) ]
      );

  # A machine says how long a quest keeps its tmp/ in one line, and the
  # account's workspaces source stays whole around it. The source was one
  # default, which a line said of it replaced: its kind and its folders
  # were gone, and the guard refused the config it was given.
  disk-guard-takes-one-term-of-a-hyphas-source =
    let
      saying =
        workspaces:
        account (bareNixos [
          self.nixosModules.workstation
          {
            home-manager.users.someone.jitsusama.disk-guard.settings.sources = {
              inherit workspaces;
            };
          }
        ]);
      source = home: home.jitsusama.disk-guard.settings.sources.workspaces;
      plain = source (account workstation);
    in
    holds "disk-guard-takes-one-term-of-a-hyphas-source"
      "A machine that says how long a hypha keeps its tmp/ loses the rest of its workspaces source, or the term it said; or one that forces the source to null still has it."
      (
        !(plain ? temp_keeps)
        && plain.kind == "workspaces"
        &&
          source (saying {
            temp_keeps = "2d";
          }) == plain // { temp_keeps = "2d"; }
        && source (saying (lib.mkForce null)) == null
      );

  # The marks the guard reads as a carry's are the going mark mycelium's
  # carry writes and the done file a session writes, and a machine's
  # folder of handovers goes by the name its writers give it: a session
  # by what the node recorded, else its hostname's first label, and the
  # node by its hostname's first label. The guard repeats each, in
  # another language than one writer and another crate than the other,
  # so a changed ending or naming on either side would leave it holding
  # nothing for a carried quest, whose scratch then goes by age, and no
  # test of either side would see it, each being right alone. The
  # sources are read by their lines and nothing is run: a writer that
  # came to say the same another way fails here, each line by a clause
  # of its own that names it, and is then read anew; one that keeps its
  # lines and files its marks another way passes. That it can fail is
  # seen on an ending nothing writes, and on a name the carry gives to
  # nothing.
  disk-guard-reads-the-marks-a-carry-writes =
    let
      # A source's lines, none where it isn't there: a file moved then
      # fails this check by name and doesn't stop every evaluation.
      lines =
        file: if builtins.pathExists file then lib.splitString "\n" (builtins.readFile file) else [ ];
      carried = lines ./src/carried.rs;
      through = lines ../../mycelium/src/carry/through.rs;
      records = lines ../../mycelium/src/place/records.rs;
      session = lines ../../harness/lib/internal/machine/machine.ts;
      handed = lines ../../harness/lib/internal/carry/handover.ts;
      bare = line: builtins.head (builtins.match "[[:space:]]*(.*)" line);
      # What the one line of `source` that starts with `head` gives
      # between its quotes, where there is one such line.
      given =
        head: source:
        let
          found = builtins.filter (lib.hasPrefix head) source;
        in
        if builtins.length found != 1 then
          null
        else
          lib.removeSuffix "\";" (lib.removePrefix head (builtins.head found));
      said = ending: if ending == null then "none it gives on one line" else ending;
      # The guard's endings, however many: one more than is written
      # keeps more and never less, as while an ending is renamed.
      marks = builtins.filter (lib.hasPrefix "const MARKS: [&str; ") carried;
      read = ending: ending != null && builtins.any (lib.hasInfix "\"${ending}\"") marks;
      going = given "pub const GOING: &str = \"" through;
      done = given "pub const DONE: &str = \"" through;
      written = given "const DONE = \"" handed;
      times = text: source: builtins.length (builtins.filter (line: bare line == text) source);
      # Whether the lines after the one that opens `function` are those
      # of `body`, in its order.
      runs =
        function: body: source:
        let
          at = lib.lists.findFirstIndex (lib.hasInfix function) null source;
          line = n: bare (builtins.elemAt source (at + n));
        in
        at != null
        && builtins.length source > at + builtins.length body
        && lib.imap1 (n: _: line n) body == body;
      reshaped = file: what: "${file} no longer ${what}";
      wrong =
        lib.optional (builtins.length marks != 1) (
          reshaped "modules/disk-guard/src/carried.rs" "gives its marks on one line, `const MARKS`"
        )
        ++
          lib.optional (!(read going))
            "the guard reads no mark ending as mycelium's carry writes its going mark, GOING in mycelium/src/carry/through.rs, which is ${said going}"
        ++
          lib.optional (!(read done))
            "the guard reads no mark ending as mycelium's carry reads a done file, DONE in mycelium/src/carry/through.rs, which is ${said done}"
        ++
          lib.optional (!(read written))
            "the guard reads no mark ending as a session writes its done file, DONE in harness/lib/internal/carry/handover.ts, which is ${said written}"
        ++
          lib.optional (read ".nowhere" || given "pub const NOWHERE: &str = \"" through != null)
            "this check reads an ending nothing writes as a mark, or finds a name mycelium's carry gives to nothing, so it can no longer fail"
        ++ lib.optional (times "let handover = workspace.join(\"handover\");" carried != 1) (
          reshaped "modules/disk-guard/src/carried.rs" "looks for marks in a workspace's handover folder"
        )
        ++ lib.optional (given "export const HANDOVER = \"" handed != "handover") (
          reshaped "harness/lib/internal/carry/handover.ts" "names a session's handover folder handover, HANDOVER"
        )
        ++
          lib.optional (times "scratch.join(quest).join(\"handover\").join(short_host(host))" through != 1)
            (
              reshaped "mycelium/src/carry/through.rs" "files a machine's marks under handover and its short hostname, in handover"
            )
        ++ lib.optional (
          !(runs "fn short_host(host: &str) -> &str {" [
            "host.split('.')"
            ".next()"
            ".filter(|short| !short.is_empty())"
            ".unwrap_or(host)"
          ] through)
        ) (reshaped "mycelium/src/carry/through.rs" "takes a hostname to its first label as short_host did")
        ++ lib.optional (times ''return kept ?? (system.split(".")[0] || system);'' session != 3) (
          reshaped "harness/lib/internal/machine/machine.ts" "names a machine by its node's record, else its hostname's first label, in each of thisMachine, thisMachineOff and thisMachineRead"
        )
        ++
          lib.optional
            (!(runs "fn machine_record(state: &Path) -> PathBuf {" [ ''state.join("machine")'' ] records))
            (
              reshaped "mycelium/src/place/records.rs" "keeps a node's record of its machine's name in its state's machine file, machine_record"
            )
        ++
          lib.optional
            (
              !(runs "fn label(name: &str) -> Option<String> {" [
                "let whole = name.trim();"
                "let first = whole.split('.').next().unwrap_or(whole);"
                "let plain = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';"
                "(!first.is_empty() && first.bytes().all(plain)).then(|| first.to_ascii_lowercase())"
              ] carried)
            )
            (
              reshaped "modules/disk-guard/src/carried.rs" "takes a name to its first label, lower-cased, as label did"
            );
    in
    holds "disk-guard-reads-the-marks-a-carry-writes"
      "The disk guard keeps a carried quest's scratch by the marks a carry leaves in its handover, and this check holds the guard's reading of them to the lines that write them: ${lib.concatStringsSep "; and " wrong}. Where a writer changed what it writes, make the guard read it too, keeping an ending it read before for as long as marks of it may stand on a disk. Where a line only moved or was reshaped with its meaning kept, change the line this check quotes, in modules/disk-guard/checks.nix."
      (wrong == [ ]);

  # The account's GitHub predicate calls a checkout finished only when a
  # merged pull request's head is exactly its own, built as home.nix builds
  # it but over a stand-in gh (tests/disk-guard-asks-github-what-merged.sh).
  disk-guard-asks-github-what-merged =
    let
      gh = pkgs.writeShellApplication {
        name = "gh";
        text = builtins.readFile ./tests/stand-in-gh.sh;
      };
      merged = pkgs.callPackage ./merged-on-github.nix { inherit gh; };
    in
    pkgs.runCommandLocal "disk-guard-asks-github-what-merged" { } ''
      ${lib.getExe pkgs.bash} ${./tests/disk-guard-asks-github-what-merged.sh} ${lib.getExe merged}
      touch $out
    '';

  # The machine guard's Nix collects garbage while programs hand it roots
  # and leave at once, as an unpatched 2.34 or 2.35 doesn't
  # (tests/nix-collects-beside-leaving-clients.sh). The race shows on
  # tmpfs, as /dev/shm is in the build sandbox.
  disk-guard-nix-collects-beside-leaving-clients =
    pkgs.runCommand "disk-guard-nix-collects-beside-leaving-clients" { }
      ''
        export TMPDIR=/dev/shm
        ${lib.getExe pkgs.bash} ${./tests/nix-collects-beside-leaving-clients.sh} \
          ${builtins.dirOf workstation.config.jitsusama.disk-guard.settings.nix.bin} \
          ${lib.getExe pkgs.python3} ${./tests/leave-at-once.py}
        touch $out
      '';

  # The guard's scenarios pass, run here and not as the guard's package
  # builds, so a change to a scenario alone builds this and no new guard
  # (package.nix).
  disk-guard-passes-its-scenarios =
    (pkgs.callPackage ./package.nix { scenarios = true; }).overrideAttrs
      {
        pname = "disk-guard-passes-its-scenarios";
        # Its own word, so it runs them whatever the package comes to choose.
        doCheck = true;
      };

  # No scenario is part of the guard a machine these checks run for is
  # given, nor what only scenarios read: built-without-scenarios.nix says
  # what is read, and of which machines.
  disk-guard-is-built-without-its-scenarios = import ./built-without-scenarios.nix {
    inherit
      account
      bareNixos
      holds
      lib
      macWorkstation
      pkgs
      self
      workstation
      ;
  };

  # clippy finds nothing in the guard, its scenarios included.
  disk-guard-passes-clippy = passesClippy "disk-guard-passes-clippy" (
    pkgs.callPackage ./package.nix { scenarios = true; }
  );

  # The macOS guard builds from the same crate and no check runs on a Mac,
  # so clippy reads the crate, its scenarios included, as macOS would compile it.
  disk-guard-compiles-for-macos = compilesForMacos "disk-guard-compiles-for-macos" (
    pkgs.callPackage ./package.nix { scenarios = true; }
  );
}
