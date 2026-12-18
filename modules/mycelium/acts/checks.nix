# The checks of mycelium's named acts, which checks.nix gathers with every
# other folder's; its opening comment says what each kind of check proves.
# Each reads a machine's evaluation and runs nothing: that polkit and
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
  # Three acts of a machine whose account declares itself. Two are
  # root's, one with a word a shell would split, end a command at and
  # read a variable in, the other ended sooner than most, its runs
  # held five minutes apart, run for two hyphae alone, one named by
  # each word an id opens with, and only for a session the person
  # wrote to in the last half hour, four times for one such line at
  # most; the third the account does itself,
  # with such a word too. Their commands are made up and built by nothing.
  # A second account declares itself too, which the machine lets do
  # no act.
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
          hyphae = theirs;
          typedWithin = 1800;
          mostALine = 4;
        };
        ${own} = {
          as = "account";
          command = [
            tool
            "--today"
            "two words; $HOME"
          ];
          says = "counts the day's runs";
          lasts = 30;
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
  # The hyphae the second act runs for, both made up.
  theirs = [
    "QEST-20261216-AAAAAA"
    "HYPH-20261217-B2B2B2"
  ];
  # The act the account does itself, and root's two.
  own = "counts-the-day";
  rooted = lib.remove own names;
  # A machine whose one act its account does itself, and only reads.
  alone = bareNixos [
    self.nixosModules.workstation
    {
      jitsusama.mycelium.account = "someone";
      jitsusama.mycelium.acts.${own} = act // {
        as = "account";
        reads = true;
      };
      home-manager.users.someone.jitsusama.mycelium.declares.reach = [ "internet" ];
    }
  ];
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
  # The hyphae it runs for go the same way (`hyphae`): said empty of
  # an act that names none, its node would run it for no one. The
  # seconds since the person's line go as the seconds apart do
  # (`typed_within_s`): left out of an act that names them, it would
  # run for a session they never wrote to. The most runs such a line
  # lets go so too (`most_a_line`): left out of an act that names
  # them, it would run as often as it is asked.
  saidAs =
    act: runs:
    {
      inherit runs;
      does = act.says;
    }
    // lib.optionalAttrs (act.apart != null) { apart_s = act.apart; }
    // lib.optionalAttrs (act.hyphae != [ ]) { inherit (act) hyphae; }
    // lib.optionalAttrs (act.typedWithin != null) { typed_within_s = act.typedWithin; }
    // lib.optionalAttrs (act.mostALine != null) { most_a_line = act.mostALine; };
  # Whether a machine's declaration says the hyphae of the one act
  # that names them, as it named them, and none of the acts beside it.
  forItsHyphae =
    machine:
    (said machine).wakes-a-disk.hyphae or null == theirs
    && !((said machine).frees-the-builder ? hyphae)
    && !((said machine).${own} ? hyphae);
  # Whether a machine's declaration says the seconds of the one act
  # that names them, as it named them, and none of the act beside it.
  heldApart =
    machine:
    (said machine).wakes-a-disk.apart_s or null == 300 && !((said machine).frees-the-builder ? apart_s);
  # Whether a machine's declaration says how lately the person must
  # have written to the asker of the one act that names it, and the
  # most runs one such line lets, each as it named it, and neither
  # of the acts beside it.
  heldToALine =
    machine:
    (said machine).wakes-a-disk.typed_within_s or null == 1800
    && (said machine).wakes-a-disk.most_a_line or null == 4
    && !((said machine).frees-the-builder ? typed_within_s)
    && !((said machine).frees-the-builder ? most_a_line)
    && !((said machine).${own} ? typed_within_s)
    && !((said machine).${own} ? most_a_line);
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
  # An act the account does that takes one word, on either of two
  # hosts, reaches those and a third, and sees a folder and a file of
  # the account's home, beside one that takes a word and is fenced by
  # nothing.
  reached = [
    "pages.example"
    "2.pages.example"
  ];
  reaching = bareNixos [
    self.nixosModules.workstation
    {
      jitsusama.mycelium.account = "someone";
      jitsusama.mycelium.acts = {
        reads-a-page = act // {
          as = "account";
          takes.https = reached;
          reaches = reached ++ [ "signs-in.example" ];
          sees = [
            ".config/a tool"
            "a-key"
          ];
        };
        ${own} = act // {
          as = "account";
          takes.https = [ "pages.example" ];
        };
        wakes-a-disk = act;
      };
      home-manager.users.someone.jitsusama.mycelium.declares.reach = [ "internet" ];
    }
  ];
  # An act the account does that is fed its asker's input and takes
  # no word, beside one that takes a word and is fed too.
  feeding = bareNixos [
    self.nixosModules.workstation
    {
      jitsusama.mycelium.account = "someone";
      jitsusama.mycelium.acts = {
        posts-a-note = act // {
          as = "account";
          takes.input = 262144;
        };
        ${own} = act // {
          as = "account";
          takes.https = [ "pages.example" ];
          takes.input = 1;
        };
        wakes-a-disk = act;
      };
      home-manager.users.someone.jitsusama.mycelium.declares.reach = [ "internet" ];
    }
  ];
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
  # Whether an act fed so many bytes at most is no act a machine may name.
  unfed =
    most:
    !(builtins.tryEval
      (acts (bareNixos [
        self.nixosModules.workstation
        {
          jitsusama.mycelium.account = "someone";
          jitsusama.mycelium.acts.posts-a-note = act // {
            as = "account";
            takes.input = most;
          };
        }
      ])).posts-a-note.takes.input
    ).success;
  # An act the account does, named wrongly in one more word.
  wrong =
    more:
    refusedOnly {
      jitsusama.mycelium.account = "someone";
      jitsusama.mycelium.acts.reads-a-page =
        act
        // {
          as = "account";
        }
        // more;
    };
  # The check of what a reaching act writes and is told, with the
  # machine it reads (checks-kept.nix).
  kept = import ./checks-kept.nix {
    inherit
      act
      acts
      bareNixos
      holds
      lib
      lines
      refused
      said
      self
      tool
      wrong
      ;
  };
  # The check of an act whose word is a path, with the machine it
  # reads (checks-path.nix).
  pathed = import ./checks-path.nix {
    inherit
      act
      acts
      bareNixos
      holds
      lib
      lines
      refused
      refusedOnly
      said
      self
      tool
      wrong
      ;
  };
