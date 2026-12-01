# The checks of ir-camera, which checks.nix gathers with every other folder's:
# the device's wait against udev's, and the relay's own tests and lint.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
onLinux {
  # The relay binds to the loopback's device and starts after it, and
  # systemd fails the device's job at 90 s from when boot first asks for
  # it, before the loopback's wait for udev starts; the device's own
  # timeout, the last one its drop-in sets, outlasts that wait, as the add
  # script has it, by a minute for what runs ahead of the wait. The device
  # exists only as udev tags the node for systemd under its name, and the
  # timeout reaches it only as a drop-in: written whole, the unit would
  # replace the one udev makes. Each rule naming the camera matches only a
  # virtual device, so a USB device calling itself the same can't take the
  # link face unlock reads, and one wants the relay, so a late device starts
  # it.
  ir-camera-device-outlasts-udevs-wait =
    let
      machine =
        (bareNixos [
          self.nixosModules.ir-camera
          {
            jitsusama.irCamera = {
              source = "/run/ir-camera/source";
              format = "Y10";
              width = 640;
              height = 360;
            };
          }
        ]).config;
      inherit (machine.systemd) services units;
      device = "dev-ir\\x2dcamera.device";
      unit = units.${device} or { };
      lines = text: map lib.trim (lib.splitString "\n" text);
      rules = lib.filter (lib.hasInfix ''ATTR{name}=="IR Camera"'') (
        lines machine.services.udev.extraRules
      );
      virtual = ''DEVPATH=="/devices/virtual/video4linux/*"'';
      wants = ''ENV{SYSTEMD_WANTS}+="ir-camera.service"'';
      # The seconds the first match of pattern in text's lines gives, with
      # its unit, or of the last when last is set; 0 when none matches.
      seconds =
        pattern: last: text:
        let
          found = lib.filter (match: match != null) (map (builtins.match pattern) (lines text));
          pick = if last then lib.last found else lib.head found;
          suffix = toString (lib.last pick);
          scale = {
            "" = 1;
            s = 1;
            min = 60;
          };
        in
        if found == [ ] then 0 else lib.toInt (lib.head pick) * scale.${suffix} or 0;
      # The unit's group is optional, never an empty (), since macOS's regex library
      # refuses an empty group and the error stops a Mac evaluating every Linux check.
      waited = seconds ".*/udevadm wait --timeout ([0-9]+)(s|min)? .*" false (
        services.ir-camera-loopback.serviceConfig.ExecStart.text or ""
      );
      allowed = seconds "JobRunningTimeoutSec=([0-9]+)(s|min)?" true (unit.text or "");
      ahead = 60;
    in
    holds "ir-camera-device-outlasts-udevs-wait"
      (lib.concatStringsSep " " [
        "the IR camera's device, given ${toString allowed} s, doesn't outlast the loopback's"
        "${toString waited} s wait for udev by ${toString ahead} s, by a drop-in,"
        "udev doesn't tag it for systemd, a rule naming the camera matches more than"
        "a virtual device, none wants the relay,"
        "or the relay doesn't bind to it and start after it"
      ])
      (
        unit.enable or false
        && unit.overrideStrategy or null == "asDropin"
        && waited > 0
        && allowed >= waited + ahead
        && lib.hasInfix ''SYMLINK+="ir-camera", TAG+="systemd"'' machine.services.udev.extraRules
        && rules != [ ]
        && lib.all (lib.hasInfix virtual) rules
        && lib.any (lib.hasInfix wants) rules
        && lib.elem device services.ir-camera.bindsTo
        && lib.elem device services.ir-camera.after
      );

  # ir-camera's tests run as it builds: each sample's highest eight bits
  # kept, lines their stride apart, and a short frame refused.
  ir-camera-relays-grey-frames = pkgs.callPackage ./package.nix { };

  # clippy finds nothing in ir-camera, its tests included.
  ir-camera-passes-clippy = passesClippy "ir-camera-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
