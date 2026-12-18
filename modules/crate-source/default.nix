# The source one of the Rust crates under modules/ is built from, cut from
# modules/ itself so each crate it reads by path lies where its manifest
# says: its own manifest, lock and src, what else of its own it names in
# `also` (its tests, a file they read), and the manifest and src of each
# crate it names in `beside`. Every such crate's package.nix said these
# lines itself, the same in each but for the names, and says them here once.
#
# A crate is named by its manifest and not by its folder, its own as
# `./Cargo.toml` and one beside it as `../terminal-kit/Cargo.toml`: what
# reads the tree for the files a check takes (tools/changed-checks) reads a
# folder named whole as every file under it, its checks.nix among them, and
# a manifest as that one file. The cut is the same store path the lines it
# replaces made, since a fileset's source is named by what it holds.
lib:
{
  manifest,
  also ? [ ],
  beside ? [ ],
}:
let
  # The folder a manifest lies in, and a path in it.
  within = crate: name: dirOf crate + "/${name}";
in
lib.fileset.toSource {
  root = ../.;
  fileset = lib.fileset.unions (
    [
      manifest
      (within manifest "Cargo.lock")
      (within manifest "src")
    ]
    ++ also
    ++ lib.concatMap (theirs: [
      theirs
      (within theirs "src")
    ]) beside
  );
}