in
onLinux {
  # On NixOS each act a machine names for root is a unit that runs the act's one
  # program, its command and words quoted as they were named, once and as
  # root; the declaration hands the node a start of that unit that waits
  # and never asks, by the systemctl the system links; and the one rule
  # that speaks of an act's unit lets the machine's account start those
  # units and names no other. The seconds an act's runs are held apart,
  # the hyphae it runs for, how lately the person wrote to its
  # asker and the most runs one such line lets reach the node where
  # the machine names them and not otherwise, and an act that names
  # the last with no such line is refused. The machine ends an act that outlasts
  # what it names, a switch starts none again, the other account's node
  # is told of none, and an act with no account, an account sudoers
  # would read as more, a name mycelium wouldn't take, a hypha named
  # by what is no id or a command outside the store is refused in this
  # module's words, while an account named with a dot is refused
  # nothing.
  mycelium-starts-only-the-acts-a-machine-names =
    let
      inherit (linux.config.systemd) services;
      rules = linux.config.security.polkit.extraConfig;
    in
    holds "mycelium-starts-only-the-acts-a-machine-names"
      "A NixOS machine naming two acts for root doesn't run each as its own unit, once, by one program holding the command's words as they were named, hands its node other words than a start of that unit, by the systemctl its system links, that waits and never asks, says seconds apart, hyphae, seconds since the person's line or runs for one such line the machine didn't name or leaves out those it did, leaves an act with no end or to a switch to start again, tells another account's node of them, takes an act named wrongly, refuses an account named with a dot, or its polkit rule names another account or other units than those two."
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
        ) rooted
        && heldApart linux
        && forItsHyphae linux
        && heldToALine linux
        &&
          lib.all
            (
              wrongly:
              refusedOnly {
                jitsusama.mycelium.account = "someone";
                jitsusama.mycelium.acts.wakes-a-disk = act // {
                  hyphae = [ wrongly ];
                };
              } "Each hypha in"
            )
            [
              "qest-20261216-aaaaaa"
              "QEST-20261216-AAAAA"
              "NEST-20261216-AAAAAA"
              ""
            ]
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
          jitsusama.mycelium.acts.wakes-a-disk = act // {
            mostALine = 1;
          };
        } "names how lately that line was written too"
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
          == map (name: "mycelium-act-${name}") rooted
        && lib.hasInfix ''var account = "someone";'' rules
        && lib.hasInfix "var units = ${builtins.toJSON (map unit rooted)};" rules
        && times "mycelium-act-" rules == 2
        && times "the-nodes-account" rules == 0
        && times "the-acts-units" rules == 0
      );

  # On a Mac the declaration hands the node one program for each of root's acts,
  # which the system links and which runs sudo, never asking, on the
  # act's one program, which goes to the root folder and runs the
  # command with no environment and nothing to read; and sudoers gives
  # the machine's account alone that program with no argument, in one
  # line for each act and no line more that names one. The seconds an
  # act's runs are held apart, the hyphae it runs for and how lately
  # the person wrote to its asker reach the node where the machine
  # names them. The other
  # account's node is told of none, and an account named with a dot,
  # as a Mac's often is, is refused nothing and stands in its line whole.
  mycelium-sudoes-only-the-acts-a-mac-names =
    let
      sudoers = mac.config.security.sudo.extraConfig;
    in
    holds "mycelium-sudoes-only-the-acts-a-mac-names"
      "A Mac naming two acts for root hands its node other words than one program its system links, running sudo, never asking, on the act's own program, which drops what sudo kept of its caller, says seconds apart, hyphae, seconds since the person's line or runs for one such line the machine didn't name or leaves out those it did, tells another account's node of them, its sudoers lines give more than the account each act's program with no argument, or an account named with a dot is refused or stands in its line as another."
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
        ) rooted
        &&
          lines (acts mac).frees-the-builder.program == [
            "cd /"
            "exec /usr/bin/env -i ${tool} --once 'two words; $HOME' </dev/null"
          ]
        && heldApart mac
        && forItsHyphae mac
        && heldToALine mac
        && lib.attrNames (said mac) == names
        && !tellsTheOther mac
        # Each line that names an act's program, whole, so one that gave
        # it to an account more or with a word more is another line.
        &&
          lib.filter (lib.hasInfix "mycelium-act-") (lib.splitString "\n" sudoers)
          == map (name: "someone ALL=(root) NOPASSWD: ${(acts mac).${name}.program} \"\"") rooted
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

  # An act that says the node's own account does it is, on NixOS and
  # on a Mac alike, one program the system links, which the
  # declaration hands the node by where it is linked and nothing
  # beside it: it goes to the root folder and runs the command, its
  # words quoted as they were named, with no environment and nothing
  # to read, ended once it outlasts the seconds the act names. No
  # road to root is made for it: no unit, no word of it in the polkit
  # rule or in sudoers, and no program of root's linked in its name;
  # NixOS links none of root's acts' programs, as before; and a
  # machine whose one act its account does itself has no rule or
  # unit of an act's at all. Where such an act says it only reads,
  # its command runs on NixOS under bubblewrap, every file system
  # read-only but a `/tmp` of its own, with no network, ending with
  # what started it; one that says so for root, or on a Mac, is
  # refused in this module's words.
  mycelium-runs-as-its-account-the-acts-that-say-so =
    holds "mycelium-runs-as-its-account-the-acts-that-say-so"
      "A machine naming an act its node's own account does hands its node other words than the one program its system links for it, doesn't link that program, runs the command there with an environment, something to read, no end or words other than those named, or makes a road to root for it: a unit, a word in the polkit rule or in sudoers, or root's program linked in its name; a NixOS machine links a program for one of root's acts; a machine whose one act its account does has a unit or a rule of an act's; such an act that says it only reads runs on NixOS with a file system it may write or a network; or one that says so for root, or on a Mac, is refused nothing or more than its own line."
      (
        lib.all
          (
            machine:
            let
              act = (acts machine).${own};
              tools = "${machine.pkgs.coreutils}/bin";
              packages = machine.config.environment.systemPackages;
            in
            (said machine).${own} == saidAs act [ "${linked}/mycelium-acts-${own}" ]
            && lib.elem act.asAccount packages
            && !lib.elem act.asRoot packages
            && act.asAccount.meta.mainProgram == "mycelium-acts-${own}"
            &&
              lines act.asAccount == [
                "cd /"
                "exec ${tools}/env -i ${tools}/timeout 30 ${tool} --today 'two words; $HOME' </dev/null"
              ]
          )
          [
            linux
            mac
          ]
        && !(linux.config.systemd.services ? "mycelium-act-${own}")
        && !lib.hasInfix own linux.config.security.polkit.extraConfig
        && !lib.hasInfix own mac.config.security.sudo.extraConfig
        && lib.all (
          name: !lib.elem (acts linux).${name}.asRoot linux.config.environment.systemPackages
        ) rooted
        && lib.filter (lib.hasPrefix "mycelium-act-") (lib.attrNames alone.config.systemd.services) == [ ]
        && !lib.hasInfix "mycelium-act-" alone.config.security.polkit.extraConfig
        && (said alone).${own}.runs == [ "${linked}/mycelium-acts-${own}" ]
        &&
          lines (acts alone).${own}.asAccount == [
            "cd /"
            (
              "exec ${alone.pkgs.coreutils}/bin/env -i ${alone.pkgs.coreutils}/bin/timeout 900 "
              + "${alone.pkgs.bubblewrap}/bin/bwrap --ro-bind / / --dev /dev --tmpfs /tmp --unshare-net "
              + "--die-with-parent --new-session ${tool} </dev/null"
            )
          ]
        && refusedOnly {
          jitsusama.mycelium.account = "someone";
          jitsusama.mycelium.acts.wakes-a-disk = act // {
            reads = true;
          };
        } "is one the account does itself"
        &&
          map (refusal: lib.hasInfix "on a Mac" refusal.message) (
            lib.filter (refusal: !refusal.assertion && lib.hasInfix "jitsusama.mycelium.acts" refusal.message)
              (bareDarwin [
                self.darwinModules.workstation
                {
                  jitsusama.mycelium.account = "someone";
                  jitsusama.mycelium.acts.${own} = act // {
                    as = "account";
                    reads = true;
                  };
                }
              ]).config.assertions
          ) == [ true ]
      );

  # An act the account does that takes one word says the hosts that
  # word may be on to the node, under the key the node reads (`takes`),
  # and its program hands its own first word on to the command as the
  # last, quoted whole; an act that names none says no such key and
  # hands nothing on. One that reaches hosts runs its command through
  # reach.py, which is told each host, then bubblewrap: every file
  # system read-only, `/tmp`, `/run`, `/var`, `/nix/var` and the
  # account's home empty but for what the act sees of that home, no
  # name space shared with the machine, ending with what started it,
  # and reach.py again within. A word or a host for root, a host no
  # host is named so, a reach beside `reads`, something seen with no
  # reach or outside the account's home, and a reach on a Mac are
  # each refused in this module's words.
  mycelium-fences-the-acts-that-reach-the-web =
    let
      page = (acts reaching).reads-a-page;
      tools = "${reaching.pkgs.coreutils}/bin";
      out = "${reaching.pkgs.python3.interpreter} ${./reach.py}";
      home = reaching.config.users.users.someone.home;
    in
    holds "mycelium-fences-the-acts-that-reach-the-web"
      "A NixOS machine naming an act that takes a word says other hosts to its node than the act names or says some of an act that names none, hands the command no word, one unquoted or one where the act takes none; an act that reaches hosts runs with a network of the machine's, a file system it may write, more of the account's home than it names, or a way out told other hosts; or a word or a host for root, a host named wrongly, a reach beside reads or on a Mac, or something seen with no reach or outside the home is refused nothing or more than its own line."
      (
        (said reaching).reads-a-page.takes == {
          https = reached;
        }
        && (said reaching).${own}.takes == { https = [ "pages.example" ]; }
        && !((said reaching).wakes-a-disk ? takes)
        && !((said linux).${own} ? takes)
        &&
          lib.attrNames (said reaching).reads-a-page == [
            "does"
            "runs"
            "takes"
          ]
        &&
          lines (acts reaching).${own}.asAccount == [
            "cd /"
            ''exec ${tools}/env -i ${tools}/timeout 900 ${tool} "$1" </dev/null''
          ]
        &&
          lines page.asAccount == [
            "cd /"
            (
              "exec ${tools}/env -i ${tools}/timeout 900 ${out} --host pages.example "
              + "--host 2.pages.example --host signs-in.example -- "
              + "${reaching.pkgs.bubblewrap}/bin/bwrap --ro-bind / / --dev /dev --proc /proc "
              + "--tmpfs /tmp --tmpfs /run --tmpfs /var --tmpfs /nix/var --tmpfs ${home} "
              + "--ro-bind-try '${home}/.config/a tool' '${home}/.config/a tool' "
              + "--ro-bind-try ${home}/a-key ${home}/a-key "
              + "--unshare-all --die-with-parent --new-session ${out} --within -- "
              + ''${tool} "$1" </dev/null''
            )
          ]
        && lib.hasPrefix "/" home
        && home != "/"
        && refusedOnly {
          jitsusama.mycelium.account = "someone";
          jitsusama.mycelium.acts.wakes-a-disk = act // {
            takes.https = [ "pages.example" ];
          };
        } "that takes a word is one the account does itself"
        && refusedOnly {
          jitsusama.mycelium.account = "someone";
          jitsusama.mycelium.acts.wakes-a-disk = act // {
            reaches = [ "pages.example" ];
          };
        } "that reaches hosts is one the account does itself on NixOS"
        &&
          lib.all
            (
              wrongly:
              wrong { takes.https = [ wrongly ]; } "Each host in"
              && wrong { reaches = [ wrongly ]; } "Each host in"
            )
            [
              ""
              "Pages.example"
              "pages.example."
              "-pages.example"
              "pages..example"
              "pages.example:443"
              "pages.example/said"
              "*.example"
            ]
        && wrong {
          reads = true;
          reaches = [ "pages.example" ];
        } "that reaches hosts is one the account does itself on NixOS"
        && wrong { sees = [ "a-key" ]; } "names the hosts it reaches too"
        &&
          lib.all
            (
              wrongly:
              wrong {
                reaches = [ "pages.example" ];
                sees = [ wrongly ];
              } "Each path an act"
            )
            [
              ""
              "/etc"
              ".."
              "a/../b"
              "a//b"
              "./a"
              "a/"
            ]
        &&
          map (refusal: lib.hasInfix "that reaches hosts" refusal.message) (
            lib.filter (refusal: !refusal.assertion && lib.hasInfix "jitsusama.mycelium.acts" refusal.message)
              (bareDarwin [
                self.darwinModules.workstation
                {
                  jitsusama.mycelium.account = "someone";
                  jitsusama.mycelium.acts.${own} = act // {
                    as = "account";
                    reaches = [ "pages.example" ];
                  };
                }
              ]).config.assertions
          ) == [ true ]
      );

  # An act the account does that is fed its asker's input says the
  # most bytes of it to the node, under the key the node reads
  # (`takes.input`), beside the hosts of its word where it takes one
  # and alone where it takes none, and its program closes no standard
  # input, so what the node feeds it reaches the command; an act that
  # names no such bytes says none and reads nothing. Input for root's
  # act is refused in this module's words, and bytes that are no whole
  # number from 1 to 16777216 are no value the option takes.
  mycelium-feeds-only-the-acts-that-say-input =
    let
      tools = "${feeding.pkgs.coreutils}/bin";
    in
    holds "mycelium-feeds-only-the-acts-that-say-input"
      "A NixOS machine naming an act that is fed input says other bytes to its node than the act names, says them beside hosts the act doesn't name or says some of an act that names none; the fed act's program closes its standard input or one fed nothing leaves it open; or input for root's act is refused nothing or more than its own line, or bytes outside 1 to 16777216 are taken."
      (
        (said feeding).posts-a-note.takes == {
          input = 262144;
        }
        &&
          (said feeding).${own}.takes == {
            https = [ "pages.example" ];
            input = 1;
          }
        && !((said feeding).wakes-a-disk ? takes)
        && !((said reaching).reads-a-page.takes ? input)
        &&
          lines (acts feeding).posts-a-note.asAccount == [
            "cd /"
            "exec ${tools}/env -i ${tools}/timeout 900 ${tool}"
          ]
        &&
          lines (acts feeding).${own}.asAccount == [
            "cd /"
            ''exec ${tools}/env -i ${tools}/timeout 900 ${tool} "$1"''
          ]
        &&
          lines (acts linux).${own}.asAccount == [
            "cd /"
            "exec ${tools}/env -i ${tools}/timeout 30 ${tool} --today 'two words; $HOME' </dev/null"
          ]
        && refusedOnly {
          jitsusama.mycelium.account = "someone";
          jitsusama.mycelium.acts.wakes-a-disk = act // {
            takes.input = 1024;
          };
        } "that is fed input is one the account does itself"
        && lib.all unfed [
          0
          (-1)
          16777217
          "1024"
        ]
        && !(unfed 16777216)
      );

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
      );

  # What an act that reaches hosts writes and is told, said beside it.
  inherit (kept) mycelium-lays-what-a-reaching-act-writes-and-is-told;

  # What an act whose word is a path says and hands on, said beside it.
  inherit (pathed) mycelium-hands-a-path-only-under-the-folders-an-act-names;
}
