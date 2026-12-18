# Desktop

The files the hypha workflow keeps for the desktop's launcher to read.
The hypha index's pass, `keepDesktopListsCurrent` in
`../quest-index.ts`, writes them from one walk of the hyphae.

- `file.ts`: writing one such file, by a rename so a reader never
  sees half of it, and only when what it says changed.
- `changes.ts`: what the index says of each open hypha's changes:
  how many it proposed, how many are on trunk and how far those came
  against the machines the person works at.
- `orchestrators.ts`: `orchestrators.json`, the list of orchestrators
  the desktop once read, emptied where an earlier install left one
  and never written after.
