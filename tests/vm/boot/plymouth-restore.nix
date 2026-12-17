# Hibernates the graphical role, its swap file on btrfs inside LUKS as the
# laptops' is, and starts it from its image, the disk's passphrase typed at
# the theme's ask. The kernel stops every program before it reads the image
# back, Plymouth with them, so what the screen shows while it reads is the
# last frame Plymouth drew: the test shoots the screen until the
# kernel says it has read it all, and reads the shots taken while it
# was reading for the theme's words for a restore. Once the machine is back,
# the hook says how long the restore took after the disk opened. The
# machine holds incompressible bytes in memory first, so the image takes
# seconds to read rather than the moment a bare machine's does.
#
# It runs core's kernel, whose patch fills a bar on every screen as the
# image is read (modules/kernel/hibernate-progress.patch), on two screens
# of different sizes, as a laptop's panel and a monitor are. The disk is
# held to a crawl until the kernel starts reading, so both screens are
# shot with the theme's track still empty, then let go, and the
# shots taken while it reads must show the kernel's bar lying exactly
# on the track, partly filled and never going back. The script is
# plymouth-restore-vm-test.py.
#
# The kernel that reads the image lets the screens go some 4 to 18 ms after
# it says the image is read, as it quiesces the GPU, sooner than a busy
# host shoots two screens: the full track was shot black, and so was the
# last shot of the read. So the initrd has that kernel wait before each
# line it says from the restore's start (kernel.printk_delay), which puts
# two waits between that line and the GPU's quiesce, at the lines for the
# read's speed and the consoles' suspension, and the screens stand as the
# kernel left them for half a second. The image's own kernel never had
# the wait, so the machine comes back without it.
{ self, pkgs }:
let
  account = "jitsusama";
  passphrase = "4815";
  # The first is the console the test driver reads; the second is larger in
  # both directions, so the bar has to follow the canvas Plymouth centres
  # on each, as plymouth-screens.nix has it.
  small = {
    width = 1280;
    height = 800;
  };
  large = {
    width = 1920;
    height = 1200;
  };
  # How long the restoring kernel waits before each line it says, in
  # milliseconds: two of them outlast any shot, and the score of lines a
  # restore says add some five seconds to it.
  waits = 250;
  linesWait = pkgs.writeShellScript "restore-lines-wait" ''
    echo "$1" > /proc/sys/kernel/printk_delay
  '';
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "plymouth-restore";
  enableOCR = true;
  # The base role sets nixpkgs' own settings.
  node.pkgsReadOnly = false;

  nodes.machine =
    { config, lib, ... }:
    {
      imports = [
        self.nixosModules.graphical
        self.nixosModules.hibernate
        self.nixosModules.kernel
      ];
      # The GPU's driver in the initrd, so Plymouth has a screen before the
      # disk opens, and Plymouth drawing though the test reads the machine
      # through a serial console.
      boot.initrd.kernelModules = [ "virtio_gpu" ];
      boot.kernelParams = [ "plymouth.ignore-serial-consoles" ];

      jitsusama.login.account = account;
      users.users.${account}.isNormalUser = true;
      home-manager.users.${account}.home.stateVersion = "26.05";

      virtualisation = {
        memorySize = 3072;
        cores = 4;
        qemu.options = [
          "-vga none"
          "-device virtio-gpu-pci,xres=${toString small.width},yres=${toString small.height}"
          "-device virtio-gpu-pci,id=large,xres=${toString large.width},yres=${toString large.height}"
        ];
        useEFIBoot = true;
        # The hook knows the machine started from its image by the TPM's
        # counts, as hibernate.nix's does, and the firmware without TPM
        # support keeps its memory map from start to start, which the
        # kernel needs to take an image back.
        tpm.enable = true;
        efi.OVMF = pkgs.OVMF;
        # The disk LUKS and btrfs are made on, in the tests, as /dev/vdc,
        # with room for a swap file as big as memory.
        emptyDiskImages = [ (config.virtualisation.memorySize + 1024) ];
        # The image is written to and read from the machine's own disks,
        # and a store shared from the host isn't one.
        useNixStoreImage = true;
        sharedDirectories = lib.mkForce { };
      };
      boot.initrd.supportedFilesystems.btrfs = true;
      # Opened in the initrd with the passphrase, at the theme's ask. It's
      # empty until the tests make it, so the first boot carries on without
      # it.
      boot.initrd.luks.devices = lib.mkVMOverride {
        disk = {
          device = "/dev/vdc";
          crypttabExtraOpts = [ "nofail" ];
        };
      };
      boot.initrd.availableKernelModules = [ "tpm_tis" ];
      # Last before the image is looked for, so nothing else the unit runs
      # first is slowed, and taken back should there be no image to read
      # and the boot carry on.
      boot.initrd.systemd.services.systemd-hibernate-resume.serviceConfig = {
        ExecStartPre = lib.mkAfter [ "${linesWait} ${toString waits}" ];
        ExecStopPost = [ "${linesWait} 0" ];
      };
      boot.initrd.systemd.storePaths = [ linesWait ];
      environment.systemPackages = [
        pkgs.btrfs-progs
        pkgs.cryptsetup
      ];
      # The driver's shell is stopped before the image is made and started
      # again after, or the driver would talk to a shell frozen mid-word.
      powerManagement.powerDownCommands = ''
        systemctl --no-block stop backdoor.service
      '';
      powerManagement.resumeCommands = ''
        systemctl --no-block restart backdoor.service
      '';
    };

  tests = ./plymouth-restore-vm-test.py;
  # The track's colour and the bar's, the account's theme's edge and text
  # (modules/plymouth/nixos.nix), and the words', which OCR reads alone.
  values =
    { nodes, ... }:
    let
      inherit (nodes.machine.home-manager.users.${account}.jitsusama.theme) colours;
    in
    pkgs.writeText "plymouth-restore-values.json" (
      builtins.toJSON {
        inherit passphrase small large;
        track = colours.edge;
        bar = colours.text;
        words = colours.text;
      }
    );
}
