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
  # change's unit says that change, though its repository is wanted beside
  # it, and a repository's each change open in it, and in a few readings
  # each that has ended since; what was open in a repository is kept
  # through readings that refused it or left it out, as is a change still
  # open that is no longer shown, each asked after in its turn; every
  # field is said in mycelium's words, and left unsaid where GitHub's
  # answer holds it in no shape read or errs on it; a unit GitHub can't
  # answer is refused in the program's own words, never GitHub's nor the
  # broker's, while the others are read; a GitHub that can't be asked is
  # asked once, and one that is slow is left inside the reader's minute,
  # the reading ending as one that read what it could; each line is one
  # sense-reader takes; and the built command ends as its help says a
  # reading of each kind does.
  changes-github-says-how-each-change-stands = pkgs.callPackage ./package.nix { };

  # clippy finds nothing in the program, its tests included.
  changes-github-passes-clippy = passesClippy "changes-github-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
