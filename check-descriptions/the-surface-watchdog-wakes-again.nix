''
  the Surface Laptop 4 arms systemd's runtime watchdog at 30 s, and its sleep hook, run with an
  empty PATH against a stand-in of busctl, stops that watchdog before a sleep and starts it again
  after at the same timeout, touching nothing when it isn't running
''
