# Change Reads Tests

The tests of `lib/change-reads`, a test file beside the name of the
module it tests. `hosts.test.ts` proves the register with a made-up
host (`tests/support/change-read-host.ts`): how a host registers over
the bus before or after the reader, and what the reader takes of what
a host answers. `asked.test.ts` proves which forms of a `view` and a
`checks` ask for what a watch tells.
