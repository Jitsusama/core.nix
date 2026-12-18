# Every check `nix flake check` runs: the crate built with its tests, held to
# clippy and rustfmt, and every other tracked file to its own linter, with the
# tree's own rules (tree.sh), with no real name in it; and on Linux, the
# command linked in whole.
{
  pkgs,
  package,
  # The command linked in whole, and its tests in a derivation of their
  # own, or null on a system with no musl.
  static,
  staticTested,
  source,
  # The crate's folder as a path, which a source cut to some of its
  # files is cut from: `source` itself where that is one, and the
  # folder it was copied from where the crate lies in a larger
  # repository and `source` is its copy in the store.
  tree ? source,
  # The Mac's own rustc of the same nixpkgs, or null on a Mac.
  macRustc,
}:
let
  # A UTF-8 locale for the gate's cases and the counts' own, which read a
  # list line opening with a space outside ASCII under one, as a merger's
  # shell might.
  utf8 = pkgs.glibcLocales.override {
    allLocales = false;
    locales = [ "en_US.UTF-8/UTF-8" ];
  };
  inUtf8 = pkgs.lib.optionalString pkgs.stdenv.hostPlatform.isLinux ''
    export LOCALE_ARCHIVE=${utf8}/lib/locale/locale-archive
  '';

  # A check that runs `script` in a copy of `from`, with `tools` on its
  # path, and passes when the script does.
  inCopy =
    from: name: tools: script:
    pkgs.runCommand name { nativeBuildInputs = tools; } ''
      cp -r ${from} tree
      chmod -R u+w tree
      cd tree
      ${script}
      touch $out
    '';
  # The same in a copy of the whole repository, so one that any change
  # anywhere builds again.
  inTree = inCopy source;

  # What the gate's own suites read of the repository, each path said from
  # its top, and a source cut to them. A head that changes none of these
  # asks for `merge-gate-holds` from the source the head before it did, so
  # nix keeps the pass and no builder runs the suites again: they are the
  # longest thing a merge waits for, and of the six heads landed in an hour
  # of 12 December 2026 none had changed a line they read. A path is
  # added here when a suite comes to read it. A folder is named whole, so
  # a script added to it is in the cut, and `merge-gate-fits-the-tree`
  # fails where a file under scripts isn't.
  gateReads = [
    "scripts"
    "nix/counts.sh"
    "nix/pages.sh"
  ];
  gateSource = pkgs.lib.fileset.toSource {
    root = tree;
    fileset = pkgs.lib.fileset.unions (map (path: tree + "/${path}") gateReads);
  };

  # The merge gate names every check the flake has on Linux, this one
  # among them, so a check added is one it names: those a merge waits
  # for and those left for main once it has landed, each in a list of its
  # own. It says whether a main may be taken, and whether a head keeps
  # the counts that only fall (scripts/merge-gate.sh). The red-first
  # check's cases run here too, beside the gate it serves. It is built
  # from the source cut to what the suites read (`gateSource`), and what
  # the gate's scripts are asked of the whole tree is a check of its own
  # below, `merge-gate-fits-the-tree`. Every suite runs a second time
  # with the crate laid under a folder of a larger repository, as it lies
  # once it is a part of one (scripts/crate-under-kit.sh), beside the
  # first run rather than after it, so the check takes no longer for it
  # where a builder has a second core; each suite of that run is said as
  # it is asked, so a red there names the suite and how to ask it again.
  # The layout script's cases run once: it reads no repository, so where
  # the crate lies in one changes nothing it does. So do those of the
  # script that holds a head's counts to its base, which lay the crate
  # both ways themselves.
  # The rise cases, the cases of the lists and of the files no head
  # lengthens and the red-first check's run again under the one true
  # awk, a Mac's own, since the gate weighs a rise, the counts read each
  # list and each long file as it was, and the check reads Rust, with
  # whatever awk its host has.
  # On Linux the red-first check's cases have util-linux's flock, so the two
  # of a place another shell really holds run there; a Mac's say they didn't.
  gateTools = [
    pkgs.git
    pkgs.shellcheck
  ]
  ++ pkgs.lib.optional pkgs.stdenv.hostPlatform.isLinux pkgs.util-linux;
  gateHolds =
    named:
    inCopy gateSource "merge-gate-holds" gateTools ''
      ${inUtf8}
      shellcheck --enable=all --external-sources scripts/merge-gate.sh scripts/gate-test-kit.sh \
        scripts/merge-gate-test.sh scripts/merge-gate-rise-test.sh \
        scripts/red-first.sh scripts/red-first-test.sh \
        scripts/merge-gate-ends-test.sh scripts/merge-gate-lists-test.sh \
        scripts/crate-under-kit.sh scripts/writers-gate-held.sh scripts/writers-gate-held-test.sh \
        scripts/writers-gate.sh scripts/writers-gate-test.sh scripts/red-first-names-test.sh \
        scripts/merge-gate-grows-test.sh scripts/writers-gate-stand-ins.sh \
        scripts/writers-gate-address-test.sh scripts/writers-gate-silent-test.sh \
        scripts/red-first-words-cases.sh scripts/writers-gate-pins-test.sh \
        scripts/red-first-reads-rust.sh scripts/red-first-laid-cases.sh \
        scripts/writers-gate-stale-test.sh scripts/writers-gate-address.sh \
        scripts/writers-gate-format-test.sh scripts/rust-is-formatted.sh \
        scripts/rust-is-formatted-test.sh scripts/writers-gate-watched.sh \
        scripts/head-keeps-counts.sh scripts/head-keeps-counts-test.sh \
        scripts/writers-gate-stands-test.sh scripts/writers-gate-left.sh \
        scripts/writers-gate-left-test.sh
      under() {
        echo "GATE_TEST_UNDER='held in/the crate' bash $*"
        GATE_TEST_UNDER='held in/the crate' bash "$@"
      }
      (
        under scripts/red-first-test.sh scripts/red-first.sh &&
          under scripts/red-first-names-test.sh scripts/red-first.sh &&
          under scripts/merge-gate-test.sh scripts/merge-gate.sh nix/counts.sh &&
          under scripts/merge-gate-ends-test.sh scripts/merge-gate.sh nix/counts.sh &&
          under scripts/merge-gate-lists-test.sh scripts/merge-gate.sh nix/counts.sh &&
          under scripts/merge-gate-grows-test.sh scripts/merge-gate.sh nix/counts.sh &&
          under scripts/merge-gate-rise-test.sh scripts/merge-gate.sh nix/counts.sh &&
          under scripts/writers-gate-test.sh scripts/writers-gate.sh &&
          under scripts/writers-gate-address-test.sh scripts/writers-gate.sh &&
          under scripts/writers-gate-silent-test.sh scripts/writers-gate.sh &&
          under scripts/writers-gate-stands-test.sh scripts/writers-gate.sh &&
          under scripts/writers-gate-stale-test.sh scripts/writers-gate.sh &&
          under scripts/writers-gate-pins-test.sh scripts/writers-gate.sh &&
          under scripts/writers-gate-held-test.sh scripts/writers-gate.sh &&
          under scripts/writers-gate-left-test.sh scripts/writers-gate.sh &&
          under scripts/writers-gate-format-test.sh scripts/writers-gate.sh
      ) > "$TMPDIR/under-a-folder" 2>&1 &
      under_a_folder=$!
      bash scripts/red-first-test.sh scripts/red-first.sh
      bash scripts/red-first-names-test.sh scripts/red-first.sh
      bash scripts/merge-gate-test.sh scripts/merge-gate.sh nix/counts.sh
      bash scripts/merge-gate-ends-test.sh scripts/merge-gate.sh nix/counts.sh
      bash scripts/merge-gate-lists-test.sh scripts/merge-gate.sh nix/counts.sh
      bash scripts/merge-gate-grows-test.sh scripts/merge-gate.sh nix/counts.sh
      bash scripts/merge-gate-rise-test.sh scripts/merge-gate.sh nix/counts.sh
      bash scripts/writers-gate-test.sh scripts/writers-gate.sh
      bash scripts/writers-gate-address-test.sh scripts/writers-gate.sh
      bash scripts/writers-gate-silent-test.sh scripts/writers-gate.sh
      bash scripts/writers-gate-stands-test.sh scripts/writers-gate.sh
      bash scripts/writers-gate-stale-test.sh scripts/writers-gate.sh
      bash scripts/writers-gate-pins-test.sh scripts/writers-gate.sh
      bash scripts/writers-gate-held-test.sh scripts/writers-gate.sh
      bash scripts/writers-gate-left-test.sh scripts/writers-gate.sh
      bash scripts/writers-gate-format-test.sh scripts/writers-gate.sh
      bash scripts/rust-is-formatted-test.sh scripts/rust-is-formatted.sh
      bash scripts/head-keeps-counts-test.sh scripts/head-keeps-counts.sh nix/counts.sh
      mkdir "$TMPDIR/bwk"
      ln -s ${pkgs.nawk}/bin/nawk "$TMPDIR/bwk/awk"
      [[ $(PATH="$TMPDIR/bwk:$PATH" awk --version) == "awk version "* ]]
      for one in merge-gate-{rise,grows,lists}-test.sh; do
        PATH="$TMPDIR/bwk:$PATH" bash "scripts/$one" scripts/merge-gate.sh nix/counts.sh
      done
      PATH="$TMPDIR/bwk:$PATH" bash scripts/red-first-test.sh scripts/red-first.sh
      PATH="$TMPDIR/bwk:$PATH" bash scripts/red-first-names-test.sh scripts/red-first.sh
      PATH="$TMPDIR/bwk:$PATH" bash scripts/writers-gate-left-test.sh scripts/writers-gate.sh
      if ! wait "$under_a_folder"; then
        echo "asked of a crate that lies under a folder of a larger repository, a suite failed:"
        cat "$TMPDIR/under-a-folder"
        exit 1
      fi
      ${pkgs.lib.optionalString (static != null) ''
        waits=$(bash scripts/merge-gate.sh --asks)
        leaves=$(bash scripts/merge-gate.sh --asks --after)
        asked=$(printf '%s\n' "$waits" "$leaves" | sed 's/^checks\.x86_64-linux\.//' | sort)
        ahead=$(sed -n 's/^ahead=//p' scripts/merge-gate.sh)
        has=$(
          {
            for name in ${pkgs.lib.escapeShellArgs named} merge-gate-holds; do
              if [[ -z "$ahead" || "$name" == "''${ahead%-}" || "$name" == "$ahead"* ]]; then
                echo "$name"
              else
                echo "$ahead$name"
              fi
            done
            bash scripts/merge-gate.sh --asks --around | sed 's/^checks\.x86_64-linux\.//'
          } | sort
        )
        if [[ "$asked" != "$has" ]]; then
          echo "the merge gate asks for these checks:"; echo "$asked"
          echo "but the flake has these:"; echo "$has"
          exit 1
        fi
        left=$(printf '%s\n' "$leaves" | sed 's/^checks\.x86_64-linux\.//' | tr '\n' ' ')
        if [[ "$left" != "mycelium mycelium-as-shipped mycelium-needs-no-libraries mycelium-tests-pass-in-dev " ]]; then
          echo "the merge gate leaves these for main, where only the release builds and the tests in a debug build are: $left"
          exit 1
        fi
      ''}
    '';

  # What holds of the static command and its tests, weighed as the check
  # that reads them is asked for and as `merge-gate-holds` is, a check a
  # merge waits for, so a head that parts them is refused before it lands
  # and not found on main after: the command runs no test as it builds,
  # its tests run in the derivation of their own, and both are built for
  # one target with one set of flags. The gate fails to evaluate
  # otherwise.
  staticIsSplit =
    assert !static.doCheck;
    assert staticTested.doCheck;
    assert staticTested.RUSTFLAGS == static.RUSTFLAGS;
    assert staticTested.stdenv.hostPlatform.config == static.stdenv.hostPlatform.config;
    true;

  # The package built from its tests read, the tests and the folders'
  # notes with the code, which the package a machine takes leaves out
  # (nix/package.nix). Every check here that runs a test, lints one or
  # type-checks one is made from this, so none passes by reading a
  # source the tests aren't in. It holds no page and none of the
  # tests that read the pages, so a change of pages builds none of
  # those checks anew: `mycelium-says-its-pages` is made from a source
  # of its own, which holds them.
  whole = package.override { gateTests = true; };

  # A check that has clippy read programs of the crate's and then runs
  # their tests, as `mycelium-passes-clippy` below says of itself:
  # `from` is the package whose source holds them, `lint` what clippy
  # is asked to read, `run` the test programs cargo is asked for,
  # `count` how many they are and `whose` their name in words. It
  # builds once from an empty target, thrown away, so it writes no
  # incremental cache for nothing to read: 266 s where it took 318 s.
  # What clippy is asked is a program of the check's own, `lints`,
  # named for the check and carried on it, so that whatever lints a
  # tree of the crate's outside this build asks it in these words and
  # holds no copy of them: the crate's shell has the one of
  # `mycelium-passes-clippy` on its path (outputs.nix), and `merge-net
  # ready` runs it there on the tree a head merges with main as
  # (tools/merge-net/src/ready/which/past/check.rs). What the program
  # is handed goes to cargo, ahead of clippy's own words. What the
  # check does as it builds is lints-then-runs.sh, which runs that
  # program and holds no word of clippy's.
  lintsThenRuns =
    {
      name,
      from,
      lint,
      run,
      count,
      whose,
    }:
    let
      lints = pkgs.writeShellScriptBin "lints-as-${name}" ''
        exec cargo clippy ${lint} --offline "$@" -- -D warnings
      '';
      made = from.overrideAttrs (old: {
        pname = name;
        passthru = (old.passthru or { }) // {
          inherit lints;
        };
        nativeBuildInputs =
          old.nativeBuildInputs
          ++ old.nativeCheckInputs
          ++ [
            pkgs.clippy
            lints
          ];
        buildPhase = ''
          bash ${./lints-then-runs.sh} ${name} ${toString count} \
            ${pkgs.lib.escapeShellArg whose} ${run}
        '';
        doCheck = false;
        installPhase = "touch $out";
      });
    in
    if pkgs.stdenv.hostPlatform.isDarwin then made.overrideAttrs { __noChroot = true; } else made;

  checks = {
    # The dev shell's cargo, built over a stand-in that says its words, sends
    # only an agent's through nix-offload, and sheds a build folder's stale
    # incremental sessions after it, and passes a stop on to it
    # (cargo-for-agents-test.sh says each case). On Linux the cases hold a
    # session's lock with flock, as rustc does.
    agents-cargo-goes-through-nix-offload =
      let
        cargo = pkgs.writeShellScriptBin "cargo" ''printf '%s\n' cargo "$@"'';
        shim = pkgs.callPackage ./cargo-for-agents.nix { inherit cargo; };
      in
      pkgs.runCommand "agents-cargo-goes-through-nix-offload"
        {
          nativeBuildInputs = [
            pkgs.shellcheck
          ]
          ++ pkgs.lib.optional pkgs.stdenv.hostPlatform.isLinux pkgs.util-linux;
        }
        ''
          shellcheck --enable=all ${./cargo-for-agents.sh} ${./cargo-for-agents-test.sh}
          bash ${./cargo-for-agents-test.sh} ${pkgs.lib.getExe shim} ${pkgs.lib.getExe cargo}
          touch $out
        '';

    # The crate builds and its tests pass, which the package alone never
    # runs (nix/package.nix). On a Mac it asks to be built
    # outside Nix's sandbox, which refuses FSEvents and listeners there, so
    # a Mac whose sandbox is on refuses it by name rather than failing 80
    # tests; the lent Mac builds with no sandbox. The assertions keep the
    # split: the package runs no tests, and this runs them all. Its
    # tests run optimised as a release build is, the one tests/cells.rs,
    # tests/ties.rs and src/swarm/tests.rs hold to their tightest bars
    # of time; a debug build is held there by growth alone, or to a
    # looser bar, so a check built for debug holds none of those
    # (`mycelium-tests-pass-in-dev` below names them and the bars it
    # does hold).
    # They are built in Cargo.toml's `tested` profile, release in sixteen
    # codegen units with no link-time optimisation: release's own,
    # measured in one unit, had one rustc build the lib's tests for 21
    # minutes, and in `tested` the whole of it takes under four. The
    # profile is held to exactly that as this is evaluated, so one
    # loosened, as by debug assertions, which would turn the bars
    # off, or folded back into one unit, builds nothing.
    # On Linux it builds no command to ship, which `mycelium-as-shipped`
    # does as release, only what the tests ask for, under a name of its
    # own, and fails unless cargo left its tests in the tested folder
    # and none in release. On a Mac it is the one check a gate asks
    # for, so there it builds the command as release too, as it always
    # did, and "a Mac built it" stays so. The tests' own runs of the
    # command are of one built as `tested`, so no test here drives the
    # command as shipped: `mycelium-needs-no-libraries` runs that once.
    # The gate leaves this for main, once a change has landed
    # (scripts/merge-gate.sh).
    mycelium =
      let
        mac = pkgs.stdenv.hostPlatform.isDarwin;
        profile = (builtins.fromTOML (builtins.readFile ../Cargo.toml)).profile.tested;
        left = ''
          quick=0
          for built in target/*/tested/deps/mycelium-*; do
            if [ -e "$built" ]; then quick=1; fi
          done
          if [ "$quick" = 0 ]; then
            echo "no test of mycelium's was left in a tested folder"
            exit 1
          fi
        '';
        tested = whole.overrideAttrs (
          {
            cargoCheckType = "tested";
            postCheck = left;
          }
          // pkgs.lib.optionalAttrs (!mac) {
            pname = "mycelium-tests-pass-optimised";
            dontBuild = true;
            postCheck = left + ''
              for built in target/*/release/deps/mycelium-*; do
                if [ -e "$built" ]; then
                  echo "the tests were built for release, not in the tested profile"
                  exit 1
                fi
              done
            '';
            installPhase = ''
              touch $out
            '';
          }
        );
      in
      assert tested.doCheck;
      assert !package.doCheck;
      # And the package is built from the code alone, so a change of
      # pages, notes or tests builds no machine its command anew, while
      # this is built from the tests read, and from no page, so a change
      # of pages builds it no more anew (nix/package.nix).
      assert !builtins.pathExists "${package.src}/tests";
      assert !builtins.pathExists "${package.src}/PROTOCOL.md";
      assert !builtins.pathExists "${package.src}/src/README.md";
      assert builtins.pathExists "${tested.src}/tests";
      assert !builtins.pathExists "${tested.src}/PROTOCOL.md";
      assert !builtins.pathExists "${tested.src}/protocol";
      assert !builtins.pathExists "${tested.src}/tests/frames_written";
      assert !builtins.pathExists "${tested.src}/tests/written.rs";
      assert !builtins.pathExists "${tested.src}/tests/mission_written.rs";
      assert !builtins.pathExists "${tested.src}/tests/idle_written.rs";
      assert
        profile == {
          inherits = "release";
          lto = "off";
          codegen-units = 16;
        };
      if mac then tested.overrideAttrs { __noChroot = true; } else tested;

    # The tests pass in a debug build. No merge waits for it since 7
    # December 2026: it is left for main with the release builds and
    # built there right after a merge, so a join that breaks a test is
    # found before a lock or a node takes that main; scripts/merge-gate.sh
    # says why. Left to the release builds are the bars that hold a
    # release build alone: the second tests/cells.rs and tests/ties.rs
    # each give ten thousand cells, where a debug build is held by
    # growth alone, and the 5 s src/swarm/tests.rs gives a cut, where a
    # debug build gets 30.
    # The bars that hold whatever the build are held here too, so every
    # main is held to them in a debug build: tests/ties.rs's
    # `LOCKED_WITHIN`, 5 ms, tests/woven.rs's `WITHIN`, 5 s, and
    # tests/held.rs's `ENDS_WITHIN`, 400 ms. It builds no command to
    # ship, only what the tests ask for, and fails unless cargo left its
    # tests in the debug folder and none in release.
    # On Linux its tests keep their temporary folder in memory
    # (nix/package.nix), where the release builds' keep theirs on disk.
    mycelium-tests-pass-in-dev =
      let
        dev = (whole.override { testsInMemory = !mac; }).overrideAttrs {
          pname = "mycelium-tests-pass-in-dev";
          cargoBuildType = "debug";
          cargoCheckType = "debug";
          dontBuild = true;
          postCheck = ''
            dev=0
            for built in target/*/debug/deps/mycelium-*; do
              if [ -e "$built" ]; then dev=1; fi
            done
            if [ "$dev" = 0 ]; then
              echo "no test of mycelium's was left in a debug folder"
              exit 1
            fi
            for built in target/*/release/deps/mycelium-*; do
              if [ -e "$built" ]; then
                echo "the tests were built for release, which no check asks for"
                exit 1
              fi
            done
          '';
          installPhase = ''
            touch $out
          '';
        };
        mac = pkgs.stdenv.hostPlatform.isDarwin;
      in
      assert dev.doCheck;
      if mac then dev.overrideAttrs { __noChroot = true; } else dev;

    # The package itself, as a machine takes it, so the gate builds the very
    # derivation and the lent builder's cache holds it: core.nix, whose
    # mycelium follows the nixpkgs this flake locks, then fetches it rather
    # than building it again.
    mycelium-as-shipped = package;

    # clippy finds nothing, tests included, at the lints Cargo.toml sets,
    # and the command's own tests pass, those in src/main.rs and under
    # src/main/. The tests
    # joined it on 8 December 2026: a verb landed whose first help line
    # was four characters past what `every_command_says_one_plain_line_
    # and_an_example_that_parses` allows, its writer's run of the
    # library's tests and the checks a merge waited for all green,
    # since none of them built the command's tests, and three mains
    # stood red before the mend was under a green one. They run here
    # and under no name of their own: until the change after 10
    # December 2026 `merge-gate.sh --after` asked a main's record for
    # every name in main's lists, and a name that joined them was in
    # the record of no main before it, which was then given no yes.
    # So a red here is clippy not ending clean,
    # a test that failed, tests that did not build or a run of none.
    # Its last lines say which and name again the tests that failed
    # and clippy's first error lines, since Nix shows of a failed
    # build its last lines alone; the rest is in the build's log.
    # The tests are built beside clippy, in a folder of their own, a
    # debug build with no debug lines, and run once clippy has ended:
    # one of them holds a wait to 900 ms of the clock, `a_dialled_
    # links_end_waits_for_the_mark_within_what_its_node_left`, as it
    # does wherever main's checks run it, and is not run while a
    # build beside it holds the cores. Clippy's lines and the run's
    # are said as they come, so one that hangs is seen as it hangs.
    # The tests are the command's and, since 9 December 2026, those of
    # tests/sources/, which read the source alone and call no code
    # of the crate: a library test of that kind,
    # `no_line_outside_the_tests_reaches_stderr_but_through_here`,
    # stood red at main from the 797th to the 800th, every merge's
    # checks green, since none of them builds the library's tests,
    # and building those here took 326 seconds where the check takes
    # 202; as a test of their own they add none. The tests that read
    # PROTOCOL.md's pages against the crate are not in this check's
    # source and run in `mycelium-says-its-pages`, so a change of
    # pages never builds this anew. No test of the library and no other
    # under tests/ runs here: those are left for main
    # (scripts/merge-gate.sh). A run in which cargo ran none of one of
    # the two fails, since a run of no test ends as a pass does, and
    # that refusal says the result lines it read and how many counted;
    # a tree without tests/sources/ fails sooner, as tests that did
    # not build. Each of the two runs though the other fails, so a red
    # names the tests that failed in all, eight of them at most, and
    # each one's result line. They find on their path what the package
    # gives its tests wherever they run.
    # On a Mac it asks to be built
    # outside Nix's sandbox, as every check that runs tests does there
    # (nix/package.nix says what the sandbox refuses); no gate asks a
    # Mac for it.
    mycelium-passes-clippy =
      let
        judged = lintsThenRuns {
          name = "mycelium-passes-clippy";
          from = whole;
          lint = "--all-targets";
          run = "--bin mycelium --test sources";
          count = 2;
          whose = "the command's tests and the sources'";
        };
      in
      assert builtins.pathExists "${judged.src}/tests";
      assert !builtins.pathExists "${judged.src}/PROTOCOL.md";
      assert !builtins.pathExists "${judged.src}/tests/written.rs";
      judged;

    # What PROTOCOL.md and its pages say of the node's own words and
    # limits holds against the code: the three programs under tests/
    # that read them pass, and clippy finds nothing in them at the lints
    # Cargo.toml sets. It is made from the code, those three and the
    # pages (nix/package.nix), the one source here that holds a page, so
    # a head of pages alone builds this anew and none of the checks that
    # lint, type-check or run the other tests: those took most of what
    # such a head waited for. A red is clippy not ending clean, a test
    # that failed, tests that did not build or a run of none of one of
    # the three. The three run nowhere else among the checks: not
    # optimised, not in the dev or the static build, and no Mac's types
    # are read against them, which is what the split gives up.
    mycelium-says-its-pages =
      let
        paged = lintsThenRuns {
          name = "mycelium-says-its-pages";
          from = package.override { pageTests = true; };
          lint = "--test written --test mission_written --test idle_written";
          run = "--test written --test mission_written --test idle_written";
          count = 3;
          whose = "the written's tests, the mission's and the idle page's";
        };
      in
      # Its source holds the pages, the three that read them and no other program under tests/.
      assert builtins.pathExists "${paged.src}/PROTOCOL.md";
      assert builtins.pathExists "${paged.src}/protocol";
      assert builtins.pathExists "${paged.src}/tests/frames_written/mod.rs";
      assert builtins.pathExists "${paged.src}/tests/written.rs";
      assert builtins.pathExists "${paged.src}/tests/mission_written.rs";
      assert builtins.pathExists "${paged.src}/tests/idle_written.rs";
      assert !builtins.pathExists "${paged.src}/tests/sources";
      paged;

    # Rust is laid out as rustfmt lays it out. What asks is a script
    # (scripts/rust-is-formatted.sh), so whatever else asks it of a
    # tree asks the same of the same files.
    rust-is-formatted = inTree "rust-is-formatted" [ pkgs.rustfmt ] ''
      bash scripts/rust-is-formatted.sh
    '';

    # Nix is laid out by nixfmt, with nothing unused and nothing statix flags.
    nix-is-clean = inTree "nix-is-clean" [ pkgs.nixfmt pkgs.deadnix pkgs.statix ] ''
      nixfmt --check nix/*.nix
      deadnix --fail nix
      statix check .
    '';

    # TOML is laid out by taplo and reads as TOML.
    toml-is-clean = inTree "toml-is-clean" [ pkgs.taplo ] ''
      taplo fmt --check
      taplo lint
    '';

    # Markdown keeps markdownlint's rules, as .rumdl.toml sets them.
    markdown-is-clean = inTree "markdown-is-clean" [ pkgs.rumdl ] ''
      rumdl check --config ${../../.rumdl.toml} .
    '';

    # PROTOCOL.md and the pages its list names under protocol/ join to
    # one page that cuts again to them byte for byte, so no word was laid
    # where the cut wouldn't lay it, and every link of theirs reaches what
    # it names (scripts/protocol-pages-test.sh): under the host's awk and
    # under the one true awk, a Mac's own, since a writer cuts or joins
    # the pages with whichever their machine has.
    protocol-reads-as-one = inTree "protocol-reads-as-one" [ pkgs.shellcheck ] ''
      ${inUtf8}
      shellcheck --enable=all scripts/protocol-pages.sh scripts/protocol-pages-test.sh
      bash scripts/protocol-pages-test.sh scripts/protocol-pages.sh .
      mkdir "$TMPDIR/bwk"
      ln -s ${pkgs.nawk}/bin/nawk "$TMPDIR/bwk/awk"
      [[ $(PATH="$TMPDIR/bwk:$PATH" awk --version) == "awk version "* ]]
      PATH="$TMPDIR/bwk:$PATH" bash scripts/protocol-pages-test.sh scripts/protocol-pages.sh .
    '';

    # What the gate's scripts are asked of the whole tree, apart from
    # `merge-gate-holds` so that check is built from the cut source alone
    # and this one, which any change builds again, takes seconds. Two
    # things. Every file under scripts, nix/counts.sh and nix/pages.sh is in the cut,
    # whatever `gateReads` has come to say, or a script the suites never
    # saw would pass as read. And the tree's own Rust is asked of
    # the red-first check's reader, under the host's awk and the
    # one true awk, laid in a repository of its own since the tree built
    # here is none: a line there that names a file for the compiler with no
    # string sets every pin of every change aside, and on 9 December 2026
    # one landed with nothing a merge waits for saying so. Every file of
    # the tree goes into that repository, the ones its own .gitignore names
    # as well, and the check counts them: a file the build compiles and the
    # reader never saw would pass as read.
    merge-gate-fits-the-tree = inTree "merge-gate-fits-the-tree" [ pkgs.git ] ''
      ${inUtf8}
      unread=$(find scripts nix/counts.sh nix/pages.sh \( -type f -o -type l \) |
        while IFS= read -r file; do
          [[ -e ${gateSource}/$file ]] || echo "$file"
        done)
      if [[ -n "$unread" ]]; then
        echo "merge-gate-holds is built from a source that leaves these out, so each would pass unread; name scripts whole in gateReads (nix/checks.nix):"
        echo "$unread"
        exit 1
      fi
      mkdir "$TMPDIR/bwk"
      ln -s ${pkgs.nawk}/bin/nawk "$TMPDIR/bwk/awk"
      [[ $(PATH="$TMPDIR/bwk:$PATH" awk --version) == "awk version "* ]]
      under=$(sed -n 's/^crate=//p' scripts/red-first.sh)
      mkdir -p "$TMPDIR/read''${under:+/$under}"
      cp -r . "$TMPDIR/read''${under:+/$under}"
      git -C "$TMPDIR/read" init -q -b main
      git -C "$TMPDIR/read" add -A --force
      git -C "$TMPDIR/read" -c user.name=check -c user.email=check@localhost \
        -c commit.gpgsign=false commit -q -m 'the tree as it is built'
      kept=$(git -C "$TMPDIR/read" ls-tree -r --name-only HEAD | wc -l)
      laid=$(find "$TMPDIR/read" -path "$TMPDIR/read/.git" -prune -o \
        \( -type f -o -type l \) -print | wc -l)
      if [[ "$kept" != "$laid" ]]; then
        echo "the repository the red-first check's reader is asked of keeps $kept of the tree's $laid files, so a line in the rest would pass unread"
        exit 1
      fi
      (cd "$TMPDIR/read''${under:+/$under}" && bash scripts/red-first.sh --reads HEAD)
      (cd "$TMPDIR/read''${under:+/$under}" && PATH="$TMPDIR/bwk:$PATH" bash scripts/red-first.sh --reads HEAD)
    '';

    # The repository is public, so no file names a real machine, employer,
    # person's account or place: tests and docs say kestrel, skiff, osprey and
    # tern for machines, and the documentation ranges (192.0.2.x, 2001:db8::)
    # for addresses. It reads every tracked file but this one, which has to
    # name the words, and the lock file, which only names pins.
    names-stay-out =
      let
        real = [
          "optimus"
          "penelope"
          "methuselah"
          "equilibrius"
          "shopify"
          "grrbrr"
          "joel-gerber"
          "joel.gerber"
          "192.168.4."
        ];
      in
      inTree "names-stay-out" [ pkgs.ripgrep ] ''
        if rg --ignore-case --fixed-strings --line-number --no-heading --hidden \
          --glob '!nix/checks.nix' --glob '!flake.lock' \
          ${pkgs.lib.concatMapStringsSep " " (word: "-e ${pkgs.lib.escapeShellArg word}") real} .; then
          echo "The lines above name a real machine, employer, account or place."
          exit 1
        fi
      '';

    # Long files, crowded folders and lints turned off only fall: each one
    # there before the rule waits in a list beside nix/counts.sh, which only
    # shrinks, and merge-gate.sh runs main's copy of it over each head, with main's nix/pages.sh,
    # by which it holds the pages' time words and long lines to main's sums. The cases, the
    # pages' reader's among them, run under gawk and again under the one true awk, a Mac's own,
    # since the gate runs the counts with whatever awk its host has; that awk is checked to
    # answer first, so a broken link can't leave gawk to run them again.
    counts-only-fall = inTree "counts-only-fall" [ pkgs.shellcheck pkgs.git ] ''
      ${inUtf8}
      shellcheck --enable=all --external-sources nix/counts*.sh nix/pages*.sh
      bash nix/counts.sh
      bash nix/counts-test.sh nix/counts.sh
      mkdir "$TMPDIR/bwk"
      ln -s ${pkgs.nawk}/bin/nawk "$TMPDIR/bwk/awk"
      [[ $(PATH="$TMPDIR/bwk:$PATH" awk --version) == "awk version "* ]]
      PATH="$TMPDIR/bwk:$PATH" bash nix/counts-test.sh nix/counts.sh
    '';

    # Each line this tree's own nix/counts.sh reads as turning a lint off,
    # as `PATH LINE`, so the merge gate can see which lines a sharper
    # reader a head brings counts that main's doesn't, without running the
    # head's code outside this sandbox.
    counts-name-their-lines = pkgs.runCommand "counts-name-their-lines" { } ''
      cp -r ${source} tree
      chmod -R u+w tree
      cd tree
      bash nix/counts.sh --name-lines > $out
    '';

    # Every folder says what it holds, and every file is read by a linter.
    tree-keeps-its-rules = inTree "tree-keeps-its-rules" [ pkgs.shellcheck ] ''
      shellcheck --enable=all nix/tree.sh nix/lints-then-runs.sh
      bash nix/tree.sh
    '';
  }
  // pkgs.lib.optionalAttrs (static != null) {
    # The command linked in whole needs no library, so it runs where no Nix
    # is. It runs no test as it builds, so a machine that builds it to take
    # it builds the command alone; its tests pass in a derivation of their
    # own (flake.nix), which this names, so it is built before this runs
    # and main is green only once they passed: it is the only build their
    # musl branches get (`staticIsSplit` above holds the two as they
    # are). Those tests drive a command built as `tested`, so
    # the one shipped, built as release, is run here once and must name
    # its acts: the one run any check gives a command as shipped.
    mycelium-needs-no-libraries =
      assert staticIsSplit;
      pkgs.runCommand "mycelium-needs-no-libraries" { nativeBuildInputs = [ pkgs.file ]; } ''
        # Named so the static command's tests are built, and passed, first.
        test -e ${staticTested}
        said=$(file --brief --dereference ${static}/bin/mycelium)
        case $said in
          *"static-pie linked"* | *"statically linked"*) ;;
          *) echo "the static mycelium is linked to libraries: $said"; exit 1 ;;
        esac
        acts=$(${static}/bin/mycelium ssh --acts)
        case $acts in
          *"frame Take"*) ;;
          *) echo "the static mycelium, run, names no take among its acts: $acts"; exit 1 ;;
        esac
        touch $out
      '';
  }
  // pkgs.lib.optionalAttrs (macRustc != null) {
    # The crate type-checked for a Mac, on Linux, before it lands: the
    # library, the command, every test and the benches, for
    # aarch64-apple-darwin, with nothing linked and no test run. No
    # Linux check compiles a line under `cfg(target_os = "macos")` or
    # `cfg(unix)`'s Mac types, so one that didn't compile there landed
    # green: on 9 December 2026 four lines handed a hold's device, an
    # `i32` on a Mac and a `u64` on Linux, to a call that takes the
    # system's own type, and lay in main from the 952nd to the 1017th
    # until a Mac was asked to build it. rustc type-checks for a target
    # whose standard library it is given, so the Mac's own rustc of the
    # same nixpkgs, fetched and never run, lends its library through a
    # sysroot of links beside the host's own, which build scripts and
    # macros are built against. A build script that asks a C compiler
    # for the Mac is handed one that writes an empty file: nothing is
    # linked, so nothing reads it. It says nothing of what a Mac's
    # linker or its tests would: `checks.aarch64-darwin.mycelium`,
    # built on a Mac, still says that, and the gate's yes still says
    # no Mac built it. Where no cache has the Mac's rustc the check
    # cannot be built, and says so as a build that could not start,
    # never as a red of the tree. Like the lint it writes no incremental
    # cache: the same check for Linux took 247 s so, 289 s writing one.
    mycelium-type-checks-for-a-mac =
      let
        sysroot = pkgs.runCommand "mycelium-mac-sysroot" { } ''
          mkdir -p $out/lib/rustlib
          ln -s ${macRustc}/lib/rustlib/aarch64-apple-darwin $out/lib/rustlib/aarch64-apple-darwin
          for each in ${pkgs.rustc.unwrapped}/lib/rustlib/*; do
            name=''${each##*/}
            [ -e "$out/lib/rustlib/$name" ] || ln -s "$each" "$out/lib/rustlib/$name"
          done
          test -d $out/lib/rustlib/aarch64-apple-darwin/lib
        '';
        noCc = pkgs.writeShellScript "no-cc-for-a-mac" ''
          out=
          while [ $# -gt 0 ]; do
            case $1 in
              -o)
                out=$2
                shift
                ;;
              -o*) out=''${1#-o} ;;
              *) ;;
            esac
            shift
          done
          [ -z "$out" ] || : > "$out"
        '';
        noAr = pkgs.writeShellScript "no-ar-for-a-mac" ''
          [ $# -lt 2 ] || : > "$2"
        '';
        forMac = whole.overrideAttrs {
          pname = "mycelium-type-checks-for-a-mac";
          buildPhase = ''
            export CARGO_INCREMENTAL=0
            export RUSTFLAGS="''${RUSTFLAGS:-} --sysroot ${sysroot}"
            export CC_aarch64_apple_darwin=${noCc} AR_aarch64_apple_darwin=${noAr}
            mkdir "$TMPDIR/no-sdk"
            export SDKROOT=$TMPDIR/no-sdk
            if ! cargo check --offline --keep-going --target aarch64-apple-darwin --all-targets; then
              echo "mycelium-type-checks-for-a-mac: the crate does not type-check for a Mac (aarch64-apple-darwin), as cargo's lines above say; a Linux build passes them by, so read each under a Mac's types"
              exit 1
            fi
          '';
          doCheck = false;
          installPhase = "touch $out";
        };
      in
      # Every test is type-checked only where the tests are in its source.
      assert builtins.pathExists "${forMac.src}/tests";
      forMac;
  };
in
checks
// {
  merge-gate-holds =
    assert static == null || staticIsSplit;
    gateHolds (builtins.attrNames checks);
}
