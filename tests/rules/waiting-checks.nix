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
  # isn't long. An entry under a name that isn't its own is refused, so two
  # changes adding the same entry still meet in one file, and so is one that
  # isn't the kind its list holds.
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
      judged =
        name: entries:
        self.lib.everyLongFileSaysWhy pkgs {
          inherit name;
          src = tree;
          waiting = waitingLists.list (planted entries);
        };
      holding = judged "planted-long-file-waits" [ "long.rs.nix" ];
      failing = pkgs.testers.testBuildFailure (
        judged "planted-short-file-waits" [
          "long.rs.nix"
          "short.rs.nix"
        ]
      );
      refused = read: !(builtins.tryEval (builtins.deepSeq read true)).success;
      wrong =
        lib.optional (
          waitingLists.set (planted [ "src+a.rs.nix" ]) != { "src/a.rs" = 2; }
        ) "a count read from its own file came out as something else"
        ++ lib.optional (
          !refused (waitingLists.list (planted [ "elsewhere.nix" ]))
        ) "an entry under a name that isn't its own was read"
        ++ lib.optional (
          !refused (waitingLists.set (planted [ "short.rs.nix" ]))
        ) "a path was read as a count";
    in
    pkgs.runCommandLocal "waiting-lists-hold-one-entry-a-file" { } ''
      ${lib.concatMapStrings (said: "echo ${lib.escapeShellArg said} >&2; ") wrong}
      ${lib.optionalString (wrong != [ ]) "exit 1"}
      test -e ${holding}
      grep -qF "short.rs waits to be split" ${failing}/testBuildFailure.log || { cat ${failing}/*.log; exit 1; }
      touch $out
    '';
}
