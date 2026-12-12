# pi-packages installs each git package pi loads into a version of its own
# and swaps it in whole (src/lib.rs says how), so no update changes a file
# a running pi has loaded. pi is given each one as a local path, the link
# to its current version, and pi never installs or changes a package named
# that way, so `pi update` can't reach it either.
#
# It installs a package with no version yet at a switch, before pi's
# settings are written. On Linux it updates only at a switch, which
# starts a run in the background without waiting on it, so a new
# version rides the switch, swapped in at once whatever the hour's pace
# says, since no run comes between switches. Through 27 November a timer every fifteen
# minutes swapped versions in between switches, and every swap that
# day pushed the next switch back (A210E4CA). A Mac, whose switch starts
# no run once each package has a version, still updates every fifteen
# minutes. `pi-packages update` runs it now, after a merge, and `pi-packages status`
# says where each package is. A swap happens at most once an hour across
# every package, since each one costs every running pi a rewrite of its
# prompt cache (src/run.rs): a run inside the hour builds nothing and says
# how long is left, and the first run past it swaps in whatever merged
# meanwhile, together. `pi-packages update --now` swaps at once, for a fix
# that unblocks work or one somebody waits on, and with `--at KEY=COMMIT`
# takes that one package to a whole commit somebody cleared, whatever has
# landed since, refusing one off its branch's line or behind what is
# installed; a package with no version yet is never held. `pi-packages hold [--for 2h] WHY` stops every swap,
# the switch's own run and `--now` included, until `pi-packages release`
# or the time runs out, since stopping the timer doesn't stop a switch. A
# package whose first install fails, as with no network at the switch,
# has no link yet, and pi warns that it is missing until a later run
# installs it.
#
# A version goes once no pi runs it, keeping `current` and the version
# before it. A pi says which version it loaded in the package's `loaded/`
# folder, and each change there starts `pi-packages sweep`, which removes
# what no pi runs any more, so a version goes with its last pi.
#
# A package may be one folder of a repository that holds more (`folders`):
# only that folder's files are installed, with no repository among them,
# and only a merge on the branch's own line that moves the folder is a new
# version. It keeps the place its own name gives it, so a package whose
# repository moved into another's folder is, to every pi following its
# link, one more version.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.pi-packages;
  package = pkgs.callPackage ./package.nix { };
  # The node and pnpm a version is installed and checked with, and git with
  # them, whatever a shell has on its PATH; pnpm runs install scripts
  # through sh, and its shims for a dependency's programs use sed. A native
  # module with no prebuilt binding for this node would need a compiler
  # too, which isn't given: its build fails, and the version is never
  # swapped in.
  tools = [
    pkgs.git
    cfg.node
    pkgs.pnpm
    pkgs.bash
    pkgs.coreutils
    pkgs.gnused
  ];
  gitPackages = builtins.filter (source: lib.hasPrefix "git:" source) cfg.sources;
  urlOf = source: "https://${lib.removePrefix "git:" source}";
  # What an update is told of one package: where it is fetched from, the
  # place it is kept under, which is its own name's whatever repository
  # holds it, and the folder of that repository it is, when it is one.
  installed =
    source:
    let
      held = cfg.folders.${source} or null;
    in
    {
      url = urlOf (if held == null then source else "git:${held.repository}");
      key = lib.removePrefix "git:" source;
    }
    // lib.optionalAttrs (held != null) { inherit (held) folder; };
  # The names in `folders` that are no git package of `sources`: each
  # would turn nothing, and its package go on being fetched whole from
  # where it was.
  strays = builtins.filter (source: !builtins.elem source gitPackages) (
    builtins.attrNames cfg.folders
  );
  # Whether `path` is names alone, as the program asks of a folder
  # (src/config.rs, `named_folders`).
  named =
    path:
    lib.all (part: part != "" && part != "." && part != "..") (
      lib.splitString "/" (lib.removeSuffix "/" path)
    );
  # Whether `path` names a host and a path under it, as the program asks
  # of a repository (src/config.rs, `Package::new`), which reads past
  # every `.git` it ends with and counts no `.` or `..` left by that: a
  # host alone would cost every package its update, since the program
  # refuses the whole of its settings. Both are held to the one list of
  # spellings (tests/repositories.json), read by tests/folder.rs and by
  # checks.nix.
  hostAndPath =
    path:
    let
      bare = said: if lib.hasSuffix ".git" said then bare (lib.removeSuffix ".git" said) else said;
      parts = builtins.filter (part: part != "" && part != "." && part != "..") (
        lib.splitString "/" (bare (lib.removeSuffix "/" path))
      );
    in
    builtins.length parts >= 2;
  # The names in `folders` whose repository or folder the program would
  # refuse, or fetch from somewhere other than was meant.
  misnamed = builtins.attrNames (
    lib.filterAttrs (
      _: held:
      lib.hasPrefix "git:" held.repository
      || lib.hasInfix "://" held.repository
      || !named held.repository
      || !hostAndPath held.repository
      || !named held.folder
    ) cfg.folders
  );
  # The `git:` sources the program refuses: one that names no host and a
  # path under it, as `folders`' repositories are, or isn't names alone,
  # since a package is kept under its source as it is said (`installed`,
  # and src/config.rs, `Package::kept_at`).
  unplaced = builtins.filter (
    source:
    let
      key = lib.removePrefix "git:" source;
    in
    !named key || !hostAndPath key
  ) gitPackages;
  # Where each package's pis say what they loaded (src/loaded.rs).
  loadedDirs = map (source: "${cfg.root}/${lib.removePrefix "git:" source}/loaded") gitPackages;
  # Where pnpm keeps what the versions install, what it read of the
  # registry, where node-gyp keeps node's headers, and npm's own cache,
  # where prebuild-install keeps the native bindings it fetched (see env
  # below).
  store = "${cfg.root}/.pnpm-store";
  cache = "${cfg.root}/.pnpm-cache";
  headers = "${cfg.root}/.node-gyp";
  npmCache = "${cfg.root}/.npm-cache";
  configFile = pkgs.writeText "pi-packages.json" (
    builtins.toJSON {
      inherit (cfg) root;
      packages = map installed gitPackages;
      git = lib.getExe pkgs.git;
      node = lib.getExe cfg.node;
      pnpm = lib.getExe pkgs.pnpm;
      path = map (tool: "${lib.getBin tool}/bin") tools ++ cfg.extraPath;
      # A store of its own under the root, never the account's one store
      # (modules/pnpm). pi loads every dependency from the store's global
      # virtual store, and its files are hard links to the store's own, so
      # in a folder an agent's fenced commands write, one could rewrite
      # code pi then runs outside the fence. The fence holds the root
      # read-only, so the store lies under it. pnpm's metadata cache and
      # node-gyp's headers go there too, out of ~/.cache, which fenced
      # commands write: a rewritten package document or header would be
      # built into what pi runs. npm's cache moves too: a dependency's
      # install script, such as sqlite3's prebuild-install, takes a native
      # binding from its _prebuilds unchecked, and it lay in ~/.npm.
      # XDG_CACHE_HOME stays, since warming runs pis with this environment.
      env = {
        npm_config_store_dir = store;
        pnpm_config_store_dir = store;
        npm_config_cache_dir = cache;
        pnpm_config_cache_dir = cache;
        npm_config_devdir = headers;
        npm_config_cache = npmCache;
      };
    }
  );
  command = "${lib.getExe package} update --config ${configFile}";
  # A Linux switch's own run swaps in at once: with no timer, the switch is
  # the only moment a version moves, so the hour's wait would leave one that
  # merged inside the hour waiting a whole switch more. On 27 November
  # switch 1420 came inside the hour, its run swapped nothing, and the
  # timer then swapped at 16:28, restarting both hosts between switches.
  atASwitch = "${command} --now";
  # The command, told its settings, for the account to run. It reads its
  # own line, help included, wherever `--help` stands (src/ask.rs).
  configured = pkgs.writeShellScriptBin "pi-packages" ''
    exec ${lib.getExe package} --config ${configFile} "$@"
  '';
