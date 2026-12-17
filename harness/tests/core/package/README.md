# Rules lib/core Keeps

Tests that read every library in `lib/core` at once, for promises no
single library's tests can hold: each git command names its repo, importing
the package loads none of its heaviest dependencies, and a remote's URL
reaches a person without its credential.

They import none of what they read, so a change reaches one only by
changing the rule itself. `pnpm check` and every gate's rule lane run
this folder whole beside `tests/package`, and
`tests/package/code/check-runs-the-package-rules.test.ts` holds each
lane to that.
