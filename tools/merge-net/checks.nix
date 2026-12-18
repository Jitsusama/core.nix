# The checks of merge-net, which checks.nix gathers with every other folder's.
{
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
let
  # The lines of the list `file` that name anything, trimmed.
  named =
    file:
    lib.filter (line: line != "" && !lib.hasPrefix "#" line) (
      map lib.trim (lib.splitString "\n" (builtins.readFile file))
    );

  # The names on a line of a list.
  names = line: lib.filter (name: name != "") (lib.splitString " " line);

  # The lines of the list `file` that aren't two names of checks the
  # flake holds, the second named first by no line of that list nor of
  # one of `beside`: a list of checks left unbuilt before a merge, each
  # with the twin a gate builds in its place.
  twinless =
    file: beside:
    let
      left = map (line: lib.head (names line)) (lib.concatMap named ([ file ] ++ beside));
      held = name: self.checks.x86_64-linux ? ${name};
      paired =
        line:
        let
          pair = names line;
        in
        builtins.length pair == 2 && lib.all held pair && !(lib.elem (lib.last pair) left);
    in
    lib.filter (line: !(paired line)) (named file);
in
{
  # clippy finds nothing in merge-net, its tests included.
  merge-net-passes-clippy = passesClippy "merge-net-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );

  # Each file of the net's quarantine list is named for its test and holds
  # that test's entries alone, and at least one, since every reader refuses
  # the whole list over one that doesn't, and the one file stands beside
  # none of them. The readers' own rule says so (quarantine-list's, run by
  # its program quarantine-holds; the rule's tests plant each wrong shape),
  # with the parser they read with, and it reads the files as it builds, so one that isn't
  # JSON is named rather than stopping the evaluation of every check.
  the-quarantine-holds-one-test-a-file =
    let
      list = pkgs.callPackage ../../modules/quarantine-list/programs/package.nix { };
      held = "${list}/bin/quarantine-holds";
      # Either may be gone: the one file once every entry is in the folder.
      there = path: if builtins.pathExists path then path else "/none";
    in
    pkgs.runCommandLocal "the-quarantine-holds-one-test-a-file" { } ''
      ${held} ${there ./quarantine} ${there ./quarantine.json}
      touch $out
    '';

  # Each check at-the-merge.txt has `merge-net ready` build at what a head
  # lands as is a check the flake holds. Ready passes over a name the merge
  # lacks, so that a change renaming or dropping one lands with the program
  # main builds; without this a rename that forgot the list would leave its
  # check unweighed from then on, with no word. A list read as naming
  # nothing fails too, since that reading would pass any list.
  every-check-weighed-at-the-merge-exists =
    let
      lines = map lib.trim (lib.splitString "\n" (builtins.readFile ./at-the-merge.txt));
      named = lib.filter (line: line != "" && !lib.hasPrefix "#" line) lines;
      gone = lib.filter (name: !(self.checks.x86_64-linux ? ${name})) named;
      said =
        if named == [ ] then
          "tools/merge-net/at-the-merge.txt names no check, so ready weighs nothing at a merge."
        else
          "tools/merge-net/at-the-merge.txt names ${lib.concatStringsSep ", " gone}, and the "
          + "flake holds no check of that name: give each line its check's name now, or take "
          + "the line off, or ready passes it over at every merge.";
    in
    holds "every-check-weighed-at-the-merge-exists" said (named != [ ] && gone == [ ]);

  # Each check left-to-the-gate.txt has changed-checks leave unbuilt for a
  # change its writers' gate speaks for is a check the flake holds. The
  # list is matched against the names changed-checks compares, which are
  # the flake's attributes and never a derivation's own name: a line that
  # names none, as one written from a build's log would, leaves nothing,
  # with no word. An empty list is no fault: it leaves nothing, and says
  # so by naming nothing.
  every-check-left-to-the-gate-exists =
    let
      list = builtins.readFile ./left-to-the-gate.txt;
      lines = map lib.trim (lib.splitString "\n" list);
      named = lib.filter (line: line != "" && !lib.hasPrefix "#" line) lines;
      gone = lib.filter (name: !(self.checks.x86_64-linux ? ${name})) named;
    in
    holds "every-check-left-to-the-gate-exists" (
      "tools/merge-net/left-to-the-gate.txt names ${lib.concatStringsSep ", " gone}, and the "
      + "flake holds no check of that name: give each line a check's attribute, as "
      + "`nix flake show` names it, or take the line off, since changed-checks leaves "
      + "unbuilt only a check it compares by that name."
    ) (gone == [ ]);

  # Each line of left-to-the-net.txt names two checks the flake holds, the
  # one changed-checks leaves unbuilt before every merge and the twin a
  # gate builds in its place, and no twin is a check left itself. The
  # list is matched against the flake's attributes, as the gate's is: a
  # line whose first name is no check leaves nothing, with no word, and
  # one whose twin is none, or is left too, would leave a check to the net
  # with nothing like it built before a merge. An empty list is no fault.
  every-check-left-to-the-net-has-its-twin =
    let
      wrong = twinless ./left-to-the-net.txt [ ];
    in
    holds "every-check-left-to-the-net-has-its-twin" (
      "tools/merge-net/left-to-the-net.txt holds the line "
      + lib.concatStringsSep "; and the line " wrong
      + ", which isn't two names of checks the flake holds, the second left to the net by no "
      + "line: give it the check left and then its twin, each as `nix flake show` names it, "
      + "or take the line off, since changed-checks leaves a check unbuilt only by such a line."
    ) (wrong == [ ]);

  # Each line of left-to-the-merge.txt names two checks the flake holds,
  # the one changed-checks leaves to the merge's own tree where it must
  # build the crate's tests and the twin it builds in its place, and no
  # twin is a check that list or the net's leaves unbuilt itself. A line
  # whose first name is no check leaves nothing, with no word, and one
  # whose twin is none, or is left too, would leave a check to the main
  # that holds the merge with nothing like it built before. An empty list
  # is no fault.
  every-check-left-to-the-merge-has-its-twin =
    let
      wrong = twinless ./left-to-the-merge.txt [ ./left-to-the-net.txt ];
    in
    holds "every-check-left-to-the-merge-has-its-twin" (
      "tools/merge-net/left-to-the-merge.txt holds the line "
      + lib.concatStringsSep "; and the line " wrong
      + ", which isn't two names of checks the flake holds, the second left unbuilt by no "
      + "line of it or of left-to-the-net.txt: give it the check left and then its twin, "
      + "each as `nix flake show` names it, or take the line off, since changed-checks "
      + "leaves a check to the merge's own tree only by such a line."
    ) (wrong == [ ]);

  # No list here leaves unbuilt a check of mycelium's that runs test
  # programs once its lints end: one a `run = ` line of
  # mycelium/nix/checks.nix belongs to, named by the nearest `name = `
  # line above it. The writers' gate runs no test program for a head that
  # moves nothing compiled under the crate
  # (mycelium/scripts/writers-gate-left.sh), so the programs that read a
  # file by its path run for such a head in those checks alone, and the
  # crate's own cases hold each of them to such a line
  # (mycelium/scripts/protocol-pages-test.sh). One of those checks named
  # first on a line of a list would let that head merge with its readers
  # run by nothing. A file that shows no such check fails as well, since
  # this would then pass by reading nothing.
  no-check-left-unbuilt-runs-what-the-gate-leaves =
    let
      lines = lib.splitString "\n" (builtins.readFile ../../mycelium/nix/checks.nix);
      called = line: builtins.match ''[[:space:]]*name = "([^"]+)";'' line;
      runs = line: builtins.match ''[[:space:]]*run = ".*";'' line != null;
      none = {
        last = null;
        running = [ ];
      };
      step =
        so: line:
        if called line != null then
          so // { last = lib.head (called line); }
        else if runs line && so.last != null then
          so // { running = so.running ++ [ so.last ]; }
        else
          so;
      read = lib.foldl' step none lines;
      left = map (line: lib.head (names line)) (
        lib.concatMap named [
          ./left-to-the-gate.txt
          ./left-to-the-merge.txt
          ./left-to-the-net.txt
        ]
      );
      wrong = lib.filter (name: lib.elem name left) read.running;
    in
    holds "no-check-left-unbuilt-runs-what-the-gate-leaves" (
      if read.running == [ ] then
        "mycelium/nix/checks.nix shows no check that runs test programs, by a line opening "
        + "`run = ` under one opening `name = `, so nothing says which checks the writers' "
        + "gate leaves a head's readers to: keep those two lines as this check reads them, "
        + "or teach it the new shape."
      else
        "A list under tools/merge-net leaves ${lib.concatStringsSep ", " wrong} unbuilt before "
        + "a merge, and mycelium/nix/checks.nix runs test programs there that the writers' "
        + "gate runs for no head it lets off, so such a head would merge with none of them "
        + "run: take the name off left-to-the-gate.txt, left-to-the-merge.txt and "
        + "left-to-the-net.txt, or move those programs to a check no list leaves."
    ) (read.running != [ ] && wrong == [ ]);

  # Each line of tools-built-from.txt names a path the tree holds, a
  # folder with its slash and a file without. `ready` matches a head's
  # paths against the lines as they are written
  # (tools/merge-net/src/ready/pull/tools.rs): a line that names
  # nothing, as one for a file since moved would, or a folder written as
  # a file, sends no head that moves the merge tools to the keeper of
  # main, with no word.
  every-path-the-merge-tools-are-built-from-exists =
    let
      path = line: ../.. + "/${lib.removeSuffix "/" line}";
      folder = line: builtins.readFileType (path line) == "directory";
      wrong = line: !(builtins.pathExists (path line)) || lib.hasSuffix "/" line != folder line;
      gone = lib.filter wrong (named ./tools-built-from.txt);
    in
    holds "every-path-the-merge-tools-are-built-from-exists" (
      "tools/merge-net/tools-built-from.txt names ${lib.concatStringsSep ", " gone}, and the "
      + "tree holds no such path, or holds a folder where the line names a file or a file "
      + "where it names a folder: write each line as the path lies in the tree, a folder "
      + "with its slash, or take the line off, since merge-net ready sends to the keeper "
      + "of main only a head that moves a path a line names."
    ) (gone == [ ]);

  # A gate's first line names `nix run .#merge-net -- needs --touched` for
  # a machine whose own merge-net is older than the tree's and refuses the
  # option (NEEDS_BESIDE in tools/changed-checks/src/command.rs). That
  # runs only while the flake offers merge-net under that name: without
  # this the offer could go, and the line would send a writer to an
  # attribute nix can't find.
  the-flake-offers-the-merge-net-a-gate-names = holds "the-flake-offers-the-merge-net-a-gate-names" (
    "The flake's legacyPackages offers no merge-net, which a gate's first line tells a "
    + "writer to run (nix run .#merge-net -- needs --touched): offer it again in "
    + "flake.nix, or take those words off NEEDS_BESIDE in "
    + "tools/changed-checks/src/command.rs."
  ) (self.legacyPackages.x86_64-linux ? merge-net);
}
# merge-net reads a process's start from /proc, which only Linux has.
// onLinux {
  # merge-net decides what to run, tell, quarantine and hold from what
  # each run gave, so its tests drive a round against a stand-in for git,
  # nix and GitHub, and run as it builds (tools/merge-net).
  merge-net-catches-a-broken-merge = pkgs.callPackage ./package.nix { };
}
