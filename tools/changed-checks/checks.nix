# The checks of changed-checks, which checks.nix gathers with every other
# folder's.
{
  holds,
  lib,
  passesClippy,
  pkgs,
  self,
  ...
}:
{
  # changed-checks names a check by how its derivation moved, so what it
  # builds is what a change touched: its tests run as it builds, the
  # whole program among them, against stand-ins for git and nix
  # (tools/changed-checks).
  changed-checks-names-what-moved = pkgs.callPackage ./package.nix { };

  # Each check built-first.txt has changed-checks evaluate first, and
  # begin building while it evaluates the rest, is a check the flake
  # holds. The list is matched against the names changed-checks compares,
  # which are the flake's attributes: a line that names none, as one
  # renamed since or written from a build's log would, is passed over
  # with no word, and its check is built as late as it ever was.
  every-check-built-first-exists =
    let
      lines = map lib.trim (lib.splitString "\n" (builtins.readFile ./built-first.txt));
      named = lib.filter (line: line != "" && !lib.hasPrefix "#" line) lines;
      gone = lib.filter (name: !(self.checks.x86_64-linux ? ${name})) named;
    in
    holds "every-check-built-first-exists" (
      "tools/changed-checks/built-first.txt names ${lib.concatStringsSep ", " gone}, and the "
      + "flake holds no check of that name: give each line a check's attribute, as "
      + "`nix flake show` names it, or take the line off, since changed-checks builds "
      + "first only a check it compares by that name."
    ) (gone == [ ]);

  # clippy finds nothing in changed-checks, its tests included.
  changed-checks-passes-clippy = passesClippy "changed-checks-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
