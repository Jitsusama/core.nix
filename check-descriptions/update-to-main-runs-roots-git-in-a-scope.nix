''
  root's git for update-to-main asks systemd-run for a scope capped at 4 GB high, 8 GB at most
  and 1 GB of swap and runs git once inside it, its words, output and answer passed on; when no
  scope is made it runs git uncapped and says so, rather than answering systemd-run's own 1 for
  git; anyone but root runs git as it is
''
