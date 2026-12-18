# Rules the Tests Keep

How the package's own tests are written: an expect says what failed, a
sleep says why, a stop on a timer says why any time will do, a test ends
a renderer by killing it rather than letting it crash, the host's
suites run alone, and `test:host` takes every file a gate's rest lane
leaves to it.

A stop on a timer is any `.abort` or `.kill(` set off by a clock: a
`setTimeout` whose callback stops, an `AbortSignal.timeout`, or a sleep
with a stop within two code lines after it, with any delay but 0. It
passes only with a comment that opens with `any time:` and gives the
reason, on the stop's own lines or just above. Where the stop must land
after something happened, a child started or a request handed over, the
test waits for that with `until` from `tests/support/until.ts` instead.
`sleeps-say-why.test.ts` holds both.

A rule here reads the whole shape of what it looks for, not one spelling
of it, since each rule that read one spelling missed the next. Every
form a rule is known to meet is planted in its own self-test, so a
narrower reading fails there first.

`uncommented-sleeps.txt` lists the sleeps still waiting for their
comment, and only shrinks.

A room's gate runs `test:host` beside the rest of a head's check, and
the rest then leaves out the folders that script names in
`package.json`, read by `scripts/lent-check-left.ts`, so the host's
whole suites run once. `test-host-takes-what-the-rest-leaves.test.ts`
reads both as vitest does, a word of the script taking each file whose
path holds it and a glob leaving out each file it matches, and fails
where a file would be run by neither, or where the script asks vitest
for anything but the process lane, its reporters and those folders: a
name pattern or a shard would narrow what `test:host` takes under a
folder the rest has left whole.

A test makes its folders under `tmpdir()`, which the setup points at the
run's own folder and removes at the end. One it makes in /tmp or
/var/tmp itself is left whenever its own cleanup doesn't run, so
`shared-temp-folders-say-why.test.ts` asks each to say why, on its line
or just above.
