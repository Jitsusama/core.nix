''
  hang-panic's sleep hook, run with an empty PATH against a stand-in of busctl, stops systemd's
  runtime watchdog for each step that hibernates and hands it back to systemd's own setting
  after, leaves it running through a suspend, suspend-then-hibernate's first step included,
  and touches nothing when it isn't running
''
