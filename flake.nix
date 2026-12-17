# The index of core.nix: every module, role and piece of hardware it offers,
# by module system, the packages it builds, and what each one is given.
# Modules live in modules/<tool>/, roles in roles/<role>/ and hardware in
# hardware/<model>/, one file per module system: home.nix for home-manager,
# darwin.nix, nixos.nix, or system.nix for one file that is both of the last
# two, and treefmt.nix for how a repository is formatted and linted. A
# module's other files sit beside it. Each module system's modules, roles
# and hardware are listed in a file beside this one, which this reads:
# home-modules.nix, darwin-modules.nix and nixos-modules.nix. What a
# repository built on core calls, `lib`, is read from lib-outputs.nix. To
# see how any file fits, find its path here, in the list of its module
# system or there.
{
  description = "Joel's machines as a library: the modules and roles every machine builds from";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    home-manager = {
      url = "github:nix-community/home-manager";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    nix-darwin = {
      url = "github:nix-darwin/nix-darwin";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # Releases, since both decide whether a machine boots at all.
    lanzaboote = {
      # Past 1.2.0 for protectedSystem, which keeps the booted generation
      # installed so the disk's policy never loses PCR 4, and for loader
      # measurements that survive a boot loader update. Back to a tag once a
      # release carries both.
      url = "github:nix-community/lanzaboote/5bc59941ad05cfa434501ab20770bc6c6e824d4a";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.rust-overlay.follows = "rust-overlay";
      # Only lanzaboote's own CI uses it.
      inputs.pre-commit.follows = "";
    };
    # Rust's standard library for other platforms, so a check can lint a
    # crate as macOS compiles it where no Mac runs (compilesForMacos).
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    disko = {
      url = "github:nix-community/disko/v1.13.0";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    wallpapers.url = "github:Jitsusama/wallpapers.nix";
    # Builds Spotify's client with the theme's colours in it.
    spicetify-nix = {
      url = "github:Gerg-L/spicetify-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    neovim-pi = {
      url = "github:Jitsusama/neovim.pi";
      flake = false;
    };
    # The ErgoDox's firmware: ZSA's QMK, the firmware24 branch its layout was
    # made for, and the two of its submodules a board with an AVR chip builds
    # with, at the commits that branch records for them. The three move
    # together, so they're pinned by commit rather than by branch.
    qmk = {
      url = "github:zsa/qmk_firmware/5456d00fd858d746df47b1f30e456075c6a4ba24";
      flake = false;
    };
    lufa = {
      url = "github:qmk/lufa/549b97320d515bfca2f95c145a67bd13be968faa";
      flake = false;
    };
    printf = {
      url = "github:qmk/printf/c2e3b4e10d281e7f0f694d3ecbd9f320977288cc";
      flake = false;
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      home-manager,
      nix-darwin,
      treefmt-nix,
      lanzaboote,
      rust-overlay,
      disko,
      wallpapers,
      neovim-pi,
      spicetify-nix,
      qmk,
      lufa,
      printf,
    }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-darwin"
      ];
      forEachSystem = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      # Core holds itself to the linters it offers, and to what only it has.
      treefmt =
        pkgs:
        treefmt-nix.lib.evalModule pkgs {
          imports = [
            self.treefmtModules.treefmt
            ./treefmt.nix
          ];
        };

      # The module a file makes once it's given what it takes from here. The
      # key gives it the identity a path import has, so importing it twice
      # counts once and disabledModules can name it.
      moduleFrom = file: given: {
        key = toString file;
        imports = [ (nixpkgs.lib.modules.importApply file given) ];
      };

      # The stick's own system, which installs and repairs a machine.
      stick = nixpkgs.lib.nixosSystem {
        modules = [
          self.nixosModules.guide-stick
          { nixpkgs.hostPlatform = "x86_64-linux"; }
        ];
      };
      # The same, for an Apple silicon Mac.
      appleSiliconStick = nixpkgs.lib.nixosSystem {
        modules = [
          self.nixosModules.guide-stick
          self.nixosModules.guide-stick-apple-silicon
        ];
      };
      # Each stick by the system of the machines it installs.
      sticks = {
        x86_64-linux = stick;
        aarch64-linux = appleSiliconStick;
      };

      # The node that carries the harness mesh between a realm's machines,
      # as this repository holds it under mycelium/, in the shape a flake
      # given as an input has: its folder, and its builds, which say no
      # commit (mycelium/nix/outputs.nix says why).
      mycelium = import ./mycelium/nix/outputs.nix { inherit nixpkgs; };

      # Every check by its name, with the file that gives it, of which the
      # checks are one output and their files, for changed-checks, another.
      gathered = forEachSystem (
        pkgs:
        let
          inherit (treefmt pkgs) config;
        in
        import ./checks.nix {
          inherit
            self
            pkgs
            nixpkgs
            nix-darwin
            rust-overlay
            treefmt-nix
            ;
          formatting = config.build.check self;
          # Core's treefmt settings: each linter as it runs, with the files
          # it's handed, and what no linter is.
          treefmtSettings = config.settings;
          # What core's linters are told to leave unread, apart from what
          # treefmt-nix leaves for every repository: every-pattern-names-a-file
          # holds each to naming a file.
          formatterExcludes =
            let
              inherit (config) settings;
              everyRepository = (treefmt-nix.lib.evalModule pkgs { }).config.settings.excludes;
            in
            nixpkgs.lib.subtractLists everyRepository settings.excludes
            ++ nixpkgs.lib.concatMap (formatter: formatter.excludes or [ ]) (
              builtins.attrValues settings.formatter
            );
        }
      );
    in
    {
      # Each module system's list is a file of its own, since 17 December
      # 2026. Every check reads this file, so a module listed here made every
      # merge gate evaluate every check until a base past it was kept, and 16
      # merges moved it in the 48 hours before. A check reads a list only
      # where what it builds reads that output, so listing a module reaches
      # those checks alone (tools/changed-checks).
      homeModules = import ./home-modules.nix {
        inherit
          self
          moduleFrom
          mycelium
          lufa
          neovim-pi
          printf
          qmk
          spicetify-nix
          wallpapers
          ;
      };
      darwinModules = import ./darwin-modules.nix {
        inherit
          self
          moduleFrom
          mycelium
          home-manager
          ;
      };
      nixosModules = import ./nixos-modules.nix {
        inherit
          self
          moduleFrom
          mycelium
          disko
          home-manager
          lanzaboote
          nixpkgs
          wallpapers
          ;
      };

      # What core.nix builds that a cache can hold apart from any machine: the
      # kernel for any x86-64 machine, the guide that installs and repairs
      # one, the image of the stick it runs on, and the harness whole as a
      # machine with no checkout takes it. A machine builds its own kernel
      # from the same file, for its CPU. The harness says the commit and the
      # time this flake was read at; read from a tree with changes, which is
      # no one commit, it says neither.
      packages.x86_64-linux = {
        guide = nixpkgs.legacyPackages.x86_64-linux.callPackage ./modules/guide/package.nix { };
        harness = self.lib.harnessAt {
          commit = self.rev or null;
          committed = if self ? rev then self.lastModified else null;
        };
        stick = stick.config.system.build.image;
        kernel = import ./modules/kernel/package.nix nixpkgs.legacyPackages.x86_64-linux {
          cpu = null;
          profile = null;
        };
      };

      # The stick for an Apple silicon Mac, which a cache can hold as well.
      packages.aarch64-linux.stick = appleSiliconStick.config.system.build.image;

      # The guide as a Mac runs it, to write a stick and nothing else.
      packages.aarch64-darwin.guide =
        nixpkgs.legacyPackages.aarch64-darwin.callPackage ./modules/guide/package.nix
          { };

      # What a repository built on core calls, each `core.lib.<name>`, in a
      # file of its own since 17 December 2026, when they had brought this
      # one to 9 lines under the 800 a code file may reach. Every check
      # still reads lib-outputs.nix, since the checks' names are read
      # through `self.lib` (mycelium/checks.nix), so a change to it reaches
      # every check as a change here does.
      lib = import ./lib-outputs.nix {
        inherit
          self
          moduleFrom
          mycelium
          nixpkgs
          sticks
          ;
      };

      # How a repository built on core formats and lints itself as core does,
      # imported into the module it gives treefmt-nix.
      treefmtModules = {
        treefmt = ./modules/treefmt/treefmt.nix;
      };

      formatter = forEachSystem (pkgs: (treefmt pkgs).config.build.wrapper);
      # The tools for working on core's own programs, the disk guard and
      # wifid among them, with the toolchain their packages build with, so
      # nothing but Nix has to be installed first. direnv enters it anywhere in
      # the repository (.envrc), or `nix develop` then cargo in a program's
      # directory. It also holds shots-changed, which compares two runs of the
      # desktop test's pictures, changed-checks, which names and builds the
      # checks a change touches, merge-net, whose `needs` says whether a
      # change runs its VM tests before merging, and on Linux run-subtests, which runs some
      # of a VM test's subtests in seconds, and shell-preview, which shows the
      # shell from the working copy in a niri window (docs/testing.md).
      devShells = forEachSystem (pkgs: rec {
        default = pkgs.mkShell {
          # wifid's sign-in window builds against GTK and WebKit, which
          # only Linux has.
          inputsFrom = pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [
            (pkgs.callPackage ./modules/wifid/sign-in/package.nix { })
          ];
          packages = [
            # Ahead of cargo itself, so an agent's whole suite goes to a lent
            # builder (modules/nix-offload/cargo.sh).
            (pkgs.callPackage ./modules/nix-offload/cargo.nix { })
            pkgs.cargo
            # red-here mutates the lines a change touches, so a test that
            # passes with its fix undone is found before review is.
            pkgs.cargo-mutants
            pkgs.clippy
            # The terminal kit's tests read a quoted word back through
            # these three and bash, as its package gives them.
            pkgs.dash
            pkgs.fish
            pkgs.zsh
            # code-health's tests run these three over Terraform, tflint
            # with Google's rules, as the program itself does.
            pkgs.opentofu
            pkgs.rust-analyzer
            pkgs.rustc
            pkgs.rustfmt
            (pkgs.tflint.withPlugins (plugins: [ plugins.tflint-ruleset-google ]))
            pkgs.trivy
            (pkgs.callPackage ./tools/changed-checks/package.nix { })
            (pkgs.callPackage ./tools/merge-net/package.nix { })
            (pkgs.callPackage ./tools/shots-changed/shots-changed.nix { })
          ]
          # The guide's tests check the sticks it writes with sfdisk,
          # fsck.fat and mtools, and its signatures against sbsign's.
          # VM tests boot under QEMU, which they need Linux for.
          ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [
            (pkgs.callPackage ./tools/run-subtests/run-subtests.nix { })
            (pkgs.callPackage ./tools/shell-preview/package.nix { })
          ]
          ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [
            pkgs.dosfstools
            pkgs.mtools
            pkgs.openssl
            pkgs.sbsigntool
            pkgs.util-linux
          ];
          # A guide built here finds its tools as the package's does.
          env = pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux (
            {
              GUIDE_TEST_EFI = "${pkgs.systemd}/lib/systemd/boot/efi";
            }
            // import ./modules/guide/tools.nix { inherit pkgs; }
          );
        };

        # The same, entered in modules/guide (its .envrc), holding on Linux
        # the QEMU the guide's VM tests boot under. It's built with canokey
        # (tests/vm/guide/canokeys.nix), so no cache has it and it takes an
        # hour or more to compile; held here, nix-direnv's root for the
        # shell keeps it, so it's built once for each nixpkgs core pins
        # rather than again whenever the store is collected. Only the shell's
        # first entry after nixpkgs moves waits for it, and a VM test would
        # build it then anyway.
        guide = default.overrideAttrs (old: {
          env =
            old.env
            // pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
              GUIDE_VM_TESTS_QEMU = "${(import ./tests/vm/guide/canokeys.nix { inherit pkgs; }).qemu}";
            };
        });
        # The crate's own shell (mycelium/nix/outputs.nix), which its
        # gate asks cargo in: `nix develop .#mycelium`, from mycelium/.
        mycelium = self.lib.mycelium.devShells.${pkgs.stdenv.hostPlatform.system};
      });

      # The tools other machines run for a checkout: changed-checks, which
      # `nix-offload there --changed` runs from the commit it sends;
      # merge-net, for a machine whose own is older than the checkout's
      # and so refuses `needs --touched` (`nix run .#merge-net -- needs
      # --touched`, the ask a gate's first line names); and some
      # of a VM test's subtests as a build of their own, for
      # `run-subtests --there` to have built where its VM can run:
      # `subtests { check = "vm-..."; words = [ ... ]; }`, on Linux; and the
      # file that gives each check, for changed-checks to tell what a check
      # reads only because checks.nix gathers every folder's. It's no check,
      # so `nix flake check` neither builds it nor warns of it.
      legacyPackages = forEachSystem (
        pkgs:
        {
          changed-checks = pkgs.callPackage ./tools/changed-checks/package.nix { };
          merge-net = pkgs.callPackage ./tools/merge-net/package.nix { };
          checkFiles = gathered.${pkgs.stdenv.hostPlatform.system}.files;
        }
        // pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
          subtests = import ./tools/run-subtests/subtests.nix {
            inherit pkgs;
            checks = self.checks.${pkgs.stdenv.hostPlatform.system};
          };
        }
      );

      checks = builtins.mapAttrs (_: these: these.checks) gathered;
    };
}
