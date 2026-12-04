''
  a NixOS machine's update-to-main runs root's git through its own bin/git, which puts it in a
  scope with its memory capped at 4 GB high and 8 GB at most, page cache counted, rather than
  git as it is
''
