''
  the Nix daemon's door for sandboxes takes at least 1024 connections at once, so several gates
  evaluating beside a round of VM tests aren't refused at systemd's default of 64, which ends an
  evaluation with a broken pipe
''
