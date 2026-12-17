# The checks of trial, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{ pkgs, ... }:
{
  # The command, built, run over a folder `trial new` lays, against a server
  # standing in for the models in each maker's own API (tests/trial-test.py):
  # it answers help at each level and refuses a wrong word with the line put
  # right; says everything wrong with a folder at once; lets a rule go only
  # with its reason; makes what is missing and no more, and anew what was
  # read of a piece since made again; sets aside, uncounted, a call that
  # failed, was cut off or answered what can't be read, for the next run to
  # make; prices a call from its tokens with cache read and write apart, at
  # its own model's prices; sends a reader only what its reader would hold,
  # and the context to truth's alone; decides a pair only by a reader of
  # neither maker whose two orders both stand and agree; reads a real piece
  # where an item has one; sends an arm made from another that arm's piece;
  # says what each table rests on, by the items read; keeps what was declared
  # once reading begins; stops at a ceiling of dollars partway; and draws an
  # interval over items. Then over the trial of sessions in tests/works,
  # whose start script stands in for a headless session: a session works in
  # a fresh tree under its caps, named from where the caller stands, and is
  # priced by its tokens; hidden tests say what its change solved and broke
  # on the tree made anew; heavy work is left unmade while the machine is
  # loaded or another trial holds the places; a session that ended by an
  # error, a crash or in silence is set aside with what it spent, each cap
  # is kept as what stopped one, and a scoring that left no score fails
  # alone; and a run told to stop ends its sessions. Last, over the laid
  # folder again: the person picks from a blind set that names no arm and
  # each reader is counted against them; a report says what a good-enough
  # piece costs and who leads; and publishing lays the report and the
  # declaration, refusing a line of an item's context. git keeps each
  # session's change. A Mac's sandbox gives a build its own loopback only
  # when asked, which the stand-in listens on.
  trial-compares-what-a-folder-declares =
    pkgs.runCommandLocal "trial-compares-what-a-folder-declares"
      {
        nativeBuildInputs = [
          pkgs.git
          pkgs.python3
        ];
        __darwinAllowLocalNetworking = true;
      }
      ''
        python3 ${./tests}/trial-test.py ${pkgs.callPackage ./package.nix { }}/bin/trial
        touch $out
      '';
}
