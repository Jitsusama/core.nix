# The machine's disk guard: the daemon that owns what lies outside every
# home. It collects Nix's garbage once something lets it go, oldest first;
# expires generations, never one that runs, boots
# or has a boot entry; links the store's identical files weekly in a spare
# moment; and takes old cores, the build directories Nix left and root's
# caches. Each account's guard asks it to collect when they share a
# filesystem, and to vouch for processes the account can't read.
# README.md beside this says how it decides.
#
# jitsusama.disk-guard.settings is the guard's own config, declared and
# rendered in system.nix. Each source core gives is a default, replaced whole
# by a machine's own, or dropped by setting it null.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  package = pkgs.callPackage ./package.nix { };
  inherit (config.jitsusama.disk-guard) configFile;
  # The same folder in each ordinary account's home, for a class of the
  # disk's account that every such account holds a part of.
  homes = lib.mapAttrsToList (_: user: user.home) (
    lib.filterAttrs (_: user: user.isNormalUser) config.users.users
  );
  # The file behind cargo's own filesystem, where the machine gives its
  # builds one (modules/cargo).
  cargoImage = config.jitsusama.cargo.builds.image or null;
  # Where a night's balance keeps its word of a disk it left short of
  # room in no chunk, on a machine that balances one (modules/disko).
  chunksShort = config.jitsusama.disk.chunksShort or null;
  inHomes = folders: lib.concatMap (home: map (folder: "${home}/${folder}") folders) homes;
  # A class of what homes hold, on a machine that has a home to hold it.
  inHome = class: lib.mkIf (homes != [ ]) (lib.mkDefault class);
  # Whether a home's folders are named one by one: only where the
  # machine has one ordinary account, whose names are then its own to
  # read. The count's names are any account's to read, a home is closed
  # to the others, and two homes' folders of one name would be one item.
  named = builtins.length homes == 1;
  podman = config.virtualisation.podman;

  # Nix's collector takes other programs' temporary roots on a
  # socket, a thread a client, and a client that left before its thread
  # was registered left a stale entry: the next given the same descriptor
  # ended the collector with std::terminate. On 11 November that aborted
  # the guard's deletes at 06:16 and 11:54, each freeing nothing. So the
  # guard's own Nix carries upstream's two fixes (NixOS/nix#16569 and
  # #15963), and the machine's Nix stays as it is, so nothing else is
  # built again. They apply unchanged to 2.34 and 2.35, neither of which
  # holds them; any other version goes unpatched, so
  # disk-guard-nix-collects-beside-leaving-clients fails until they're
  # carried to it or upstream has them, rather than a bump quietly
  # dropping them.
  patchedVersions = [
    "2.34"
    "2.35"
  ];
  nix =
    let
      machine = config.nix.package;
    in
    if
      machine ? appendPatches && builtins.elem (lib.versions.majorMinor machine.version) patchedVersions
    then
      machine.appendPatches [
        ./nix-gc-roots-client-leaves.patch
        ./nix-gc-roots-client-interrupted.patch
      ]
    else
      machine;
