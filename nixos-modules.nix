# The NixOS modules, roles and hardware core.nix offers, which flake.nix
# gives as `nixosModules`: each by its name and its file, in alphabetical
# order within its group, with what the file takes. To see how a NixOS file
# fits, find its path here. It is a file of its own for the reason flake.nix
# gives where it reads it, handing it the flake's own outputs, its
# moduleFrom, the mycelium it holds and the inputs these lines hand on.
{
  self,
  moduleFrom,
  mycelium,
  disko,
  home-manager,
  lanzaboote,
  nixpkgs,
  wallpapers,
}:
{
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
  desktop-acts = ./modules/desktop-acts/system.nix;
  device-check = ./modules/device-check/nixos.nix;
  dictation = ./modules/dictation/nixos.nix;
  disk-dirtiers = ./modules/disk-dirtiers/nixos.nix;
  disk-guard = ./modules/disk-guard/nixos.nix;
  disk-guard-count = ./modules/disk-guard/count.nix;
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
  hardware-report = ./modules/hardware-report/nixos.nix;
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
  net = moduleFrom ./modules/net/nixos.nix { inherit (self.nixosModules) pi-fence-doors; };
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
  pi-fence-doors = ./modules/pi/fence-doors/nixos.nix;
  pipewire = ./modules/pipewire/nixos.nix;
  plymouth = moduleFrom ./modules/plymouth/nixos.nix { inherit wallpapers; };
  podman = ./modules/podman/nixos.nix;
  power-profiles-daemon = ./modules/power-profiles-daemon/nixos.nix;
  processor-telemetry = ./modules/processor-telemetry/nixos.nix;
  quickshell = ./modules/quickshell/nixos.nix;
  reader = ./modules/reader/nixos.nix;
  shaper = ./modules/shaper/nixos.nix;
  shure-mv7 = ./modules/shure-mv7/nixos.nix;
  slice-tally = ./modules/slice-tally/nixos.nix;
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
}
