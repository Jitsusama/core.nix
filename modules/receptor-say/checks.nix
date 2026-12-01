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
  # stops there and is said by mycelium's exit alone, its words read,
  # kept to 2 KiB and logged as one plain line, no ignorable mark in it, as
  # a warning naming the program and source, once per source until they
  # or the exit change, a log that can't be written losing that line
  # rather than panicking over it;
  # a hang is stopped within its time, its words
  # logged; and error output past a pipe's size, or held open by another
  # program, holds a say a quarter second at most past mycelium's exit,
  # its words still heard; only a declared address or login, ASCII case
  # aside, is taken as the source's own; a realm's owners are those it
  # alone lists; and the declared owners mycelium takes, and those the
  # given items spell, are each named once in byte order before the items
  # as given. What a caller adds is proved by its own crate's check, as
  # repos-reads-the-disk proves the GitHub receptor's.
  receptor-say-gives-mycelium-words-and-numbers-alone = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in receptor-say, its tests included.
  receptor-say-passes-clippy = passesClippy "receptor-say-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
