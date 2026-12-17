# The account's disk guard: a daemon that keeps the disks its sources lie on
# from filling, taking what regenerates, cheapest first, and never what a
# build or a person is using. It owns everything in the home: build targets
# and dependency installs, caches, temporary leftovers, the trash, finished
# quests' workspaces, the older builds a newer one replaced, and the account's
# own Nix generations. Once critically full with nothing left to take it freezes the
# writer filling the disk until there's room. Below healthy it says what it
# did in one notice, replaced in place, and it writes a status file for the
# shell. README.md beside this says how it decides.
#
# jitsusama.disk-guard.settings is the guard's own config, rendered as it is,
# and the build refuses one check-config refuses. Each source core gives is a
# default, replaced whole by a machine's own, or dropped by setting it null;
# the quests' source, `workspaces`, is a default a key, so a machine's own
# keys are laid over it, and it is replaced or dropped whole with mkForce.
# jitsusama.disk-guard.path puts the programs a machine's own sources run
# ahead of the guard's, under systemd and launchd alike.
{
  config,
  lib,
  pkgs,
  # The machine's own settings, which Home Manager gives when it's part of
  # one, for whether Podman keeps the account's images.
  osConfig ? { },
  ...
}:
let
  package = pkgs.callPackage ./package.nix { };
  # The guard that refuses the config as it is built, which is the
  # builder's to run: the account's own guard wherever its builder can
  # run that, and otherwise one made for the builder, with no scenario
  # (system.nix).
  refuser =
    if pkgs.stdenv.buildPlatform.canExecute pkgs.stdenv.hostPlatform then
      package
    else
      pkgs.buildPackages.callPackage ./package.nix { scenarios = false; };
  json = pkgs.formats.json { };
  settings = config.jitsusama.disk-guard.settings;
  home = config.home.homeDirectory;
  inherit (config.xdg)
    cacheHome
    dataHome
    stateHome
    ;

  # The coding harness's trees and workspaces, where agents build in parallel
  # and leave a target behind each.
  harness = {
    trees = "${stateHome}/pi/agentic-harness.pi/work/trees";
    # The broker's record of each tree it cut, and the sessions holding it.
    records = "${stateHome}/pi/agentic-harness.pi/work/cut";
    # Its record of each coding session and the quest it works on.
    sessions = "${stateHome}/pi/agentic-harness.pi/quest-workflow/sessions";
    # Each pi host's roster of the conversations it holds.
    rosters = "${stateHome}/pi/agentic-harness.pi/host-rosters";
    # Its marker of each session it parked, ended idle to be started again.
    parked = "${stateHome}/pi/agentic-harness.pi/park-workflow/parked";
    workspaces = "${cacheHome}/pi/agentic-harness.pi/quest-workspace";
    quests = "${dataHome}/pi/agentic-harness.pi/quest-workflow/quests";
    # The home realm's node's record of the name this machine goes by,
    # which names the folder its sessions hand a quest over in.
    machine = "${stateHome}/mycelium/machine";
    # Mycelium's ledger of each quest it shares between machines, naming
    # the folders of its scratch it shares: where the home realm's node
    # keeps them, and where each further realm's does, in its own state.
    shared = [
      "${stateHome}/mycelium/shared"
    ]
    ++ map (realm: "${stateHome}/mycelium/${realm}/shared") (
      lib.attrNames (lib.attrByPath [ "jitsusama" "mycelium" "alsoJoins" ] { } config)
    );
  };
  checkouts = [
    "${home}/src"
    harness.trees
    harness.workspaces
  ];

  # A source that refills on demand, cheapest to refill first, a download
  # before a rebuild: emptied once nearly full, or once filling when nothing
  # has written to it for a week.
  cache = rank: path: {
    kind = "cache";
    inherit path rank;
  };

  # Whether a checkout's branch was merged as it stands: a merged pull
  # request whose head is the checkout's. More work on top isn't finished,
  # committed or not: the guard asks nothing of a checkout with edits.
  merged = pkgs.callPackage ./merged-on-github.nix { gh = config.programs.gh.package; };

  # What the guard says a disk past its bound by, into the count the agents'
  # harness keeps of a machine's own pains (src/pain.rs): the harness's
  # script in the account's own install, said once (../pi-packages/home.nix),
  # and its node. node starts in a scope of its own in background.slice,
  # not in the guard's unit, whose memory marks are sized for the guard and
  # its producers. Every program is named by its store path, and the state
  # folder is the account's as this module reads it, whatever the manager's
  # environment says: the line is kept where the account's sessions keep
  # theirs.
  piPackages = config.jitsusama.pi-packages or null;
  ownPain = pkgs.writeShellScript "own-pain-in-the-background" ''
    export XDG_STATE_HOME=${lib.escapeShellArg stateHome}
    exec ${lib.getExe' (osConfig.systemd.package or pkgs.systemd) "systemd-run"} --user --scope \
      --quiet --collect --slice=background.slice -- ${lib.getExe piPackages.node} "$@"
  '';

  podman = osConfig.virtualisation.podman or { };
  cargoBuilds = osConfig.jitsusama.cargo.builds.folder or null;
  inherit (pkgs.stdenv.hostPlatform) isDarwin isLinux;

  # A Mac's Nix, as its machine's guard finds it (darwin.nix): nix-darwin's
  # when it manages Nix, and otherwise the installer's, as Determinate's is.
  # The guard's default lives in /run/current-system/sw/bin, where nix-darwin
  # puts Nix only when it manages it, so expiring the account's generations
  # would run a nix-env that isn't there. NixOS keeps Nix there always.
  macNix =
    if osConfig.nix.enable or false then
      lib.getExe' osConfig.nix.package "nix"
    else
      "/nix/var/nix/profiles/default/bin/nix";

  # Predicates and worktree pruning ask git, which the guard finds on PATH
  # as the account's own programs do, after what a machine puts first.
  path = lib.makeBinPath (config.jitsusama.disk-guard.path ++ [ config.programs.git.package ]);

  rendered = settings // {
    version = 1;
    scope = "user";
    sources = lib.filterAttrs (_: source: source != null) settings.sources;
  };

  # The config as the guard reads it, refused at build by the guard itself.
  configFile =
    pkgs.runCommandLocal "disk-guard-user.json"
      {
        text = builtins.toJSON rendered;
        passAsFile = [ "text" ];
      }
      ''
        ${lib.getExe refuser} check-config "$textPath"
        cp "$textPath" $out
      '';
