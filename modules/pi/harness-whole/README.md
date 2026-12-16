# The Harness Built Whole

The harness as one folder of the store, for a machine that takes it as a
built path rather than from a checkout. `package.nix` builds it from this
repository's `harness/` folder with its production dependencies, says inside
it the commit and the time it was read at, and runs `made-ahead.mjs` to keep
what pi's loader would otherwise turn at every start. The flake offers it as
`packages.x86_64-linux.harness`, and `checks.nix` builds it at no commit, so
a change that would stop it building fails before it merges.

A machine given a path and a commit can check the two against each other
with nothing built:

```sh
nix eval --raw github:Jitsusama/core.nix/COMMIT#packages.x86_64-linux.harness.outPath
```

The dependencies' hash in `package.nix` follows `harness/package.json`,
`harness/pnpm-lock.yaml`, `harness/pnpm-workspace.yaml` and nixpkgs' pnpm. A
change to one of them fails `the-harness-builds-whole` with the hash it got,
which goes in `package.nix`.
