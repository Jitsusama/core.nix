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
  # a shell would split, end a command at and read a variable in, the
  # other ended sooner than most and its runs held five minutes apart;
  # both commands made up and built by nothing. A second account
  # declares itself too, which the machine lets do no act.
  tool = "${builtins.storeDir}/00000000000000000000000000000000-a-tool/bin/a-tool";
  naming = {
    jitsusama.mycelium = {
      account = "someone";
      acts = {
        frees-the-builder = {
          command = [
            tool
            "--once"
            "two words; $HOME"
          ];
          says = "starts the builder again";
        };
        wakes-a-disk = {
          command = [ tool ];
          says = "wakes a disk";
          lasts = 60;
          apart = 300;
        };
      };
    };
    home-manager.users.someone.jitsusama.mycelium.declares.reach = [ "internet" ];
    home-manager.users.other = {
      home.stateVersion = "26.05";
      jitsusama.mycelium.declares.reach = [ "internet" ];
    };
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
    { users.users.other.isNormalUser = true; }
  ];
  mac = bareDarwin [
    self.darwinModules.workstation
    naming
    { users.users.other.home = "/Users/other"; }
  ];
  # A machine whose account is named with a dot, as a Mac's often is,
  # and names one act.
  dotted = {
    jitsusama.mycelium.account = "some.one";
    jitsusama.mycelium.acts.wakes-a-disk = act;
  };
  dottedMac = bareDarwin [
    self.darwinModules.workstation
    dotted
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
  # What a machine's declaration says of one act where it says all the
  # node reads of it and no word more: the words to run, what it does,
  # and the seconds its runs are held apart under the key the node
  # reads (`apart_s`), only where the machine names them. Said of an
  # act that names none, the node would refuse asks no machine meant
  # it to; left out of one that does, nothing would be held apart.
  saidAs =
    act: runs:
    {
      inherit runs;
      does = act.says;
    }
    // lib.optionalAttrs (act.apart != null) { apart_s = act.apart; };
  # Whether a machine's declaration says the seconds of the one act
  # that names them, as it named them, and none of the act beside it.
  heldApart =
    machine:
    (said machine).wakes-a-disk.apart_s or null == 300 && !((said machine).frees-the-builder ? apart_s);
  # A program's lines after the one that names its shell.
  lines = program: lib.tail (lib.splitString "\n" (lib.removeSuffix "\n" program.text));
  # Whether the other account's declaration speaks of acts at all.
  tellsTheOther =
    machine:
    builtins.fromJSON (
      builtins.unsafeDiscardStringContext
        machine.config.home-manager.users.other.xdg.configFile."mycelium/declared.json".text
    )
    ? acts;
  # What a machine naming acts wrongly is refused with, of this module's
  # own refusals.
  refused =
    wrongly:
    map (refusal: refusal.message) (
      lib.filter (refusal: !refusal.assertion && lib.hasInfix "jitsusama.mycelium.acts" refusal.message)
        (bareNixos [
          self.nixosModules.workstation
          wrongly
        ]).config.assertions
    );
  refusedOnly = wrongly: saying: map (lib.hasInfix saying) (refused wrongly) == [ true ];
  act = {
    command = [ tool ];
    says = "wakes a disk";
  };
  # How many times text says a word.
  times = word: text: builtins.length (lib.splitString word text) - 1;
in
onLinux {
  # On NixOS each act a machine names is a unit that runs the act's one
  # program, its command and words quoted as they were named, once and as
  # root; the declaration hands the node a start of that unit that waits
  # and never asks, by the systemctl the system links; and the one rule
  # that speaks of an act's unit lets the machine's account start those
  # units and names no other. The seconds an act's runs are held apart
  # reach the node where the machine names them and not otherwise. The
  # machine ends an act that outlasts
  # what it names, a switch starts none again, the other account's node
  # is told of none, and an act with no account, an account sudoers
  # would read as more, a name mycelium wouldn't take or a command
  # outside the store is refused in this module's words, while an
  # account named with a dot is refused nothing.
  mycelium-starts-only-the-acts-a-machine-names =
    let
      inherit (linux.config.systemd) services;
      rules = linux.config.security.polkit.extraConfig;
    in
    holds "mycelium-starts-only-the-acts-a-machine-names"
      "A NixOS machine naming two acts doesn't run each as its own unit, once, by one program holding the command's words as they were named, hands its node other words than a start of that unit, by the systemctl its system links, that waits and never asks, says seconds apart the machine didn't name or leaves out those it did, leaves an act with no end or to a switch to start again, tells another account's node of them, takes an act named wrongly, refuses an account named with a dot, or its polkit rule names another account or other units than those two."
      (
        lib.all (
          name:
          let
            act = (acts linux).${name};
            service = services."mycelium-act-${name}".serviceConfig;
          in
          service.Type == "oneshot"
          && service.ExecStart == "${act.program}"
          && service.TimeoutStartSec == act.lasts
          && !services."mycelium-act-${name}".restartIfChanged
          &&
            (said linux).${name} == saidAs act [
              "${linked}/systemctl"
              "start"
              "--wait"
              "--no-ask-password"
              (unit name)
            ]
        ) names
        && heldApart linux
        && lines (acts linux).frees-the-builder.program == [ "exec ${tool} --once 'two words; $HOME'" ]
        && (acts linux).frees-the-builder.lasts == 900
        && (acts linux).wakes-a-disk.lasts == 60
        && lib.attrNames (said linux) == names
        && !tellsTheOther linux
        && refusedOnly { jitsusama.mycelium.acts.wakes-a-disk = act; } "needs the account whose node"
        && refusedOnly {
          jitsusama.mycelium.account = "someone, other";
          jitsusama.mycelium.acts.wakes-a-disk = act;
        } "as sudoers takes one"
        && refused dotted == [ ]
        && refusedOnly {
          jitsusama.mycelium.account = "someone";
          jitsusama.mycelium.acts.Wakes_a_disk = act;
        } "Each name in"
        && refusedOnly {
          jitsusama.mycelium.account = "someone";
          jitsusama.mycelium.acts.wakes-a-disk = act // {
            command = [
              "/bin/sh"
              "-c"
              "true"
            ];
          };
        } "Each command in"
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
  # act's one program, which goes to the root folder and runs the
  # command with no environment and nothing to read; and sudoers gives
  # the machine's account alone that program with no argument, in one
  # line for each act and no line more that names one. The seconds an
  # act's runs are held apart reach the node where the machine names
  # them. The other
  # account's node is told of none, and an account named with a dot,
  # as a Mac's often is, is refused nothing and stands in its line whole.
  mycelium-sudoes-only-the-acts-a-mac-names =
    let
      sudoers = mac.config.security.sudo.extraConfig;
    in
    holds "mycelium-sudoes-only-the-acts-a-mac-names"
      "A Mac naming two acts hands its node other words than one program its system links, running sudo, never asking, on the act's own program, which drops what sudo kept of its caller, says seconds apart the machine didn't name or leaves out those it did, tells another account's node of them, its sudoers lines give more than the account each act's program with no argument, or an account named with a dot is refused or stands in its line as another."
      (
        lib.all (
          name:
          let
            act = (acts mac).${name};
          in
          (said mac).${name} == saidAs act [ "${linked}/mycelium-acts-${name}" ]
          && lib.elem act.asRoot mac.config.environment.systemPackages
          && act.asRoot.meta.mainProgram == "mycelium-acts-${name}"
          && lines act.asRoot == [ "exec /usr/bin/sudo -n ${act.program}" ]
        ) names
        &&
          lines (acts mac).frees-the-builder.program == [
            "cd /"
            "exec /usr/bin/env -i ${tool} --once 'two words; $HOME' </dev/null"
          ]
        && heldApart mac
        && lib.attrNames (said mac) == names
        && !tellsTheOther mac
        # Each line that names an act's program, whole, so one that gave
        # it to an account more or with a word more is another line.
        &&
          lib.filter (lib.hasInfix "mycelium-act-") (lib.splitString "\n" sudoers)
          == map (name: "someone ALL=(root) NOPASSWD: ${(acts mac).${name}.program} \"\"") names
        # An account named with a dot is refused nothing of this module's
        # and stands in its line as it is named.
        &&
          lib.filter (
            refusal: !refusal.assertion && lib.hasInfix "jitsusama.mycelium.acts" refusal.message
          ) dottedMac.config.assertions == [ ]
        &&
          lib.filter (lib.hasInfix "mycelium-act-") (
            lib.splitString "\n" dottedMac.config.security.sudo.extraConfig
          ) == [ "some.one ALL=(root) NOPASSWD: ${(acts dottedMac).wakes-a-disk.program} \"\"" ]
      );
}
