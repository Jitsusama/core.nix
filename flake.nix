# Mycelium's package, its development shell and its one gate: `nix flake
# check` runs every check there is, on Linux and on a Mac that builds
# outside Nix's sandbox (nix/checks.nix says why).
{
  description = "A nimble core for agent networks";

  # The Rust toolchain comes from here, and with it the tables
  # `char::is_alphabetic` asks, which Cargo.toml's notes on its Unicode
  # crates say to check against the places each names whenever this
  # moves.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs =
    { self, nixpkgs }:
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
        (pkgs.pkgsCross.${musl.${pkgs.stdenv.hostPlatform.system}}.callPackage ./nix/package.nix {
          inherit gateTests revision commit;
        }).overrideAttrs
          (old: {
            env = (old.env or { }) // {
              RUSTFLAGS = "-C target-feature=+crt-static";
            };
          });
      # The static command, which runs no test as it builds, as the
      # package a machine takes runs none (nix/package.nix): a machine that
      # takes it builds it, and on 6 December 2026 that build spent ten of
      # its twenty minutes building every crate a second time for the
      # tests and running them, on a tree whose tests the gate had passed.
      # So a build of it says nothing of its tests: a machine takes it at
      # a main the gate said yes to once landed (AGENTS.md), as it takes
      # the package.
      static = pkgs: linkedWhole pkgs false;
      # The static command's tests, in a derivation of their own, which
      # the `mycelium-needs-no-libraries` check asks for beside the command
      # (nix/checks.nix): the only build musl's branches of the tests get.
      # It is built for the target and with the flags the command is, in
      # Cargo.toml's `tested` profile, which builds the tests in minutes
      # where release took 21. It builds no command to ship and holds
      # nothing, only what the tests ask for, and fails unless cargo left
      # its tests in musl's tested folder and none in a release one.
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
      # The time of the commit built from, which a take reads as the build's
      # revision (nix/package.nix). A tree with no commit to time, as a path
      # flake is, says 0, which a take refuses as no revision.
      revision = self.lastModified or 0;
      # The commit built from, which the build says of itself beside its
      # revision (nix/package.nix), or null of a tree that holds changes no
      # commit does, which then says none.
      commit = self.rev or null;
    in
    {
      packages = each (
        pkgs:
        {
          default = pkgs.callPackage ./nix/package.nix { inherit revision commit; };
        }
        // nixpkgs.lib.optionalAttrs (hasStatic pkgs) {
          static = static pkgs;
          static-tested = staticTested pkgs;
        }
      );

      checks = each (
        pkgs:
        import ./nix/checks.nix {
          inherit pkgs;
          package = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
          static = self.packages.${pkgs.stdenv.hostPlatform.system}.static or null;
          staticTested = self.packages.${pkgs.stdenv.hostPlatform.system}.static-tested or null;
          source = ./.;
          # The Mac's own rustc of the same nixpkgs, for the standard
          # library it carries, which a Linux type-checks the crate
          # against (nix/checks.nix): fetched from a cache, never built
          # and never run there. None on a Mac, which builds the crate.
          macRustc =
            if pkgs.stdenv.hostPlatform.isLinux then
              nixpkgs.legacyPackages.aarch64-darwin.rustc.unwrapped
            else
              null;
        }
      );

      devShells = each (pkgs: {
        default = pkgs.mkShell {
          # The package as its check builds it, since the package runs no tests
          # and so would bring none of what they need, Nix's git among them.
          inputsFrom = [
            (self.packages.${pkgs.stdenv.hostPlatform.system}.default.override { gateTests = true; })
          ];
          packages = [
            # Ahead of cargo itself, so an agent's whole suite goes to a lent
            # builder (nix/cargo-for-agents.sh).
            (pkgs.callPackage ./nix/cargo-for-agents.nix { })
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
        };
      });

      formatter = each (pkgs: pkgs.nixfmt);
    };
}
