# The index of core.nix: every module, role and piece of hardware it offers,
# by module system, the packages it builds, and what each one is given.
# Modules live in modules/<tool>/, roles in roles/<role>/ and hardware in
# hardware/<model>/, one file per module system: home.nix for home-manager,
# darwin.nix, nixos.nix, or system.nix for one file that is both of the last
# two, and treefmt.nix for how a repository is formatted and linted. A
# module's other files sit beside it. To see how any file fits, find
# its path here. Long because it names every module, role and piece of
# hardware once, so that every connection is found by opening this one
# file; split up, they would have to be found again across several.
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
      homeModules = {
        agents = ./modules/agents/home.nix;
        backlight = ./modules/backlight/home.nix;
        bat = ./modules/bat/home.nix;
        broot = ./modules/broot/home.nix;
        btop = ./modules/btop/home.nix;
        cadence = moduleFrom ./modules/cadence/home.nix { inherit (self.homeModules) quickshell; };
        call-transcripts = moduleFrom ./modules/call-transcripts/home.nix {
          inherit mycelium;
          inherit (self.homeModules) people quickshell;
        };
        call-under-load = ./modules/call-under-load/home.nix;
        camera = ./modules/camera/home.nix;
        cargo = ./modules/cargo/home.nix;
        chrome = ./modules/chrome/home.nix;
        claude = ./modules/claude/home.nix;
        code-health = ./modules/code-health/home.nix;
        collector = ./modules/collector/home.nix;
        curl = ./modules/curl/home.nix;
        delta = ./modules/delta/home.nix;
        dictation = moduleFrom ./modules/dictation/home.nix { inherit (self.homeModules) quickshell; };
        dig = ./modules/dig/home.nix;
        direnv = ./modules/direnv/home.nix;
        disk-account = ./modules/disk-account/home.nix;
        disk-guard = ./modules/disk-guard/home.nix;
        du = ./modules/du/home.nix;
        eero = ./modules/eero/home.nix;
        ergodox = moduleFrom ./modules/ergodox/home.nix { inherit qmk lufa printf; };
        fd = ./modules/fd/home.nix;
        file-link-keys = ./modules/file-link-keys/home.nix;
        find = ./modules/find/home.nix;
        firmware-notice = ./modules/firmware-notice/home.nix;
        fontconfig = ./modules/fontconfig/home.nix;
        fzf = ./modules/fzf/home.nix;
        gcloud-broker = ./modules/gcloud-broker/home.nix;
        gcp-provider = moduleFrom ./modules/gcp-provider/home.nix {
          inherit (self.homeModules) mycelium;
        };
        gh = ./modules/gh/home.nix;
        ghostty = moduleFrom ./modules/ghostty/home.nix { inherit wallpapers; };
        gimp = moduleFrom ./modules/gimp/home.nix { inherit (self.homeModules) niri quickshell; };
        git = ./modules/git/home.nix;
        git-upkeep = ./modules/git-upkeep/home.nix;
        github-broker = ./modules/github-broker/home.nix;
        gnupg = ./modules/gnupg/home.nix;
        google = moduleFrom ./modules/google/home.nix {
          inherit mycelium;
          inherit (self.homeModules) people quickshell;
        };
        gtk = ./modules/gtk/home.nix;
        health = ./modules/health/home.nix;
        home-manager = ./modules/home-manager/home.nix;
        homebrew = ./modules/homebrew/home.nix;
        identity = ./modules/identity/home.nix;
        inkscape = moduleFrom ./modules/inkscape/home.nix {
          inherit (self.homeModules) niri quickshell;
        };
        inlyne = ./modules/inlyne/home.nix;
        jobs-broker = ./modules/jobs-broker/home.nix;
        jq = ./modules/jq/home.nix;
        keys = ./modules/keys/home.nix;
        kitty = moduleFrom ./modules/kitty/home.nix { inherit (self.homeModules) quickshell; };
        lag-watch = ./modules/lag-watch/home.nix;
        libvirt = ./modules/libvirt/home.nix;
        link-keys = ./modules/link-keys/home.nix;
        load-proof = ./modules/load-proof/home.nix;
        local-sites = ./modules/local-sites/home.nix;
        lock-follows = ./modules/lock-follows/home.nix;
        looks = ./modules/looks/home.nix;
        lsd = ./modules/lsd/home.nix;
        machine = ./modules/machine/home.nix;
        margin-cat = moduleFrom ./modules/margin-cat/home.nix {
          inherit (self.homeModules) niri quickshell;
        };
        meaning = ./modules/meaning/home.nix;
        merge-net = ./modules/merge-net/home.nix;
        merge-ready = ./modules/merge-ready/home.nix;
        model-relay = ./modules/model-relay/home.nix;
        mpv = ./modules/mpv/home.nix;
        mycelium = moduleFrom ./modules/mycelium/home.nix {
          inherit mycelium;
          coreMade = self.lastModified or null;
        };
        name-lookups = ./modules/name-lookups/home.nix;
        necromass = moduleFrom ./modules/necromass/home.nix {
          inherit (self.homeModules) omni;
          inherit mycelium;
        };
        neovim = moduleFrom ./modules/neovim/home.nix { inherit neovim-pi; };
        net = ./modules/net/home.nix;
        network-revive = ./modules/network-revive/home.nix;
        night-shift = ./modules/night-shift/home.nix;
        niri = ./modules/niri/home.nix;
        nix-offload = ./modules/nix-offload/home.nix;
        nixfmt = ./modules/nixfmt/home.nix;
        noise-cancelled = ./modules/noise-cancelled/home.nix;
        notices = ./modules/notices/home.nix;
        omni = ./modules/omni/home.nix;
        onepassword = moduleFrom ./modules/onepassword/home.nix { inherit (self.homeModules) passwords; };
        open-quests = moduleFrom ./modules/open-quests/home.nix { inherit mycelium; };
        open-with = ./modules/open-with/home.nix;
        opencode = ./modules/opencode/home.nix;
        openssl = ./modules/openssl/home.nix;
        ostioles = ./modules/ostioles/home.nix;
        pain-points = ./modules/pain-points/home.nix;
        passwords = moduleFrom ./modules/passwords/home.nix { inherit (self.homeModules) quickshell; };
        pi = ./modules/pi/home.nix;
        people = moduleFrom ./modules/people/home.nix { inherit (self.homeModules) quickshell; };
        pi-keys = ./modules/pi-keys/home.nix;
        pi-packages = ./modules/pi-packages/home.nix;
        pineapple = ./modules/pineapple/home.nix;
        pnpm = ./modules/pnpm/home.nix;
        podman = ./modules/podman/home.nix;
        portal = ./modules/portal/home.nix;
        programs = ./modules/programs/home.nix;
        prompt = ./modules/prompt/home.nix;
        qt = ./modules/qt/home.nix;
        quest-backup = ./modules/quest-backup/home.nix;
        quests = ./modules/quests/home.nix;
        quickshell = moduleFrom ./modules/quickshell/home.nix { inherit wallpapers; };
        reader = ./modules/reader/home.nix;
        repos = moduleFrom ./modules/repos/home.nix { inherit mycelium; };
        rests-on-battery = ./modules/rests-on-battery/home.nix;
        rhythm = ./modules/rhythm/home.nix;
        ripgrep = ./modules/ripgrep/home.nix;
        sccache = ./modules/sccache/home.nix;
        screen-text = ./modules/screen-text/home.nix;
        secret-asks = moduleFrom ./modules/secret-asks/home.nix { inherit (self.homeModules) quickshell; };
        secure-enclave-signing = ./modules/secure-enclave-signing/home.nix;
        session-backup = ./modules/session-backup/home.nix;
        sessions-come-back = moduleFrom ./modules/sessions-come-back/home.nix { inherit mycelium; };
        signing = ./modules/signing/home.nix;
        slack = moduleFrom ./modules/slack/home.nix {
          inherit mycelium;
          inherit (self.homeModules) people quickshell;
        };
        sound = ./modules/sound/home.nix;
        spend-watch = ./modules/spend-watch/home.nix;
        spotify = moduleFrom ./modules/spotify/home.nix {
          inherit spicetify-nix;
          inherit (self.homeModules) quickshell;
        };
        ssh-tpm-agent = ./modules/ssh-tpm-agent/home.nix;
        subvolumes = ./modules/subvolumes/home.nix;
        sudo = ./modules/sudo/home.nix;
        swayidle = ./modules/swayidle/home.nix;
        swayimg = moduleFrom ./modules/swayimg/home.nix { inherit (self.homeModules) niri quickshell; };
        system = ./modules/system/home.nix;
        telnet = ./modules/telnet/home.nix;
        theme = ./modules/theme/home.nix;
        to-do = ./modules/to-do/home.nix;
        tpm-signing = ./modules/tpm-signing/home.nix;
        tree = ./modules/tree/home.nix;
        tree-sitter = ./modules/tree-sitter/home.nix;
        trial = ./modules/trial/home.nix;
        tuple = moduleFrom ./modules/tuple/home.nix {
          inherit (self.homeModules) niri people quickshell;
        };
        unlisted = ./modules/unlisted/home.nix;
        vivid = ./modules/vivid/home.nix;
        wezterm = moduleFrom ./modules/wezterm/home.nix { inherit wallpapers; };
        wifid = ./modules/wifid/home.nix;
        windows = ./modules/windows/home.nix;
        yq = ./modules/yq/home.nix;
        yubikey-signing = ./modules/yubikey-signing/home.nix;
        yubikey-spare = ./modules/yubikey-spare/home.nix;
        zathura = ./modules/zathura/home.nix;
        zoom = ./modules/zoom/home.nix;
        zoxide = ./modules/zoxide/home.nix;
        zsh = ./modules/zsh/home.nix;

        base = moduleFrom ./roles/base/home.nix { inherit (self) homeModules; };
        workstation = moduleFrom ./roles/workstation/home.nix { inherit (self) homeModules; };
      };

      darwinModules = {
        disk-guard = ./modules/disk-guard/darwin.nix;
        fonts = ./modules/fonts/system.nix;
        home-manager = moduleFrom ./modules/home-manager/darwin.nix { inherit home-manager; };
        homebrew = ./modules/homebrew/darwin.nix;
        house-report = ./modules/house-report/darwin.nix;
        linux-builder = ./modules/linux-builder/darwin.nix;
        local-name = ./modules/local-name/darwin.nix;
        mycelium = moduleFrom ./modules/mycelium/system.nix { inherit mycelium; };
        # Handed the commit this core is, as the NixOS module of its
        # name is below, for a Mac that imports it to say the same.
        mycelium-built-from = moduleFrom ./modules/mycelium-built-from/darwin.nix {
          commit = self.rev or null;
          floor = self.lastModified or 0;
        };
        mycelium-keeps-up = ./modules/mycelium-keeps-up/darwin.nix;
        macos-defaults = ./modules/macos-defaults/darwin.nix;
        netconsole = ./modules/netconsole/darwin.nix;
        nix-daemon = ./modules/nix-daemon/darwin.nix;
        nixpkgs = ./modules/nixpkgs/system.nix;
        openssh = ./modules/openssh/darwin.nix;
        pi = ./modules/pi/darwin.nix;
        sudo = ./modules/sudo/darwin.nix;
        update-to-main = ./modules/update-to-main/darwin.nix;
        yubikey = ./modules/yubikey/system.nix;
        zsh = ./modules/zsh/system.nix;

        base = moduleFrom ./roles/base/darwin.nix { inherit (self) darwinModules homeModules; };
        workstation = moduleFrom ./roles/workstation/darwin.nix {
          inherit (self) darwinModules homeModules;
        };
        graphical = moduleFrom ./roles/graphical/darwin.nix {
          inherit (self) darwinModules homeModules;
        };
      };

      nixosModules = {
        account-keys = ./modules/account-keys/nixos.nix;
        asahi-audio = ./modules/asahi-audio/nixos.nix;
        asahi-firmware = ./modules/asahi-firmware/nixos.nix;
        asahi-nvram = ./modules/asahi-nvram/nixos.nix;
        backlight = ./modules/backlight/nixos.nix;
        bluetooth = ./modules/bluetooth/nixos.nix;
        bluetooth-again = ./modules/bluetooth-again/nixos.nix;
        bluetooth-disk-prompt = ./modules/bluetooth-disk-prompt/nixos.nix;
        bluetooth-links = ./modules/bluetooth-links/nixos.nix;
        btrfs = ./modules/btrfs/nixos.nix;
        call-transcripts = ./modules/call-transcripts/nixos.nix;
        camera = ./modules/camera/nixos.nix;
        camera-guard = ./modules/camera-guard/nixos.nix;
        cargo = ./modules/cargo/nixos.nix;
        chrome = ./modules/chrome/nixos.nix;
        chrony = ./modules/chrony/nixos.nix;
        console = ./modules/console/nixos.nix;
        coredump = ./modules/coredump/nixos.nix;
        creative-pebble-x-plus = ./modules/creative-pebble-x-plus/nixos.nix;
        dbus = ./modules/dbus/nixos.nix;
        ddcutil = ./modules/ddcutil/nixos.nix;
        desk-facts = ./modules/desk-facts/nixos.nix;
        device-check = ./modules/device-check/nixos.nix;
        dictation = ./modules/dictation/nixos.nix;
        disk-dirtiers = ./modules/disk-dirtiers/nixos.nix;
        disk-guard = ./modules/disk-guard/nixos.nix;
        disk-loss-panic = ./modules/disk-loss-panic/nixos.nix;
        disko = moduleFrom ./modules/disko/nixos.nix { inherit disko; };
        ergodox = ./modules/ergodox/nixos.nix;
        firmware-errors = ./modules/firmware-errors/nixos.nix;
        firmware-settings = ./modules/firmware-settings/nixos.nix;
        fonts = ./modules/fonts/nixos.nix;
        fwupd = ./modules/fwupd/nixos.nix;
        gcp-node = ./modules/gcp-node/nixos.nix;
        gnome-keyring = ./modules/gnome-keyring/nixos.nix;
        gpu = ./modules/gpu/nixos.nix;
        greetd = ./modules/greetd/nixos.nix;
        guide = ./modules/guide/nixos.nix;
        hang-panic = ./modules/hang-panic/nixos.nix;
        hardening = ./modules/hardening/nixos.nix;
        hibernate = ./modules/hibernate/nixos.nix;
        home-manager = moduleFrom ./modules/home-manager/nixos.nix { inherit home-manager; };
        house-report = ./modules/house-report/nixos.nix;
        idevicerestore = ./modules/idevicerestore/nixos.nix;
        idle-sleep = ./modules/idle-sleep/nixos.nix;
        inlyne = ./modules/inlyne/nixos.nix;
        ir-camera = ./modules/ir-camera/nixos.nix;
        kernel = ./modules/kernel/nixos.nix;
        key-counts = ./modules/key-counts/nixos.nix;
        keyboard = ./modules/keyboard/nixos.nix;
        keyd = ./modules/keyd/nixos.nix;
        kmscon = ./modules/kmscon/nixos.nix;
        lag-watch = ./modules/lag-watch/nixos.nix;
        lanzaboote = moduleFrom ./modules/lanzaboote/nixos.nix { inherit lanzaboote; };
        last-seconds = ./modules/last-seconds/nixos.nix;
        libvirt = ./modules/libvirt/nixos.nix;
        lid = ./modules/lid/nixos.nix;
        lid-hinge = ./modules/lid-hinge/nixos.nix;
        linux-id = ./modules/linux-id/nixos.nix;
        litra = ./modules/litra/nixos.nix;
        memory = ./modules/memory/nixos.nix;
        memory-modules = ./modules/memory-modules/nixos.nix;
        mic-mute-light = ./modules/mic-mute-light/nixos.nix;
        mpv = ./modules/mpv/nixos.nix;
        mx-brio = ./modules/mx-brio/nixos.nix;
        mx-brio-seat = ./modules/mx-brio-seat/nixos.nix;
        mycelium = moduleFrom ./modules/mycelium/nixos.nix { inherit mycelium; };
        # Handed the commit this core is, for a machine that imports it
        # to say its system was built from it; none where core is taken
        # by a path or from a tree with changes, which is no one commit.
        mycelium-built-from = moduleFrom ./modules/mycelium-built-from/nixos.nix {
          commit = self.rev or null;
          floor = self.lastModified or 0;
        };
        name-service = ./modules/name-service/nixos.nix;
        sd-switch = ./modules/sd-switch/nixos.nix;
        net = ./modules/net/nixos.nix;
        netconsole = ./modules/netconsole/nixos.nix;
        network-revive = ./modules/network-revive/nixos.nix;
        nftables = ./modules/nftables/nixos.nix;
        niri = ./modules/niri/nixos.nix;
        niri-off-cpu = ./modules/niri-off-cpu/nixos.nix;
        nix-daemon = ./modules/nix-daemon/nixos.nix;
        nix-offload = ./modules/nix-offload/nixos.nix;
        nixpkgs = ./modules/nixpkgs/system.nix;
        onepassword = ./modules/onepassword/nixos.nix;
        open-with = ./modules/open-with/nixos.nix;
        openssh = ./modules/openssh/nixos.nix;
        panel = ./modules/panel/nixos.nix;
        perf = ./modules/perf/nixos.nix;
        pi = ./modules/pi/agent-proxy/nixos.nix;
        pipewire = ./modules/pipewire/nixos.nix;
        plymouth = moduleFrom ./modules/plymouth/nixos.nix { inherit wallpapers; };
        podman = ./modules/podman/nixos.nix;
        power-profiles-daemon = ./modules/power-profiles-daemon/nixos.nix;
        processor-telemetry = ./modules/processor-telemetry/nixos.nix;
        quickshell = ./modules/quickshell/nixos.nix;
        reader = ./modules/reader/nixos.nix;
        shaper = ./modules/shaper/nixos.nix;
        shure-mv7 = ./modules/shure-mv7/nixos.nix;
        slices = moduleFrom ./modules/slices/nixos.nix { inherit mycelium; };
        speakersafetyd = ./modules/speakersafetyd/nixos.nix;
        swayimg = ./modules/swayimg/nixos.nix;
        switch-system = ./modules/switch-system/nixos.nix;
        systemd = ./modules/systemd/nixos.nix;
        systemd-networkd = ./modules/systemd-networkd/nixos.nix;
        tally = ./modules/tally/nixos.nix;
        tcp = ./modules/tcp/nixos.nix;
        touchpad = ./modules/touchpad/nixos.nix;
        tpm = ./modules/tpm/nixos.nix;
        udp = ./modules/udp/nixos.nix;
        unlisted = ./modules/unlisted/nixos.nix;
        update-to-main = ./modules/update-to-main/nixos.nix;
        usb-camera-holders = ./modules/usb-camera-holders/nixos.nix;
        usb-wake = ./modules/usb-wake/nixos.nix;
        v4l2loopback = ./modules/v4l2loopback/nixos.nix;
        wifid = ./modules/wifid/nixos.nix;
        wpa_supplicant = ./modules/wpa_supplicant/nixos.nix;
        yubikey = ./modules/yubikey/nixos.nix;
        zathura = ./modules/zathura/nixos.nix;
        zsh = ./modules/zsh/nixos.nix;

        base = moduleFrom ./roles/base/nixos.nix { inherit (self) nixosModules homeModules; };
        workstation = moduleFrom ./roles/workstation/nixos.nix {
          inherit (self) nixosModules homeModules;
        };
        graphical = moduleFrom ./roles/graphical/nixos.nix {
          inherit (self) nixosModules homeModules;
        };
        laptop = moduleFrom ./roles/laptop/nixos.nix { inherit (self) nixosModules homeModules; };

        # The stick's own system, which installs and repairs a machine.
        guide-stick = moduleFrom ./modules/guide/stick.nix {
          inherit (self) nixosModules;
          inherit nixpkgs;
        };
        guide-stick-apple-silicon = ./modules/guide/stick-apple-silicon.nix;

        apple-macbook-air-m2-a2681 = moduleFrom ./hardware/apple-macbook-air-m2-a2681/nixos.nix {
          inherit (self.nixosModules) bluetooth-disk-prompt hibernate;
        };
        apple-macbook-pro-m4-pro-a3401 = moduleFrom ./hardware/apple-macbook-pro-m4-pro-a3401/nixos.nix {
          inherit (self.nixosModules) bluetooth-disk-prompt hibernate;
        };
        dell-xps-14-da14260 = ./hardware/dell-xps-14-da14260/nixos.nix;
        microsoft-surface-laptop-4-1958 = ./hardware/microsoft-surface-laptop-4-1958/nixos.nix;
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

      # The harness whole as this flake's harness folder and recipe build it,
      # said to be of the commit and the time given. A machine handed a
      # harness's path with a commit and a time asks this of a main it read
      # for itself, and takes the path only where this gives the same one
      # (modules/pi/harness-whole/README.md): the folder and the recipe are
      # then that main's, whatever the one who handed it over holds.
      lib.harnessAt =
        { commit, committed }:
        import ./modules/pi/harness-whole/package.nix {
          pkgs = nixpkgs.legacyPackages.x86_64-linux;
          inherit commit committed;
        };

      # A machine's guide, for its own repository to offer as `nix run
      # .#guide`: the stick's image and the machine's payload built in, so
      # writing its stick on a host needs nothing more than plugging one in.
      lib.guide =
        {
          # The machine's configuration, nixosSystem's config.
          config,
          # Its YubiKeys by the names the person knows them by.
          yubikeys,
          # The account the person signs in with, when it has no greeter
          # to name it.
          account ? null,
          # The system the stick is written from: an x86-64 Linux machine,
          # or a Mac, as aarch64-darwin. The stick and what it installs are
          # the machine's own system either way, so a Mac takes them from a
          # cache or a Linux builder (docs/recovering.md says why not its own).
          host ? "x86_64-linux",
          # Apple's restore images for the stick to carry, each `{ url,
          # hash }` from Apple's list of them, so it can put macOS back on a
          # Mac with Apple silicon (`guide revive`). Each is tens of
          # gigabytes, built where the stick is and written with it.
          appleRestores ? [ ],
        }:
        let
          system = config.nixpkgs.hostPlatform.system;
          linux = nixpkgs.legacyPackages.${system};
          pkgs = nixpkgs.legacyPackages.${host};
          guide = pkgs.callPackage ./modules/guide/package.nix { };
          payload = linux.callPackage ./modules/guide/payload.nix { } {
            inherit config yubikeys account;
          };
          plain = sticks.${system} or (throw "core.nix has no stick for ${system}");
          stick' =
            if appleRestores == [ ] then
              plain
            else
              plain.extendModules {
                modules = [
                  {
                    jitsusama.stick.appleRestores = map (linux.callPackage ./modules/guide/apple-restore.nix
                      { }
                    ) appleRestores;
                  }
                ];
              };
          image = "${stick'.config.system.build.image}/${stick'.config.image.filePath}";
        in
        pkgs.runCommand "guide-${config.networking.hostName}"
          {
            nativeBuildInputs = [ pkgs.makeBinaryWrapper ];
            meta.mainProgram = "guide";
          }
          ''
            makeBinaryWrapper ${pkgs.lib.getExe guide} $out/bin/guide --add-flags "host ${image} --install ${payload}"
          '';

      # The mycelium this repository holds, for core's checks and for a
      # repository built on core, in the shape a flake given as an input
      # has: `"${core.lib.mycelium}/src/main.rs"` is a file of its source,
      # `core.lib.mycelium.packages.${system}.default` its command.
      lib.mycelium = mycelium;

      # That mycelium as the build of this commit of core, for a machine
      # to name for its nodes (`jitsusama.mycelium.nodeFrom`) from a core
      # it pins for them alone: each command says the commit's time and
      # name, which a take reads, and is the very build core's checks ran.
      # Named from the core a machine builds on, its nodes would start
      # again at every pin of core.
      lib.myceliumNamed = mycelium.named {
        revision = self.lastModified;
        commit = self.rev or null;
      };

      # How a repository built on core holds its Rust to clippy as core does:
      # `(core.lib.clippy pkgs).passes { name = ...; package = ...; }` is a
      # check that the package passes, with its lints and core's settings.
      lib.clippy = pkgs: pkgs.callPackage ./modules/clippy/clippy.nix { };

      # How a repository built on core builds pi as a windowed session runs
      # it, with core's windowed patches: `core.lib.windowedPi pkgs` is that
      # pi, built from the pi pkgs gives.
      lib.windowedPi = pkgs: import ./modules/pi/windowed-pi { inherit pkgs; };

      # How a repository built on core gives the machines its provider makes
      # for mycelium the keeper of the keys their sshd lets in:
      # `core.lib.nodeKeys pkgs` is node-keys, built with the pkgs the made
      # machine is, which that machine runs as root before sshd starts
      # (modules/node-keys/src/lib.rs says what it lets in).
      lib.nodeKeys = pkgs: pkgs.callPackage ./modules/node-keys/package.nix { };

      # How a repository built on core puts the image its provider's
      # machines boot in its cloud project: `core.lib.gcpImage pkgs {
      # prefix, landedAs }` is gcp-image, told what every image's name
      # starts with and the field its log names a landed commit by
      # (modules/gcp-image/src/lib.rs says how it sends one).
      lib.gcpImage = pkgs: settings: pkgs.callPackage ./modules/gcp-image/program.nix settings;

      # How it names and publishes that image, given the NixOS `machine`
      # the image is of and the same `prefix`: the image, its `hashes`,
      # its `name` and `publish`, the three as gcp-image's run lines read
      # them (modules/gcp-image/image.nix).
      lib.gcpImagePublished = import ./modules/gcp-image/image.nix;

      # How it starts the node on such a machine: `core.lib.nodeStarts pkgs
      # { mycelium, guards, feeds }` is mycelium-node, which the machine's
      # mycelium account runs, told the mycelium it becomes, the network
      # its node guards by name, or none, and where each feed its lender
      # sends is written (modules/gcp-node/node-starts.nix); and
      # `nodeStartsWrittenIn` is the script it is built from, for a test
      # outside core that runs its text against a mycelium of its own.
      lib.nodeStarts =
        pkgs: settings: import ./modules/gcp-node/node-starts.nix ({ inherit pkgs; } // settings);
      lib.nodeStartsWrittenIn = ./modules/gcp-node/node-starts.sh;

      # When the kit such a machine's node is given says it was made:
      # `core.lib.kitMade [ input ... ]` is the newest date among the
      # locked sources its programs are built from, in seconds, refused
      # where none says a date (modules/gcp-node/kit-made.nix).
      lib.kitMade = sources: import ./modules/gcp-node/kit-made.nix { inherit sources; };

      # How a repository built on core reads what the provider of cloud
      # machines is written to make, to hold it to a table of its own, as
      # a price for each machine type and kind of disk: the files
      # homeModules.gcp-provider's program is built from.
      lib.gcpProviderWrittenIn = [
        ./modules/gcp-provider/provider.sh
        ./modules/gcp-provider/keep.sh
        ./modules/gcp-provider/list.sh
        ./modules/gcp-provider/package.nix
      ];

      # How a repository built on core holds work of its own back while a
      # call is on, as core's units do: `lib.getExe (core.lib.aCallIsOn pkgs)`
      # is a-call-is-on, built with the pkgs the machine is, which exits 0
      # while one is on, 1 while none is and 69 when it can't tell
      # (modules/calls/src/main.rs says what a call is, and what `--here`
      # leaves out).
      lib.aCallIsOn = pkgs: pkgs.callPackage ./modules/calls/package.nix { };

      # How a repository built on core runs git's own clean-up from a unit
      # of its own, on a machine the night's job doesn't fit
      # (homeModules.git-upkeep), as one a provider made:
      # `lib.getExe (core.lib.gitUpkeep pkgs)` is git-upkeep, built with the
      # pkgs the machine is. The command alone comes with it: the unit
      # that runs it gives the bounds the home module gave its own, on
      # its time, its memory and what it runs beside, and names as roots
      # to keep only those where no fenced command can write a clone's
      # config, which git reads, and no root to name inside one of them,
      # which the module refuses and the command doesn't.
      # modules/git-upkeep/README.md says which roots those are.
      lib.gitUpkeep = pkgs: pkgs.callPackage ./modules/git-upkeep/package.nix { };

      # What `pi-carry brings` says of a folder, for a repository built on
      # core whose unit believes that command by the harness's own line and
      # end: the text of the three files that word it. `says` words each
      # line (harness/lib/internal/carry/brings.ts), `ends` names each end
      # (help.ts) and `folder` reads the folder asked of (start-folder.ts).
      # A check there holds the lines its unit believes to these, so core
      # wording one anew fails there rather than keeping every session.
      lib.carryBrings = {
        says = builtins.readFile ./harness/lib/internal/carry/brings.ts;
        ends = builtins.readFile ./harness/lib/internal/carry/help.ts;
        folder = builtins.readFile ./harness/lib/internal/carry/start-folder.ts;
      };

      # The terminal kit's crate, for a repository built on core whose
      # commands take their shape from it: its Rust package lays this folder
      # beside its own crate, whose Cargo.toml names the kit by a path beside
      # it as core's commands do (docs/commands.md). It's the crate's
      # manifest and source alone, a folder of its own in the store, so a
      # package built on it is built again only when the kit changes, not
      # with every commit of core's, and nothing else of core's source is
      # read through it.
      lib.terminalKit = "${nixpkgs.lib.fileset.toSource {
        root = ./modules/terminal-kit;
        fileset = nixpkgs.lib.fileset.unions [
          ./modules/terminal-kit/Cargo.toml
          ./modules/terminal-kit/src
        ];
      }}";

      # How a repository built on core holds its docs to naming only what
      # exists, as core does: `core.lib.docsNameWhatExists pkgs { src = ./.;
      # exempt = [ ... ]; }` is a check that fails on a link or a backticked
      # path from one of its top folders that names nothing.
      lib.docsNameWhatExists = pkgs: pkgs.callPackage ./tests/repository/docs-name-what-exists.nix { };

      # How a repository built on core holds its code comments to naming only
      # what exists, as core does: `core.lib.commentsNameWhatExists pkgs { src
      # = ./.; waiting = [ ... ]; }` is a check that fails on a comment naming
      # a path from one of its top folders that names nothing, but those it
      # waits with, each `file path`, and on a line listed more often than found.
      lib.commentsNameWhatExists = pkgs: pkgs.callPackage ./tests/rules/comments-name-what-exists.nix { };

      # How a repository built on core holds a count ruled a ratchet, as core
      # does: `core.lib.noChangeRaisesAHeldCount pkgs { src = ./.; held = {
      # duplicated-lines = 2075; }; }` is a check that fails on a code-health
      # count above the figure it's held at, and says one fallen under it.
      lib.noChangeRaisesAHeldCount =
        pkgs: pkgs.callPackage ./tests/rules/no-change-raises-a-held-count.nix { };

      # Core's own held figures and the day each was set, `{ held; setOn; }`,
      # for a reader of core's hourly code-health figures to hold core where
      # its no-change-raises-a-held-count check does, refused unless each
      # figure has its day (tests/rules/held-counts-name-their-days.nix).
      lib.heldCounts = import ./tests/rules/held-counts-name-their-days.nix (
        import ./tests/rules/held-counts.nix
      );

      # How a repository built on core holds every folder to saying what it
      # holds, as core does: `core.lib.everyFolderSaysWhatItHolds pkgs { src =
      # ./.; waiting = [ ... ]; }` is a check that fails on a folder with no
      # note, and on a waiting one that has its note or is gone.
      lib.everyFolderSaysWhatItHolds =
        pkgs: pkgs.callPackage ./tests/repository/every-folder-says-what-it-holds.nix { };

      # How a repository built on core holds every long file and crowded folder
      # to saying why, as core does: `core.lib.everyLongFileSaysWhy pkgs { src =
      # ./.; waiting = [ ... ]; }` is a check that fails on a code file past 800
      # lines or a folder of more than 40 entries that doesn't say why it stays
      # whole, and on a waiting one that's split, says why or is gone.
      lib.everyLongFileSaysWhy = pkgs: pkgs.callPackage ./tests/rules/every-long-file-says-why.nix { };

      # How a repository built on core keeps its programs out of Nix strings, as
      # core does: `core.lib.programsLiveInTheirOwnFiles pkgs { src = ./.;
      # waiting = { ... }; }` is a check that fails on a file holding more shell,
      # QML, Python or JavaScript past five lines in its strings than it waits
      # with, and on one holding fewer until its count is lowered.
      lib.programsLiveInTheirOwnFiles =
        pkgs: pkgs.callPackage ./tests/rules/programs-live-in-their-own-files.nix { };

      # How a repository built on core keeps its tests waiting on events, as core
      # does: `core.lib.everyFixedWaitSaysWhy pkgs { src = ./.; waiting = { ... };
      # }` is a check that fails on a test file holding more sleeps that neither
      # poll nor say what passes while they wait than it waits with, and on one
      # holding fewer until its count is lowered.
      lib.everyFixedWaitSaysWhy = pkgs: pkgs.callPackage ./tests/rules/every-fixed-wait-says-why.nix { };

      # How a repository built on core keeps a failed file read from passing as
      # nothing, as core does: `core.lib.everyFailedReadSaysWhy pkgs { src =
      # ./.; waiting = { ... }; }` is a check that fails on a file holding more
      # Rust reads that turn their error into a default without saying why
      # than it waits with, and on one holding fewer until its count is lowered.
      lib.everyFailedReadSaysWhy =
        pkgs: pkgs.callPackage ./tests/rules/every-failed-read-says-why.nix { };

      # How a repository built on core keeps its failing assertions saying what
      # was wrong, as core does: `core.lib.everyAssertSaysWhatWasWrong pkgs { src
      # = ./.; waiting = { ... }; }` is a check that fails on a file holding more
      # Rust `assert!`s or Python non-comparison asserts without a message than
      # it waits with, and on one holding fewer until its count is lowered.
      lib.everyAssertSaysWhatWasWrong =
        pkgs: pkgs.callPackage ./tests/rules/every-assert-says-what-was-wrong.nix { };

      # How a repository built on core keeps a test that can't run from passing,
      # as core does: `core.lib.everyTestRunsOrFails pkgs { src = ./.; waiting =
      # { ... }; }` is a check that fails on a test file holding more skips than
      # it waits with, and on one holding fewer until its count is lowered.
      lib.everyTestRunsOrFails = pkgs: pkgs.callPackage ./tests/rules/every-test-runs-or-fails.nix { };

      # How a repository built on core keeps each lint suppression saying why, as
      # core does: `core.lib.everySuppressionSaysWhy pkgs { src = ./.; waiting =
      # { ... }; }` is a check that fails on a file holding more `# noqa`s, `#
      # type: ignore`s, shellcheck or qmllint disables without a reason than it
      # waits with, and on one holding fewer until its count is lowered.
      lib.everySuppressionSaysWhy =
        pkgs: pkgs.callPackage ./tests/rules/every-suppression-says-why.nix { };

      # How a repository built on core holds its shell scripts to shellcheck's
      # optional checks that find faults, as core does:
      # `core.lib.everyScriptMeetsShellcheckAtItsStrictest pkgs { src = ./.;
      # waiting = { ... }; }` is a check that fails on a script holding more
      # findings than it waits with, and on one holding fewer until its count is
      # lowered.
      lib.everyScriptMeetsShellcheckAtItsStrictest =
        pkgs: pkgs.callPackage ./tests/rules/every-script-meets-shellcheck-at-its-strictest.nix { };

      # How a repository built on core keeps each function in its test code
      # once, as core does: `core.lib.everyTestFunctionLivesOnce pkgs { src =
      # ./.; waiting = { ... }; }` is a check that fails on a test file holding
      # more functions copied from another than it waits with, and on one
      # holding fewer until its count is lowered.
      lib.everyTestFunctionLivesOnce =
        pkgs: pkgs.callPackage ./tests/rules/every-test-function-lives-once.nix { };

      # How a repository built on core keeps each Cargo.lock agreeing with its
      # crates' manifests, as core does: `core.lib.everyLockAgreesWithItsManifests
      # pkgs { src = ./.; waiting = [ ... ]; }` is a check that fails on a lock
      # missing a dependency a manifest gained, or holding one it dropped, and on
      # a waiting lock once it agrees.
      lib.everyLockAgreesWithItsManifests =
        pkgs: pkgs.callPackage ./tests/rules/every-lock-agrees-with-its-manifests.nix { };

      # How a repository built on core keeps each folder's scripts finding what
      # they import when one changes alone, as core does:
      # `core.lib.everyScriptFindsWhatItImports pkgs { src = ...; excludes = ...;
      # mypy = ...; }` is a check that hands the mypy its treefmt runs each
      # folder's scripts alone, and fails on a folder whose scripts mypy fails
      # then.
      lib.everyScriptFindsWhatItImports =
        pkgs: pkgs.callPackage ./tests/rules/every-script-finds-what-it-imports.nix { };

      # How a repository built on core holds its daemons to docs/daemons.md's
      # convention, as core does: `core.lib.daemonsAgree pkgs { src = ./.; home
      # = ...; waiting = { ... }; }` is a check that fails on a daemon the
      # account runs from the repository's crates breaking a point of it it
      # doesn't wait on, and on one waiting on a point it keeps.
      lib.daemonsAgree = pkgs: pkgs.callPackage ./tests/rules/daemons-agree.nix { };

      # How a repository built on core holds its commands to docs/commands.md's
      # convention, as core does: `core.lib.commandsAgree pkgs { src = ./.;
      # commands = { ... }; waiting = { ... }; }` is a check that fails on a
      # command the repository's crates or script wrappers build breaking a
      # point of it it doesn't wait on, and on one waiting on a point it keeps; each command on the
      # terminal kit is given built, to be run for its help. Given `machine = ...;` too, one of the
      # repository's own, each option its units start a command with is held to that help.
      lib.commandsAgree = pkgs: pkgs.callPackage ./tests/rules/commands-agree.nix { };

      # How a repository built on core holds its names to core's glossary:
      # `core.lib.namesSayTheGlossary pkgs { names = ...; otherSenses = ...;
      # waiting = ...; }` is a check that no name says a name the glossary
      # replaces, but those it keeps, each with why.
      lib.namesSayTheGlossary = pkgs: pkgs.callPackage ./tests/repository/names.nix { };

      # How a machine repository holds its modules to being its owner's, so one
      # any machine could use is seen to belong here: `core.lib.everyModuleSaysWhoseItIs
      # pkgs { src = ./.; names = [ ... ]; whose = ...; waiting = { ... }; }` is a
      # check that fails on a module whose opening names nothing of its owner's
      # by the names given, but those it waits with, and on one waiting to say
      # that says, or that's gone.
      lib.everyModuleSaysWhoseItIs =
        pkgs: pkgs.callPackage ./tests/rules/every-module-says-whose-it-is.nix { };

      # How a repository built on core holds itself to reading core by these
      # outputs: `core.lib.coreIsReadByItsOutputs pkgs { src = ./.; inputs = [
      # "core" ]; waiting = { ... }; }` is a check that fails on a file of Nix
      # holding more lines that follow the input with a path into core's source
      # than it waits with, and on one holding fewer until its count is lowered.
      lib.coreIsReadByItsOutputs =
        pkgs: pkgs.callPackage ./tests/rules/core-is-read-by-its-outputs.nix { };

      # How a repository built on core keeps a rule's waiting list as core
      # does, a folder of a file an entry (tests/rules/waiting.nix), which
      # code-health counts where it's named for one of the two rules above:
      # `(core.lib.waitingLists pkgs).points ./every-module-says-whose-it-is-waiting`
      # is the set the rule takes, and `.counts` and `.list` read the other kinds.
      lib.waitingLists = pkgs: import ./tests/rules/waiting.nix { inherit (pkgs) lib; };

      # What VM tests' scripts share, for a repository built on core to give
      # its own: `extraPythonPackages = core.lib.vmHelpers pkgs;` lets a
      # script import vm_helpers, and core's linters read its types.
      lib.vmHelpers = pkgs: python: [ (pkgs.callPackage ./tests/lib/vm-helpers.nix { } python) ];

      # How a repository built on core writes a VM test as a file of pytest
      # tests, as core's are: `core.lib.pytestVmTest pkgs { name = ...; tests =
      # ./tests.py; nodes = { ... }; }` is that test, and
      # tests/lib/pytest-vm-test.nix says what else it takes. The driver's
      # own check of the test's types is left off, as for core's, whose
      # linters hold the tests to them (`treefmtModules`).
      lib.pytestVmTest = pkgs: import ./tests/lib/pytest-vm-test.nix { inherit pkgs; };

      # The least machine of each class, as one module, which core's checks
      # add a module to, for a repository built on core to check its own
      # modules the same way: it calls `nixosSystem` or `darwinSystem` with
      # the bare module and its own, and `core.lib.evaluates pkgs name
      # machine` is a check that the machine evaluates and no module warns.
      # The bare modules are for checks only, never a machine's base.
      lib.bareNixosModule = moduleFrom ./tests/lib/bare-nixos.nix { inherit self; };
      lib.bareDarwinModule = moduleFrom ./tests/lib/bare-darwin.nix { inherit self; };
      lib.evaluates = pkgs: pkgs.callPackage ./tests/lib/evaluates.nix { };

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
