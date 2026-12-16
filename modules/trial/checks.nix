# The checks of trial, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{ pkgs, ... }:
{
  # The command, built, run over a folder `trial new` lays, against a server
  # standing in for the models in each maker's own API (tests/trial-test.py):
  # it answers help at each level and refuses a wrong word with the line put
  # right; says everything wrong with a folder at once; lets a rule go only
  # with its reason; makes what is missing and no more; sets a failed call
  # aside, uncounted, for the next run to make; prices a call from its tokens
  # with cache read and write apart; sends a reader only what its reader
  # would hold, and the context to truth's alone; decides a pair only by a
  # reader of neither maker whose two orders agree; sends an arm made from
  # another that arm's piece; says what each table rests on; and keeps what
  # was declared once reading begins. A Mac's sandbox gives a build its own
  # loopback only when asked, which the stand-in listens on.
  trial-compares-what-a-folder-declares =
    pkgs.runCommandLocal "trial-compares-what-a-folder-declares"
      {
        nativeBuildInputs = [ pkgs.python3 ];
        __darwinAllowLocalNetworking = true;
      }
      ''
        python3 ${./tests/trial-test.py} ${pkgs.callPackage ./package.nix { }}/bin/trial
        touch $out
      '';
}
