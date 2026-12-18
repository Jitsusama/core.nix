# Hosted Pi Tests

The tests of pi as a host runs it, built with every host patch by
`../../hosted-pi.nix`. Each runs against that build's folder in a check of
`../../hosted-pi-checks.nix` named for it, and those of the patches the
windowed pi shares run against its build too, in `../../windowed-pi/checks.nix`.
The helpers some tests import sit beside them: `hosted-pi-session.mjs`,
`hosted-keyed-packages.mjs` and `mid-output-handoff-streams.mjs`.
