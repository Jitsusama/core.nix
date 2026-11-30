# A machine's IR camera, as a camera any program can open: ir-camera
# (src/main.rs) relays its raw greyscale frames to a loopback camera,
# /dev/ir-camera, as 8-bit grey, and only while a program reads it, so the
# camera and its IR light are off otherwise. The hardware's module says
# where the raw frames come from, and what wires a media pipeline to them.
#
# Nothing here signs anyone in. Howdy, should a machine turn it on, reads
# this camera, and PAM then offers it only to the services that ask for it,
# as enough on its own, since a face is weaker than a password.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.irCamera;
  relay = pkgs.callPackage ./package.nix { };
  ctl = config.jitsusama.v4l2loopback.package.bin;
  loopback = lib.getExe' ctl "v4l2loopback-ctl";
  takeLoopback = pkgs.callPackage ../v4l2loopback/loopback.nix { inherit ctl; };
  name = "IR Camera";
  sink = "/run/ir-camera-loopback/sink";
  # The loopback's node as soon as it's made or taken, before udev is done
  # with it and the sink names it, so the stop finds it either way.
  node = "/run/ir-camera-loopback/node";
  device = "dev-ir\\x2dcamera.device";

  # The seconds the loopback waits for udev, and the device's own: its
  # clock starts when boot first asks for it, before the loopback even
  # starts, so it has a minute more for what runs ahead of the wait.
  udevWait = 120;
  deviceWait = udevWait + 60;

  # The loopback announces itself as an output as well as a camera, which
  # browsers take as not a camera, so it's never offered for a call.
  # The node is root's alone until udev gives it to the video group, so the
  # relay is let at it only once udev is done with it. udev answers in a
  # second on a quiet machine; ten seconds may not be enough on a loaded
  # one, the untested reading of a VM test that failed once on a builder
  # running 33 builds. The wait ends as soon as udev is done, so two
  # minutes costs nothing when it's quick. The stop's delete fails while a
  # program holds the camera open, as face unlock may, so a loopback left
  # from before is taken rather than added beside, which would leave two IR
  # cameras for udev to give the one link (../v4l2loopback/loopback.sh).
  add = pkgs.writeShellScript "ir-camera-add" ''
    set -eu
    ${lib.getExe takeLoopback} '${name}' ${node} -x 0 -b 2
    device=$(cat ${node})
    ${lib.getExe' config.systemd.package "udevadm"} wait --timeout ${toString udevWait} "$device"
    ln -sfn "$device" ${sink}
  '';
  delete = pkgs.writeShellScript "ir-camera-delete" ''
    if device=$(cat ${node}); then
      ${loopback} delete "$device"
    fi
  '';

  # Over Howdy's own defaults, and under a machine's.
  overHowdy = lib.mkOverride 900;
in
{
  imports = [ ../v4l2loopback/nixos.nix ];

  options.jitsusama.irCamera = {
    source = lib.mkOption {
      type = lib.types.str;
      example = "/run/ir-camera/source";
      description = ''
        The raw camera to read: a V4L2 capture node, or a link the prepare
        program makes to one.
      '';
    };
    format = lib.mkOption {
      type = lib.types.enum [
        "Y10"
        "Y12"
        "Y16"
      ];
      description = "The raw camera's V4L2 format.";
    };
    width = lib.mkOption {
      type = lib.types.ints.positive;
      description = "The raw camera's width, in pixels.";
    };
    height = lib.mkOption {
      type = lib.types.ints.positive;
      description = "The raw camera's height, in pixels.";
    };
    prepare = lib.mkOption {
      type = lib.types.nullOr lib.types.path;
      default = null;
      description = ''
        A program run before each stream, as the relay's user, who is in the
        video group: one that wires a media pipeline to the camera, and may
        link the source to the node the pipeline ends at. Null for none.
      '';
    };
  };

  config = {
    # Tagged for systemd, so the relay can wait on it as a device unit, and
    # wanting the relay, so a relay whose wait ran out on a slow boot starts
    # once the device comes after all, as mx-brio's does. systemd reads the
    # wants on the device's own sysfs unit, not on the link's. Only a virtual
    # device is matched, so a USB device calling itself the same can neither
    # take the link face unlock reads nor start the relay.
    services.udev.extraRules =
      let
        loopback = ''SUBSYSTEM=="video4linux", DEVPATH=="/devices/virtual/video4linux/*"'';
        named = ''${loopback}, ATTR{name}=="${name}"'';
      in
      ''
        ${named}, SYMLINK+="ir-camera", TAG+="systemd"
        ${named}, ENV{SYSTEMD_WANTS}+="ir-camera.service"
      '';

    # Nor is it offered through PipeWire.
    services.pipewire.wireplumber.extraConfig."50-hide-ir-camera"."monitor.v4l2.rules" = [
      {
        matches = [ { "device.product.name" = name; } ];
        actions.update-props."device.disabled" = true;
      }
    ];

    services.howdy.settings.video.device_path = overHowdy "/dev/ir-camera";
    services.howdy.control = lib.mkDefault "sufficient";
    security.pam.howdy.enable = lib.mkDefault false;

    # Which programs have the IR camera open, face unlock among them, for
    # the shell to show; the relay that fills it isn't one.
    jitsusama.v4l2loopback.holders.ir-camera = {
      device = sink;
      unit = "ir-camera-loopback.service";
      card = name;
      ignoreUnits = [ "ir-camera.service" ];
    };

    # Making the loopback needs root, so it's a unit of its own, and the
    # relay's, which needs none, can be closed off. The loopback outlasts a
    # relay that fails, so the camera programs open stays where it is.
    # The relay's device fails the relay at systemd's 90 s, counted from
    # when boot first asks for it, which is before the loopback's wait for
    # udev starts; deviceWait outlasts both.
    systemd.units.${device} = {
      overrideStrategy = "asDropin";
      text = ''
        [Unit]
        JobRunningTimeoutSec=${toString deviceWait}s
      '';
    };

    systemd.services.ir-camera-loopback = {
      description = "The loopback camera the IR camera is relayed to";
      wants = [ "modprobe@v4l2loopback.service" ];
      after = [ "modprobe@v4l2loopback.service" ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        RuntimeDirectory = "ir-camera-loopback";
        ExecStart = add;
        ExecStop = delete;
      };
    };

    systemd.services.ir-camera = {
      description = "The IR camera, as a V4L2 camera programs can open";
      wantedBy = [ "multi-user.target" ];
      # Bound to the device as well as the unit making it, so a relay
      # started with the device gone, as when the module is reloaded, waits
      # for it rather than failing every two seconds for good.
      bindsTo = [
        "ir-camera-loopback.service"
        device
      ];
      after = [
        "ir-camera-loopback.service"
        device
      ];
      serviceConfig = {
        ExecStart = lib.escapeShellArgs (
          [
            (lib.getExe relay)
            "--source"
            cfg.source
            "--sink"
            sink
            "--raw"
            cfg.format
            "--width"
            (toString cfg.width)
            "--height"
            (toString cfg.height)
          ]
          ++ lib.optionals (cfg.prepare != null) [
            "--prepare"
            cfg.prepare
          ]
        );
        Restart = "on-failure";
        RestartSec = 2;
        RuntimeDirectory = "ir-camera";
        DynamicUser = true;
        SupplementaryGroups = [ "video" ];
        DevicePolicy = "closed";
        DeviceAllow = [
          "char-video4linux rw"
          "char-media rw"
        ];
        CapabilityBoundingSet = "";
        LockPersonality = true;
        MemoryDenyWriteExecute = true;
        PrivateNetwork = true;
        ProtectClock = true;
        ProtectControlGroups = true;
        ProtectHome = true;
        ProtectHostname = true;
        ProtectKernelLogs = true;
        ProtectKernelModules = true;
        ProtectKernelTunables = true;
        ProtectProc = "invisible";
        RestrictAddressFamilies = "none";
        RestrictNamespaces = true;
        RestrictRealtime = true;
        SystemCallArchitectures = "native";
        SystemCallFilter = [ "@system-service" ];
      };
    };
  };
}
