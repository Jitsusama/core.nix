# The checks of receptor-say, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  onLinux,
  passesClippy,
  pkgs,
  ...
}:
onLinux {
  # Its tests run as it builds: mycelium is run by its absolute path with
  # fixed words, a realm of its letters and counts held to u32, each
  # receptor's arguments alone, with any words its caller adds put after
  # its own and given as built; said off, each count is none; a refusal
  # stops there, and a hang is stopped within its time; only a declared
  # address or login, ASCII case aside, is taken as the source's own; a
  # realm's owners are those it alone lists; and the declared owners
  # mycelium takes, and those the given items spell, are each named once
  # in byte order before the items as given. What a caller adds is proved by its own
  # crate's check, as repos-reads-the-disk proves the GitHub receptor's.
  receptor-say-gives-mycelium-words-and-numbers-alone = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in receptor-say, its tests included.
  receptor-say-passes-clippy = passesClippy "receptor-say-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
