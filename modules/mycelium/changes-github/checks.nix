# The checks of changes-github, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  onLinux,
  passesClippy,
  pkgs,
  ...
}:
# sense-reader runs the program, and builds only on Linux.
onLinux {
  # The program's tests run as it builds, against a stand-in GitHub: a
  # change's unit says that change and a repository's each change open in
  # it, and once more each that has ended since; every field is said in
  # mycelium's words, and left unsaid where GitHub's answer holds it in no
  # shape read; a unit GitHub can't answer is refused in the program's own
  # words while the others are read; and a GitHub that can't be asked is
  # asked once.
  changes-github-says-how-each-change-stands = pkgs.callPackage ./package.nix { };

  # clippy finds nothing in the program, its tests included.
  changes-github-passes-clippy = passesClippy "changes-github-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
