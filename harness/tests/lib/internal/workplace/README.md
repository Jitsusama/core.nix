# Workplace Library Tests

The tests of `lib/internal/workplace`: what a machine's config tells
the harness of the place it works at, and what is refused of a
config that can't be read.

- **`workplace.test.ts`**: the section's own keys, each settled on
  its own, so a slip in one undoes nothing another decides.
- **`heavy.test.ts`**: the heavy builders and heavy checkouts a
  place tells, each word held to what a pattern takes as written, and
  the whole section settled in one read.
- **`hidden.test.ts`**: the places a machine hides from fenced
  commands of its own, and the fixed words a config that tried to
  name some and can't be read is refused with.
- **`ledger-tools.test.ts`**: the tools a place adds that the
  ledger counts by name: a relay and the argument that names what it
  ran, and the retrieval tools added to the package's own.
- **`hidden-cases.json`**: the table `hidden.test.ts` runs, a row
  for each config it reads or refuses, kept as data so a case is
  added without touching the test.
