# Head Lands Tests

The tests of the programs in `scripts/head-lands/`, by which a
writer lands its own head: the one it runs (`lay.test.ts`), the run
that one lays (`laid-run.test.ts`) and what that run reads of the
repository's waiting lists before a lane begins
(`waiting-lists.test.ts`), each run against a real git origin.
`gate-stand-in.sh` stands in for the harness's gate on the main a
machine of those cases holds, `net-stand-in.sh` for `merge-net` on
its path and `rule-stand-in.sh` for each of the repository's rules
whose list is read, and `support/` holds what the files share.
