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
# warned of it until it names the source that passed them, unless it
# is of the system these checks run them for. Its config files are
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
  # The two ARM machines are given the guard's own modules and none
  # of a role's beside them, so neither a role's every package is
  # evaluated for ARM here nor one of them that can't be fails this.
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
  # What a machine says of the source that passed its guard's
  # scenarios: its own guard's, or one with more in it.
  vouching =
    scenarios:
    { pkgs, ... }:
    {
      jitsusama.disk-guard.scenariosVouchedSource =
        (pkgs.callPackage ./package.nix { inherit scenarios; }).src;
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
      }
    )
    # Its builder can't run its code, so its config files are
    # refused by a guard made for its builder. What refuses each
    # is read and neither is built, so that the build runs is
    # unproven: on 11 December building the two took 52
    # derivations, a Nix and a systemd made for ARM among them.
    (
      on armOnX86 { }
      // {
        name = "an ARM machine built on x86";
        crossed = true;
        warned = true;
      }
    )
    (
      on armOnX86 (vouching false)
      // {
        name = "an ARM machine built on x86 that names its guard's source";
        crossed = true;
      }
    )
    (
      on armOnX86 (vouching true)
      // {
        name = "an ARM machine built on x86 that names another source";
        crossed = true;
        warned = true;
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
      ++
        lib.optional
          (names command != [ refuser.drvPath ] || !lib.hasInfix "${exe refuser} check-config " command)
          (
            "${whose} config file isn't refused by ${baseNameOf refuser.drvPath}, as it is meant "
            + "to be: its build names ${said (map baseNameOf (names command))}"
          );
  failures =
    {
      machine,
      starts,
      whole ? false,
      bare ? false,
      warned ? false,
      crossed ? false,
      tried ? null,
      ...
    }:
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
      ++ lib.optional (
        tried != null && guard.drvPath != tried.drvPath
      ) "its guard isn't the one these checks' own tools build, whose scenarios they run"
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
  + "runs on is given a guard that runs none, a machine is warned wrongly of what ran them, or "
  + "a machine names a second guard, in what its daemons start or what refuses its config. "
  + lib.concatStringsSep "; " failed
) (failed == [ ])
