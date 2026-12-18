# The check of an act that is told its asker, apart from checks.nix
# beside this so neither file runs long: that one gathers this with its
# own and hands it what both read, each said there. It reads a
# machine's evaluation and runs nothing, as those do.
{
  act,
  acts,
  bareNixos,
  holds,
  lines,
  own,
  refusedOnly,
  said,
  self,
  tool,
}:
let
  # An act the account does that is told its asker, beside one that
  # is told nothing and one root does.
  telling = bareNixos [
    self.nixosModules.workstation
    {
      jitsusama.mycelium.account = "someone";
      jitsusama.mycelium.acts = {
        raises-a-window = act // {
          as = "account";
          asker = true;
        };
        ${own} = act // {
          as = "account";
        };
        wakes-a-disk = act;
      };
      home-manager.users.someone.jitsusama.mycelium.declares.reach = [ "internet" ];
    }
  ];
in
{
  # An act the account does that is told its asker says so to its
  # node, as `asker`, and its program hands on its own first word,
  # which the node makes the address of the session that asks; an act
  # that says no such thing says none and hands on nothing. Root's
  # act told its asker, and an act told its asker that takes a word
  # too, are each refused in this module's words: a unit is started
  # with nothing, and a command is handed one word.
  mycelium-tells-only-the-acts-that-say-asker =
    let
      tools = "${telling.pkgs.coreutils}/bin";
    in
    holds "mycelium-tells-only-the-acts-that-say-asker"
      "A NixOS machine naming an act that is told its asker says no such word to its node or says it of an act that names none; the told act's program hands on no word or one told nothing hands one on; or root's act told its asker, or one told its asker that takes a word too, is refused nothing or more than its own line."
      (
        (said telling).raises-a-window.asker
        && !((said telling).${own} ? asker)
        && !((said telling).wakes-a-disk ? asker)
        && !((said telling).raises-a-window ? takes)
        &&
          lines (acts telling).raises-a-window.asAccount == [
            "cd /"
            ''exec ${tools}/env -i ${tools}/timeout 900 ${tool} "$1" </dev/null''
          ]
        &&
          lines (acts telling).${own}.asAccount == [
            "cd /"
            "exec ${tools}/env -i ${tools}/timeout 900 ${tool} </dev/null"
          ]
        && refusedOnly {
          jitsusama.mycelium.account = "someone";
          jitsusama.mycelium.acts.wakes-a-disk = act // {
            asker = true;
          };
        } "that is told its asker is one the account does itself"
        && refusedOnly {
          jitsusama.mycelium.account = "someone";
          jitsusama.mycelium.acts.wakes-a-disk = act // {
            as = "account";
            asker = true;
            takes.https = [ "pages.example" ];
          };
        } "is told its asker and takes a word too"
        && refusedOnly {
          jitsusama.mycelium.account = "someone";
          jitsusama.mycelium.acts.wakes-a-disk = act // {
            as = "account";
            asker = true;
            takes.path = [ "/srv/pages" ];
          };
        } "is told its asker and takes a word too"
      );
}
