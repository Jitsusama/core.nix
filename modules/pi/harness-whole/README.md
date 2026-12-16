# The Harness Built Whole

The harness as one folder of the store, for a machine that takes it as a
built path rather than from a checkout. `package.nix` builds it from this
repository's `harness/` folder, less its tests and what a machine with no
person's sign-ins leaves out, with its production dependencies; says inside
it the commit and the time it is given; and runs `made-ahead.mjs` to keep
what pi's loader would otherwise turn at every start. The flake offers it as
`packages.x86_64-linux.harness`, of the flake's own commit, and as
`lib.harnessAt`, of a commit and a time given. `checks.nix` builds it for no
commit, so a change that would stop it building fails before it merges.

## Holding a Path to a Main

A machine handed a harness's path, with the commit and the time it is said
to be of, checks them against a main it read for itself, with nothing built:

```sh
nix eval --raw github:Jitsusama/core.nix/MAIN#lib.harnessAt \
  --apply 'at: (at { commit = "COMMIT"; committed = TIME; }).outPath'
```

`COMMIT` and `TIME` become words nix reads, so they are held first to forty
letters of `0-9a-f` and to digits alone. An equal path is the harness folder
and the recipe of `MAIN`, whoever handed the path over. The commit and the
time are only what the build says of itself, so the machine holds them to
what it knows: a time no later than now. A machine never evaluates the flake
at a commit it was handed, since evaluating is running what that commit
says.

That the bytes at the path are that recipe's output is not said by the path,
which names what went in: it rests on the key that signed them.

The builder asks the flake itself, `packages.x86_64-linux.harness` of
`github:Jitsusama/core.nix/COMMIT`, directly and with no `--impure`, no
override of an input and no checkout. Asked any other way it can build a path
no machine works out, and nothing on the builder says so.

## The Dependencies' Hash

The hash in `package.nix` follows `harness/package.json`,
`harness/pnpm-lock.yaml`, `harness/pnpm-workspace.yaml`, nixpkgs and its
pnpm. A change to one of them fails `the-harness-builds-whole` with the hash
it got, which goes in `package.nix`. A pnpm in nixpkgs other than the one
`harness/package.json` names fails it too, at the change that moves nixpkgs.
