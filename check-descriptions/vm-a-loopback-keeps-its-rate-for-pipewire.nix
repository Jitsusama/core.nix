''
  a loopback camera asked for 30 fps unreduced, as Chromium's 10000/300000 or v4l2-ctl's
  1000/30000, reads back 1/30 and says 30; an account's PipeWire then gives frames to a reader
  with the camera check's plugins asking for 1 to 30 fps, as Tuple does, rather than refusing, and
  a read naming a node PipeWire no longer has is never given the other camera, which the same
  read without the check's setting is; and the module's check says nothing of its own build,
  and runs again and warns in the journal once another build is loaded and the camera starts,
  and runs again when systemd itself restarts a camera whose service died; and a run of the check a
  restart stops, as a switch and a camera's start both ask, warns of nothing in the journal
''
