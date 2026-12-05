''
  the Nix daemon's door for sandboxes takes between 128 and 256 connections at once: enough that
  several gates evaluating beside a round of VM tests aren't refused at systemd's default of 64,
  which ends an evaluation with a broken pipe, and few enough that a sandbox opening them in a
  loop holds no more than some 4.5 GB of daemons outside itself
''
