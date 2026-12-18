# The check of an act whose one word is a file's path, apart from
# checks.nix beside this so neither file runs long: that one gathers
# this with its own and hands it what both read, each said there. It
# reads a machine's evaluation and runs nothing, as those do.
{
  act,
  acts,
  bareNixos,
  holds,
  lib,
  lines,
  refused,
  refusedOnly,
  said,
  self,
  tool,
  wrong,
}:
let
  # The folders a word may be under: one of a home, one with every
  # sign a name may hold.
  under = [
    "/home/someone/notes"
    "/srv/a-b_c.d/shown"
  ];
  # An act the account does whose word is a path under either folder,
  # beside one of root's that takes nothing, on a machine whose
  # account declares itself.
  pathed = bareNixos [
    self.nixosModules.workstation
    {
      jitsusama.mycelium.account = "someone";
      jitsusama.mycelium.acts = {
        shows-a-file = act // {
          as = "account";
          takes.path = under;
        };
        wakes-a-disk = act;
      };
      home-manager.users.someone.jitsusama.mycelium.declares.reach = [ "internet" ];
    }
  ];
in
{
  # An act the account does whose word is a path says the folders it
  # may be under to its node, under the key the node reads, and its
  # program hands its own first word on to the command as the last,
  # quoted whole, with nothing on its input; an act that names no
  # folder says none. A path for root's act, a path beside an https
  # address, and a folder that is no path from the root, ends in a
  # slash, stays or climbs, or holds a space, a quote, a backslash or
  # a letter outside ASCII are each refused in this module's words.
  mycelium-hands-a-path-only-under-the-folders-an-act-names =
    let
      tools = "${pathed.pkgs.coreutils}/bin";
    in
    holds "mycelium-hands-a-path-only-under-the-folders-an-act-names"
      "A NixOS machine naming an act whose word is a path says other folders to its node than the act names, or some of an act that names none, hands the command no word or an unquoted one, or refuses a path for root's act, a path beside an https address or a folder that is no path from the root nothing, or more than its own line."
      (
        (said pathed).shows-a-file.takes == {
          path = under;
        }
        && !((said pathed).wakes-a-disk ? takes)
        &&
          lines (acts pathed).shows-a-file.asAccount == [
            "cd /"
            ''exec ${tools}/env -i ${tools}/timeout 900 ${tool} "$1" </dev/null''
          ]
        && refusedOnly {
          jitsusama.mycelium.account = "someone";
          jitsusama.mycelium.acts.wakes-a-disk = act // {
            takes.path = under;
          };
        } "that takes a word is one the account does itself"
        && wrong {
          takes.https = [ "pages.example" ];
          takes.path = under;
        } "takes an https address and a path both"
        && lib.all (wrongly: wrong { takes.path = [ wrongly ]; } "Each folder a word may be under") [
          ""
          "/"
          "notes"
          "~/notes"
          "/notes/"
          "/a//b"
          "/a/./b"
          "/a/../b"
          "/a b"
          "/a'b"
          "/a\"b"
          "/a`b"
          "/a\\b"
          "/café"
        ]
        &&
          refused {
            jitsusama.mycelium.account = "someone";
            jitsusama.mycelium.acts.reads-a-page = act // {
              as = "account";
              takes.path = [ "/a" ] ++ under;
            };
          } == [ ]
      );
}
