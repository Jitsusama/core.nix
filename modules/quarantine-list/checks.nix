# The checks of quarantine-list, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  passesClippy,
  pkgs,
  ...
}:
{
  # Its tests run as it builds: a commit's list is read from the folder
  # alone once it holds a test's file, from the one file while it holds
  # none, as empty where the folder stands alone and as none where neither
  # does; a stray file never makes the folder win; and a file that won't
  # show, isn't a list, or is misnamed, empty or holding another test's
  # entry leaves the whole list unread, naming the file and why; and the
  # rule the check's program, quarantine-holds, runs names each such file,
  # and the one file beside a test's, with the readers' own parser.
  quarantine-list-reads-one-rule-for-every-reader = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in quarantine-list, its tests and stand-in git
  # included.
  quarantine-list-passes-clippy = passesClippy "quarantine-list-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
  # clippy finds nothing in the commands built on it, quarantine-holds and
  # quarantine-at.
  quarantine-list-programs-passes-clippy = passesClippy "quarantine-list-programs-passes-clippy" (
    pkgs.callPackage ./programs/package.nix { }
  );
}
