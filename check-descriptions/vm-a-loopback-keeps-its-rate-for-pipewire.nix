''
  a loopback camera asked for 30 fps unreduced, as Chromium's 10000/300000 or v4l2-ctl's
  1000/30000, reads back 1/30 and says 30; an account's PipeWire then gives frames to a reader
  asking for 1 to 30 fps, as Tuple does, rather than refusing; and the module's check warns when
  the driver loaded is another build than its own
''
