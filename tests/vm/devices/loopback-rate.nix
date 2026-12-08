# A loopback camera a Chromium app has had, read through PipeWire as Tuple
# reads it. Chromium asks for 30 fps as 10000/300000, the loopback keeps one
# frame interval for both its sides, and PipeWire's V4L2 source reads 30 fps
# put any way but 1/30 as faster than a reader's 30/1 at most, so it refused
# the camera ("no more input formats"); the module's patch keeps the interval
# in lowest terms (../../../modules/v4l2loopback/rate-in-lowest-terms.patch).
# What has to hold shows only with the loopback's driver, a writer filling it
# and an account's PipeWire reading it: the interval reads 1/30 however it was
# asked for, and a PipeWire reader asking for 1 to 30 fps gets frames after a
# program asked for 30 fps as Chromium does. loopback-rate-ask.py stands in for
# Chromium, asking as 10000/300000 and as v4l2-ctl's 1000/30000, and reads the
# interval back by VIDIOC_G_PARM, as PipeWire does; a test pattern stands in
# for the camera, and the reader is given the plugins the camera check's own is
# (../../../modules/call-under-load/reader-plugins.nix). And since a switch
# leaves the old driver loaded, the module's check says nothing of its own
# build, and when the kernel's unpatched one is loaded in its place and the
# camera starts again, the check warns of it in the journal; a run of it a
# restart stops, as a switch and a camera's start both ask, warns of nothing.
# The tests are loopback-rate-vm-test.py, which pytest runs inside the driver
# (tests/lib/vm_pytest.py).
{ self, pkgs }:
let
  # The relay's: a test pattern written to the loopback.
  plugins = pkgs.lib.makeSearchPathOutput "lib" "lib/gstreamer-1.0" [
    pkgs.gst_all_1.gstreamer.out
    pkgs.gst_all_1.gst-plugins-base
    pkgs.gst_all_1.gst-plugins-good
  ];
  readerPlugins = pkgs.callPackage ../../../modules/call-under-load/reader-plugins.nix { };
  gstLaunch = "${pkgs.gst_all_1.gstreamer.bin}/bin/gst-launch-1.0";
  device = "/run/camera/device";
  # What the tests need from Nix, their `values` fixture.
  values = pkgs.writeText "loopback-rate-values.json" (
    builtins.toJSON {
      inherit device;
      reader_plugins = readerPlugins;
      gst_launch = gstLaunch;
      ask = "${pkgs.python3.interpreter} ${./loopback-rate-ask.py}";
      # Another build of the driver than the one loaded: the kernel's own.
      another = "${pkgs.linuxPackages.v4l2loopback}";
    }
  );
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "loopback-rate";

  nodes.machine =
    { config, ... }:
    let
      ctl = "${config.jitsusama.v4l2loopback.package.bin}/bin/v4l2loopback-ctl";
    in
    {
      imports = [
        self.nixosModules.v4l2loopback
        ../../../modules/pipewire/nixos.nix
      ];
      # The loopback's driver, which the module adds only for a camera it
      # names holders for, with the check that the build loaded is its own.
      jitsusama.v4l2loopback.holders.camera = {
        inherit device;
        unit = "camera.service";
        ignoreUnits = [ "camera.service" ];
      };
      # A camera's relay, as the shared cameras' services run theirs, writing
      # a test pattern at 30 fps, so readers see a capture device; left
      # stopped until the tests start it.
      systemd.services.camera = {
        wants = [ "modprobe@v4l2loopback.service" ];
        after = [ "modprobe@v4l2loopback.service" ];
        environment.GST_PLUGIN_PATH = plugins;
        # Started again when it dies, as the shared cameras' relays are, so
        # a restart systemd makes itself can be driven.
        serviceConfig = {
          RuntimeDirectory = "camera";
          Restart = "always";
        };
        preStart = "${ctl} add -n 'Stand-in camera' -x 1 > ${device}";
        script = ''
          exec ${gstLaunch} videotestsrc is-live=true \
            ! video/x-raw,format=NV12,width=320,height=240,framerate=30/1 \
            ! v4l2sink device="$(cat ${device})" sync=false
        '';
        postStop = ''${ctl} delete "$(cat ${device})" || true'';
      };
      # WirePlumber watches cameras only while the account's seat is active
      # (its monitor.camera.seat-monitoring), and a test's su session holds
      # no seat, so that is turned off; the camera is then watched as it is
      # at a desk.
      services.pipewire.wireplumber.extraConfig."10-no-seat"."wireplumber.profiles".main = {
        "monitor.camera.seat-monitoring" = "disabled";
      };
      users.users.joel = {
        isNormalUser = true;
        extraGroups = [ "video" ];
      };
      environment.systemPackages = [
        pkgs.jq
        pkgs.v4l-utils
      ];
    };

  tests = ./loopback-rate-vm-test.py;
  inherit values;
}
