# What the Stretches Keep Apart

What `../stretches.rs` keeps in files of their own:

- `alike.rs`: what the maps of one ledger hold alike, held once as
  the ledger is read: a file's key in each map by machine as the
  file's own, what a machine holds of a file as the file's entry
  says it, one in memory for every machine that holds that, and one
  version for the deletions forgotten at it; and how a worker's
  later word is held beside what the other workers hold.
- `key.rs`: a key as a stretch holds it, its words one in memory
  for every stretch given that key.
