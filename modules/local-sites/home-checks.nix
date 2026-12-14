# The checks of what the home's builder does with a fault it meets in the
# sites' folder and with its own copies there, which local-sites' checks.nix
# gathers beside its own. Both run the builder over cases on a stand-in for
# a disk, since no build can fill or fail one, and both lay and build a
# home for a case the same way, so the two are handed the same things.
{ homeBuilds }:
let
  # The stand-in for a disk, and what the two files of cases share.
  handed = [
    ./tests/home-on-a-failing-disk.py
    ./tests/home-cases.sh
  ];
in
{
  # What stands at a name in the sites' folder is the sessions', and costs
  # the builder a line at most: a folder, a pipe, a link to a device with no
  # end, none of which is waited on or read without end, and a folder, a
  # file or a record the account may not write or read. No session ends a
  # build: only a fault the machine is shown to have made, met writing,
  # ends it, by a traceback, a line of the home's naming the file, and 1,
  # no copy left, and the step at a switch ends there. Any other fault, and
  # every fault met reading, is said and passed over. A record that can't
  # be read with no home built yet leaves a home
  # (tests/home-tells-whose-fault-it-is.sh).
  home-tells-whose-fault-it-is = homeBuilds {
    name = "home-tells-whose-fault-it-is";
    cases = ./tests/home-tells-whose-fault-it-is.sh;
    inherit handed;
  };

  # A build's copy is its own: made new and through no link at a name
  # where something was planted, left alone by a build beside it, said as
  # the sessions' where it is taken away before its move, taken away when a
  # signal stops the build, which then ends as that signal ends a program,
  # and swept once its build is gone (tests/home-minds-its-copies.sh).
  home-minds-its-copies = homeBuilds {
    name = "home-minds-its-copies";
    cases = ./tests/home-minds-its-copies.sh;
    inherit handed;
  };
}
