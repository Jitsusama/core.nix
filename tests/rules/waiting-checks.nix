# The check that a rule's waiting list read from its folder (waiting.nix)
# says what the list said, in a file of its own since checks.nix, which
# gathers it, holds the rules themselves.
{
  pkgs,
  self,
  waitingLists,
}:
{
  # Each waiting list is a folder of one file for each entry, named for what
  # it waits on, so two changes adding or taking off different entries touch
  # different files and never conflict, as they did in one file of every
  # entry. A list read that way has to say what the file said: a rule given
  # the entries of waiting-planted/ passes a planted tree whose long file
  # waits, and fails it, saying which, once an entry waits on a file that
  # isn't long, and each of a folder's entries comes back, its note aside.
  # An entry under a name that isn't its own is refused, so two changes
  # adding the same entry still meet in one file, and so is one that isn't
  # the kind its list holds, a dated row with no day, one in another form,
  # no lines, a head past one line's field or a fourth field,
  # a key its file's name can't hold, a file that isn't an entry, and the
  # list's old file come back beside its folder, which waiting-beside/
  # plants. The reader's only throws are its refusals, and
  # tryEval catches nothing else, so each refused read below is refused for
  # what it plants, as its kept reads show a planted entry reads otherwise.
  waiting-lists-hold-one-entry-a-file =
    let
      inherit (pkgs) lib;
      planted =
        names:
        builtins.path {
          name = "waiting";
          path = ./waiting-planted;
          filter = path: _: lib.elem (baseNameOf path) names;
        };
      tree = pkgs.runCommandLocal "planted-tree" { } ''
        mkdir $out
        seq 801 >$out/long.rs
        echo 'fn main() {}' >$out/short.rs
      '';
      # The folder holding `entries`, with the note every folder holds.
      folder = entries: planted ([ "README.md" ] ++ entries);
      judged =
        name: entries:
        self.lib.everyLongFileSaysWhy pkgs {
          inherit name;
          src = tree;
          waiting = waitingLists.list (folder entries);
        };
      holding = judged "planted-long-file-waits" [ "long.rs.nix" ];
      failing = pkgs.testers.testBuildFailure (
        judged "planted-short-file-waits" [
          "long.rs.nix"
          "short.rs.nix"
        ]
      );
      refused = read: !(builtins.tryEval (builtins.deepSeq read true)).success;
      kept = {
        "the paths of a folder came back as others" =
          lib.sort lib.lessThan (
            waitingLists.list (folder [
              "long.rs.nix"
              "short.rs.nix"
            ])
          ) != [
            "long.rs"
            "short.rs"
          ];
        "the counts of a folder came back as others" =
          waitingLists.counts (folder [
            "src+a.rs.nix"
            "src+b@c.rs.nix"
          ]) != {
            "src/a.rs" = 2;
            "src/b c.rs" = 1;
          };
        "a daemon's points came back as others" =
          waitingLists.points (folder [ "agents.nix" ]) != { agents = [ "shown" ]; };
        "a dated row came back as another" =
          waitingLists.dated (folder [ "dated.rs.nix" ]) != {
            "dated.rs" = {
              by = "2026-12-13";
              head = "a head that lowers it";
              lines = 2;
            };
          };
        "a folder with no old file beside it came back as another" =
          waitingLists.list (
            builtins.path {
              name = "back-waiting";
              path = ./waiting-beside/back-waiting;
            }
          ) != [ "long.rs" ];
      };
      unrefused = {
        "an entry under a name that isn't its own was read" = waitingLists.list (folder [
          "elsewhere.nix"
        ]);
        "a path was read as a count" = waitingLists.counts (folder [ "short.rs.nix" ]);
        "a count was read as a path" = waitingLists.list (folder [ "src+a.rs.nix" ]);
        "a count was read as points" = waitingLists.points (folder [ "src+a.rs.nix" ]);
        "points were read as a count" = waitingLists.counts (folder [ "agents.nix" ]);
        "a count of 0 was read" = waitingLists.counts (folder [ "none.rs.nix" ]);
        "a count was read as a dated row" = waitingLists.dated (folder [ "src+a.rs.nix" ]);
        "a dated row was read as a count" = waitingLists.counts (folder [ "dated.rs.nix" ]);
        "a row with no day was read" = waitingLists.dated (folder [ "undated.rs.nix" ]);
        "a row whose day isn't YYYY-MM-DD was read" = waitingLists.dated (folder [
          "misdated.rs.nix"
        ]);
        "a row of no lines was read" = waitingLists.dated (folder [ "linesless.rs.nix" ]);
        "a row whose head holds a tab was read" = waitingLists.dated (folder [ "tabbed.rs.nix" ]);
        "a row with a fourth field was read" = waitingLists.dated (folder [ "wider.rs.nix" ]);
        "a key holding a + was read" = waitingLists.counts (folder [ "a+b.nix" ]);
        "a file that isn't an entry was read" = waitingLists.list (folder [
          "long.rs.nix"
          "stray.txt"
        ]);
        "a folder was read with its old file back beside it" =
          waitingLists.list ./waiting-beside/back-waiting;
      };
      wrong =
        lib.attrNames (lib.filterAttrs (_: differs: differs) kept)
        ++ lib.attrNames (lib.filterAttrs (_: read: !refused read) unrefused);
      told =
        lib.concatMapStrings (said: "echo ${lib.escapeShellArg said} >&2; ") wrong
        + lib.optionalString (wrong != [ ]) "exit 1";
    in
    pkgs.runCommandLocal "waiting-lists-hold-one-entry-a-file" { } ''
      ${told}
      test -e ${holding}; l=${failing}/testBuildFailure.log
      grep -qF "short.rs waits to be split" $l || { cat $l; exit 1; }
      ! grep -qF "long.rs is past" $l || { cat $l; exit 1; }
      touch $out
    '';
}
