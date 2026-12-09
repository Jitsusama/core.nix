# Runs the disk guard in a virtual machine, the machine's daemon and an
# account's, and drives the disks through the bands. Both start on the configs
# their modules render; then the test gives them bands it can reach by filling
# a 4 GiB Btrfs /home, compressed as a workstation's is. Once filling, an idle
# target goes while a fresh one and a cache stay, and so does an idle one in an
# image on /home that discards, though the image has room. Once critically full, the
# cache and the fresh target go, but a real cargo build, waiting in its build script
# with cargo's locks held, keeps its own until it ends. The account takes
# nothing at all without the machine's guard vouching for the processes it
# can't read. A target in a Btrfs subvolume is offered as one beside it is,
# and one in a read-only snapshot isn't. A folder that is a subvolume is sized
# again, as what holds the disks is measured, only once something was written
# in it, which Btrfs itself says at once. A target on a disk too full to make
# a trash in is deleted in place. With its store filling, the machine's guard expires all but
# the newest five of a profile's generations and collects what that and
# anything else left dead. The machine's guard says what an account's
# compressed files take on the disk, and refuses what isn't the account's,
# and what each disk wrote, with an NVMe disk's wear asked through its unit.
# An account of /home says the kernel's own lines for it, which sum to the disk.
# The tests are disk-guard-vm-test.py, which pytest
# runs inside the driver (tests/lib/vm_pytest.py); one runs alone with
# `run-subtests vm-disk-guard-keeps-the-disk <words>`.
{ self, pkgs }:
let

  # The account's guard, watching only what the test fills.
  userConfig = pkgs.writeText "disk-guard-user-test.json" (
    builtins.toJSON {
      version = 1;
      scope = "user";
      status_file = true;
      notify = false;
      bands = {
        filling = "40%";
        nearly_full = "25%";
        critically_full = "10%";
        target = "50%";
      };
      # Paced as a workstation's is, but resting a second rather than a
      # commit's thirty, so the test waits on what it proves.
      pacing.rest = "1s";
      # Always past it, so what holds the disks is measured on a healthy
      # disk too, which takes nothing more.
      budget = "5%";
      sources = {
        src = {
          kind = "cargo";
          roots = [
            "/home/joel/src"
            "/srv/small"
            # An image on /home, as cargo's own build disk is on the system's, once
            # a test mounts one there.
            "/home/joel/builds"
          ];
        };
        thing = {
          kind = "cache";
          path = "/home/joel/.cache/thing";
          rank = 10;
        };
      };
    }
  );

  # A build script that waits for a file, so cargo holds its locks and runs
  # from the target until the test lets it end.
  waiting = pkgs.writeText "build.rs" ''
    fn main() {
        while !std::path::Path::new("/home/joel/release").exists() {
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
    }
  '';
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "disk-guard";

  nodes.machine = {
    imports = [
      self.nixosModules.home-manager
      self.nixosModules.disk-guard
    ];

    virtualisation = {
      memorySize = 2048;
      cores = 2;
      # What Nix adds to the store lands on a disk, as on a machine.
      writableStoreUseTmpfs = false;
      # An NVMe disk holding nothing, whose health log the machine's guard
      # asks through its unit's sandbox, as it asks a laptop's.
      qemu.options = [
        "-blockdev driver=null-co,node-name=wear,size=268435456,read-zeroes=on"
        "-device nvme,serial=wear,drive=wear"
      ];
      emptyDiskImages = [
        {
          size = 4096;
          driveConfig.deviceExtraOpts.serial = "home";
        }
        {
          size = 256;
          driveConfig.deviceExtraOpts.serial = "small";
        }
      ];
      fileSystems = {
        "/home" = {
          device = "/dev/disk/by-id/virtio-home";
          fsType = "btrfs";
          autoFormat = true;
          options = [
            "compress=zstd:1"
            "noatime"
          ];
        };
        "/srv/small" = {
          device = "/dev/disk/by-id/virtio-small";
          fsType = "ext4";
          autoFormat = true;
        };
      };
    };

    environment.systemPackages = [
      pkgs.btrfs-progs
      pkgs.cargo
      pkgs.e2fsprogs
      pkgs.jq
      pkgs.rustc
      # Dates the store's paths back, as the guard never collects the last hour's.
      pkgs.sqlite
      pkgs.stdenv.cc
    ];

    users.users.joel = {
      isNormalUser = true;
      uid = 1000;
    };
    # Activation makes the home before the disk mounts over /home, so it's
    # made again on the disk, ahead of home-manager.
    systemd.tmpfiles.rules = [ "d /home/joel 0700 joel users -" ];
    home-manager.users.joel = {
      imports = [ self.homeModules.disk-guard ];
      home.stateVersion = "26.05";
    };
  };

  # The driver runs on the host, so what the tests need from Nix, the
  # drop-ins that give each guard the test's config and the build script
  # that waits, reaches them in one file, their `values` fixture.
  tests = ./disk-guard-vm-test.py;
  values =
    { nodes, ... }:
    let
      # The machine's guard as its module renders it, with its store
      # filling from the start and only Nix's build directories beside it,
      # which it removes itself under the unit's own sandbox.
      systemConfig = pkgs.writeText "disk-guard-system-test.json" (
        builtins.toJSON (
          nodes.machine.jitsusama.disk-guard.settings
          // {
            version = 1;
            scope = "system";
            sources = {
              inherit (nodes.machine.jitsusama.disk-guard.settings.sources) nix-builds;
            };
            bands = {
              filling = "100%";
              nearly_full = "0%";
              critically_full = "0%";
              target = "100%";
            };
            pacing.rest = "1s";
          }
        )
      );
      dropIn = config: ''
        [Service]
        ExecStart=
        ExecStart=/run/current-system/sw/bin/disk-guard ${config.scope} --config ${config.file}
      '';
      systemDropIn = pkgs.writeText "system.conf" (dropIn {
        scope = "system";
        file = systemConfig;
      });
      userDropIn = pkgs.writeText "user.conf" (dropIn {
        scope = "user";
        file = userConfig;
      });
      values = pkgs.writeText "disk-guard-values.json" (
        builtins.toJSON {
          systemDropIn = "${systemDropIn}";
          userConfig = "${userConfig}";
          userDropIn = "${userDropIn}";
          waiting = "${waiting}";
        }
      );
    in
    values;
}