in
{
  options.jitsusama.pi-packages = {
    sources = lib.mkOption {
      description = ''
        pi's packages as its settings name them. Each `git:` one is installed
        here; anything else is handed to pi as it is.
      '';
      type = lib.types.listOf lib.types.str;
      default = [ ];
    };
    folders = lib.mkOption {
      description = ''
        The `git:` sources that are one folder of a repository holding
        more, each by its name in `sources`. Only that folder's files are
        installed, a commit that moves the rest of the repository is no
        new version, and the package keeps the place and the link its own
        name gives it, so one whose repository moved into a folder of
        another turns only this.

        The mirror kept at that place is the holding repository's from
        then on, so what reads it as the package's own history turns
        with this. A commit an update is told to take is weighed against
        the one installed, so the holding repository must hold the
        package's history, as one that merged it in does. One folder
        turned to another of the same repository is installed at the
        new folder's next move.
      '';
      type = lib.types.attrsOf (
        lib.types.submodule {
          options = {
            repository = lib.mkOption {
              description = "The repository holding the folder, as a `git:` source names one, less the `git:`.";
              type = lib.types.str;
              example = "github.com/someone/larger";
            };
            folder = lib.mkOption {
              description = "The folder of that repository that is the package.";
              type = lib.types.str;
              example = "inside";
            };
          };
        }
      );
      default = { };
    };
    root = lib.mkOption {
      description = "Where each package's mirror, versions and current link are kept.";
      type = lib.types.str;
      default = "${config.xdg.dataHome}/pi-packages";
      defaultText = lib.literalExpression ''"''${config.xdg.dataHome}/pi-packages"'';
    };
    extraPath = lib.mkOption {
      description = ''
        Folders a build may run programs from after its own, such as the
        credential helper the account's git config names for a private
        package. Its own git, node and pnpm always come first, and npm's
        settings from a shell never reach it.
      '';
      type = lib.types.listOf lib.types.str;
      default = [
        "${config.home.profileDirectory}/bin"
      ]
      ++ lib.optional pkgs.stdenv.hostPlatform.isLinux "/run/current-system/sw/bin";
      defaultText = lib.literalExpression ''[ "''${config.home.profileDirectory}/bin" "/run/current-system/sw/bin" ]'';
    };
    node = lib.mkOption {
      description = ''
        The node pi runs on, which a version's native modules are built for
        and loaded with before it is swapped in.
      '';
      type = lib.types.package;
      default = pkgs.nodejs;
      defaultText = lib.literalExpression "pkgs.nodejs";
    };
    harness = {
      source = lib.mkOption {
        description = ''
          The agent harness as pi's settings name it. Every module that
          loads, runs or reads the harness takes it from here, so a move of
          the harness to another repository turns this line, or its entry
          in `folders` where it keeps its name, and no module's own.
        '';
        type = lib.types.str;
        default = "git:github.com/Jitsusama/agentic-harness.pi";
      };
      install = lib.mkOption {
        description = ''
          Where the harness is installed: the folder holding its mirror, its
          versions and its `current` and `loaded` links.
        '';
        type = lib.types.str;
        readOnly = true;
        default = "${cfg.root}/${lib.removePrefix "git:" cfg.harness.source}";
        defaultText = lib.literalExpression ''"''${config.jitsusama.pi-packages.root}/''${lib.removePrefix "git:" config.jitsusama.pi-packages.harness.source}"'';
      };
    };
    links = lib.mkOption {
      description = "The sources pi is given: each `git:` one as its current link.";
      type = lib.types.listOf lib.types.str;
      readOnly = true;
      default = map (
        source:
        if lib.hasPrefix "git:" source then
          "${cfg.root}/${lib.removePrefix "git:" source}/current"
        else
          source
      ) cfg.sources;
    };
  };

  config = lib.mkIf (gitPackages != [ ]) {
    assertions = [
      {
        assertion = strays == [ ];
        message = "jitsusama.pi-packages.folders names ${lib.concatStringsSep ", " strays}, which jitsusama.pi-packages.sources has no git: source of.";
      }
      {
        # The program refuses these as it starts, which would stop every
        # package's update and not this one's alone.
        assertion = unplaced == [ ];
        message = "jitsusama.pi-packages.sources names ${lib.concatStringsSep ", " unplaced}, which is no host and a path of names under it.";
      }
      {
        # As above: one refused stops every package's update.
        assertion = misnamed == [ ];
        message = "jitsusama.pi-packages.folders gives ${lib.concatStringsSep ", " misnamed} a repository that isn't a host and path alone, or a folder that isn't names inside it.";
      }
    ];

    home.packages = [ configured ];

    # Before pi's settings name the links: a package with no version yet is
    # installed then and there, so a first switch has it, and a run that
    # fails leaves the switch to go on. Once each has one, a switch only
    # starts the service and goes on, rather than waiting on a fetch.
    home.activation.piPackagesInstall = lib.hm.dag.entryAfter [ "writeBoundary" ] ''
      missing=
      for link in ${lib.escapeShellArgs (builtins.filter (lib.hasSuffix "/current") cfg.links)}; do
        [ -e "$link" ] || missing=1
      done
      if [ -n "$missing" ]; then
        run ${command} || echo "pi-packages: not every package was installed; the next run tries again" >&2
      ${lib.optionalString pkgs.stdenv.hostPlatform.isLinux ''
        else
          run ${config.systemd.user.systemctlPath} --user start --no-block pi-packages.service || true
      ''}
      fi
    '';

    systemd.user.services.pi-packages = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
      Unit = {
        Description = "Installs pi's packages as whole versions and swaps them in";
        X-RestartIfChanged = false;
      };
      Service = {
        Type = "oneshot";
        ExecStart = atASwitch;
        Slice = "background.slice";
      };
    };

    # A pi starting, reloading or ending changes what it says it loaded,
    # and a version no pi runs any more goes then, not at the next update.
    systemd.user.services.pi-packages-sweep = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
      Unit = {
        Description = "Removes the versions of pi's packages that no pi runs";
        X-RestartIfChanged = false;
        # Every pi rewrites its file at once when an install moves, and the
        # path starts a sweep for each: on 29 October six in a second hit
        # systemd's limit of five in ten seconds, which stopped the path
        # too. A sweep takes milliseconds and sweeps every package, so a
        # burst of them costs nothing.
        StartLimitIntervalSec = 0;
      };
      Service = {
        Type = "oneshot";
        ExecStart = "${lib.getExe package} sweep --config ${configFile}";
        Slice = "background.slice";
      };
    };
    systemd.user.paths.pi-packages-sweep = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
      Unit.Description = "Watches what each pi says it loaded of its packages";
      Path = {
        PathChanged = loadedDirs;
        MakeDirectory = true;
      };
      Install.WantedBy = [ "paths.target" ];
    };

    launchd.agents.pi-packages = lib.mkIf pkgs.stdenv.hostPlatform.isDarwin {
      enable = true;
      config = {
        ProgramArguments = [
          (lib.getExe package)
          "update"
          "--config"
          "${configFile}"
        ];
        StartInterval = 900;
        ProcessType = "Background";
        LowPriorityIO = true;
      };
    };
    launchd.agents.pi-packages-sweep = lib.mkIf pkgs.stdenv.hostPlatform.isDarwin {
      enable = true;
      config = {
        ProgramArguments = [
          (lib.getExe package)
          "sweep"
          "--config"
          "${configFile}"
        ];
        WatchPaths = loadedDirs;
        ProcessType = "Background";
        LowPriorityIO = true;
      };
    };
  };
}
