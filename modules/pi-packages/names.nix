# What a name in pi-packages' settings must be for the program to take
# it (src/config.rs): readings of one string, kept apart from home.nix
# so checks.nix holds each to the program's own list of spellings
# (tests/repositories.json) with no machine built.
{ lib }:
let
  # `said` with no slash after it, however many it ends with, as the
  # program trims them.
  unslashed = said: if lib.hasSuffix "/" said then unslashed (lib.removeSuffix "/" said) else said;
  # `said` with no `.git` after it, however many it ends with.
  bare = said: if lib.hasSuffix ".git" said then bare (lib.removeSuffix ".git" said) else said;
  # Whether a part of a path is a name.
  isName = part: part != "" && part != "." && part != "..";
in
rec {
  # Whether `path` is names alone, as the program asks of a folder
  # (`named_folders`).
  named = path: lib.all isName (lib.splitString "/" (unslashed path));

  # Whether `path` names a host and a path under it, as the program asks
  # of a repository (`repository`, `Package::new`), which reads past
  # every slash and then every `.git` it ends with and counts no `.` or
  # `..` left by that.
  hostAndPath =
    path: builtins.length (builtins.filter isName (lib.splitString "/" (bare (unslashed path)))) >= 2;

  # Whether `path` is a repository the program fetches from where it
  # says and keeps under that name: a host alone would cost every
  # package its update, since the program refuses the whole of its
  # settings, and one not names alone is fetched from somewhere other
  # than it reads.
  placed = path: named path && hostAndPath path;

  # Whether `ref` is a ref said whole, as the program asks of one a
  # package follows (`names_a_ref`): `refs`, then two names or more of
  # letters, digits, `-`, `_` and `.`, none of them one git holds no ref
  # by (starting with a dot, ending `.lock`, or with two dots together),
  # and the whole not ending with a dot, which git holds no ref by
  # either.
  followed =
    ref:
    let
      held = part: !lib.hasPrefix "." part && !lib.hasSuffix ".lock" part && !lib.hasInfix ".." part;
    in
    builtins.match "refs(/[A-Za-z0-9_.-]+)(/[A-Za-z0-9_.-]+)+" ref != null
    && !lib.hasSuffix "." ref
    && lib.all held (lib.splitString "/" ref);
}