in
{
  options.jitsusama.disk-guard.settings = lib.mkOption {
    type = lib.types.submodule { freeformType = json.type; };
    default = { };
    description = ''
      The account's guard's config: its bands, its sources and how it treats
      the account's Nix generations. A source set to null is dropped, the
      quests' source (`workspaces`) by `lib.mkForce null`, since a
      machine's own keys are laid over core's for that one. `keep`
      names what the machine keeps, a reason by path, which the guard never
      offers to clear or asks about. `pain` names the script and the node
      the guard says a disk past its bound by, into the count of the
      machine's own pains; `lib.mkForce null` has it say none.
    '';
  };

  options.jitsusama.disk-guard.path = lib.mkOption {
    type = lib.types.listOf (lib.types.either lib.types.package lib.types.str);
    default = [ ];
    description = ''
      Programs the guard finds first on its PATH, for what a machine's own
      sources and predicates run, such as a git of its own or a producer's
      command, ahead of the git core gives it: packages, or the folders of
      profiles kept outside the store, each of whose bin is searched.
    '';
  };

  config = {
    jitsusama.disk-guard.settings = {
      status_file = lib.mkDefault true;
      # The generations Home Manager and nix profile make, which no system
      # daemon may expire for the account.
      nix.profiles = lib.mkDefault "${stateHome}/nix/profiles";
      nix.bin = lib.mkIf isDarwin (lib.mkDefault macNix);
      # Where each account's calls-heard (modules/calls, which
      # modules/shaper starts) keeps whether a call is on, which holds
      # the guard's passes, listings, collections, measures and walks
      # for its marks off as a writers' hold does. An account's guard
      # reads every account's it can, which is most often its own, and
      # where nothing keeps the file nothing is held.
      calls_heard = lib.mkIf (!isDarwin) (lib.mkDefault "/run/user");
      # Each program's own data, state and cache, sized and named beside
      # what the sources clear, so a pile no source names still shows:
      # a package manager's every version, kept by nothing, once held 7 GiB
      # unseen there.
      holders.roots = lib.mkDefault [
        cacheHome
        dataHome
        stateHome
      ];
      # A Mac asleep through the night would measure what holds its disk
      # in no night's hours, so there a measure begins at any hour, by
      # how far the disk moved.
      holders.hours = lib.mkIf isDarwin (lib.mkDefault null);
      # A disk past its bound is said into the count the harness keeps of
      # the machine's own pains, where the account holds the harness; an
      # account without it is given nothing, and one whose install holds
      # no such script yet says nothing (src/pain.rs). Each key is a
      # default of its own, so a machine says another node without saying
      # the script again. Linux alone: a Mac has no slice to start node
      # in, and nothing has run the script from a Mac's guard.
      pain = lib.mkIf (isLinux && piPackages != null) (
        lib.mapAttrs (_: lib.mkDefault) {
          script = "${piPackages.harness.install}/current/scripts/own-pain.ts";
          node = "${ownPain}";
        }
      );
      sources = {
        src = lib.mkDefault {
          kind = "cargo";
          roots = checkouts;
        };
        # A target a build was pointed at with CARGO_TARGET_DIR, left at the
        # top of the cache folder under no checkout: one there sat idle at
        # 4.4 GiB for nine days, since no root above reached it. Only the top
        # is searched, so the caches and workspaces inside aren't walked
        # twice.
        cache-targets = lib.mkDefault {
          kind = "cargo";
          roots = [ cacheHome ];
          depth = 1;
        };
        # Each workspace's intermediates, on the filesystem cargo has to
        # itself where a machine gives it one, in a folder named by two
        # levels of a hash of where the workspace is. Each is judged as a
        # target is, by its checkout and whether any process holds it. Past
        # 20 GiB the least recently used go in any band: on 17 November it
        # held 63 GiB, 59 of it written within a day, which no idle window
        # reached while the disk it lies on was 83% used.
        cargo-builds = lib.mkDefault (
          if cargoBuilds == null then
            null
          else
            {
              kind = "cargo";
              roots = [ "${cargoBuilds}/${config.home.username}" ];
              depth = 2;
              budget = "20GiB";
            }
        );
        installs = lib.mkDefault {
          kind = "installs";
          roots = checkouts;
        };
        # Each key is a default of its own, so a machine says one more,
        # as how long a quest keeps its tmp/ (`temp_keeps`), without
        # saying the source again.
        workspaces = lib.mapAttrs (_: lib.mkDefault) {
          kind = "workspaces";
          path = harness.workspaces;
          inherit (harness) quests;
          trees = harness.records;
          # A session's record names its process by its start ticks on
          # Linux and by the second it started on a Mac, so on both a
          # quest a live session works on keeps what it left.
          inherit (harness) sessions rosters parked;
          # What a quest shares is the share's to keep or take away, on
          # every machine holding it.
          inherit (harness) shared;
          # A carry's mark holds a quest on the machine the carry left,
          # which the folder it stands in names.
          inherit (harness) machine;
        };
        # A Mac's /tmp and /var/tmp are links into /private.
        tmp = lib.mkDefault {
          kind = "temp";
          path = if isDarwin then "/private/tmp" else "/tmp";
        };
        var-tmp = lib.mkDefault {
          kind = "temp";
          path = if isDarwin then "/private/var/tmp" else "/var/tmp";
        };
        # A Mac gives each account a temporary folder of its own under
        # /var/folders, where its programs' TMPDIR points, which the guard
        # asks the Mac for as it reads its config, since only the Mac names
        # it.
        account-tmp = lib.mkIf isDarwin (lib.mkDefault { kind = "temp"; });
        trash = lib.mkDefault {
          kind = "trash";
          path = if isDarwin then "${home}/.Trash" else "${dataHome}/Trash";
        };
        npm = lib.mkDefault (cache 10 "${home}/.npm/_cacache");
        # On a Mac, pnpm, Go and sccache keep their caches where a Mac's
        # programs do, under ~/Library, rather than where XDG says: pnpm
        # unless XDG_DATA_HOME is set, and Go and sccache unless GOCACHE or
        # SCCACHE_DIR is. Nothing here sets any of the three.
        pnpm = lib.mkDefault (
          cache 10 (if isDarwin then "${home}/Library/pnpm/store" else "${dataHome}/pnpm/store")
        );
        nix = lib.mkDefault (cache 20 "${cacheHome}/nix");
        # Go trims its own by when each entry was last used, so the guard
        # takes the oldest first rather than all of it.
        go-build = lib.mkDefault (
          cache 40 (if isDarwin then "${home}/Library/Caches/go-build" else "${cacheHome}/go-build")
          // {
            protocol = "go-build";
          }
        );
        # The modules Go downloads, which it fetches again as a build asks.
        # Go makes them read-only, and the guard makes each folder its
        # owner's to write before it empties it.
        go-mod = lib.mkDefault (cache 45 "${home}/go/pkg/mod");
        sccache = lib.mkDefault (
          cache 60 (if isDarwin then "${home}/Library/Caches/Mozilla.sccache" else "${cacheHome}/sccache")
        );
        # The images Lima's machines start from, fetched again when one is
        # made, which is a large download, so they go last. Lima keeps them
        # where Go's programs keep a cache.
        lima = lib.mkDefault (
          cache 70 (if isDarwin then "${home}/Library/Caches/lima" else "${cacheHome}/lima")
        );
        # JetBrains' IDEs' indexes, a folder for each release, which an IDE
        # builds again as it opens a project: slow, so after Lima's images.
        # A release upgraded past leaves its folder behind for good.
        jetbrains = lib.mkDefault (
          cache 80 (if isDarwin then "${home}/Library/Caches/JetBrains" else "${cacheHome}/JetBrains")
        );
        # pi's code as node compiled it, which node makes again as each
        # file is next loaded, at a slower start and no download: the
        # first cache to go. Whole, as any cache: a version's folder
        # past its use can't be told from one in use where the guard
        # can't date it, and on 10 December two of one laptop's
        # nineteen held 149,000 and 411,000 entries, past what the guard
        # reads to date a folder, in 4 GiB between them all.
        pi-compiled = lib.mkDefault (cache 5 "${stateHome}/pi/agentic-harness.pi/node-compile-cache");
        # Xcode's builds, which it makes again as a target is.
        derived-data = lib.mkIf isDarwin (
          lib.mkDefault (cache 50 "${home}/Library/Developer/Xcode/DerivedData")
        );
        # Simulators of runtimes no Xcode here has any more, which an upgrade
        # leaves behind for good and only Xcode's own tool removes; the
        # simulators of what's installed stay. Without Xcode it fails and
        # is journaled, removing nothing.
        simulators = lib.mkIf isDarwin (
          lib.mkDefault {
            kind = "producer";
            command = [
              "/usr/bin/xcrun"
              "simctl"
              "delete"
              "unavailable"
            ];
            path = "${home}/Library/Developer/CoreSimulator";
            every = "7d";
            from = "filling";
            timeout = "10m";
          }
        );
        # Homebrew's downloads and the versions it upgraded past, which it
        # prunes itself, weekly and once filling.
        homebrew = lib.mkIf (osConfig.homebrew.enable or false) (
          lib.mkDefault {
            kind = "producer";
            command = [
              "${osConfig.homebrew.prefix}/bin/brew"
              "cleanup"
              "--prune=all"
            ];
            path = "${home}/Library/Caches/Homebrew";
            every = "7d";
            from = "filling";
            timeout = "10m";
          }
        );
        github = lib.mkIf config.programs.gh.enable (
          lib.mkDefault {
            kind = "finished";
            remote = "^(https://github\\.com/|git@github\\.com:|ssh://git@github\\.com/)";
            command = [ (lib.getExe merged) ];
            timeout = "20s";
          }
        );
        podman = lib.mkIf (podman.enable or false) (
          lib.mkDefault {
            kind = "podman";
            command = lib.getExe podman.package;
            path = "${dataHome}/containers/storage";
          }
        );
      };
    };

    home.packages = [ package ];
    xdg.configFile."disk-guard/config.json".source = configFile;

    launchd.agents.disk-guard = lib.mkIf isDarwin {
      enable = true;
      config = {
        # Waits for the store's volume and then becomes the guard, as
        # the machine's does: a job launchd starts before the store is
        # there finds no program and is tried no more.
        ProgramArguments = [
          "/bin/sh"
          "-c"
          "/bin/wait4path /nix/store && exec \"$0\" \"$@\""
          (lib.getExe package)
          "user"
          "--config"
          "${configFile}"
        ];
        EnvironmentVariables.PATH = path;
        RunAtLoad = true;
        # Started again whenever it stops, but not more than every 30 s.
        KeepAlive = true;
        ThrottleInterval = 30;
        # Past launchd's soft 256 open files, as the machine's guard is:
        # a walk holds a folder open for each level it is down.
        SoftResourceLimits.NumberOfFiles = 8192;
        # Whatever the account runs comes first, as background.slice does
        # on Linux.
        ProcessType = "Background";
        # Where a Mac keeps an account's logs, there before the guard is.
        StandardOutPath = "${home}/Library/Logs/disk-guard.log";
        StandardErrorPath = "${home}/Library/Logs/disk-guard.log";
      };
    };

    systemd.user.services.disk-guard = lib.mkIf isLinux {
      Unit.Description = "Keeps the account's disks from filling";
      Service = {
        ExecStart = "${lib.getExe package} user --config ${configFile}";
        Environment = [ "PATH=${path}" ];
        # Whatever the account runs comes first: the guard's own passes
        # yield, and its notices wait for nothing.
        Slice = "background.slice";
        # Each fanotify group the guard hears through holds a descriptor, up
        # to half of the 2,048 groups nixos.nix lets the account hold, beside
        # the folders a walk keeps open. A manager whose soft limit is the
        # common 1,024 would refuse groups past it, so the unit says its own.
        LimitNOFILE = 65536;
        # A stop goes to the guard alone, which ends its commands with SIGKILL
        # (src/commands.rs); sent to the whole unit, it made Nix abort in a
        # delete and dump core. What's left once the guard exits is killed.
        KillMode = "mixed";
        # A stop the guard can't take mid-step is killed after 3 s, not the
        # default 90: a switch's restart of it held the shell's start behind
        # it for 91 s on 10 November, and 5 s still did on 13 November.
        # The guard leaves by itself at 250 ms, and closing the fanotify
        # groups it holds then takes about 2.2 ms each, 0.5 s for the 226
        # of 4 December and over 2 s for the 1,024 it may hold, which 1 s
        # cut short. So the kill is a fallback (src/serve.rs).
        # Killing it is safe: what it learns is saved as it goes, but for
        # the sizes learned since they were last kept, at a whole survey
        # an hour or more after the keeping before (`KEEP_EVERY` in
        # src/sizes.rs), which the next guard walks again, and its
        # commands are killed the same way.
        TimeoutStopSec = "3s";
        # The high mark reclaims what the guard's walks fill, the kernel's
        # records of the entries walked and the pages read, and no mark
        # bounds that: on a workstation on 6 December memory.stat gave
        # 108.7 MiB of slab in the 123.5 the unit held at a mark of 128M,
        # and at 256M the unit's memory.peak reached the mark in its first
        # hour as well. Each time reclaim took some of the guard's heap with
        # it: in that hour at each mark memory.stat counted 35,397 and then
        # 54,193 pages of 4 KiB read back from swap, 138 and 212 MiB, in
        # hours of different passes, beside about as many from zswap,
        # which keeps them compressed in memory. Swap stays allowed:
        # with none, heap past the mark couldn't be reclaimed at all, and no
        # unit holding both has been measured. The ceiling is the producers
        # it runs, Podman's prune among them, which need more than the guard
        # does.
        MemoryHigh = "256M";
        MemoryMax = "512M";
        # A command that still overruns it is killed and journaled, never
        # the guard.
        OOMPolicy = "continue";
        Restart = "on-failure";
        RestartSec = "30s";
      };
      Install.WantedBy = [ "default.target" ];
    };
  };
}
