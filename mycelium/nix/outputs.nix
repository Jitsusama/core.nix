# Mycelium in the shape a flake given as an input has: its folder, its
# packages, its checks and its development shell, as the flake at the
# repository's root hands them out. The one place the crate's builds
# are said, so the command a machine is given, the build a node is
# named and the gate's checks are built alike.
#
# The crate's build says no commit: the time and name of a commit of
# the whole repository move at every commit, whatever it touched, and
# written into the build they would have the crate built again, and
# every check over it, for a change that reaches none of it. So the
# flake's own command, and every check's, is the build as it is, and a
# build a machine names for its nodes (`named`) is that build copied,
# with the commit's time and name written beside it where a take reads
# them (src/take/floored.rs, src/take/stood.rs).
{ nixpkgs }:
let
  systems = [
    "x86_64-linux"
    "aarch64-linux"
    "aarch64-darwin"
  ];
  each = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
  # The command linked in whole against musl, so it runs on a Linux machine
  # with no Nix, such as a provider's sandbox. Where no musl is named for a
  # system, there is none.
  musl = {
    x86_64-linux = "musl64";
    aarch64-linux = "aarch64-multiplatform-musl";
  };
  # The package built for musl and linked in whole, its tests run as
  # it builds or not as `gateTests` says: the one place the target and
  # the flags are said, so the command and its tests are built alike.
  linkedWhole =
    pkgs: gateTests:
    (pkgs.pkgsCross.${musl.${pkgs.stdenv.hostPlatform.system}}.callPackage ./package.nix {
      inherit gateTests;
    }).overrideAttrs
      (old: {
        env = (old.env or { }) // {
          RUSTFLAGS = "-C target-feature=+crt-static";
        };
      });
  # The static command, which runs no test as it builds, as the
  # package a machine takes runs none (package.nix): a machine that
  # takes it builds it, and on 6 December 2026 that build spent ten of
  # its twenty minutes building every crate a second time for the
  # tests and running them, on a tree whose tests the gate had passed.
  # So a build of it says nothing of its tests: a machine takes it at
  # a main the gate said yes to once landed (AGENTS.md), as it takes
  # the package.
  static = pkgs: linkedWhole pkgs false;
  # The static command's tests, in a derivation of their own, which
  # the `mycelium-needs-no-libraries` check asks for beside the command
  # (checks.nix): the only build musl's branches of the tests get.
  # It is built for the target and with the flags the command is, in
  # Cargo.toml's `tested` profile, which leaves out release's link-time
  # optimisation (Cargo.toml says what that cost the tests' build). It
  # builds no command to ship and holds nothing, only what the tests
  # ask for, and fails unless cargo left its tests in musl's tested
  # folder and none in a release one.
  staticTested =
    pkgs:
    let
      tested = linkedWhole pkgs true;
      target = tested.stdenv.hostPlatform.rust.rustcTargetSpec;
    in
    tested.overrideAttrs (old: {
      pname = "mycelium-static-tests-pass";
      cargoCheckType = "tested";
      dontBuild = true;
      postCheck = ''
        quick=0
        for built in target/${target}/tested/deps/mycelium-*; do
          if [ -e "$built" ]; then quick=1; fi
        done
        if [ "$quick" = 0 ]; then
          echo "no test of the static mycelium's was left in ${target}'s tested folder"
          exit 1
        fi
        for built in target/*/release/deps/mycelium-*; do
          if [ -e "$built" ]; then
            echo "the static mycelium's tests were built for release, which nothing here asks for"
            exit 1
          fi
        done
      '';
      installPhase = ''
        touch $out
      '';
      meta = removeAttrs old.meta [ "mainProgram" ] // {
        description = "The static mycelium's tests, passed: it holds no command";
      };
    });
  hasStatic = pkgs: musl ? ${pkgs.stdenv.hostPlatform.system};
  # The crate's folder alone, copied apart from the repository it sits
  # in, so what reads the tree moves only with what is under it.
  source = builtins.path {
    path = ../.;
    name = "mycelium";
  };
  packages = each (
    pkgs:
    {
      default = pkgs.callPackage ./package.nix { };
    }
    // nixpkgs.lib.optionalAttrs (hasStatic pkgs) {
      static = static pkgs;
      static-tested = staticTested pkgs;
    }
  );
  # A build saying the commit it is named at: the build itself,
  # copied whole, with the commit's time in whole seconds and, where
  # the tree had one, its name in full, each a line of its own file.
  # Copied and never built again, so the command a named node runs is
  # byte for byte the one the checks ran.
  saying =
    pkgs:
    { revision, commit }:
    built:
    pkgs.runCommandLocal built.name { inherit (built) pname version meta; } ''
      cp -r ${built} $out
      chmod -R u+w $out
      mkdir -p $out/share/mycelium
      echo ${toString revision} > $out/share/mycelium/revision
      ${nixpkgs.lib.optionalString (commit != null) "echo ${commit} > $out/share/mycelium/commit"}
    '';
  checks = each (
    pkgs:
    import ./checks.nix {
      inherit pkgs source;
      tree = ../.;
      package = packages.${pkgs.stdenv.hostPlatform.system}.default;
      static = packages.${pkgs.stdenv.hostPlatform.system}.static or null;
      staticTested = packages.${pkgs.stdenv.hostPlatform.system}.static-tested or null;
      # The Mac's own rustc of the same nixpkgs, for the standard
      # library it carries, which a Linux type-checks the crate
      # against (checks.nix): fetched from a cache, never built
      # and never run there. None on a Mac, which builds the crate.
      macRustc =
        if pkgs.stdenv.hostPlatform.isLinux then
          nixpkgs.legacyPackages.aarch64-darwin.rustc.unwrapped
        else
          null;
    }
  );
in
{
  inherit packages checks;
  outPath = source;

  # The command as the oldest holder a node carries was built
  # (older.nix), for the one check that runs such a holder under this
  # tree's node. No package of the flake's: nothing takes it but that
  # check, on the Linux it runs on.
  older = nixpkgs.lib.genAttrs [ "x86_64-linux" ] (
    system:
    import ./older.nix {
      pkgs = nixpkgs.legacyPackages.${system};
      package = packages.${system}.default;
    }
  );

  # This mycelium as a machine names it for its nodes, the build of
  # one commit: the same folder, the commit's time and name as a flake
  # given as an input says them (`lastModified`, `rev`), and each
  # command a machine takes saying both. `revision` is that time; a
  # take refuses a build that says none. `commit` is null of a tree no
  # commit holds whole.
  named =
    {
      revision,
      commit ? null,
    }:
    {
      outPath = source;
      lastModified = revision;
      packages = each (
        pkgs:
        builtins.mapAttrs (_: saying pkgs { inherit revision commit; }) (
          removeAttrs packages.${pkgs.stdenv.hostPlatform.system} [ "static-tested" ]
        )
      );
    }
    // nixpkgs.lib.optionalAttrs (commit != null) { rev = commit; };

  devShells = each (
    pkgs:
    pkgs.mkShell {
      # The package as its check builds it, since the package runs no tests
      # and so would bring none of what they need, Nix's git among them.
      inputsFrom = [
        (packages.${pkgs.stdenv.hostPlatform.system}.default.override { gateTests = true; })
      ];
      packages = [
        # Ahead of cargo itself, so an agent's whole suite goes to a lent
        # builder (cargo-for-agents.sh).
        (pkgs.callPackage ./cargo-for-agents.nix { })
        # Clippy as main's check asks it, by the check's own program
        # (checks.nix), so a tree linted here is asked what that check
        # asks and no copy of its flags is kept elsewhere:
        # `lints-as-mycelium-passes-clippy`, what it is handed going
        # to cargo. `merge-net ready` runs it on a merge's tree.
        checks.${pkgs.stdenv.hostPlatform.system}.mycelium-passes-clippy.lints
        pkgs.clippy
        pkgs.deadnix
        pkgs.nixfmt
        pkgs.rumdl
        pkgs.rust-analyzer
        pkgs.rustfmt
        pkgs.shellcheck
        pkgs.statix
        pkgs.taplo
      ];
    }
  );
}
