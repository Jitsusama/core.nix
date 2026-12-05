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
      # system, there is none. Its tests run as it builds, since it is the
      # only build musl's branches of them get and core.nix never takes it,
      # so nothing fetches it in place of building it. The command is built
      # as release and its tests in Cargo.toml's `tested` profile, which
      # builds them in minutes where release took 21, and it fails unless
      # cargo left its tests in the tested folder.
      musl = {
        x86_64-linux = "musl64";
        aarch64-linux = "aarch64-multiplatform-musl";
      };
      static =
        pkgs:
        (pkgs.pkgsCross.${musl.${pkgs.stdenv.hostPlatform.system}}.callPackage ./nix/package.nix {
          gateTests = true;
          inherit revision;
        }).overrideAttrs
          (old: {
            cargoCheckType = "tested";
            postCheck = ''
              quick=0
              for built in target/*/tested/deps/mycelium-*; do
                if [ -e "$built" ]; then quick=1; fi
              done
              if [ "$quick" = 0 ]; then
                echo "no test of the static mycelium's was left in a tested folder"
                exit 1
              fi
            '';
            env = (old.env or { }) // {
              RUSTFLAGS = "-C target-feature=+crt-static";
            };
          });
      hasStatic = pkgs: musl ? ${pkgs.stdenv.hostPlatform.system};
      # The time of the commit built from, which a take reads as the build's
      # revision (nix/package.nix). A tree with no commit to time, as a path
      # flake is, says 0, which a take refuses as no revision.
      revision = self.lastModified or 0;
    in
    {
      packages = each (
        pkgs:
        {
          default = pkgs.callPackage ./nix/package.nix { inherit revision; };
        }
        // nixpkgs.lib.optionalAttrs (hasStatic pkgs) { static = static pkgs; }
      );

      checks = each (
        pkgs:
        import ./nix/checks.nix {
          inherit pkgs;
          package = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
          static = self.packages.${pkgs.stdenv.hostPlatform.system}.static or null;
          source = ./.;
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
