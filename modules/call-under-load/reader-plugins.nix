# The GStreamer plugins the camera check's reader is given: GStreamer's own,
# for the caps filter and the sink that drops frames, and PipeWire's source.
# The package and the VM test that reads a loopback through PipeWire take
# them from here, so the test reads with what the check runs.
{
  gst_all_1,
  lib,
  pipewire,
}:
lib.makeSearchPathOutput "lib" "lib/gstreamer-1.0" [
  gst_all_1.gstreamer.out
  pipewire
]
