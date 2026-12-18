# The checks of what tests share, proven against stand-ins, which checks.nix
# gathers with every other folder's; README.md beside this says what each
# file here is.
{
  bareDarwin,
  bareNixos,
  evaluates,
  holds,
  macosTools,
  onLinux,
  onMacos,
  pkgs,
  self,
  ...
}:
let
  python = pkgs.python3.withPackages (python: [ python.pytest ]);
in
{
  # What VM tests share (tests/lib), proven against stand-ins for the
  # driver and its machines, which record what they're handed. Named
  # without vm- so the machine queue doesn't take these milliseconds for
  # a VM test.
  what-vm-tests-share-does-what-it-says =
    pkgs.runCommandLocal "what-vm-tests-share-does-what-it-says" { }
      ''
        cd ${./.}
        PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 ${python}/bin/python -m pytest \
          -p no:cacheprovider --import-mode=importlib --quiet \
          vm-helpers-test.py vm-pytest-test.py
        touch $out
      '';

  # A machine repository reads core by the flake's outputs, never by a path
  # into its source (docs/architecture.md), while core's own modules call
  # the files beside them. So nothing else here reads the outputs given
  # for what such a repository read by a path, the helper for VM tests in
  # this folder among them, and one could break with every other check
  # passing, seen first when that repository next moved its lock.
  # Nothing is built: each command is compared as a derivation with the one
  # its module builds, the kit's folder is listed beside the one it's
  # cut from, so a file the crate gains is given or named here as core's
  # alone, and the helper is handed a test, whose name and script are read.
  # What `pi-carry brings` says is held to the files that word it and to
  # the words a machine's unit believes each by, so a harness that moves
  # or rewords one fails here, before that unit stops believing it.
  the-flake-gives-what-machines-read =
    let
      built = pkgs.callPackage ../../modules/calls/package.nix { };
      given = self.lib.aCallIsOn pkgs;
      upkeepBuilt = pkgs.callPackage ../../modules/git-upkeep/package.nix { };
      upkeep = self.lib.gitUpkeep pkgs;
      shell = self.lib.shellSource;
      clock = self.lib.keyTimes pkgs;
      clockBuilt = pkgs.callPackage ../../modules/quickshell/key-times/package.nix { };
      lint = self.lib.qmllintCounted pkgs;
      lintBuilt = pkgs.callPackage ./qmllint-counted.nix { };
      agents = self.lib.cargoForAgents pkgs;
      agentsBuilt = pkgs.callPackage ../../modules/nix-offload/cargo.nix { };
      # A cargo as a toolchain gives it: a tree named for the toolchain,
      # which says no main program.
      toolchain = pkgs.runCommandLocal "toolchain-1.0" { } "mkdir -p $out/bin";
      # Each file the flake gives for its text, by where it lies in core
      # and a line its reader looks for, so a file that moves or loses
      # the line fails here and not in a machine's check.
      writtenIn = {
        builderRoomWrittenIn = {
          lies = "modules/linux-builder/room.sh";
          holds = "<offered> <state folder> <floor %> <hold s> <log>";
        };
        staleListMeasureWrittenIn = {
          lies = "modules/cadence/src/hour/measures/listed.rs";
          holds = "pub const KEY: &str = \"";
        };
        shaperLanesWrittenIn = {
          lies = "modules/shaper/src/lanes.rs";
          holds = "pub const NODE_CLASS: &str = \"1:";
        };
      };
      # A row for each of those. The line is found by a split, since
      # hasInfix runs a pattern over the whole file and the shaper's
      # lanes are long enough to overflow the evaluator's stack.
      writtenRow =
        name:
        let
          inherit (writtenIn.${name}) holds lies;
          file = ../.. + "/${lies}";
          given = (self.lib.${name} or null) == file && builtins.pathExists file;
          found = builtins.split (pkgs.lib.escapeRegex holds) (builtins.readFile file);
        in
        {
          name = "lib.${name} is ${lies}, which holds `${holds}`";
          value = given && builtins.length found > 1;
        };
      heldLies = self.lib.heldCountsLieIn;
      heldRead = import ../rules/held-counts-name-their-days.nix (import (../.. + "/${heldLies}"));
      spend = self.lib.spendWatch pkgs;
      spendBuilt = pkgs.callPackage ../../modules/spend-watch/package.nix { };
      empties = self.lib.emptiesAMachine pkgs;
      emptiesBuilt = pkgs.callPackage ../../modules/mycelium/empties/package.nix { };
      # Each name of the shell's source the flake gives, by where it lies in
      # core, so a file that moves fails here and not in a machine's check.
      shellLies = {
        folder = "modules/quickshell";
        daemon = "modules/quickshell/Daemon.qml";
        sessions = "modules/quickshell/Sessions.qml";
        piece = "modules/quickshell/pieces/Piece.qml";
        queryKeys = "modules/quickshell/QueryKeys.js";
        qmldir = "modules/quickshell/tests/qmldir.sh";
        personSource = "modules/people/PersonSource.qml";
        binds = "modules/niri/binds.nix";
      };
      # A row for each of those names, so a failure says which file moved.
      shellRow =
        name:
        let
          lies = ../.. + "/${shellLies.${name}}";
        in
        {
          name = "lib.shellSource.${name} is ${shellLies.${name}}, which is there";
          value = (shell.${name} or null) == lies && builtins.pathExists lies;
        };
      # What the kit's folder holds that only core reads: its own lock,
      # package, checks and tests, none of which a crate built on it takes.
      coresAlone = [
        "Cargo.lock"
        "checks.nix"
        "package.nix"
        "tests"
      ];
      test = self.lib.pytestVmTest pkgs {
        name = "given";
        tests = ./vm-pytest-test.py;
        nodes.machine = { };
      };
      script = test.config.testScriptString;
      inherit (pkgs.lib) getExe hasInfix hasSuffix;
      brings = self.lib.carryBrings;
      # A word a machine's unit believes `pi-carry brings` by, and that the
      # part of the output it is worded in holds it: a row each, so a
      # failure names the word that went. That the command prints each is
      # held by the harness's own tests of it.
      believed = part: word: {
        name = "lib.carryBrings.${part} holds what a unit believes: ${word}";
        value = hasInfix word brings.${part};
      };
      # Each thing the outputs say of themselves, by whether it's so, so a
      # failure names the ones that aren't.
      said = {
        "lib.aCallIsOn of a package set is modules/calls' package, its command a-call-is-on" =
          given.drvPath == built.drvPath && hasSuffix "/bin/a-call-is-on" (getExe given);
        "lib.gitUpkeep of a package set is modules/git-upkeep's package, its command git-upkeep" =
          upkeep.drvPath == upkeepBuilt.drvPath && hasSuffix "/bin/git-upkeep" (getExe upkeep);
        "lib.terminalKit is modules/terminal-kit less what this check names core's alone" =
          builtins.readDir self.lib.terminalKit
          == removeAttrs (builtins.readDir ../../modules/terminal-kit) coresAlone;
        "lib.pytestVmTest of a package set, handed a test, is that test running its file" =
          test.name == "vm-test-run-given" && hasInfix "-vm-pytest-test.py\")" script;
        "lib.shellSource gives the names this check holds a row for, and no other" =
          builtins.attrNames shell == builtins.attrNames shellLies;
        "lib.qmllintCounted of a package set is tests/lib's package, its command qmllint-counted" =
          lint.drvPath == lintBuilt.drvPath && hasSuffix "/bin/qmllint-counted" (getExe lint);
        "lib.cargoForAgents of a package set is modules/nix-offload's cargo, its command cargo" =
          agents.drvPath == agentsBuilt.drvPath && hasSuffix "/bin/cargo" (getExe agents);
        "lib.cargoForAgents given a toolchain as its cargo runs the cargo in it, by name" =
          (agents.override { cargo = toolchain; }).runs == "${toolchain}/bin/cargo";
        "lib.heldCountsLieIn is the file lib.heldCounts is read from, by its path from core's top" =
          heldLies == "tests/rules/held-counts.nix" && heldRead == self.lib.heldCounts;
        "lib.carryBrings gives five texts: says, ends, folder, leaves and presence" =
          builtins.attrNames brings == [
            "ends"
            "folder"
            "leaves"
            "presence"
            "says"
          ];
      }
      # The key clock, spend-watch and the program that empties a machine
      # build on Linux alone, and such a derivation can't be so much as
      # read for another system, so only Linux holds their rows.
      // pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
        "lib.keyTimes of a package set is the shell's key clock built on that set's Qt" =
          clock.drvPath == clockBuilt.drvPath;
        "lib.spendWatch of a package set is modules/spend-watch's package and command" =
          spend.drvPath == spendBuilt.drvPath && hasSuffix "/bin/spend-watch" (getExe spend);
        "lib.emptiesAMachine of a package set is modules/mycelium/empties' package and command" =
          empties.drvPath == emptiesBuilt.drvPath
          && hasSuffix "/bin/mycelium-empties-a-machine" (getExe empties);
      }
      // builtins.listToAttrs (map shellRow (builtins.attrNames shellLies))
      // builtins.listToAttrs (map writtenRow (builtins.attrNames writtenIn))
      // builtins.listToAttrs [
        (believed "says" "brings its checkout, ")
        (believed "says" "leaves nothing of it behind. ")
        (believed "says" "No carry brings ")
        (believed "says" "would not bring it, and is refused for it. ")
        (believed "ends" "export const BRINGS_UNREAD = 66;")
        (believed "ends" "export const BRINGS_BY_FENCE = 2;")
        (believed "folder" "never added among them")
        (believed "says" "go as a tree of that session's own")
        (believed "says" "go whole by the work tool's record of it")
        (believed "leaves" "CARRY_LEAVES: readonly string[] = [\n\t\"older-files\",\n\t\"credential-files\",\n]")
        (believed "presence" "? { carryLeaves: leaves } : {}")
      ];
      untrue = builtins.filter (thing: !said.${thing}) (builtins.attrNames said);
    in
    holds "the-flake-gives-what-machines-read"
      "Untrue of the flake's outputs: ${builtins.concatStringsSep "; " untrue}."
      (untrue == [ ]);

  # The halves of core.lib.evaluates that every machine core checks passes,
  # and that a repository built on core relies on: a machine that warns
  # fails it, saying the check and each warning, and so does one whose
  # assertion fails. The third warning names a package that can't build, so
  # this fails if evaluates ever builds what a warning names.
  evaluates-refuses-a-machine-that-warns =
    let
      never = pkgs.runCommandLocal "never-built" { } ''
        echo "evaluates built a package a warning names"
        exit 1
      '';
      said = [
        "warning-machine warns:"
        "a setting here does nothing"
        "another does nothing either"
        "nor does never-built, at ${builtins.storeDir}/"
      ];
      failed = pkgs.testers.testBuildFailure (
        evaluates "warning-machine" (bareNixos [
          {
            warnings = [
              "a setting here does nothing"
              "another does nothing either"
              "nor does never-built, at ${never}"
            ];
          }
        ])
      );
    in
    # Kept in Nix because it only looks for the words set just above in the
    # failed build's log, which a file of its own would take back as
    # arguments.
    pkgs.runCommandLocal "evaluates-refuses-a-machine-that-warns" { } ''
      for words in ${pkgs.lib.escapeShellArgs said}; do
        if ! grep -qF "$words" ${failed}/testBuildFailure.log; then
          echo "evaluates failed without saying '$words'; its log:"
          cat ${failed}/testBuildFailure.log
          exit 1
        fi
      done
      touch $out
    '';

  # A failed assertion throws as the machine evaluates, before anything is
  # built, so tryEval is what sees evaluates refuse it. The same machine
  # with its assertion holding has to pass evaluates, built before this is,
  # so only the assertion's value tells them apart, and a refusal for any
  # other reason fails this check's evaluation, saying why. That machine
  # holds a package that can't build, so evaluates building the machine it
  # passes fails here too.
  evaluates-refuses-a-machine-that-fails =
    let
      never = pkgs.runCommandLocal "never-built" { } ''
        echo "evaluates built the machine it passed"
        exit 1
      '';
      asserting =
        holds:
        bareNixos [
          {
            environment.systemPackages = [ never ];
            assertions = [
              {
                assertion = holds;
                message = "a setting here is wrong";
              }
            ];
          }
        ];
      holding = evaluates "holding-machine" (asserting true);
      tried = builtins.tryEval (evaluates "failing-machine" (asserting false)).drvPath;
    in
    pkgs.runCommandLocal "evaluates-refuses-a-machine-that-fails" { } (
      if tried.success then
        ''
          echo "evaluates passed a machine whose assertion fails"
          exit 1
        ''
      else
        ''
          test -e ${holding}
          touch $out
        ''
    );

  # What each bare machine sets for itself is weaker than a module's own
  # default, as the platform in a hardware file nixos-generate-config wrote,
  # so a repository can check such a module on it. Read from the machines'
  # settings, which needs nothing built.
  a-bare-machine-takes-a-modules-own-defaults =
    let
      inherit (pkgs) lib;
      nixos =
        (bareNixos [
          {
            nixpkgs.hostPlatform = lib.mkDefault "aarch64-linux";
            boot.loader.grub.enable = lib.mkDefault true;
            fileSystems."/" = lib.mkDefault {
              device = "/dev/disk/by-label/nixos";
              fsType = "ext4";
            };
            system.stateVersion = lib.mkDefault "25.11";
            home-manager.users.someone.home.stateVersion = lib.mkDefault "25.11";
          }
        ]).config;
      darwin =
        (bareDarwin [
          {
            nixpkgs.hostPlatform = lib.mkDefault "x86_64-darwin";
            system.primaryUser = lib.mkDefault "someone-else";
          }
        ]).config;
      # Its own, since what home-manager sets is read from packages for the
      # machine's platform, which nixpkgs refuses for x86_64-darwin.
      versioned =
        (bareDarwin [
          {
            system.stateVersion = lib.mkDefault 5;
            home-manager.users.someone.home.stateVersion = lib.mkDefault "25.11";
          }
        ]).config;
      home = machine: machine.home-manager.users.someone.home.stateVersion;
      kept =
        lib.optional (nixos.nixpkgs.hostPlatform.system != "aarch64-linux") "NixOS platform"
        ++ lib.optional (!nixos.boot.loader.grub.enable) "NixOS boot loader"
        ++ lib.optional (nixos.fileSystems."/".fsType != "ext4") "NixOS disk"
        ++ lib.optional (nixos.system.stateVersion != "25.11") "NixOS state version"
        ++ lib.optional (home nixos != "25.11") "NixOS home state version"
        ++ lib.optional (darwin.nixpkgs.hostPlatform.system != "x86_64-darwin") "Mac platform"
        ++ lib.optional (darwin.system.primaryUser != "someone-else") "Mac primary user"
        ++ lib.optional (versioned.system.stateVersion != 5) "Mac state version"
        ++ lib.optional (home versioned != "25.11") "Mac home state version";
      said = "the bare machine kept its own ${lib.concatStringsSep ", " kept} over a module's";
    in
    pkgs.runCommandLocal "a-bare-machine-takes-a-modules-own-defaults" { } (
      if kept == [ ] then
        "touch $out"
      else
        ''
          echo ${lib.escapeShellArg said}
          exit 1
        ''
    );
}
# The qemu wrapper waits on its sockets with inotify, which only Linux has.
// onLinux {
  # The qemu VM tests run, put in front of a stand-in qemu that says how
  # it was run.
  qemu-starts-after-its-sockets =
    let
      standIn =
        pkgs.runCommandLocal "qemu-stand-in" { } ''
          mkdir -p $out/bin
          printf '#!%s\nprintf "%%s\\n" "$@" > "$QEMU_RAN"\n' ${pkgs.runtimeShell} \
            > $out/bin/qemu-system-x86_64
          printf '#!%s\n' ${pkgs.runtimeShell} > $out/bin/qemu-img
          chmod +x $out/bin/*
        ''
        // {
          inherit (pkgs) stdenv;
        };
      qemuAfterItsSockets = pkgs.callPackage ./qemu-after-its-sockets.nix { };
    in
    pkgs.runCommandLocal "qemu-starts-after-its-sockets" { } ''
      QEMU=${qemuAfterItsSockets standIn} PYTHONDONTWRITEBYTECODE=1 \
        ${python}/bin/python -m pytest -p no:cacheprovider --import-mode=importlib \
        --quiet ${./qemu-after-its-sockets-test.py}
      touch $out
    '';

  # Expect.run, run once for each way a case can end, since a QML test
  # that hands its cases to it fails only as run does. It runs in Qt's
  # own engine, as every QML test's check does, on Linux alone.
  expect-run-fails-each-case-that-throws =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "expect-run-fails-each-case-that-throws" { } ''
      cp ${./expect-test.qml} expect-test.qml
      cp ${./Expect.js} Expect.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
      ${pkgs.bash}/bin/bash ${./expect-test.sh} ${qt} $PWD
      touch $out
    '';
}
# macOS's own tools are on a Mac alone. check-descriptions/ holds only
# Linux's checks, so this one says what it proves here alone.
// onMacos {
  # macosTools runs a script with /usr/bin's tr, sed and find, and tr there
  # refuses a byte that isn't UTF-8 unless LC_ALL=C says to read bytes, as a
  # Mac's account runs it and stdenv's GNU tr doesn't.
  a-mac-check-runs-macos-own-tools = macosTools {
    name = "a-mac-check-runs-macos-own-tools";
    script = ./macos-tools-test.sh;
  };
}
# Among Linux's checks, since it was the cloud machines' roots the second
# copies filled.
// onLinux {
  # A check that reads the whole tree reads the copy its flake made
  # (tests/rules/as-stored.nix), where a path put in a string writes a
  # second. Each line is one way the helper could go wrong: handing over
  # another copy, handing a build a path it was never told to read first,
  # renaming a folder's copy, taking a set that reads as a store entry for
  # a tree, or changing a word. Without it a helper that stopped finding
  # the tree's entry would cost each head its tree twice again with nothing
  # to say so. Decided as it is evaluated, so a head it holds of builds
  # nothing. The tree is held to the one copy the store makes of it whole
  # under its entry's name, and not to the path it says it lies at, since
  # the Nix that evaluates Linux's checks may be a Mac's, which reads a tree
  # lazily and says it lies at a store path of its own making. Determinate
  # Nix 3.20.0 with `lazy-trees` on, evaluating this check on 17 December
  # 2026, said so, and gave that one copy the path any other Nix lays the
  # tree at; a copy cut or filtered under the same name comes to another.
  a-tree-read-whole-is-in-the-store-once =
    let
      asStored = import ../rules/as-stored.nix;
      whole = "${asStored ../..}";
      came = builtins.unsafeDiscardStringContext whole;
      lies = toString ../..;
      # Whether the tree lies in the store as a whole entry, told by the
      # folder it lies in and not by the helper's own pattern, so that the
      # two can disagree; and that entry's name, past its hash and a dash.
      inStore = dirOf lies == builtins.storeDir;
      name = builtins.substring 33 (-1) (baseNameOf lies);
      # The one copy the store makes of the whole tree under that name.
      once = builtins.unsafeDiscardStringContext (
        builtins.path {
          path = ../..;
          inherit name;
        }
      );
      # What reads as a store entry and is no path, as a build's result does.
      result.outPath = lies;
      said = {
        "the whole tree, at ${lies}, comes as the one copy the store holds of it, not as ${came}" =
          if inStore then came == once else asStored ../.. == ../..;
        "a build handed the tree is told to read it first" = builtins.hasAttr came (
          builtins.getContext whole
        );
        "a folder inside the tree is copied under its own name" = "${asStored ./.}" == "${./.}";
        "a set that reads as a store entry is handed on as it came" = asStored result == result;
        "a word that is no path is handed on as it came" = asStored "a word" == "a word";
      };
      untrue = builtins.filter (thing: !said.${thing}) (builtins.attrNames said);
    in
    holds "a-tree-read-whole-is-in-the-store-once"
      "Untrue of a tree read whole: ${builtins.concatStringsSep "; " untrue}."
      (untrue == [ ]);
}
