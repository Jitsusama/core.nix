# The checks of terminal-kit, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  onLinux,
  passesClippy,
  pkgs,
  ...
}:
onLinux {
  # Its tests run as it builds: the shared flags come out of a command line
  # and leave the rest in its order, ink follows --color, NO_COLOR,
  # FORCE_COLOR and the terminal in that order, each role takes the
  # terminal colour holding its pigment, a list holds a mark's cells and
  # gives way by whole items, help opens with the line to type and lists
  # commands ahead of options, a group typed bare answers its help, a wrong
  # word is refused with the line put right, a failure reads in three
  # parts and exits with its code, an answer, a stream's line and a
  # failure asked for as JSON are written with each character the kit
  # keeps from a terminal as its escape, a tag character is kept from one
  # but where it spells a flag, a word quoted for a try line reads back
  # whole in bash, dash, zsh and fish, a panic is a bug, and a local time
  # is read and written back as Eastern time's clocks say it, summer's hour
  # included, in a run of the tests again under its zone.
  terminal-kit-gives-every-command-one-shape = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in terminal-kit, its tests included.
  terminal-kit-passes-clippy = passesClippy "terminal-kit-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
  # The kit's zsh script does its own work, typed into in a real line
  # editor and written for a stand-in command that answers lines the
  # test gives it, since the crate's tests hold what a command answers
  # and can't reach the script or zsh: Tab keeps the order answered,
  # words all given no meaning reach zsh bare, with a tab after each or
  # none, and one among words given a meaning keeps its colon and so
  # its place, a word holding a colon or a backslash goes on the line
  # whole,
  # each typed word reaches the command with its quoting off and
  # unexpanded, and no word runs as code, typed or answered
  # (tests/relays-tab.zsh).
  terminal-kit-relays-tab-in-zsh =
    pkgs.runCommandLocal "terminal-kit-relays-tab-in-zsh" { nativeBuildInputs = [ pkgs.zsh ]; }
      ''
        export HOME=$PWD
        zsh -f ${./tests/relays-tab.zsh} ${./src/completion.zsh}
        touch $out
      '';
}
