# The check of which realm's node a machine tells its acts, which
# checks.nix gathers with every other folder's and keeps apart from
# checks.nix beside this so neither file runs long. It reads a machine's
# evaluation and runs nothing, as those do.
{
  account,
  bareDarwin,
  bareNixos,
  holds,
  lib,
  # What builds a check on Linux alone: this one reads a Mac's
  # evaluation too, and is built once.
  onLinux,
  self,
  ...
}:
let
  # A machine that joins a further realm beside its home one, each run
  # by a node of its own, and what its account declares.
  joining = {
    home-manager.users.someone.jitsusama.mycelium = {
      realm = "home";
      links = [ "one" ];
      alsoJoins.other.links = [ "two" ];
      declares.reach = [ "internet" ];
    };
  };
  # An act its account may ask of root. Its command is made up and built
  # by nothing.
  acting = {
    jitsusama.mycelium.account = "someone";
    jitsusama.mycelium.acts.wakes-a-disk = {
      command = [ "${builtins.storeDir}/00000000000000000000000000000000-a-tool/bin/a-tool" ];
      says = "wakes a disk";
    };
  };
  # The same machine twice on each system: once naming that act, once
  # naming none.
  twice = bare: role: {
    naming = bare [
      role
      joining
      acting
    ];
    plain = bare [
      role
      joining
    ];
  };
  linux = twice bareNixos self.nixosModules.workstation;
  mac = twice bareDarwin self.darwinModules.workstation;
  # What a machine's account reads as its declaration, and the store
  # file holding those words, built as the machine's own.
  words = machine: (account machine).xdg.configFile."mycelium/declared.json".text;
  holding = machine: "${machine.pkgs.writeText "mycelium-declared.json" (words machine)}";
  # Whether those words speak of acts: the text names programs of the
  # store, which fromJSON refuses unless it forgets it was built from
  # them, and the words are the same.
  tellsActs = machine: builtins.fromJSON (builtins.unsafeDiscardStringContext (words machine)) ? acts;
  # The word after --declared among the words a node starts with.
  given =
    said:
    let
      at = lib.lists.findFirstIndex (word: word == "--declared") null said;
    in
    if at == null then null else builtins.elemAt said (at + 1);
  # That word for a machine's node by its unit's name, on NixOS and on
  # a Mac.
  onLinuxGiven =
    machine: unit:
    given (
      lib.splitString " " (toString (account machine).systemd.user.services.${unit}.Service.ExecStart)
    );
  onMacGiven =
    machine: agent: given (account machine).launchd.agents.${agent}.config.ProgramArguments;
  # Whether a machine naming an act gives its home realm's node the
  # declaration whole and its further realm's node the one the same
  # machine naming none gives both of its nodes.
  homeAlone =
    { naming, plain }:
    givenTo:
    tellsActs naming
    && !tellsActs plain
    && givenTo naming "mycelium" == holding naming
    && givenTo naming "mycelium-other" == holding plain
    && givenTo plain "mycelium" == holding plain
    && givenTo plain "mycelium-other" == holding plain;
in
onLinux {
  # A machine that joins two realms runs a node for each, and a realm's
  # sessions ask its node alone. An act is the machine's word for what
  # its home realm's sessions may have done, so the home realm's node is
  # given the declaration whole and a further realm's node the same
  # words with no act among them: the file a machine naming no act
  # gives its nodes. Told the acts too, a further realm's node would run
  # one for a session of a realm whose text may not cross into the home
  # one, and answer it what the act read there.
  mycelium-tells-only-its-home-realm-s-node-its-acts =
    holds "mycelium-tells-only-its-home-realm-s-node-its-acts"
      "A machine that joins a further realm and names an act, on NixOS or nix-darwin, doesn't give its home realm's node the declaration that says the act, gives a further realm's node a declaration that says it too, or one other than a machine naming no act gives its nodes, or a machine naming none gives its two nodes different declarations."
      (homeAlone linux onLinuxGiven && homeAlone mac onMacGiven);
}
