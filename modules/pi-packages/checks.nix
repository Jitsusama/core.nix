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
{
  # Each of pi's git packages is installed at a switch, before pi's
  # settings name its link. On Linux it updates only at a switch, which
  # starts the service in background.slice without waiting on it, and no
  # timer swaps a version in between, so a new version rides the switch,
  # swapped in at once (`--now`). A Mac updates every fifteen minutes by a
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

  # Where the harness comes from is said once. An account told another
  # source loads it first, and every unit of the workstation's that runs
  # or reads the harness's install follows it there: none still names the
  # old one. The Agents daemon's check holds its own flag to the same.
  harness-install-is-said-once =
    let
      source = "git:example.org/someone/elsewhere";
      told = [ { home-manager.users.someone.jitsusama.pi-packages.harness = { inherit source; }; } ];
      plain = account workstation;
      moved = account (workstation.extendModules { modules = told; });
      installed = home: "${home.jitsusama.pi-packages.root}/${lib.removePrefix "git:" source}";
      # Every user unit as it is written.
      units = home: builtins.toJSON home.systemd.user;
      first = "${plain.jitsusama.pi-packages.root}/github.com/Jitsusama/agentic-harness.pi";
    in
    holds "harness-install-is-said-once"
      "An account told another source for the harness doesn't load it first, or a unit still runs or reads the harness where it was."
      (
        plain.jitsusama.pi-packages.harness.install == first
        && lib.hasInfix "${first}/current/scripts/" (units plain)
        && moved.jitsusama.pi-packages.harness.install == installed moved
        && lib.head moved.jitsusama.pi.packages == source
        && lib.head moved.jitsusama.pi.settings.packages == "${installed moved}/current"
        && lib.hasInfix "${installed moved}/current/scripts/" (units moved)
        && !lib.hasInfix "${first}/" (units moved)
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
      mistaken = {
        "a name with no git: before it"."example.org/someone/package" = held;
        "a repository with git: before it".${source} = held // {
          repository = "git:${held.repository}";
        };
        "a repository with a scheme before it".${source} = held // {
          repository = "https://${held.repository}";
        };
        "a repository that is a host alone".${source} = held // {
          repository = "example.org";
        };
        "a repository that is a host and .git alone".${source} = held // {
          repository = "example.org/.git.git";
        };
        "a repository that is a host and a dot before .git".${source} = held // {
          repository = "example.org/..git";
        };
        "a folder outside its repository".${source} = held // {
          folder = "../elsewhere";
        };
        "a folder from the root".${source} = held // {
          folder = "/inside";
        };
      };
      taken = lib.attrNames (lib.filterAttrs (_: folders: !refused folders) mistaken);
      # Spellings of the same repository the program takes.
      spelled = {
        "a repository with .git after it".${source} = held // {
          repository = "${held.repository}.git";
        };
        "a repository with a slash after it".${source} = held // {
          repository = "${held.repository}/";
        };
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
