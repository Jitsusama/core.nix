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
      system = macWorkstation.config.jitsusama.disk-guard.settings;
      user = (account macWorkstation).jitsusama.disk-guard.settings;
      # A Mac whose Nix the installer manages rather than nix-darwin.
      installers =
        (account (bareDarwin [
          self.darwinModules.workstation
          { nix.enable = false; }
        ])).jitsusama.disk-guard.settings;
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
      "A Mac's guards don't run under launchd, their config names Linux's paths or systemd-run, a cache is looked for where a Mac's programs don't keep it, a Mac's own sources are missing, a keep holds off its snapshot thinning, the account's guard runs a Nix the machine's doesn't, or a Mac's guard measures what holds its disk only by night or Linux's at hours the modules name."
      (
        builtins.elemAt daemon.ProgramArguments 1 == "system"
        && (user.nix.bin or null) == system.nix.bin
        && (installers.nix.bin or null) == "/nix/var/nix/profiles/default/bin/nix"
        && !((account workstation).jitsusama.disk-guard.settings.nix ? bin)
        && daemon.KeepAlive
        && agent.enable
        && builtins.elemAt agent.config.ProgramArguments 1 == "user"
        && agent.config.ProcessType == "Background"
        && system.dedupe.systemd_run == null
        && system.sources.tmp.path == "/private/tmp"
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
}
// onLinux {
  # The disk guard reads the configs a workstation and its account get:
  # each is refused at build by the guard's own check-config, which builds
  # the guard on the way.
  disk-guard-accepts-its-configuration =
    pkgs.runCommandLocal "disk-guard-accepts-its-configuration"
      {
        system = workstation.config.environment.etc."disk-guard/config.json".source;
        user = (account workstation).xdg.configFile."disk-guard/config.json".source;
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
    in
    holds "disk-account-names-what-a-home-holds"
      "A workstation's account of its disks no longer names the agents' work trees, the quests' scratch, the checkouts, the caches, the agents' packages, pi's session logs, the package stores, the containers, the call transcriber's models or cargo's builds as classes of their own, the first five folder by folder, or names one where its owner doesn't keep it; or it no longer names pi's state by its keepers and then by folder, programs' state and data by folder, or an account's toolchains; or the account's guard no longer empties, as the first of its caches, the folder pi's module has node compile into."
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

  # The two ways the guide gives a machine out of core's classes: all of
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

  # The guard reads each realm's ledgers where that realm's node keeps
  # them: the home realm's in mycelium's own state, a further realm's in
  # the state its node is started with. A ledger read elsewhere reads as a
  # quest sharing nothing, and what it shares goes by age. The home node
  # is given no --state, so it keeps its state where the service manager's
  # %S says, ~/.local/state under the account's default state home, which
  # is the folder the guard's literal names; one given a --state, as two
  # words or as --state=dir, would fail here. That a node keeps its
  # ledgers in its state's shared/ is mycelium's own, which only its tests
  # can show.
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
      shared = joined.jitsusama.disk-guard.settings.sources.workspaces.shared;
      alone = (account workstation).jitsusama.disk-guard.settings.sources.workspaces.shared;
      home = joined.systemd.user.services.mycelium;
      further = stateOf joined.systemd.user.services.mycelium-other;
    in
    holds "disk-guard-reads-every-realms-ledgers"
      "The disk guard doesn't read the home realm's ledgers in mycelium's state, or a further realm's in the state its node is started with."
      (
        builtins.length shared == 2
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
  # given, nor what only scenarios read. With them in its source, a
  # change to one alone made a new guard, which every machine built again
  # and restarted both its guards for at its next switch. A machine no
  # check runs for is given them still, a Mac and an ARM Linux machine
  # among them, and runs them as it builds; one built where its code
  # can't be run is given none, since nothing would run them, and is
  # warned of it. Each is read of the guard a machine of that system is
  # given, and of every place the machine names one: a reading of the
  # package's own choice under a made-up system held no machine to it,
  # and one of the guard on the machine's path alone left the account's
  # guard, and the guard each config file is refused by, free to be
  # another. What fails is said by machine and by reading.
  disk-guard-is-built-without-its-scenarios =
    let
      text = said: lib.concatStringsSep " " (lib.toList said);
      linux = machine: {
        inherit machine;
        starts = map text [
          (machine.config.systemd.services.disk-guard.serviceConfig.ExecStart or "")
          ((account machine).systemd.user.services.disk-guard.Service.ExecStart or "")
        ];
      };
      # The two ARM machines are given the guard's own modules and none
      # of a role's beside them, so neither a role's every package is
      # evaluated for ARM here nor one of them that can't be fails this.
      # Whether a machine is warned is read of these two alone: a
      # role's warnings are every module's, and took four seconds.
      on =
        platforms:
        linux (bareNixos [
          self.nixosModules.disk-guard
          {
            home-manager.users.someone.imports = [ self.homeModules.disk-guard ];
            nixpkgs = platforms;
          }
        ])
        // {
          bare = true;
        };
      mac = {
        machine = macWorkstation;
        starts = map text [
          (macWorkstation.config.launchd.daemons.disk-guard.serviceConfig.ProgramArguments or "")
          ((account macWorkstation).launchd.agents.disk-guard.config.ProgramArguments or "")
        ];
      };
      guards = lib.filter (package: (package.pname or "") == "disk-guard");
      given =
        machine: guards machine.config.environment.systemPackages ++ guards (account machine).home.packages;
      rows = [
        (linux workstation // { name = "a workstation"; })
        (
          on { hostPlatform = "aarch64-linux"; }
          // {
            name = "an ARM machine";
            whole = true;
          }
        )
        # Its builder can't run its code, so its config files are
        # refused by the guard a machine of its builder's kind is given.
        (
          on {
            buildPlatform = "x86_64-linux";
            hostPlatform = "aarch64-linux";
          }
          // {
            name = "an ARM machine built on x86";
            warned = true;
            refusedBy = builtins.head (given workstation);
          }
        )
        (
          mac
          // {
            name = "a Mac";
            whole = true;
          }
        )
      ];
      said = builtins.toJSON;
      sorted = lib.sort (one: other: one < other);
      # The derivations a text names, read with nothing built.
      names = words: builtins.attrNames (builtins.getContext words);
      # What a guard is built from, said whole and folder by folder: a
      # path this named that the source never held would otherwise pass
      # as left out, and a folder it never listed could hold a scenario.
      crate = [
        "Cargo.lock"
        "Cargo.toml"
        "src"
      ];
      shared = {
        "" = [
          "disk-guard"
          "terminal-kit"
          "test-pace"
        ];
        "/terminal-kit" = [
          "Cargo.toml"
          "src"
        ];
      };
      lean = shared // {
        "/disk-guard" = crate;
        "/test-pace" = [ "Cargo.toml" ];
      };
      full = shared // {
        "/disk-guard" = crate ++ [ "tests" ];
        "/disk-guard/tests" = [
          "guard"
          "held-stop.rs"
        ];
        "/test-pace" = [
          "Cargo.toml"
          "src"
        ];
      };
      holds' =
        guard: folder:
        let
          path = "${guard.src}${folder}";
        in
        lib.optionals (lib.pathIsDirectory path) (builtins.attrNames (builtins.readDir path));
      source =
        guard: folders:
        lib.concatLists (
          lib.mapAttrsToList (
            folder: meant:
            lib.optional (
              holds' guard folder != meant
            ) "its source${folder} holds ${said (holds' guard folder)}, not ${said meant}"
          ) folders
        );
      # Each place a guard is named beyond the machine's paths: what a
      # daemon starts and is given, and what refuses a config file.
      placed =
        {
          guard,
          refuser,
          whose,
          start,
          file,
        }:
        let
          # Only read as text here, so nothing is built to read it.
          exe = one: builtins.unsafeDiscardStringContext (lib.getExe one);
          by = file.refuser or null;
          command = file.buildCommand or "";
        in
        if file == null then
          [ "${whose} daemon is given no config file" ]
        else
          lib.optional (
            !lib.hasPrefix "${exe guard} " (builtins.unsafeDiscardStringContext start)
            ||
              names start != sorted [
                guard.drvPath
                file.drvPath
              ]
          ) "${whose} daemon starts ${said start}, not the one guard with its own config file"
          ++ lib.optional (
            by == null
            || by.drvPath != refuser.drvPath
            || names command != [ refuser.drvPath ]
            || !lib.hasInfix "${exe refuser} check-config " command
          ) "${whose} config file isn't refused by ${baseNameOf refuser.drvPath}, as it is meant to be";
      failures =
        {
          machine,
          starts,
          whole ? false,
          bare ? false,
          warned ? false,
          refusedBy ? null,
          ...
        }:
        let
          home = account machine;
          guard = builtins.head (given machine);
          refuser = if refusedBy == null then guard else refusedBy;
          # The least a guard says, as the machine's own tools build one
          # with no scenario: a guard that says more, under any name,
          # is one a change to how scenarios run would make anew.
          plain = machine.pkgs.rustPlatform.buildRustPackage {
            inherit (guard)
              pname
              version
              src
              sourceRoot
              ;
            cargoLock.lockFile = ./Cargo.lock;
            doCheck = false;
            # The one word of what a guard is that a build is told.
            meta.mainProgram = guard.meta.mainProgram or null;
          };
          saying = one: builtins.attrNames one.drvAttrs;
          apart = lib.filter (name: (guard.drvAttrs.${name} or null) != (plain.drvAttrs.${name} or null)) (
            lib.unique (saying guard ++ saying plain)
          );
          more = lib.subtractLists (saying plain) (saying guard);
          places = [
            {
              whose = "the machine's";
              start = builtins.head starts;
              file = machine.config.jitsusama.disk-guard.configFile or null;
            }
            {
              whose = "its account's";
              start = lib.last starts;
              file = home.xdg.configFile."disk-guard/config.json".source or null;
            }
          ];
          told = lib.any (lib.hasPrefix "the disk guard's scenarios were run by nothing") (
            machine.config.warnings or [ ]
          );
        in
        if guards machine.config.environment.systemPackages == [ ] || guards home.home.packages == [ ] then
          [ "its path or its account's holds no guard" ]
        else
          lib.optional (lib.any (other: other.drvPath != guard.drvPath) (
            given machine
          )) "its path and its account's hold guards that differ"
          ++ lib.concatMap (place: placed (place // { inherit guard refuser; })) places
          ++
            lib.optional (guard.doCheck != whole || (guard.doInstallCheck or false))
              "its guard ${if whole then "runs no scenario" else "runs scenarios"} as it builds"
          ++ lib.optional (
            !whole && guard.drvPath != plain.drvPath
          ) "its guard says more than one with no scenario does, under ${said apart}"
          ++ lib.optional (
            whole && (more != [ "preCheck" ] || lib.subtractLists (saying guard) (saying plain) != [ ])
          ) "its guard says how scenarios run under ${said more}, not under preCheck alone"
          ++ source guard (if whole then full else lean)
          ++ lib.optional (bare && told != warned) (
            if warned then
              "it isn't warned that nothing ran its guard's scenarios"
            else
              "it is warned that nothing ran its guard's scenarios, which its build runs"
          );
      # Said as text alone: a line that named a guard's own path would
      # have the guard built to say it.
      failed = map builtins.unsafeDiscardStringContext (
        lib.concatMap (row: map (failure: "${row.name}: ${failure}") (failures row)) rows
      );
    in
    holds "disk-guard-is-built-without-its-scenarios" (
      "A machine's disk guard isn't built as its system's is meant to be, so a change to a scenario "
      + "alone, or to how one runs, makes a new guard for a machine to restart, a system no check "
      + "runs on is given a guard that runs none, or a machine names a second guard. "
      + lib.concatStringsSep "; " failed
    ) (failed == [ ]);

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
