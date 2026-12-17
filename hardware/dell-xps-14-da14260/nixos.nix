# The Dell XPS 14 (DA14260, 2026): an Intel Core Ultra Series 3 (Panther Lake
# H) with Arc B390 graphics and an NPU, a 2880x1800 120 Hz OLED touchscreen,
# four CS35L57 SoundWire amplifiers, an IPU7 camera behind Intel's CVS bridge,
# and Intel's BE211 Wi-Fi 7. docs/hardware.md says what works, where each
# workaround comes from, and what's left.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  # nixpkgs gives only the compute runtime's OpenCL driver the graphics
  # compiler's libraries on its RUNPATH, so Level Zero's GPU driver can't load
  # libigc.so.2 and aborts in zeInit. This gives that driver the same RUNPATH,
  # as the line docs/hardware.md has for nixpkgs would. Take it out once
  # nixpkgs's package does it.
  computeRuntime = pkgs.intel-compute-runtime.overrideAttrs (old: {
    postFixup = old.postFixup + ''
      patchelf --set-rpath ${
        lib.makeLibraryPath [
          pkgs.intel-gmmlib
          pkgs.intel-graphics-compiler
          pkgs.libva
          pkgs.stdenv.cc.cc
        ]
      } \
        $out/lib/libze_intel_gpu.so.1
    '';
  });

  npuCompiler = pkgs.callPackage ./programs/npu-compiler.nix { };

  # Chrome composites a WebGPU canvas through iris from memory anv drew it
  # in, and on Xe2 and later iris reads that memory with a different tiling
  # from the one anv wrote, so the canvas shows as a checkerboard
  # (iris-memory-objects-prefer-4k-tiles.patch). nixpkgs' cache holds no
  # Mesa with it, so each update that moves Mesa builds it again. Take the
  # patch out, with its check, once Mesa's release has the fix. A patch that
  # stops applying only says Mesa changed the lines it touches: read its
  # iris_resource_configure_main, and carry the patch onto the new lines
  # unless a memory object's branch there no longer hangs off the shared one.
  mesa = pkgs.mesa.overrideAttrs (old: {
    patches = (old.patches or [ ]) ++ [ ./programs/iris-memory-objects-prefer-4k-tiles.patch ];
  });

  # Intel's microcode release of 10 November takes this chip (06-cc-02) from
  # 0x11c to 0x11d "for functional issues". Its errata (Core Ultra Series 3
  # Specification Update, PTL039) name a hang when several P-cores leave a
  # low-power state at once under heavy ring traffic, a fatal internal-timer
  # machine check, which is close to what the firmware recorded at two of
  # the laptop's resets (docs/hardware.md). nixpkgs has only the release of
  # 25 September, so this takes the newer one until nixpkgs catches up, and
  # then gives way to it by itself.
  microcode =
    if lib.versionOlder pkgs.microcode-intel.version "20261110" then
      pkgs.microcode-intel.overrideAttrs {
        version = "20261110";
        src = pkgs.fetchFromGitHub {
          owner = "intel";
          repo = "Intel-Linux-Processor-Microcode-Data-Files";
          tag = "microcode-20261110";
          hash = "sha256-mEf3UwOX1JSb2ELgacj7Wmnm3HYEpFzAlCdgSmsnC7Y=";
        };
      }
    else
      pkgs.microcode-intel;

  # turbostat's Makefile calls the compiler gcc, and the kernel's packages
  # build with clang, which has no gcc, so nixpkgs's turbostat fails to
  # build. cc is whichever compiler the set uses. Take the flag out once
  # nixpkgs's package passes it.
  turbostat = config.boot.kernelPackages.turbostat.overrideAttrs (old: {
    makeFlags = old.makeFlags ++ [ "CC=cc" ];
  });

  # power-profiles-daemon's performance profile asks the cores for the energy
  # preference performance. On this chip balance_performance idled at 3.0 to
  # 4.4 W against 7.0 to 9.5 W, ran a sixteen-thread load 9 to 11% faster,
  # and woke and burst from idle as quickly; docs/hardware.md has the
  # numbers. Its test of Intel's driver expects the value the profile writes,
  # so it changes too. Built here rather than taken from the cache, the
  # daemon runs its own tests, two of which read a value before it settles
  # (power-profiles-tests-wait.patch).
  powerProfiles = pkgs.power-profiles-daemon.overrideAttrs (old: {
    patches = (old.patches or [ ]) ++ [ ./programs/power-profiles-tests-wait.patch ];
    postPatch = (old.postPatch or "") + ''
      substituteInPlace src/ppd-driver-intel-pstate.c \
        --replace-fail 'return "performance";' 'return "balance_performance";'
      sed -i '/def test_intel_pstate(self):/,/def test_/ s/(energy_prefs, "performance")/(energy_prefs, "balance_performance")/' \
        tests/integration_test.py
    '';
  });
