# The check `disk-guard-is-built-without-its-scenarios`, in a file of its own
# for its length; checks.nix names it among the folder's checks.
#
# No scenario is part of the guard a machine these checks run for is
# given, nor what only scenarios read. With them in its source, a
# change to one alone made a new guard, which every machine built again
# and restarted both its guards for at its next switch. A machine no
# check runs for is given them still, a Mac and an ARM Linux machine
# among them, and runs them as it builds; one built where its code
# can't be run is given none, since nothing would run them, and is
# warned of it, in words that say the source its guard is built from,
# until it names that source, unless it is of the system these checks
# run them for. Its config files are
# refused by a guard made for its builder, which holds no scenario
# whatever that builder's system: a scenario's change alone would
# otherwise make new config files, and restart both guards for them.
# Each is read of the guard a machine of that system is
# given, and of every place the machine names one: a reading of the
# package's own choice under a made-up system held no machine to it,
# and one of the guard on the machine's path alone left the account's
# guard, and the guard each config file is refused by, free to be
# another. What fails is said by machine and by reading.
{
  account,
  bareNixos,
  holds,
  lib,
  macWorkstation,
  pkgs,
  self,
  workstation,
}:
let
  text = said: lib.concatStringsSep " " (lib.toList said);
  linux = machine: {
    inherit machine;
    starts = map text [
      (machine.config.systemd.services.disk-guard.serviceConfig.ExecStart or "")
      ((account machine).systemd.user.services.disk-guard.Service.ExecStart or "")
    ];
  };
  # Each bare machine is given the guard's own modules and none
  # of a role's beside them, so neither a role's every package is
  # evaluated for it here nor one of them that can't be fails this.
  # Whether a machine is warned is read of these alone: a role's
  # warnings are every module's, and took four seconds.
  on =
    platforms: more:
    linux (bareNixos [
      self.nixosModules.disk-guard
      {
        home-manager.users.someone.imports = [ self.homeModules.disk-guard ];
        nixpkgs = platforms;
      }
      more
    ])
    // {
      bare = true;
    };
  armOnX86 = {
    buildPlatform = "x86_64-linux";
    hostPlatform = "aarch64-linux";
  };
  # What a machine names as the source its guard is built from: its
  # own guard's, or one with more in it, which is what a build that
  # ran the scenarios was made from. It is written as text, as a
  # path, or by the expression that gives it.
  vouching =
    scenarios: written:
    { pkgs, ... }:
    {
      jitsusama.disk-guard.scenariosVouchedSource =
        written
          (pkgs.callPackage ./package.nix { inherit scenarios; }).src;
    };
  copied = source: builtins.unsafeDiscardStringContext "${source}";
  # The machine built across that names nothing, whose warning says
  # the source to name.
  unvouched = on armOnX86 { };
  # That source as the warning's own words give it, which is what a
  # machine copies: cut out of them, so what a row pastes is what was
  # printed. A warning that says no path gives one that is nowhere,
  # and the row that pastes it is warned.
  printed =
    let
      cut = warning: builtins.match ".*built from, (/[^ ,]+), in .*" warning;
      found = lib.concatMap (
        warning: lib.optionals (cut warning != null) (cut warning)
      ) unvouched.machine.config.warnings;
    in
    if found == [ ] then "/no-source-said-in-the-warning" else builtins.head found;
  # A row that differs from another only in what it vouches for is
  # read for its warning alone, which is all the option moves: the
  # row beside it holds the same machine's guard and config files.
  # It is held to be built as that row is, since a machine built
  # where its code runs is quiet whatever it names.
  spokenOnly = {
    alone = true;
    crossed = true;
  };
  # A Mac's machine job has sh wait for the store before it becomes
  # the guard: what it starts is read from after that wait, and a job
  # with no such wait is read whole.
  started =
    arguments: lib.removePrefix "/bin/sh -c /bin/wait4path /nix/store && exec " (text arguments);
  mac = {
    machine = macWorkstation;
    starts = map started [
      (macWorkstation.config.launchd.daemons.disk-guard.serviceConfig.ProgramArguments or "")
      ((account macWorkstation).launchd.agents.disk-guard.config.ProgramArguments or "")
    ];
  };
  guards = lib.filter (package: (package.pname or "") == "disk-guard");
  given =
    machine: guards machine.config.environment.systemPackages ++ guards (account machine).home.packages;
  rows = [
    # Its guard is the one the checks' own tools build, whose
    # scenarios disk-guard-passes-its-scenarios runs: held to the
    # machine's tools alone, an overlay every machine takes could
    # move both and leave the scenarios passing on a guard no
    # machine runs.
    (
      linux workstation
      // {
        name = "a workstation";
        tried = pkgs.callPackage ./package.nix { };
      }
    )
    (
      on { hostPlatform = "aarch64-linux"; } { }
      // {
        name = "an ARM machine";
        whole = true;
        quiet = "which its build runs";
      }
    )
    # Its builder can't run its code, so its config files are
    # refused by a guard made for its builder. What refuses each
    # is read and neither is built, so that the build runs is
    # unproven: on 11 December building the two took 52
    # derivations, a Nix and a systemd made for ARM among them.
    (
      unvouched
      // {
        name = "an ARM machine built on x86";
        crossed = true;
        warned = true;
      }
    )
    (
      on armOnX86 (vouching false (_: printed))
      // spokenOnly
      // {
        name = "an ARM machine built on x86 that names its guard's source as its warning says it";
        quiet = "though it names the source its guard is built from";
      }
    )
    # A path and not text: said as text it is the path as written,
    # where one put into other text is copied to the store under
    # another name, which no guard is built from.
    (
      on armOnX86 (vouching false (source: /. + copied source))
      // spokenOnly
      // {
        name = "an ARM machine built on x86 that names its guard's source as a path";
        quiet = "though it names the source its guard is built from";
      }
    )
    (
      on armOnX86 (vouching false lib.id)
      // spokenOnly
      // {
        name = "an ARM machine built on x86 that names its guard's source by its expression";
        quiet = "though it names the source its guard is built from";
      }
    )
    # The source of a build that ran the scenarios holds them, so it
    # is another path than the one the machine's guard is built from.
    (
      on armOnX86 (vouching true copied)
      // spokenOnly
      // {
        name = "an ARM machine built on x86 that names another source";
        warned = true;
      }
    )
    # Built where its code runs, it is warned of nothing whatever it
    # names: a name gone stale there is of a guard its build tried.
    # Its own guard's source holds the scenarios, so the one with
    # none is another.
    (
      on { hostPlatform = "aarch64-linux"; } (vouching false copied)
      // spokenOnly
      // {
        name = "an ARM machine that names another source";
        crossed = false;
        quiet = "which its build runs, whatever it names";
      }
    )
    # Its builder, left to its system's choice, would refuse with a
    # guard that holds the scenarios, and the checks run its own
    # system's: it is warned of nothing.
    (
      on {
        buildPlatform = "aarch64-linux";
        hostPlatform = "x86_64-linux";
      } { }
      // {
        name = "an x86 machine built on ARM";
        crossed = true;
        quiet = "though these checks run its system's scenarios";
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
  # A derivation's path as text alone, which is how `names` says one
  # and all a name of an attribute may be.
  drv = one: builtins.unsafeDiscardStringContext one.drvPath;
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
      known,
      whose,
      start,
      file,
    }:
    let
      # Only read as text here, so nothing is built to read it.
      exe = one: builtins.unsafeDiscardStringContext (lib.getExe one);
      command = file.buildCommand or "";
      # A guard by its derivation's name and what this check knows of
      # it: two guards of one system differ in their hash alone.
      told = path: "${baseNameOf path}, ${known.${path} or "a guard this check knows nothing of"}";
      # Whether the guard meant alone is named and isn't asked to
      # check the file: where another is named, that is said as
      # itself, and this would say a second fault of the one.
      alone = names command == [ refuser.drvPath ];
      unchecked = alone && !lib.hasInfix "${exe refuser} check-config " command;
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
      ++ lib.optional (names command != [ refuser.drvPath ]) (
        "${whose} config file's build names ${said (map told (names command))}, where "
        + "${told (drv refuser)} alone is meant to refuse it"
      )
      ++ lib.optional unchecked (
        "${whose} config file's build doesn't have the guard meant to refuse it check-config "
        + "it, so a config that guard refuses is built all the same"
      );
  # Whether a machine is warned as it is meant to be, and in words
  # it can act on: the warning ends as system.nix composes it, with
  # the source to name, whole, and the option to name it in, or with
  # the one the machine did name and the one its guard is built from,
  # each in its place. A machine meant to hear nothing is held to no
  # warning at all, since a machine's own check refuses any.
  spoken =
    {
      machine,
      from,
      warned ? false,
      quiet ? "which nothing here says why",
      ...
    }:
    let
      every = machine.config.warnings or [ ];
      ours = lib.filter (lib.hasPrefix "the disk guard's scenarios were run by nothing") every;
      more = lib.subtractLists ours every;
      named = machine.config.jitsusama.disk-guard.scenariosVouchedSource;
      # As text alone: a path that names what it is can't be looked for.
      plainly = path: builtins.unsafeDiscardStringContext (toString path);
      option = "jitsusama.disk-guard.scenariosVouchedSource";
      owed =
        if named == null then
          "name the source its guard is built from, ${plainly from}, in ${option}"
        else
          "since ${option} names ${plainly named} and its guard is built from ${plainly from} now";
    in
    if warned then
      lib.optional (ours == [ ]) "it isn't warned that nothing ran its guard's scenarios"
      ++ lib.optional (ours != [ ] && !lib.any (lib.hasInfix owed) ours) (
        "its warning that nothing ran its guard's scenarios doesn't say ${said owed}, the "
        + "source to name and any it named: ${said ours}"
      )
    else
      lib.optional (ours != [ ]) "it is warned that nothing ran its guard's scenarios, ${quiet}"
      ++ lib.optional (more != [ ]) "it is warned of more than this check reads: ${said more}";
  failures =
    {
      machine,
      starts,
      whole ? false,
      bare ? false,
      alone ? false,
      crossed ? false,
      tried ? null,
      ...
    }@row:
    let
      home = account machine;
      guard = builtins.head (given machine);
      # The row's own builder's, so no other machine's tools are
      # held to it.
      refuser =
        if crossed then
          machine.pkgs.buildPackages.callPackage ./package.nix { scenarios = false; }
        else
          guard;
      # What its builder's system would be given left to itself,
      # which is what a module that stopped asking for no scenario
      # would name.
      unasked = machine.pkgs.buildPackages.callPackage ./package.nix { };
      scenarios = one: if one.doCheck then "runs scenarios" else "runs no scenario";
      known = {
        ${drv unasked} = "its builder's as that system is given it, which ${scenarios unasked}";
      }
      // {
        ${drv refuser} = "its builder's asked for with no scenario, which ${scenarios refuser}";
      }
      // {
        ${drv guard} = "the machine's own, which ${scenarios guard}";
      };
      really = !(machine.pkgs.stdenv.buildPlatform.canExecute machine.pkgs.stdenv.hostPlatform);
      across = lib.optional (crossed != really) (
        "this check reads it as ${if crossed then "" else "not "}built where its code can't be "
        + "run, and its own tools say otherwise"
      );
      meant = "what is meant to refuse its config files";
      none.scenarios = false;
      # The least a guard says, as the machine's own tools build one
      # with no scenario: a guard that says more, under any name,
      # is one a change to how scenarios run would make anew. What
      # the guard itself comes to need of its build is said here
      # too, as its main program is: a guard that differs for that
      # alone holds no scenario.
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
      # How a guard with its scenarios may differ from one with
      # none: that it runs them, what they run with, and what is
      # done before they run.
      runs = [
        "doCheck"
        "nativeBuildInputs"
        "preCheck"
      ];
      beyond = lib.subtractLists runs apart;
      # Each is held to differ where scenarios run: one that no
      # longer does is what a guard lost, as where its scenarios
      # write, or a name that went stale here.
      same = lib.subtractLists apart runs;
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
    in
    # Its guard's source as the machine's own tools give it, with
    # nothing of the machine's paths read.
    if alone then
      across ++ spoken (row // { from = (machine.pkgs.callPackage ./package.nix none).src; })
    else if
      guards machine.config.environment.systemPackages == [ ] || guards home.home.packages == [ ]
    then
      [ "its path or its account's holds no guard" ]
    else
      lib.optional (lib.any (other: other.drvPath != guard.drvPath) (
        given machine
      )) "its path and its account's hold guards that differ"
      ++ lib.concatMap (place: placed (place // { inherit guard refuser known; })) places
      ++ across
      ++ lib.optionals crossed (
        lib.optional (
          refuser.drvPath == guard.drvPath
        ) "${meant} is its own guard, which its builder can't run"
        ++ lib.optional refuser.doCheck "${meant} runs scenarios as it builds"
        ++ map (failure: "of ${meant}, ${failure}") (source refuser lean)
      )
      ++
        lib.optional (guard.doCheck != whole)
          "its guard ${if whole then "runs no scenario" else "runs scenarios"} as it builds"
      ++ lib.optional (guard.doInstallCheck or false
      ) "its guard runs a check once installed, where a scenario could run that no reading here sees"
      ++ lib.optional (
        !whole && guard.drvPath != plain.drvPath
      ) "its guard says more than one with no scenario does, under ${said apart}"
      ++ lib.optional (whole && beyond != [ ]) (
        "its guard differs from one with no scenario under ${said beyond}, beyond what says "
        + "how its scenarios run, ${said runs}"
      )
      ++ lib.optional (whole && same != [ ]) (
        "its guard says the same as one with no scenario under ${said same}, which is listed "
        + "here as saying how its scenarios run"
      )
      ++ lib.optional (
        tried != null && guard.drvPath != tried.drvPath
      ) "its guard isn't the one these checks' own tools build, whose scenarios they run"
      ++ source guard (if whole then full else lean)
      ++ lib.optionals bare (spoken (row // { from = guard.src; }));
  # A row's failures, read whole under its name: a reading that
  # throws, as a machine's own evaluation may, is then said as that
  # row's where Nix says where an error came from.
  read =
    row:
    let
      found = failures row;
    in
    builtins.addErrorContext "while reading ${row.name}" (builtins.deepSeq found found);
  # Said as text alone: a line that named a guard's own path would
  # have the guard built to say it.
  failed = map builtins.unsafeDiscardStringContext (
    lib.concatMap (row: map (failure: "${row.name}: ${failure}") (read row)) rows
  );
in
holds "disk-guard-is-built-without-its-scenarios" (
  "A machine's disk guard isn't built as its system's is meant to be, so a change to a scenario "
  + "alone, or to how one runs, makes a new guard for a machine to restart, a system no check "
  + "runs on is given a guard that runs none, a machine is warned wrongly of what ran them, or "
  + "a machine names a second guard, in what its daemons start or what refuses its config. "
  + lib.concatStringsSep "; " failed
) (failed == [ ])
