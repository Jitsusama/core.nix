# Sweep Gone-Aside Tests

The tests of the sweep setting aside whole an ended tree whose
repository is gone (`lib/core/work/sweep-gone-aside.ts`), or that pi
won't run git in (`lib/core/work/sweep-refused-aside.ts`), each against
a real repository and real tree records, as the sweep's own tests in
`../sweep/` are: which such trees move and which stay, the bound on
how many move in a run, and what the sweep's line says of them, are in
`sweep-gone-aside.test.ts`. They lie beside `../sweep/` and not in it,
since that folder holds as many files as a reader finds his way among.
What they stand on is in `../support/`.
