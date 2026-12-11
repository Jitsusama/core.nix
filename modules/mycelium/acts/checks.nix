# The checks of mycelium's named acts, which checks.nix gathers with every
# other folder's; its opening comment says what each kind of check proves.
# Both read a machine's evaluation and run nothing: that polkit and
# systemd keep to the rule is vm-a-node-does-only-its-machine-s-named-acts'
# (tests/vm/admin), and no check runs a Mac's sudo.
{
  account,
  bareDarwin,
  bareNixos,
  holds,
  lib,
  onLinux,
  self,
  ...
}:
let
  # Two acts of a machine whose account declares itself, one with a word
  # a shell would split, both commands made up and built by nothing.
  tool = "${builtins.storeDir}/00000000000000000000000000000000-a-tool/bin/a-tool";
  naming = {
    jitsusama.mycelium = {
      account = "someone";
      acts = {
        frees-the-builder = {
          command = [
            tool
            "--once"
            "two words"
          ];
          says = "starts the builder again";
        };
        wakes-a-disk = {
          command = [ tool ];
          says = "wakes a disk";
        };
      };
    };
    home-manager.users.someone.jitsusama.mycelium.declares.reach = [ "internet" ];
  };
  names = lib.attrNames naming.jitsusama.mycelium.acts;
  unit = name: "mycelium-act-${name}.service";
  # Where a system links its programs, which a declaration names
  # rather than the store, so a new systemd or shell moves no
  # declared file and starts no node again.
  linked = "/run/current-system/sw/bin";
  linux = bareNixos [
    self.nixosModules.workstation
    naming
  ];
  mac = bareDarwin [
    self.darwinModules.workstation
    naming
  ];
  # What a machine's declaration says of its acts, read as mycelium reads
  # it: the text names programs of the store, which fromJSON refuses
  # unless it forgets it was built from them, and the words are the same.
  said =
    machine:
    (builtins.fromJSON (
      builtins.unsafeDiscardStringContext (account machine).xdg.configFile."mycelium/declared.json".text
    )).acts;
  acts = machine: machine.config.jitsusama.mycelium.acts;
  # A program's words after the line that names its shell.
  words = program: lib.last (lib.splitString "\n" (lib.removeSuffix "\n" program.text));
  # How many times text says a word.
  times = word: text: builtins.length (lib.splitString word text) - 1;
in
onLinux {
  # On NixOS each act a machine names is a unit that runs the act's one
  # program, its command and words quoted as they were named, once and as
  # root; the declaration hands the node a start of that unit that waits
  # and never asks, by the systemctl the system links; and the one rule
  # that speaks of an act's unit lets the machine's account start those
  # units and names no other.
  mycelium-starts-only-the-acts-a-machine-names =
    let
      inherit (linux.config.systemd) services;
      rules = linux.config.security.polkit.extraConfig;
    in
    holds "mycelium-starts-only-the-acts-a-machine-names"
      "A NixOS machine naming two acts doesn't run each as its own unit, once, by one program holding the command's words as they were named, hands its node other words than a start of that unit, by the systemctl its system links, that waits and never asks, or its polkit rule names another account or other units than those two."
      (
        lib.all (
          name:
          let
            act = (acts linux).${name};
            service = services."mycelium-act-${name}".serviceConfig;
          in
          service.Type == "oneshot"
          && service.ExecStart == "${act.program}"
          &&
            (said linux).${name} == {
              runs = [
                "${linked}/systemctl"
                "start"
                "--wait"
                "--no-ask-password"
                (unit name)
              ];
              does = act.says;
            }
        ) names
        && words (acts linux).frees-the-builder.program == "exec ${tool} --once 'two words'"
        && lib.attrNames (said linux) == names
        &&
          lib.filter (lib.hasPrefix "mycelium-act-") (lib.attrNames services)
          == map (name: "mycelium-act-${name}") names
        && lib.hasInfix ''var account = "someone";'' rules
        && lib.hasInfix "var units = ${builtins.toJSON (map unit names)};" rules
        && times "mycelium-act-" rules == 2
        && times "the-nodes-account" rules == 0
        && times "the-acts-units" rules == 0
      );

  # On a Mac the declaration hands the node one program for each act,
  # which the system links and which runs sudo, never asking, on the
  # act's one program; and sudoers gives the machine's account that
  # program with no argument, in one line for each act and no line more
  # that names one.
  mycelium-sudoes-only-the-acts-a-mac-names =
    let
      sudoers = mac.config.security.sudo.extraConfig;
    in
    holds "mycelium-sudoes-only-the-acts-a-mac-names"
      "A Mac naming two acts hands its node other words than one program its system links, running sudo, never asking, on the act's own program, or its sudoers lines give the account more than each act's program with no argument."
      (
        lib.all (
          name:
          let
            act = (acts mac).${name};
          in
          (said mac).${name} == {
            runs = [ "${linked}/mycelium-acts-${name}" ];
            does = act.says;
          }
          && lib.elem act.asRoot mac.config.environment.systemPackages
          && act.asRoot.meta.mainProgram == "mycelium-acts-${name}"
          && words act.asRoot == "exec /usr/bin/sudo -n ${act.program}"
          # Matched as a pattern, which may hold no path of the store
          # that still knows what built it.
          && lib.hasInfix (builtins.unsafeDiscardStringContext "someone ALL=(root) NOPASSWD: ${act.program} \"\"\n") sudoers
        ) names
        && words (acts mac).frees-the-builder.program == "exec ${tool} --once 'two words'"
        && lib.attrNames (said mac) == names
        && times "mycelium-act-" sudoers == 2
      );
}