in
{
  imports = [
    ../../modules/call-transcripts/nixos.nix
    ../../modules/device-check/nixos.nix
    ../../modules/firmware-settings/nixos.nix
    # Dell publishes this laptop's firmware updates through LVFS.
    ../../modules/fwupd/nixos.nix
    ../../modules/gpu/nixos.nix
    ../../modules/kernel/nixos.nix
    ../../modules/keyboard/nixos.nix
    ../../modules/kmscon/nixos.nix
    # It has reset itself with nothing in the journal, so what it did in
    # each boot's last seconds is kept where a reset can't take it.
    ../../modules/last-seconds/nixos.nix
    # Its lid's switch has said shut with the lid wide open, and its hinge
    # sensor tells.
    ../../modules/lid-hinge/nixos.nix
    ../../modules/mic-mute-light/nixos.nix
    ../../modules/panel/nixos.nix
    ../../modules/power-profiles-daemon/nixos.nix
    ../../modules/processor-telemetry/nixos.nix
    ../../modules/slices/cores.nix
    ../../modules/touchpad/nixos.nix
    ./camera/camera.nix
    ./deep-rest.nix
    ./kernel/local.nix
    ./kernel/next.nix
    ./sound/microphones.nix
    ./sound/speakers.nix
  ];

  nixpkgs.hostPlatform = "x86_64-linux";
  jitsusama.kernel.cpu = "pantherlake";

  # Its four performance cores are 0 to 3; the eight efficient and four
  # low-power efficient cores, 4 to 15, are the kernel's cpu_atom.
  jitsusama.slices.efficientCores = "4-15";

  # The Silicon Security Engine at 00:18.0 had no driver until 7.3's, which
  # only this laptop's parts need, so it's built here rather than in core's
  # kernel.
  boot.kernelPatches = [
    {
      name = "security-engine";
      patch = null;
      structuredExtraConfig = {
        INTEL_SSEI = lib.kernel.module;
        INTEL_SSEI_HW_HECI = lib.kernel.module;
      };
    }
  ];

  # The devices this laptop always has: every one a driver binds to, and each
  # light, sensor, control and setting those drivers give, so a kernel or
  # firmware change that loses one is named rather than found by chance.
  # The USB-C controller, the speakers' amplifiers and the camera's image processor have
  # each failed to come up here before. A PCI function is expected bound to
  # its driver, at the address it always has on this board; Wi-Fi's number,
  # the sensors' instance numbers and the WMI devices' suffixes move, so
  # those are globs.
  jitsusama.devices.expected = {
    "The USB-C ports" = "/sys/class/typec/port0";
    "Bluetooth" = "/sys/bus/pci/drivers/btintel_pcie/0000:00:14.7";
    "Bluetooth's adapter" = "/sys/class/bluetooth/hci0";
    "Wi-Fi" = "/sys/bus/pci/drivers/iwlwifi/0000:00:14.3";
    "Wi-Fi's radio" = "/sys/class/ieee80211/phy*";
    "The speakers" = "/proc/asound/sofsoundwire";
    "The graphics" = "/sys/bus/pci/drivers/xe/0000:00:02.0";
    "The screen" = "/sys/class/drm/card*-eDP-1";
    "The screen's brightness" = "/sys/class/backlight/intel_backlight";
    "The camera's image processor" = "/sys/bus/auxiliary/devices/intel_ipu7.psys.*";
    "The camera" = "/sys/bus/i2c/drivers/ov08x40/i2c-OVTI08F4:00";
    "The camera's bridge" = "/sys/bus/i2c/drivers/intel_cvs/i2c-INTC10E1:00";
    "The camera's USB link" = "/sys/bus/auxiliary/devices/usbio.usbio-i2c.*";
    "The IR camera" = "/sys/bus/i2c/drivers/hm1092/i2c-HIMX1092:00";
    "The NPU" = "/sys/bus/pci/drivers/intel_vpu/0000:00:0b.0";
    "The sensor hub" = "/sys/bus/pci/drivers/intel_ish_ipc/0000:00:12.0";
    "The light sensor" = "/sys/bus/platform/drivers/hid_sensor_als/HID-SENSOR-200041.*";
    "The hinge sensor" =
      "/sys/bus/platform/drivers/hid_sensor_custom_intel_hinge/HID-SENSOR-INT-020b.*";
    "The presence sensor" = "/sys/bus/platform/drivers/hid_sensor_prox/HID-SENSOR-200011.*";
    "The touchpad" = "/sys/bus/i2c/drivers/i2c_hid_acpi/i2c-VEN_2C2F:00";
    "The touchscreen" = "/sys/bus/i2c/drivers/i2c_hid_acpi/i2c-CUST0000:00";
    "The hotkeys" = "/sys/bus/wmi/drivers/dell-wmi/9DBB5994-A997-11DA-B012-B622A1EF5492*";
    "The power button" = "/sys/bus/platform/drivers/intel-hid/INTC10CC:00";
    "The keyboard's light" = "/sys/class/leds/dell::kbd_backlight";
    "The mic-mute light" = "/sys/class/leds/platform::micmute";
    "The camera's light" = "/sys/class/leds/OVTI08F4_00::privacy_led";
    "The IR camera's light" = "/sys/class/leds/HIMX1092_00::ir_flood_led";
    "The battery" = "/sys/class/power_supply/BAT0";
    "The charger's input" = "/sys/class/power_supply/AC";
    "The power modes" = "/sys/bus/faux/devices/dell-pc";
    "The fans" = "/sys/bus/wmi/drivers/dell_smm_hwmon/F1DDEE52-063C-4784-A11E-8A06684B9B01*";
    "The firmware's settings" = "/sys/class/firmware-attributes/dell-wmi-sysman";
    "The TPM" = "/sys/class/tpm/tpm0";
    "Thunderbolt" = "/sys/bus/thunderbolt/devices/domain*";
    "The thermal sensors" = "/sys/bus/pci/drivers/proc_thermal_pci/0000:00:04.0";
    "The power telemetry" = "/sys/bus/pci/drivers/intel_vsec/0000:00:0a.0";
    "The management engine" = "/sys/class/mei/mei0";
    "The security engine" = "/sys/class/issei/issei0";
    "The disk" = "/sys/class/nvme/nvme0";
    "The firmware's flash" = "/sys/class/mtd/mtd0";
    "The watchdog" = "/sys/class/watchdog/watchdog0";
  };

  # The keyboard is wired to the embedded controller, which presents it as a
  # PS/2 keyboard.
  jitsusama.keyboard.builtIn = [ "0001:0001" ];

  # Its firmware's boot menu and setup, for the guide to say when a stick is
  # written for it. One press of F12 can miss the moment it's read; pressed
  # over and over it worked docked or not, without Fn (2026-11-01). Its
  # Thunderbolt boot is off, so it starts nothing plugged into a dock.
  jitsusama.firmware.startFromStick = "Plug it into the laptop itself, not a dock. Press power, then tap F12 on the laptop's own keyboard over and over, without Fn, until the boot menu shows, and pick the stick.";
  jitsusama.firmware.clearSecureBootKeys = "Press F2 as it starts. Under Secure Boot, Expert Key Management, choose custom mode and delete all keys, then turn Secure Boot on.";

  # The Arc GPU. Its driver takes the firmware framebuffer's card away as it
  # starts, and has its own ready about 1.6 s later, so for that long there's
  # no card at all.
  jitsusama.gpu.path = "pci-0000:00:02.0";
  # Its 96 compute units, on half of memory, hold Gemma 4 E4B's 6 GB and
  # summed a call up in 82 seconds (2026-12-15). The 26B first run on
  # them died mid-answer four loads of four
  # (modules/call-transcripts/nixos.nix).
  jitsusama.call-transcripts.summarizerDevice = "GPU";

  # The panel is 2880 by 1800 at 14 inches, which the desktop draws at twice
  # its logical size, so the sign-in consoles draw at twice too.
  jitsusama.kmscon.scale = 2;

  # Microcode, and the firmware for Wi-Fi, Bluetooth, the GPU and the audio
  # DSP, which Sound Open Firmware runs.
  hardware.cpu.intel.updateMicrocode = true;
  hardware.cpu.intel.microcodePackage = microcode;
  hardware.enableRedistributableFirmware = true;

  # The Bluetooth chip's firmware and settings from linux-firmware's own
  # tree, which is ahead of its 20260916 release in two ways:
  # - Intel's firmware release 24.80.0.2 for this chip, from 1 October, where
  #   the release carries the build from July.
  # - The settings file, whose release copy ends in a stray newline. The
  #   kernel reads it as one record too many and rejects it with "Malformed
  #   DDC record" at every boot, after sending the records before it, so
  #   Bluetooth works either way.
  # The files keep their names and go first, so they're the ones found,
  # until nixpkgs takes a release that has them.
  hardware.firmware =
    let
      commit = "8a2941fae0d02364d8ae6542ba890fd496681b55";
      file =
        name: hash:
        pkgs.fetchurl {
          inherit name hash;
          url = "https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/plain/intel/${name}?id=${commit}";
        };
      files = {
        "ibt-00a0-01a1-iml.sfi" = "sha256-ab63c4enmnXudB/2+I94Kg/ETIsu/Me8tBxBMSKSgCY=";
        "ibt-00a0-01a1-pci.sfi" = "sha256-VFrc2+gWzKWRI6CRK0WC9GDwmUK58MXeKmy9il6haA0=";
        "ibt-00a0-01a1-pci.ddc" = "sha256-ot+YgNGJUiDpv7uGsuI1hBnFaFa13MLWMAcTlp39B0Q=";
      };
    in
    lib.mkIf (lib.versionOlder pkgs.linux-firmware.version "20261002") (
      lib.mkBefore [
        (pkgs.runCommandLocal "ibt-00a0-01a1" { } (
          lib.concatStrings (
            lib.mapAttrsToList (name: hash: ''
              install -D -m 444 ${file name hash} $out/lib/firmware/intel/${name}
            '') files
          )
        ))
      ]
    );

  # The disk, and the USB and Thunderbolt ports a dock's keyboard arrives
  # through, so the disk can be unlocked from either keyboard.
  boot.initrd.availableKernelModules = [
    "nvme"
    "xhci_pci"
    "thunderbolt"
    "usb_storage"
    "uas"
    "sd_mod"
    # The Bluetooth controller, on PCIe rather than USB, for a paired
    # keyboard at the disk prompt (bluetooth-disk-prompt).
    "btintel_pcie"
  ];
  # Its firmware and settings, which btintel picks by what the chip answers,
  # so the module tree can't name them.
  boot.initrd.extraFirmwarePaths = [
    "intel/ibt-00a0-01a1-iml.sfi"
    "intel/ibt-00a0-01a1-pci.sfi"
    "intel/ibt-00a0-01a1-pci.ddc"
  ];
  # The GPU's driver, with the firmware it asks for, so it takes the screen
  # from the firmware's framebuffer before the disk's PIN is asked for rather
  # than just after, which blanked the screen, and the greeter, which waits
  # for the GPU, starts as soon as the disk is open.
  #
  # The GPU's security controller then waits 20 s for its link to the
  # CSME, which mei_gsc_proxy makes once mei_me has found the CSME, and
  # gives up for the whole boot if it isn't there: binding later doesn't
  # start it again (xe_gsc_proxy.c in 7.2 and 7.3). Loaded after the disk
  # opens, they missed the 20 s whenever the PIN took longer, so they load
  # with xe instead.
  boot.initrd.kernelModules = [
    "xe"
    "mei_me"
    "mei_gsc_proxy"
  ];
  # The boot menu in the firmware's text mode 1, picked by eye on the panel
  # as the most readable of the modes its r key steps through.
  boot.loader.systemd-boot.consoleMode = "1";
  boot.kernelModules = [
    "kvm-intel"
    # thermald looks once, as it starts, for the power limits the CPU's own
    # registers hold, and udev loads the driver for them a second later, so
    # it warns they're missing. Loading it with the early modules, which
    # finish before thermald may start, has them there first.
    "intel_rapl_msr"
    # The same for the cores' temperatures. When udev loaded coretemp after
    # thermald started, thermald found no sensor, made no zones, and marked
    # itself to restart without its adaptive mode, which this CPU needs, so
    # it stayed down for the rest of the boot.
    "coretemp"
    # Its adaptive mode also needs the drivers for the laptop's thermal
    # tables, its sensors, and the CPU's own zone and power limits, which
    # the tables steer. At the boot it failed they came a second after
    # thermald, and a boot that lacked only coretemp still ran. Each probes
    # as it loads.
    "int3400_thermal"
    "int3403_thermal"
    "processor_thermal_device_pci"
  ];

  # Mesa with iris's tiling fixed, above; video decoding and encoding through
  # VA-API and oneVPL, and OpenCL and Level Zero for compute, all on the Arc
  # GPU; and the NPU's compiler, below.
  hardware.graphics = {
    enable = true;
    package = mesa;
    extraPackages = [
      pkgs.intel-media-driver
      pkgs.vpl-gpu-rt
      computeRuntime
      npuCompiler
    ];
  };
  environment.sessionVariables.LIBVA_DRIVER_NAME = "iHD";

  # The NPU, through Level Zero, with the compiler that turns a model into
  # its program, which nixpkgs's driver lacks. The driver looks for the
  # compiler beside itself, so both go in the graphics driver directory.
  hardware.cpu.intel.npu.enable = true;
  assertions = [
    {
      assertion = npuCompiler.version == pkgs.intel-npu-driver.version;
      message =
        "The NPU driver is ${pkgs.intel-npu-driver.version} and its compiler "
        + "${npuCompiler.version}: take the compiler from the driver's release.";
    }
  ];

  # The mute key's light follows the switch PipeWire's mute flips, as
  # alsa-ucm-conf's cs42l45 profile would attach it if it ran as root. udev
  # writes the attachment itself and runs nothing to do it. Sound Open Firmware
  # loads the LED layer before the card registers, and the kernel makes the
  # card's attach file in the same call that announces its controls, so the
  # file is there by the time udev handles that event. The card must be the
  # first one, which it is: the codec's is the only card the laptop has.
  services.udev.extraRules = ''
    SUBSYSTEM=="sound", KERNEL=="controlC0", ACTION=="add", ATTRS{id}=="sofsoundwire", ATTR{[sound/ctl-led]mic/card0/attach}="cs42l45 FU 113 Channel Switch"
  '';

  # The presence sensor, behind the Integrated Sensor Hub. Its light sensors
  # are the backlight module's, which hears them itself.
  hardware.sensor.iio.enable = true;

  # Intel's thermal daemon, which sets the chip's power limits from the
  # laptop's own thermal tables as it heats. Stopping it slept two seconds,
  # at every shutdown and restart, where it now waits only for its own
  # thread to end (thermald-joins-its-thread.patch).
  services.thermald.enable = true;
  services.thermald.package = pkgs.thermald.overrideAttrs (old: {
    patches = (old.patches or [ ]) ++ [ ./programs/thermald-joins-its-thread.patch ];
  });
  # When its adaptive mode can't run, thermald leaves itself a note and
  # stops, so that its next start runs without it. This CPU runs only in
  # adaptive mode, and thermald refuses it otherwise, so the note would keep
  # it down until the next boot. Each start clears the note, and a stop on
  # failure starts it again, adaptive, once whatever it lacked is there.
  # Three starts a minute at most, so one that never can stops trying.
  systemd.services.thermald = {
    serviceConfig = {
      ExecStartPre = "${lib.getExe' pkgs.coreutils "rm"} -f /run/thermald/ignore_adaptive";
      Restart = "on-failure";
      RestartSec = 2;
    };
    startLimitBurst = 3;
    startLimitIntervalSec = 60;
  };

  # The profiles' energy preferences, with performance's eased; see above.
  jitsusama.power-profiles-daemon.package = powerProfiles;

  # Each core's frequency and idle states and the package's power, which is
  # how the power limits and profiles here were measured.
  environment.systemPackages = [ turbostat ];

  # Authorizes Thunderbolt and USB4 docks. bolt 0.9.8 doesn't know Panther
  # Lake's USB4 controllers and warns at every boot before treating them as
  # they should be (bolt-panther-lake.patch).
  services.hardware.bolt.enable = true;
  services.hardware.bolt.package = pkgs.bolt.overrideAttrs (old: {
    patches = (old.patches or [ ]) ++ [ ./programs/bolt-panther-lake.patch ];
  });

  # The battery stops charging at 80% and starts again below 75%: a lithium
  # cell ages fastest held near full, and with the starting point that close
  # it leaves the charger near 80% however briefly it was plugged in. The
  # limits hold only in the custom mode, and the firmware won't change them
  # until it's in it. With a firmware password set, the firmware refuses them
  # through the kernel's charge_types and thresholds, which can't send the
  # password, so they're set here with it.
  jitsusama.firmware.settings = {
    PrimaryBattChargeCfg = "Custom";
    CustomChargeStart = "75";
    CustomChargeStop = "80";

    # Settings chosen here that a firmware update or reset would put back
    # without a word, as 1.11.0 turned the adapter warnings back off. The
    # firmware's own power profile isn't one of them: it's what the power
    # profile follows (modules/power-profiles-daemon), so it's balanced's
    # Optimized after a boot on battery, and the charger puts back the
    # Performance the power limits were measured in. Nor is the keyboard
    # light: KeyboardIllumination is the level the light key sets, which
    # dell::kbd_backlight writes straight through (1 reads back Dim, 2
    # Bright), and systemd-backlight puts the last one back at each boot.
    # The memory's frequency drops when it's idle, which the battery
    # needs more than the memory's latency needs it pinned.
    IntelSagv = "Enabled";
    # No pause at power-on over a charger it thinks too weak.
    PowerWarn = "Disabled";
    # No older firmware can be written from the running system, so an
    # attacker with root can't put back a release with a known flaw. A
    # bad release is still
    # rolled back by allowing it first, at F2 or with `run0
    # firmware-settings set AllowBiosDowngrade Enabled`, both behind the
    # admin password (docs/hardware.md).
    AllowBiosDowngrade = "Disabled";
    # The firmware reads the disk's own health report at power-on and stops
    # to say so when it's failing, before anything boots, so a dying disk is
    # named even when the system on it can no longer start to say it. smartd
    # watches the same report while the system runs.
    SmartErrors = "Enabled";
    # MicMuteLed isn't declared, since it follows the mic-mute light
    # itself: written Enabled before the restart of 2026-10-26, it read
    # Disabled after, once mic-mute-light had put the light out at
    # shutdown. dell-laptop sets platform::micmute through SMBIOS tokens
    # that look to be the same stored value, so the program owns it.
    # Microsoft's presence detection, as the laptop ships and as the camera
    # was proven on. Intel's gave no presence reading either; see
    # docs/hardware.md.
    HPDSensor = "MSHPD";

    # None of Dell's ways in from outside: no network stack before the
    # loader, so no HTTP(S) boot and no BIOSConnect recovery from Dell's
    # servers, no SupportAssist taking the boot over after failed ones, no
    # software handed to the operating system and no telemetry. A machine
    # that won't boot starts from the USB stick instead, which needs only
    # USB boot. The firmware measures these settings into PCR 1 alone, which
    # no disk policy here binds, and firmware recovery from the disk stays.
    # The firmware's own driver for a dock's network adapter goes too: it
    # added about 3 s to every docked boot (10.3 s against 7.1 s of firmware
    # on 2026-10-26), and Linux runs the adapter without it.
    UefiNwStack = "Disabled";
    TypeCDockLan = "Disabled";
    HttpsBoot = "Disabled";
    BIOSConnect = "Disabled";
    SupportAssistOSRecovery = "Disabled";
    AutoOSRecoveryThreshold = "OFF";
    DcsdSwDvc = "Disabled";
    TelemetryAccessLvl = "Disabled";
  };
  # Turned off at F2 at the next restart, since writing it from here needs
  # the admin password at run0; this comes out once the firmware holds it.
  jitsusama.firmware.waiting.AllowBiosDowngrade = "Joel to turn Allow BIOS Downgrade off at F2";

  # The panel takes its brightness over the display link, and xe picks how
  # from its eDP revision, read once at boot. A boot with a monitor on USB-C
  # reads it wrong, and xe then takes a PWM signal or Intel's interface,
  # both of which the OLED ignores, so the brightness keys do nothing.
  # Written by hand, only VESA's luminance in nits dimmed it, so xe is held
  # to VESA's controls whatever the read says.
  #
  # After a monitor was unplugged and plugged back in, and after a boot
  # made with the lid shut, the panel flashed under PSR2, under PSR1, and
  # under frame buffer compression, which xe takes up once self refresh
  # is off. Each has the panel shown from a
  # buffer other than the frame just drawn, so xe uses neither
  # (docs/hardware.md, The Panel's Self Refresh).
  boot.kernelParams = [
    "xe.enable_dpcd_backlight=2"
    "xe.enable_psr=0"
    "xe.enable_fbc=0"
  ];

  # The BE211's Wi-Fi 7 receive path drops links to the slowest rate, so it
  # runs as Wi-Fi 6, as Omarchy runs it. Remove this once a Wi-Fi 7 link holds
  # its rate without it.
  boot.extraModprobeConfig = "options iwlwifi disable_11be=Y";
}
