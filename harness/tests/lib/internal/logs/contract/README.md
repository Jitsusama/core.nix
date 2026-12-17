# A Lean Record's Contract

A made-up session's log and what the record's reader says of it
lean, kept side by side. A folder of tests with no source folder of
its name: it holds no test, only the two files a test reads.

Two programs read a lean record's lines, this package's reader, which
writes them, and the portal's record, which draws a session's talk
from them. Each held its own cases to shapes typed from reading the
other's source, and a failed call's two texts ran together on a far
session's page with every case of both green. So the lines are kept
once, here, and each side's case reads them from this folder: a
reader that changes what it says changes what the other reads.

## Files

- **`session.jsonl`**: a session's log as pi writes one, every line
  of it made up. It holds an entry of each kind a record's reader
  tells apart: what a person typed, with a picture, with a picture
  alone and with none; what a model thought, wrote and called; a
  thought its provider withheld; what a tool printed where it
  passed, where it failed in two text parts and where it gave a
  picture; a turn that failed; a peer's message and two jobs'
  reports; a command a person ran; a compaction; a branch left
  behind; and the notes of a session that a page shows none of.
- **`lean.jsonl`**: what `scripts/pi-record.ts` prints of that log,
  asked for its newest 300 entries, lean: the page line, the log's
  first line, each entry and where the reader is caught up to.

## Readers

- `tests/lib/internal/logs/record-contract.test.ts` holds the second
  file to be what the reader says of the first, line for line.
- The portal's record is the second reader, in `modules/portal` of
  the repository this package is kept in.

## Making the Lean File Anew

A change to what a lean entry keeps changes `lean.jsonl`, and the
case above fails until it is made anew by a run of the program, the
log laid where pi would keep it:

```sh
mkdir -p "$TMPDIR/contract/--src--"
cp tests/lib/internal/logs/contract/session.jsonl \
  "$TMPDIR/contract/--src--/2026-12-09T12-00-00-000Z_01a2c0de-0000-7000-8000-00000000c0de.jsonl"
echo '{"session":"01a2c0de-0000-7000-8000-00000000c0de","lean":true,"last":300}' |
  PI_CODING_AGENT_SESSION_DIR="$TMPDIR/contract" \
    node scripts/pi-record.ts > tests/lib/internal/logs/contract/lean.jsonl
```
