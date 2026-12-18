# The checks of pi-packages, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  compilesForMacos,
  holds,
  lib,
  macWorkstation,
  onLinux,
  passesClippy,
  pkgs,
  workstation,
  ...
}:
let
  # Spellings of a repository the program refuses and takes, which its
  # own test reads too (tests/folder.rs).
  spellings = lib.importJSON ./tests/repositories.json;
  # What the module takes a name to be (home.nix reads the same).
  names = import ./names.nix { inherit lib; };
in
{
  # Each of pi's git packages is installed at a switch, before pi's
  # settings name its link. On Linux it updates only at a switch, which
  # starts the service in background.slice without waiting on it, and no
  # timer swaps a version in between unless the machine says how often
  # (`a-package-is-guarded-as-it-is-told`), so a new version rides the
  # switch, swapped in at once (`--now`). A Mac updates every fifteen minutes by a
  # launchd agent, and each of its runs swaps at most once an hour
  # (src/run.rs). Each change to what a pi says it loaded
  # starts a sweep, on Linux by a path unit watching every package's
  # `loaded/` folder and on a Mac by a launchd agent watching the same; a
  # burst of them, as every pi reloading at once makes, never stops it.
  pi-packages-swap-in-the-background =
    let
      home = account workstation;
      mac = account macWorkstation;
      service = home.systemd.user.services.pi-packages;
      startsAtASwitch = lib.hasInfix "--user start --no-block pi-packages.service" home.home.activation.piPackagesInstall.data;
      start = lib.concatStringsSep " " (lib.toList service.Service.ExecStart);
      swapsAtOnce = lib.hasInfix " update " start && lib.hasSuffix " --now" start;
      settings = home.home.activation.piTakesCoresSettings;
      sweep = home.systemd.user.services.pi-packages-sweep;
      watched = home.systemd.user.paths.pi-packages-sweep.Path.PathChanged;
      harness = "${home.jitsusama.pi-packages.harness.install}/loaded";
    in
    holds "pi-packages-swap-in-the-background"
      "pi's packages aren't updated before pi's settings are written, or a Linux switch doesn't start an update that swaps in at once, or a timer swaps one in between switches, or a Mac doesn't update in the background, or a pi's start or end doesn't remove the versions no pi runs, or a burst of them stops the sweep."
      (
        service.Service.Slice == "background.slice"
        && service.Unit.X-RestartIfChanged == false
        && startsAtASwitch
        && swapsAtOnce
        && !(lib.elem "--now" mac.launchd.agents.pi-packages.config.ProgramArguments)
        && !(home.systemd.user.timers ? pi-packages)
        && home.home.activation ? piPackagesInstall
        && lib.elem "piPackagesInstall" settings.after
        && mac.launchd.agents.pi-packages.config.StartInterval == 900
        && sweep.Service.Slice == "background.slice"
        && sweep.Unit.StartLimitIntervalSec == 0
        && lib.hasInfix " sweep --config " (lib.concatStringsSep " " (lib.toList sweep.Service.ExecStart))
        && lib.elem harness watched
        && mac.launchd.agents.pi-packages-sweep.config.WatchPaths != [ ]
      );

  # The program refuses a source that names no host and a path under it
  # as it starts (src/config.rs, `Package::new`), or isn't names alone
  # (`Package::kept_at`), which stops every package's update and not
  # that one's alone, so an account naming one is refused as it is
  # built. What the module takes a name to be (names.nix) is held to the
  # spellings the program's own test reads, each a reading of one string
  # that needs no machine, so the module takes none of those the program
  # refuses and refuses none of those it takes; one account is built to
  # show the reading is what refuses it.
  a-source-names-its-repository =
    let
      # Whether an account is refused for the sources it names.
      refused =
        home:
        lib.any (
          check: !check.assertion && lib.hasInfix "jitsusama.pi-packages.sources" check.message
        ) home.assertions;
      # An account whose harness is the first spelling the program
      # refuses.
      mistaken = account (
        workstation.extendModules {
          modules = [
            {
              home-manager.users.someone.jitsusama.pi-packages.harness.source =
                "git:${lib.head spellings.refused}";
            }
          ];
        }
      );
      taken = builtins.filter names.placed (spellings.refused ++ spellings.unnamed);
      turnedAway = builtins.filter (source: !names.placed source) spellings.taken;
    in
    holds "a-source-names-its-repository"
      "The module takes ${lib.concatStringsSep ", " taken} for a repository, or refuses ${lib.concatStringsSep ", " turnedAway}, or an account naming ${lib.head spellings.refused} as a source is built, or one naming none is refused."
      (
        spellings.refused != [ ]
        && spellings.unnamed != [ ]
        && spellings.taken != [ ]
        && taken == [ ]
        && turnedAway == [ ]
        && refused mistaken
        && !refused (account workstation)
      );

  # Where the harness comes from is said once. An account told another
  # source loads it first, and every unit of the workstation's that runs
  # or reads the harness's install follows it there: none still names the
  # old one, and neither does a script written onto the account's path:
  # the two that run the harness's programs each name the new one, by
  # name, so one built some way this can't read fails here and doesn't
  # go unread. The Agents daemon's check holds its own flag to the same.
  # A path a program was built with is none of this check's: cadence
  # reads the harness's mirror at one (its `landings/mirror.rs`), as
  # the harness's own repository or as core's, whichever its main is.
  harness-install-is-said-once =
    let
      source = "git:example.org/someone/elsewhere";
      told = [ { home-manager.users.someone.jitsusama.pi-packages.harness = { inherit source; }; } ];
      plain = account workstation;
      moved = account (workstation.extendModules { modules = told; });
      installed = home: "${home.jitsusama.pi-packages.root}/${lib.removePrefix "git:" source}";
      # Every user unit as it is written.
      units = home: builtins.toJSON home.systemd.user;
      # Every command on the path that is a script written here, as it
      # is written.
      commands = home: lib.concatMapStrings (package: package.text or "") home.home.packages;
      # The script on the path called `name`, as it is written: nothing
      # where none is, or where it is built some other way.
      script =
        home: name:
        (lib.findFirst (package: (package.name or "") == name) { } home.home.packages).text or "";
      # The commands that run one of the harness's programs.
      runners = [
        "pi-carry"
        "pi-verbs"
      ];
      follows =
        home: install:
        lib.all (name: lib.hasInfix "${install}/current/scripts/" (script home name)) runners;
      first = "${plain.jitsusama.pi-packages.root}/github.com/Jitsusama/agentic-harness.pi";
    in
    holds "harness-install-is-said-once"
      "An account told another source for the harness doesn't load it first, or a unit or a script on the path still runs or reads the harness where it was, or pi-carry or pi-verbs is no script this can read."
      (
        plain.jitsusama.pi-packages.harness.install == first
        && lib.hasInfix "${first}/current/scripts/" (units plain)
        && moved.jitsusama.pi-packages.harness.install == installed moved
        && lib.head moved.jitsusama.pi.packages == source
        && lib.head moved.jitsusama.pi.settings.packages == "${installed moved}/current"
        && lib.hasInfix "${installed moved}/current/scripts/" (units moved)
        && !lib.hasInfix "${first}/" (units moved)
        && follows plain first
        && follows moved (installed moved)
        && !lib.hasInfix "${first}/" (commands moved)
      );
}
// onLinux {
  # pi loads its packages' dependencies from the store pnpm installs them
  # into, so that store lies under the folder the agent fence holds
  # read-only (the harness's fence-home.ts), never in the account's one
  # store, which fenced commands write; so do pnpm's metadata cache and
  # node-gyp's headers, which a build reads. pnpm is asked where they lie.
  pi-packages-keeps-its-own-store =
    let
      home = account workstation;
      inherit (home.jitsusama.pi-packages) root;
      held = "${home.home.homeDirectory}/.local/share/pi-packages";
      start = lib.concatStringsSep " " (
        lib.toList home.systemd.user.services.pi-packages.Service.ExecStart
      );
    in
    pkgs.runCommandLocal "pi-packages-keeps-its-own-store" { nativeBuildInputs = [ pkgs.jq ]; } ''
      bash ${./tests/keeps-its-own-store.sh} ${
        lib.escapeShellArgs [
          root
          held
          start
        ]
      }
      touch $out
    '';

  # A package said to be a folder of another repository is fetched from
  # that repository and installed from that folder, and stays under its own
  # name: pi's link to it, and so every pi following that link, is where it
  # was. The program's own tests (tests/folder.rs) prove what it then does.
  # A name that is none of the account's packages, which would turn
  # nothing, and a repository or a folder the program would refuse, which
  # would stop every package's update, are refused as the account is built.
  a-folder-keeps-its-packages-place =
    let
      source = "git:example.org/someone/package";
      held = {
        repository = "example.org/someone/larger";
        folder = "inside";
      };
      # An account whose harness is that package, saying `folders` of it.
      saying =
        folders:
        account (
          workstation.extendModules {
            modules = [
              {
                home-manager.users.someone.jitsusama.pi-packages = {
                  harness = { inherit source; };
                  inherit folders;
                };
              }
            ];
          }
        );
      home = saying { ${source} = held; };
      refused =
        folders:
        lib.any (
          check: !check.assertion && lib.hasInfix "jitsusama.pi-packages.folders" check.message
        ) (saying folders).assertions;
      # Each mistake is one account built. A repository's spellings are
      # held with no machine (`a-source-names-its-repository`), so one
      # refused and one taken here show `folders` reads the same.
      mistaken = {
        "a name with no git: before it"."example.org/someone/package" = held;
        "a repository with git: before it".${source} = held // {
          repository = "git:${held.repository}";
        };
        "a repository with a scheme before it".${source} = held // {
          repository = "https://${held.repository}";
        };
        "a repository the program refuses".${source} = held // {
          repository = lib.head spellings.refused;
        };
        "a folder outside its repository".${source} = held // {
          folder = "../elsewhere";
        };
        "a folder from the root".${source} = held // {
          folder = "/inside";
        };
      };
      taken = lib.attrNames (lib.filterAttrs (_: folders: !refused folders) mistaken);
      # The same repository said a way the program takes.
      spelled."a repository with .git and a slash after it".${source} = held // {
        repository = "${held.repository}.git/";
      };
      turnedAway = lib.attrNames (lib.filterAttrs (_: refused) spelled);
      start = lib.concatStringsSep " " (
        lib.toList home.systemd.user.services.pi-packages.Service.ExecStart
      );
      key = lib.removePrefix "git:" source;
      link = "${home.jitsusama.pi-packages.root}/${key}/current";
    in
    assert lib.assertMsg
      (
        lib.head home.jitsusama.pi-packages.links == link
        && home.jitsusama.pi-packages.harness.install == "${home.jitsusama.pi-packages.root}/${key}"
      )
      "A package said to be a folder of another repository is given to pi somewhere other than under its own name.";
    assert lib.assertMsg (
      !refused { ${source} = held; }
    ) "An account is refused a folder said as the option's description says one.";
    assert lib.assertMsg (taken == [ ])
      "An account is built though jitsusama.pi-packages.folders says ${lib.concatStringsSep ", " taken}.";
    assert lib.assertMsg (turnedAway == [ ])
      "An account is refused though jitsusama.pi-packages.folders says only ${lib.concatStringsSep ", " turnedAway}.";
    pkgs.runCommandLocal "a-folder-keeps-its-packages-place" { nativeBuildInputs = [ pkgs.jq ]; } ''
      bash ${./tests/a-folder-keeps-its-packages-place.sh} ${
        lib.escapeShellArgs [
          start
          "https://${held.repository}"
          held.folder
          key
        ]
      }
      touch $out
    '';

  # A package said to follow a ref has the program told that ref, of it
  # and of no other package, and an account that says none tells the
  # program of none, so every package there takes its branch's head as
  # before. The program's own tests (tests/follows.rs) prove what it then
  # does. What the module takes a ref to be (names.nix) is held to the
  # spellings the program's own test reads, so it takes none the program
  # refuses, which would stop every package's update, and refuses none it
  # takes; a ref for a package the account has none of, which would hold
  # nothing to it, is refused as the account is built.
  a-package-follows-the-ref-it-is-told =
    let
      source = "git:example.org/someone/package";
      ref = "refs/judged/main";
      # Spellings of a ref the program refuses and takes
      # (tests/follows.rs).
      refs = lib.importJSON ./tests/refs.json;
      # An account whose harness is that package, saying `follows` of it.
      saying =
        follows:
        account (
          workstation.extendModules {
            modules = [
              {
                home-manager.users.someone.jitsusama.pi-packages = {
                  harness = { inherit source; };
                  inherit follows;
                };
              }
            ];
          }
        );
      refused =
        follows:
        lib.any (
          check: !check.assertion && lib.hasInfix "jitsusama.pi-packages.follows" check.message
        ) (saying follows).assertions;
      started =
        home:
        lib.concatStringsSep " " (lib.toList home.systemd.user.services.pi-packages.Service.ExecStart);
      taken = builtins.filter names.followed refs.refused;
      turnedAway = builtins.filter (named: !names.followed named) refs.taken;
    in
    assert lib.assertMsg (
      builtins.length refs.refused > 1 && builtins.length refs.taken > 1
    ) "The list of a ref's spellings is all but empty, so the check proves nothing.";
    assert lib.assertMsg (taken == [ ])
      "The module takes ${builtins.toJSON taken} for a ref a package may follow, which the program refuses.";
    assert lib.assertMsg (turnedAway == [ ])
      "The module refuses ${builtins.toJSON turnedAway} as a ref a package may follow, which the program takes.";
    assert lib.assertMsg (
      !refused {
        ${source} = ref;
      }
    ) "An account is refused a ref said as the option's description says one.";
    assert lib.assertMsg (refused {
      "git:example.org/someone/other" = ref;
    }) "An account is built though jitsusama.pi-packages.follows names a package it has none of.";
    assert lib.assertMsg (refused
      {
        ${source} = "main";
      }
    ) "An account is built though jitsusama.pi-packages.follows gives a package a branch's short name.";
    pkgs.runCommandLocal "a-package-follows-the-ref-it-is-told" { nativeBuildInputs = [ pkgs.jq ]; } ''
      bash ${./tests/a-package-follows-the-ref-it-is-told.sh} ${
        lib.escapeShellArgs [
          (started (saying {
            ${source} = ref;
          }))
          (lib.removePrefix "git:" source)
          ref
          (started (saying { }))
        ]
      }
      touch $out
    '';

  # A guard an account says of a package reaches the program as the
  # program reads one (src/guard.rs): the built program is given the
  # very settings and must take them, since a guard it can't read whole
  # stops every package's update. A guard for a package the account has
  # none of, which would guard nothing, is refused as the account is
  # built. A Linux machine updates between switches only where it says
  # how often, by a timer whose run takes no `--now`, so only a hold,
  # the hour's pace or a guard decides what it swaps in.
  a-package-is-guarded-as-it-is-told =
    let
      source = "git:example.org/someone/package";
      guard = {
        restarts = [
          "/bin/restarts"
          "a word"
        ];
        waitsWhile = [
          {
            command = [ "/bin/someone-is-here" ];
            why = "someone is at the machine";
            restarting = true;
          }
          {
            command = [
              "/bin/held"
              "/a file"
            ];
            why = "a hold stands";
            restarting = false;
          }
        ];
        after = {
          command = [ "/bin/read" ];
          seconds = 180;
        };
      };
      saying =
        said:
        account (
          workstation.extendModules {
            modules = [
              {
                home-manager.users.someone.jitsusama.pi-packages = {
                  harness = { inherit source; };
                }
                // said;
              }
            ];
          }
        );
      refused =
        said:
        lib.any (
          check: !check.assertion && lib.hasInfix "jitsusama.pi-packages.guards" check.message
        ) (saying said).assertions;
      started =
        home:
        lib.concatStringsSep " " (lib.toList home.systemd.user.services.pi-packages.Service.ExecStart);
      guarded = saying { guards.${source} = guard; };
      paced = saying { every = "15min"; };
      between = paced.systemd.user.services.pi-packages-between-switches;
      run = lib.concatStringsSep " " (lib.toList between.Service.ExecStart);
    in
    assert lib.assertMsg (
      !refused { guards.${source} = guard; }
    ) "An account is refused a guard said as the option's description says one.";
    assert lib.assertMsg (refused {
      guards."git:example.org/someone/other" = guard;
    }) "An account is built though jitsusama.pi-packages.guards names a package it has none of.";
    assert lib.assertMsg (
      !(guarded.systemd.user.timers ? pi-packages-between-switches)
      && !(guarded.systemd.user.services ? pi-packages-between-switches)
    ) "A Linux machine that says no pace updates between switches.";
    assert lib.assertMsg (
      paced.systemd.user.timers.pi-packages-between-switches.Timer.OnUnitInactiveSec == "15min"
      && paced.systemd.user.timers.pi-packages-between-switches.Timer.OnStartupSec == "15min"
      && paced.systemd.user.timers.pi-packages-between-switches.Install.WantedBy == [ "timers.target" ]
      && between.Service.Slice == "background.slice"
      && between.Unit.X-RestartIfChanged == false
      && lib.hasInfix " update " run
      && !lib.hasInfix "--now" run
    ) "A Linux machine that says a pace has no timer at it, or its run swaps at once.";
    assert lib.assertMsg (
      !(
        (account (
          macWorkstation.extendModules {
            modules = [ { home-manager.users.someone.jitsusama.pi-packages.every = "15min"; } ];
          }
        )).systemd.user.timers
          ? pi-packages-between-switches
      )
    ) "A Mac that says a pace is given a timer of systemd's.";
    pkgs.runCommandLocal "a-package-is-guarded-as-it-is-told" { nativeBuildInputs = [ pkgs.jq ]; } ''
      bash ${./tests/a-package-is-guarded-as-it-is-told.sh} ${
        lib.escapeShellArgs [
          (started guarded)
          (lib.removePrefix "git:" source)
          (builtins.toJSON guard)
          (started (saying { }))
          (lib.getExe (pkgs.callPackage ./package.nix { }))
        ]
      }
      touch $out
    '';

  # The harness is this repository's `harness` folder. An account that
  # says nothing of where its harness comes from installs it from there,
  # under the name it had as a repository of its own, and follows the
  # main the harness's gate judged whole, on Linux and on a Mac alike.
  # Before this each machine said both itself, and one that didn't went
  # on fetching the repository the harness left, whose main had ended. An
  # account's own word for either wins whole, and one whose harness is
  # another package is given neither.
  the-harness-comes-from-this-repository =
    let
      plain = account workstation;
      name = plain.jitsusama.pi-packages.harness.source;
      own = {
        repository = "example.org/someone/fork";
        folder = "kept";
      };
      ownRef = "refs/their/own";
      saying =
        said:
        account (
          workstation.extendModules {
            modules = [ { home-manager.users.someone.jitsusama.pi-packages = said; } ];
          }
        );
      told = saying {
        folders.${name} = own;
        follows.${name} = ownRef;
      };
      elsewhere = saying { harness.source = "git:example.org/someone/elsewhere"; };
      # Where an account's harness is fetched from, and the ref it follows.
      from =
        home:
        let
          held = home.jitsusama.pi-packages.folders.${name} or { };
        in
        {
          repository = held.repository or null;
          folder = held.folder or null;
          ref = home.jitsusama.pi-packages.follows.${name} or null;
        };
      here = {
        repository = "github.com/Jitsusama/core.nix";
        folder = "harness";
        ref = "refs/judged/main";
      };
    in
    holds "the-harness-comes-from-this-repository"
      "An account that says nothing of its harness isn't given this repository's harness folder and refs/judged/main for it, or one that says its own folder or ref for it isn't left them, or one whose harness is another package is given a folder or a ref."
      (
        from plain == here
        && from (account macWorkstation) == here
        && from told == (own // { ref = ownRef; })
        && elsewhere.jitsusama.pi-packages.folders == { }
        && elsewhere.jitsusama.pi-packages.follows == { }
      );

  # clippy finds nothing in pi-packages, its tests included. This check only
  # lints; the tests run when the package itself builds (package.nix), and
  # prove a live process keeps its version, files unchanged, through an
  # update, and a build that fails or leaves a native module unbuilt is never
  # swapped in.
  pi-packages-passes-clippy = passesClippy "pi-packages-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );

  # A Mac asks libproc what each process uses (src/inuse/macos.rs), which no
  # Linux build compiles, so clippy reads the crate, its tests included, as
  # macOS would compile it.
  pi-packages-compiles-for-macos = compilesForMacos "pi-packages-compiles-for-macos" (
    pkgs.callPackage ./package.nix { }
  );
}
