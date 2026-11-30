# The checks of ir-camera, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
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
  # The relay binds to the loopback's device, whose job systemd fails at
  # 90 s from when boot first asks for it, before the loopback's two
  # minutes for udev start. The longer wait reaches the device only as a
  # drop-in: written whole, the unit would replace the one udev makes.
  ir-camera-device-outlasts-udevs-wait =
    let
      inherit
        ((bareNixos [
          self.nixosModules.ir-camera
          {
            jitsusama.irCamera = {
              source = "/run/ir-camera/source";
              format = "Y10";
              width = 640;
              height = 360;
            };
          }
        ]).config.systemd
        )
        services
        units
        ;
      device = "dev-ir\\x2dcamera.device";
      unit = units.${device} or { };
    in
    holds "ir-camera-device-outlasts-udevs-wait"
      "the IR camera's device isn't given three minutes by a drop-in, or the relay doesn't bind to it"
      (
        unit.overrideStrategy or null == "asDropin"
        && lib.hasInfix "JobRunningTimeoutSec=3min" unit.text or ""
        && lib.elem device services.ir-camera.bindsTo
      );

  # ir-camera's tests run as it builds: each sample's highest eight bits
  # kept, lines their stride apart, and a short frame refused.
  ir-camera-relays-grey-frames = pkgs.callPackage ./package.nix { };

  # clippy finds nothing in ir-camera, its tests included.
  ir-camera-passes-clippy = passesClippy "ir-camera-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