in
{
  imports = [ ./system.nix ];

  config = {
    jitsusama.disk-guard.settings = {
      status_file = lib.mkDefault true;
      boot = lib.mkDefault config.boot.loader.efi.efiSysMountPoint;
      nix.bin = lib.mkDefault (lib.getExe' nix "nix");
      # Where each account's calls-heard (modules/calls, which
      # modules/shaper starts) keeps whether a call is on, which holds
      # the guard's passes, listings, collections, measures and walks
      # for its marks off as a writers' hold does. Where nothing keeps
      # the file nothing is held.
      calls_heard = lib.mkDefault "/run/user";
      dedupe.systemd_run = lib.mkDefault (lib.getExe' config.systemd.package "systemd-run");
      # A day of garbage stays while the disk is healthy, within the guard's
      # budget, so a switch the next morning finds what the last one fetched:
      # on 7 November the reader's 329 crate tarballs, collected between two
      # switches, cost the second most of 13 minutes to fetch again.
      garbage.keep = lib.mkDefault "1d";
      # What a Btrfs disk's account is divided by wherever the guard
      # runs. A machine adds its own classes beside these, nearer roots
      # winning, so what it names comes out of the rest of home or of
      # the system. A root that isn't there marks nothing. A machine
      # that wants no nightly count sets `account.classes` to
      # `lib.mkForce { }`.
      # The classes in a home are what an account working with agents
      # fills it with, each named so its bytes read apart: on 9 December
      # a 1 TB disk stood past its owner's line with 600 work trees and
      # every quest's scratch inside one figure for the home. `each`
      # names every folder straight in a root, so a tree, a quest or a
      # program's cache that grows is said by its name, on a machine
      # of one ordinary account: with more, each class is counted whole,
      # since `each` gives every account the names. A machine that keeps
      # one of these folders elsewhere, or has named it as a class of
      # its own, replaces the class here by its name or sets it to null:
      # of two classes on one root one would count nothing, so the
      # guard refuses the pair at build. It refuses a `/` in a class's
      # name, its `made_by` or its `for` too: the disk daemon tells no
      # path, so a page would be told such a word as nothing. Four say
      # which part of the disk they are (`part`), for a reader that
      # knows none of these paths and sums the classes by that word.
      account.classes = {
        "agents' work trees" = inHome {
          roots = inHomes [ ".local/state/pi/agentic-harness.pi/work/trees" ];
          each = named;
          part = "trees";
          made_by = "agents' sessions, one for a piece of work";
          for = "a checkout a session works in, and what it built there";
        };
        "quests' scratch" = inHome {
          roots = inHomes [ ".cache/pi/agentic-harness.pi/quest-workspace" ];
          each = named;
          part = "scratch";
          made_by = "agents' hyphae";
          for = "a hypha's clones, builds and temporary files, removed when it ends";
        };
        "agents' packages" = inHome {
          roots = inHomes [ ".local/share/pi-packages" ];
          each = named;
          made_by = "pi-packages";
          for = "what the agents run, by the host it was fetched from, and the stores it installs from";
        };
        # What pi keeps in its state folder, which read as the rest of
        # home: on 10 December about 47 GiB of the 91 that no class named
        # lay there. Each of the five largest is a class, since each has
        # its own keeper and its own bound, and the folder itself is
        # one more, folder by folder, so what grows there next is said
        # by its name, as a copy a move left beside its folder is.
        "pi's tool results" = inHome {
          roots = inHomes [ ".local/state/pi/agentic-harness.pi/tool-results" ];
          made_by = "pi's sessions";
          for = "what a tool answered at length, kept for the conversation that asked";
        };
        "pi's hosted conversations" = inHome {
          roots = inHomes [ ".local/state/pi/agentic-harness.pi/host-engine" ];
          made_by = "pi's host, a store for each conversation it holds";
          for = "what a hosted conversation is resumed from";
        };
        "pi's review rounds" = inHome {
          roots = inHomes [ ".local/state/pi/agentic-harness.pi/review" ];
          made_by = "pi's reviews";
          for = "what each reviewer of a round said, which pi sweeps after a week";
        };
        "pi's compiled code" = inHome {
          roots = inHomes [ ".local/state/pi/agentic-harness.pi/node-compile-cache" ];
          made_by = "node, as pi starts";
          for = "pi's code compiled for each version run, made again at a start";
        };
        "pi's mesh records" = inHome {
          roots = inHomes [ ".local/state/pi/agentic-harness.pi/mesh-workflow" ];
          made_by = "pi's mesh";
          for = "the mesh's own records, which pi sweeps after a week";
        };
        "pi's other state" = inHome {
          roots = inHomes [ ".local/state/pi/agentic-harness.pi" ];
          each = named;
          made_by = "pi's extensions, each in a folder of its name";
          for = "what pi keeps between sessions that no class above names";
        };
        # Where programs keep what they must not lose and what they
        # can't make again, by the folder each keeps it in: a program
        # that begins to grow is said by its name with no class added.
        # The names are which programs an account runs, for any account
        # to read, as its caches' are.
        "programs' state" = inHome {
          roots = inHomes [ ".local/state" ];
          each = named;
          made_by = "each program, in a folder of its name";
          for = "what a program keeps between its runs";
        };
        "programs' data" = inHome {
          roots = inHomes [ ".local/share" ];
          each = named;
          made_by = "each program, in a folder of its name";
          for = "what a program was given or fetched to work with";
        };
        # Where rustup and perf keep theirs unless told otherwise. What
        # an account lays out for itself, as its backups, is its
        # machine's to declare beside these, and to name or not.
        "toolchains" = inHome {
          roots = inHomes [
            ".rustup"
            ".debug"
          ];
          made_by = "rustup and perf";
          for = "the compilers a build asked for, and what a profile was read against";
        };
        # pi's own folder of logs alone: what else keeps a record of an
        # agent's run keeps it elsewhere, in whichever class holds that.
        # Whole, not log by log: its folders are named for where each
        # session worked, hundreds of them. On 10 December its 2,101
        # files' sizes summed to 51 GiB, and whatever they took of the
        # disk was read as the rest of home.
        "pi's session logs" = inHome {
          roots = inHomes [ ".pi/agent/sessions" ];
          part = "logs";
          made_by = "pi, a log for each session opened in it";
          for = "what each session said and did, to resume it, mine it and count what it spent";
        };
        "caches" = inHome {
          roots = inHomes [ ".cache" ];
          each = named;
          made_by = "each program, in a folder of its name";
          for = "what a program can fetch or make again";
        };
        "checkouts" = inHome {
          roots = inHomes [ "src" ];
          each = named;
          made_by = "the accounts";
          for = "checkouts of the repositories an account works on";
        };
        "call transcriber's models" = inHome {
          roots = inHomes [ ".cache/call-transcripts" ];
          made_by = "the call transcriber";
          for = "the models it compiled, for hearing a call and for summing it up";
        };
        "package stores" = inHome {
          roots = inHomes [
            "go/pkg/mod"
            ".npm/_cacache"
            ".local/share/pnpm/store"
          ];
          made_by = "go, npm and pnpm";
          for = "every version of a package a build fetched, kept for the next build";
        };
        # One file on the system's disk, which stood first among what
        # nothing named.
        "cargo's builds" = lib.mkIf (cargoImage != null) (
          lib.mkDefault {
            roots = [ cargoImage ];
            made_by = "cargo, on the filesystem the machine gives its builds";
            for = "every workspace's intermediates, which the guard clears by use";
          }
        );
        "accounts' containers" = inHome {
          roots = inHomes [ ".local/share/containers" ];
          made_by = "an account's container engine";
          for = "the accounts' images, layers and volumes";
        };
        "Nix store" = lib.mkDefault {
          roots = [ "/nix" ];
          part = "store";
          made_by = "Nix";
          for = "every program, build and generation the machine holds";
        };
        "logs and journal" = lib.mkDefault {
          roots = [ "/var/log" ];
          made_by = "systemd's journal and the programs that log beside it";
          for = "what happened, kept to read after";
        };
        "containers" = lib.mkDefault {
          roots = [ "/var/lib/containers" ];
          made_by = "the machine's container engine";
          for = "root's images, layers and volumes";
        };
        "rest of home" = lib.mkDefault {
          roots = [ "/home" ];
          made_by = "the accounts";
          for = "everything in a home that no other class names";
        };
        "rest of system" = lib.mkDefault {
          roots = [ "/" ];
          made_by = "the machine";
          for = "what's kept outside the store and the homes";
        };
      };
      # A night's balance that ends with the disk short of room in no
      # chunk keeps a word of it, which the account of that disk says:
      # such a disk fails writes as full while `df` shows room, so
      # nothing else a reader of the account sees tells it. The guard
      # does nothing for it.
      account.chunks_short = lib.mkIf (chunksShort != null) (
        lib.mkDefault { inherit (chunksShort) file of; }
      );
      # What the Nix store's roots are sorted into, by each root link's
      # own path, so the account says what keeps the store: on 10
      # December a workstation's store held 130 GB and nothing said
      # that a tool's cache alone kept 18 GB of it. Read once where a
      # night's count is over, so a machine with no classes reads none.
      # A root no kind names is said by its own link. A machine adds its
      # own kinds beside these, and sets `account.store.holders` to
      # `lib.mkForce { }` to read no store. A kind bound to a place is
      # asked before one that names a link `anywhere`. A kind's name,
      # `made_by` and `for` hold no `/`, as a class's hold none.
      account.store.holders = lib.mapAttrs (_: lib.mkDefault) {
        "the system running and booted" = {
          links = [ "^(/run|/nix/var/nix/gcroots)/(current|booted)-system$" ];
          made_by = "a switch, and the boot";
          for = "the system that runs now and the one booted from";
        };
        "the system's generations" = {
          links = [ "^/nix/var/nix/profiles/system(-[0-9]+-link)?$" ];
          made_by = "each switch";
          for = "systems to boot back into";
        };
        "the system's other profiles" = {
          links = [ "^/nix/var/nix/profiles/system-profiles/" ];
          made_by = "a switch into a named profile";
          for = "systems kept under a name of their own";
        };
        "the machine's default profile" = {
          links = [ "^/nix/var/nix/profiles/default(-[0-9]+-link)?$" ];
          made_by = "root's `nix profile` and `nix-env`";
          for = "programs installed for every account by hand";
        };
        "homes now active" = {
          links = [ "/home-manager/gcroots/" ];
          made_by = "home-manager, as a home is activated";
          for = "each account's home as it stands";
        };
        "homes' generations" = {
          links = [ "/profiles/home-manager(-[0-9]+-link)?$" ];
          made_by = "home-manager, at each activation";
          for = "homes to go back to";
        };
        "accounts' profiles and channels" = {
          links = [ "/profiles/(per-user/[^/]+/)?(profile|channels)(-[0-9]+-link)?$" ];
          made_by = "an account's `nix profile`, `nix-env` and `nix-channel`";
          for = "programs an account installed by hand, and its channels";
        };
        "shells direnv keeps" = {
          links = [ "/\\.direnv/" ];
          anywhere = true;
          made_by = "direnv, on entering a folder with a flake";
          for = "that folder's shell, so it opens at once";
        };
        "build results" = {
          links = [ "/result(-[^/]+)?$" ];
          anywhere = true;
          made_by = "a build that left a result link";
          for = "what was built, until its link is removed";
        };
      };
      sources = {
        coredumps = lib.mkDefault {
          kind = "coredumps";
          path = "/var/lib/systemd/coredump";
        };
        nix-builds = lib.mkDefault {
          kind = "nix-builds";
          path = config.nix.settings.build-dir or "/nix/var/nix/builds";
        };
        nix = lib.mkDefault {
          kind = "cache";
          path = "/root/.cache/nix";
          rank = 20;
        };
        tmp = lib.mkDefault {
          kind = "temp";
          path = "/tmp";
        };
        var-tmp = lib.mkDefault {
          kind = "temp";
          path = "/var/tmp";
        };
        podman = lib.mkIf podman.enable (
          lib.mkDefault {
            kind = "podman";
            command = lib.getExe podman.package;
            path = "/var/lib/containers/storage";
          }
        );
      };
    };

    environment.systemPackages = [ package ];
    environment.etc."disk-guard/config.json".source = configFile;

    # An account's guard hears opens through a fanotify group for each Btrfs
    # subvolume it marks under, and keeps to half the groups the account may
    # hold. Work trees and quests' scratch folders can each be a subvolume,
    # and the kernel's default of 128 would leave it 64, short of a machine
    # with a few hundred of them: scratch claims within half the guard's
    # groups, so 2,048 leaves it 512 ids beside the builds'. A group costs a
    # descriptor and a queue that holds only what it hasn't read.
    boot.kernel.sysctl."fs.fanotify.max_user_groups" = lib.mkDefault 2048;

    # The machine's chores yield to what Joel uses, as the account's guard
    # does in its own background.slice. In system.slice the guard had the
    # weight of every account together, and used 6,554 CPU-s in 17 h against
    # niri's 1,743, a tenth of a core. At the builds' weight, with every other
    # slice busy, it still keeps about 0.7 of a core of sixteen, so a disk
    # filling under a build is still caught; its passes wait only while what
    # Joel runs wants the CPU.
    systemd.slices.background.sliceConfig.CPUWeight = 10;

    systemd.services.disk-guard = {
      description = "Keeps the machine's disks from filling";
      wantedBy = [ "multi-user.target" ];
      serviceConfig = {
        ExecStart = "${lib.getExe package} system --config ${configFile}";
        Slice = "background.slice";
        # A stop goes to the guard alone, which ends its commands with SIGKILL
        # (src/commands.rs); sent to the whole unit, it made Nix abort in a
        # delete and dump core. What's left once the guard exits is killed.
        KillMode = "mixed";
        # A stop the guard can't take mid-walk is killed after 5 s, not the
        # default 90, so a switch restarting it holds nothing else for long:
        # the account's guard held the shell's start for 91 s on 10
        # November. What it learns is saved as it goes, but for the sizes
        # learned since they were last kept, at a whole survey an hour or
        # more after the keeping before (`KEEP_EVERY` in src/sizes.rs),
        # which the next guard walks again.
        TimeoutStopSec = "5s";
        # The socket every account's guard asks, and the status file
        # `disk-guard status` reads, both open to every account. It's kept
        # while the guard is down, so its last status, heartbeat and all,
        # says the guard stopped rather than vanishing; the guard replaces
        # the socket left behind as it starts.
        RuntimeDirectory = "disk-guard";
        RuntimeDirectoryMode = "0755";
        RuntimeDirectoryPreserve = "yes";
        # Any account may pass through to the journal, which it reads beside
        # its own guard's, but not list the folder: the guard saves every
        # other file there as root's alone.
        StateDirectory = "disk-guard";
        StateDirectoryMode = "0711";
        # The guard holds 35 MiB itself, but root's Nix lists and describes
        # the dead paths in this cgroup: on a workstation's store of 100,000
        # paths the listing held about 400 MiB, and under a 256 MiB high mark
        # it swapped and crawled for minutes where it takes one. The high
        # mark leaves it that room twice over, and still reclaims the page
        # cache the walks fill. A command that overruns the ceiling is killed
        # and journaled, never the guard.
        MemoryHigh = "1G";
        MemoryMax = "2G";
        OOMPolicy = "continue";
        Restart = "on-failure";
        RestartSec = "30s";

        # Nothing that changes what the guard sees: it judges processes in
        # every home, takes leftovers in the real /tmp and runs root's Nix,
        # which remounts the store to write it. What it never needs goes.
        ProtectSystem = "full";
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectKernelLogs = true;
        ProtectClock = true;
        # ProtectClock lets the unit open only the clock's devices, so the
        # NVMe controllers are let in too, read alone, to ask each disk's
        # health log.
        DeviceAllow = [ "char-nvme r" ];
        ProtectHostname = true;
        LockPersonality = true;
        NoNewPrivileges = true;
        RestrictRealtime = true;
        # Not RestrictSUIDSGID: its filter can't read openat2's mode, so it
        # refuses every openat2 as unimplemented, and the guard opens
        # everything it removes with openat2 so nothing on the way can lead
        # it out of its root. It never makes a set-id file to restrict.
        RestrictAddressFamilies = [ "AF_UNIX" ];
        SystemCallArchitectures = "native";
      };
    };
  };
}
