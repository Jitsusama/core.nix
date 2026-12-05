''
  the Nix daemon's door for sandboxes takes between 128 and 256 connections at once: enough that
  several gates evaluating beside a round of VM tests aren't refused at systemd's default of 64,
  which ends an evaluation with a broken pipe, and no more daemons than that for a sandbox to
  start outside itself, each of a size nothing here bounds
''
