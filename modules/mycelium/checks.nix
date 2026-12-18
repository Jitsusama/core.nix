# The checks of mycelium, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves. Long because each
# check reads the same few machines built below, which a split would have to
# pass from file to file.
{
  account,
  bareDarwin,
  bareNixos,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
let
  # A workstation of either system whose account sets mycelium's options.
  linking =
    bare: role: settings:
    account (bare [
      role
      { home-manager.users.someone.jitsusama.mycelium = settings; }
    ]);
  linux = linking bareNixos self.nixosModules.workstation;
  mac = linking bareDarwin self.darwinModules.workstation;
  # The links to its kits a home lays among its packages (kits/given.nix): none
  # where its nodes are given no link.
  kitLinks = home: lib.filter (build: (build.name or null) == "mycelium-kits") home.home.packages;

  links = {
    realm = "personal";
    links = [
      "one"
      "two"
    ];
  };
  # A realm whose links are each held to a host key, one by an account's
  # name there (links/held.nix). The keys are public halves made for these
  # checks, whose private halves were never kept.
  heldKeys = {
    one = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIN1i2lYpp3uZHK/NE4rGo4E8aDx1gehx7BS6RLpmljmH";
    two = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIJU/xCQSU2BMCFmIW7v6Xd08Ay12jEA/BH74P6LSgToU";
  };
  heldLinks = [
    {
      to = "far-one";
      named = "one";
      hostKey = heldKeys.one;
    }
    {
      to = "someone@far-two.example";
      named = "two";
      hostKey = heldKeys.two;
    }
  ];
  held = {
    realm = "personal";
    links = heldLinks;
  };
  # The ten words that hold a dial to the key file named for its host in
  # `folder`, as SSH is given them, `token` being how a node's service
  # writes SSH's `%n`: mycelium's own for a dial held to a file of keys
  # (its src/link/dial.rs, `Held::options`). They are said here in a run,
  # in the order a node is to be given them, and apart from the module's
  # own list, which a case that read it would prove nothing of.
  holdsTo =
    folder: token:
    lib.splitString " " (
      "StrictHostKeyChecking=yes VerifyHostKeyDNS=no KnownHostsCommand=none"
      + " UserKnownHostsFile=${folder}/${token} GlobalKnownHostsFile=/dev/null"
      + " UpdateHostKeys=no CheckHostIP=no NoHostAuthenticationForLocalhost=no"
      + " ControlPath=none ControlMaster=no"
    );
  # Each word a node's words give after `--ssh-option`, in their order.
  sshOptions =
    words:
    lib.concatMap (
      at: lib.optional (lib.elemAt words at == "--ssh-option") (lib.elemAt words (at + 1))
    ) (lib.range 0 (lib.length words - 2));
  # Whether a commit dates this tree. One it doesn't names its own
  # build at no date, so its kit says none and a key refuses it.
  coreDated = builtins.isInt (self.lastModified or null) && self.lastModified >= 1700000000;
  # Each word a unit can say of itself by which systemd has another
  # unit's stop or start stop it, or stops it once nothing wants it
  # (systemd.unit(5)); `RequiresMountsFor` is among them, requiring
  # a path's mounts. What another unit says of this one, as its
  # `Conflicts` or `PropagatesStopTo`, is in that unit's words and
  # read by nothing here.
  stoppedWithAnother = [
    "PartOf"
    "BindsTo"
    "Requires"
    "RequiresMountsFor"
    "Requisite"
    "Conflicts"
    "StopPropagatedFrom"
    "StopWhenUnneeded"
  ];
  # A machine's system linked from two machines of a realm, and the key
  # lines it writes for them, which both link key checks read from this one
  # evaluation.
  linkKeys = {
    one = "ecdsa-sha2-nistp256 AAAAone";
    two = "ecdsa-sha2-nistp256 AAAAtwo";
  };
  keyed = bareNixos [
    self.nixosModules.workstation
    {
      jitsusama.mycelium = {
        account = "someone";
        linkedFrom.personal = linkKeys;
      };
    }
  ];
  keyLines = map builtins.unsafeDiscardStringContext keyed.config.users.users.someone.openssh.authorizedKeys.keys;
  # The package the lines pin, by its store path alone, which naming builds
  # nothing.
  lockedFor = system: self.lib.mycelium.packages.${system}.default;
  keyedFor = lockedFor keyed.pkgs.stdenv.hostPlatform.system;
  # Where a node reads its realm's vias, less the realm's name.
  viasAt = "/home/someone/.config/mycelium/vias";
  ssh = [
    "--ssh"
    "one"
    "--ssh"
    "two"
  ];
  # The harness's here-or-away file in an account's own state folder,
  # which each node is told of unless its machine says otherwise
  # (here.nix).
  hereOf = home: "${home.xdg.stateHome}/pi/agentic-harness.pi/away-workflow/here-mark";
  # home-manager keeps ExecStart as a list of its lines.
  linuxNode = toString (linux links).systemd.user.services.mycelium.Service.ExecStart;
  # The agent a unit's environment names, apart from the rest of it.
  agentOf = lib.filter (lib.hasPrefix "SSH_AUTH_SOCK=");
  linuxAgent = agentOf (linux links).systemd.user.services.mycelium.Service.Environment;
  # What sends a Linux node's ssh to its realm's key's agent, rather than
  # one the account's SSH config names.
  ownAgent = lib.escapeShellArgs [
    "--ssh-option"
    "IdentityAgent=SSH_AUTH_SOCK"
    "--ssh-option"
    "AddKeysToAgent=no"
    "--ssh-option"
    "IdentitiesOnly=no"
    "--ssh-option"
    "ForwardAgent=no"
  ];
  # The home realm's node of a machine naming sources in its table.
  stimulatingNode =
    toString
      (linux (links // { stimuli = [ "github" ]; })).systemd.user.services.mycelium.Service.ExecStart;
  # A machine opening a unit to its cells' senses: its home realm's node,
  # and the reader that makes its rounds for it.
  sensingUnits =
    (linux (links // { senses.open = [ "changes/git.example/jsama" ]; })).systemd.user.services;
  sensingNode = toString sensingUnits.mycelium.Service.ExecStart;
  sensingReader = toString sensingUnits.sense-reader-changes.Service.ExecStart;
  # A key program in the store, named with a dot as a versioned package is,
  # and never built, since only its path is read.
  modelsKey = pkgs.writeShellScript "models-key-1.0" "echo 'Bearer stand-in'";
  # What a machine lends, in the names of the file mycelium reads.
  lending = {
    vms = [
      {
        prefix = "agents-";
        budget = "models";
        also = [ ];
        requests_a_day = 500;
        usd_a_day = 25;
        hands = "models";
      }
    ];
    budgets = {
      models = {
        upstream = "model-relay/agents.sock";
        host = "models.example";
        paths = [ "/v1/messages" ];
        auth_header = "authorization";
        key = [ "${modelsKey}" ];
        kind = "models";
        # Every field set, so the file the module writes is this one.
        prices.a-model = {
          input = 3;
          output = 15;
          cache_write = 3.75;
          cache_read = 0.3;
          most_output = 64000;
        };
        spend_watch = "models";
      };
      keyless = {
        upstream = "other-relay/agents.sock";
        host = "other.example";
        paths = [ "/v1/messages" ];
        auth_header = "authorization";
        kind = "models";
      };
    };
  };
  # The home realm's node of a machine that lends.
  lendingNode =
    toString
      (linux (both // { lend = lending; })).systemd.user.services.mycelium.Service.ExecStart;
  # The home realm's node of a machine that asks the harness to park.
  sleepingNode =
    toString
      (linux (links // { easesSleep = true; })).systemd.user.services.mycelium.Service.ExecStart;
  # What a machine that makes the carries it chooses and parks the sessions
  # it would put to sleep sets, as a busy machine would, its account on
  # Linux, its home realm's node there, and a Mac's.
  easing = links // {
    easesSleep = true;
    easesCarry = true;
  };
  easingLinux = linux easing;
  carryingNode = toString easingLinux.systemd.user.services.mycelium.Service.ExecStart;
  macEasing = (mac easing).launchd.agents.mycelium.config.ProgramArguments;
  # A machine whose agents run as an account apart from the node's, as a
  # cloud VM's do, in two realms so only the home one's answers it.
  apartAgents = both // {
    agentsUid = 1001;
  };
  apartAgentsLinux = (linux apartAgents).systemd.user.services;
  apartAgentsNode = toString apartAgentsLinux.mycelium.Service.ExecStart;
  # Whether a node built from `mycelium` may make carries, by
  # carry-guards.nix's own rule, what the switch warns of an account
  # setting it anyway, and whether its node is told to carry.
  inherit (import ./carry-guards.nix { inherit lib; }) guards keepsThePersons missing;
  warnedOf = account: lib.filter (lib.hasInfix "easesCarry") account.warnings;
  carriesIn =
    account:
    lib.hasInfix "--eases-carry" (toString account.systemd.user.services.mycelium.Service.ExecStart);
  # A mycelium source as a machine overriding core's input might have it,
  # from tests/stale-mycelium, whose README says what each holds, under a
  # revision naming it. Its package is never built, since the node's
  # command line is only read as text.
  standIn =
    name:
    self.lib.mycelium
    // {
      outPath = ./tests/stale-mycelium + "/${name}";
      rev = "stand-in-${name}";
    };
  # The lines of FILE in the locked mycelium's source, and what the items
  # in them hold, read failing closed, so a check pins core's words to the
  # types the lock reads them into.
  lockedLines = file: lib.splitString "\n" (builtins.readFile "${self.lib.mycelium}/src/${file}");
  rust = import ./rust-items.nix { inherit lib; };
  # The stand-ins lacking the guard, by what the switch must say of the
  # file it is looked for in: that it has no line matching the
  # guard's pattern, named so the person can tell what form it takes, or
  # that it is missing. `commented` names the guard in line comments
  # alone, so loosening the pattern to take one lets its case through.
  refusedSays =
    let
      lacks = file: "${file} has no line of code matching ${guards.${file}}";
      gone = file: "${file} is missing";
      each = says: lib.mapAttrs (file: say: say file) says;
      easeFile = "src/carry/ease.rs";
    in
    lib.mapAttrs (_: each) {
      without = {
        ${easeFile} = lacks;
      };
      older = {
        ${easeFile} = gone;
      };
      commented = {
        ${easeFile} = lacks;
      };
    };
  refused = lib.attrNames refusedSays;
  # A workstation of either system whose account's node is built from
  # `input` in place of core's own.
  machineFrom =
    bare: role: input: settings:
    bare [
      role
      {
        home-manager.users.someone = {
          disabledModules = [ (toString ./home.nix) ];
          imports = [ (lib.modules.importApply ./home.nix { mycelium = input; }) ];
          jitsusama.mycelium = settings;
        };
      }
    ];
  # A Linux workstation with an easing account built from each stand-in,
  # evaluated once each, since every clause below reads the same few.
  staleMachines = lib.genAttrs (refused ++ [ "reshaped" ]) (
    name: machineFrom bareNixos self.nixosModules.workstation (standIn name) easing
  );
  staleAccounts = lib.mapAttrs (_: account) staleMachines;
  stale = staleAccounts.without;
  # A Mac whose account's node is built from `without`, and its account.
  staleMac = machineFrom bareDarwin self.darwinModules.workstation (standIn "without") easing;
  staleMacAccount = account staleMac;
  staleMacArguments = staleMacAccount.launchd.agents.mycelium.config.ProgramArguments;
  # How many of a system's own warnings name the stand-in `without`.
  warnsOfWithout =
    machine: lib.length (lib.filter (lib.hasInfix "(stand-in-without)") machine.config.warnings);
  # The Linux account from `without` with `settings` in place of easing's.
  withoutAs =
    settings:
    account (machineFrom bareNixos self.nixosModules.workstation (standIn "without") settings);
  # What the switch warns of an account whose node is built from the
  # stand-in `name`.
  staleWarning = name: lib.concatStrings (warnedOf staleAccounts.${name});
  # The home realm's node of a machine that makes its carries but leaves
  # parking to the harness's own rule.
  carryingAloneNode =
    toString
      (linux (links // { easesCarry = true; })).systemd.user.services.mycelium.Service.ExecStart;
  # The home realm's node for a machine set as `settings` and told the
  # most it carries in a day, forced whole so a count the option's type
  # refuses fails here.
  dailyNode =
    settings: daily:
    let
      words =
        toString
          (linux (settings // { easesCarriesADay = daily; }))
          .systemd.user.services.mycelium.Service.ExecStart;
    in
    builtins.deepSeq words words;
  # What the switch warns of an account's count of carries a day, and the
  # Linux account built from the stand-in `without`, whose source names
  # no such count, told one.
  dailyWarned = account: lib.filter (lib.hasInfix "easesCarriesADay") account.warnings;
  dailyWithout = withoutAs (easing // { easesCarriesADay = 4; });
  # The home realm's node for a machine naming the machines lent for agents
  # it may ease onto,
  # forced whole so a name the option's type refuses fails here.
  ontoNode =
    onto:
    let
      words =
        toString
          (linux (links // { easesOnto = onto; })).systemd.user.services.mycelium.Service.ExecStart;
    in
    builtins.deepSeq words words;
  # The home realm's node for a machine naming one via, and the file of vias
  # it reads, forced whole so a value the option's type refuses fails here.
  viaNode =
    via:
    let
      account = linux (links // { vias = [ via ]; });
      words = toString account.systemd.user.services.mycelium.Service.ExecStart;
      file = account.xdg.configFile."mycelium/vias-personal".text;
    in
    builtins.deepSeq [
      words
      file
    ] "${words}\n${file}";
  # The same for a machine naming one provider's program.
  providerNode =
    program:
    let
      words =
        toString
          (linux (links // { providers = [ program ]; })).systemd.user.services.mycelium.Service.ExecStart;
    in
    builtins.deepSeq words words;
  macNode = (mac links).launchd.agents.mycelium.config.ProgramArguments;
  # A Mac's node's own words, from its build on: one given its kit by a
  # link is started through what roots that kit and then becomes the
  # node (kits/roots-its-kit.sh), whose words come first, up to a `--`.
  nodesOwn =
    words:
    let
      at = lib.lists.findFirstIndex (word: word == "--") null words;
    in
    if at != null && lib.hasSuffix "/bin/roots-its-kit" (lib.head words) then
      lib.drop (at + 1) words
    else
      words;
  # A node's words before its realm's kit, which every node is given last.
  unkitted =
    words:
    let
      at = lib.lists.findFirstIndex (word: word == "--kit") null words;
    in
    if at == null then words else lib.take at words;
  # A Mac workstation signs its commits from the Secure Enclave, so its node
  # signs its links in with the same key, each option after its own flag.
  enclaveOptions = lib.concatMap (option: [
    "--ssh-option"
    option
  ]) (mac links).jitsusama.signing.signer.agentSshOptions;
  answering = linux { realm = "personal"; };
  apart = linux { };

  both = {
    realm = "home";
    links = [ "one" ];
    alsoJoins.other.links = [ "two" ];
  };
  bothOn = linux both;
  # A machine that tells two groups each hour what paid machines carried,
  # from a name of its own, and the words its unit starts with.
  telling = linux (
    both
    // {
      tellsPaid = [
        "peer.kelp01"
        "quest.reef"
      ];
      tellsPaidAs = "FLEET";
    }
  );
  tellingStart = toString telling.systemd.user.services.tells-paid-machines.Service.ExecStart;
  tellingUnneeded = toString telling.systemd.user.services.tells-unneeded-machines.Service.ExecStart;
  tellingMoved = toString telling.systemd.user.services.tells-moved-sessions.Service.ExecStart;
  # The same machine asking two providers, whose programs its unit asks
  # each hour which machines they rent, and the words that unit starts
  # with.
  asking = linux (
    both
    // {
      tellsPaid = [
        "peer.kelp01"
        "quest.reef"
      ];
      tellsPaidAs = "FLEET";
      providers = [
        "/bin/cell"
        "/bin/tank"
      ];
    }
  );
  askingUnlisted = toString asking.systemd.user.services.tells-unlisted-machines.Service.ExecStart;
  # A machine whose cells may sense the main branch of a repository it
  # names, a branch of it by its name, and a ref it keeps beside them.
  refsReading = linux (
    both
    // {
      senses.open = [ "refs/library" ];
      readers.refs.repositories.library = "https://git.example/someone/library.git";
      readers.refs.others = [ "judged/main" ];
    }
  );
  # A machine whose cells in no fence may sense that the person typed a
  # line to a session of it, under the word it gives itself.
  typedReading = linux (
    both
    // {
      senses.unfenced = [ "typed/kestrel" ];
      readers.typed.word = "kestrel";
    }
  );
  # A machine whose cells may sense how a run kept for them ended, by
  # the name it was laid under, on a road it names with its folder.
  runsReading = linux (
    both
    // {
      senses.open = [ "runs/hand" ];
      readers.runs.roads.hand = "/var/lib/kept-runs/ended";
    }
  );
  bothLinux = bothOn.systemd.user.services;
  otherNode = toString bothLinux.mycelium-other.Service.ExecStart;
  otherApart = [
    "--state"
    "/home/someone/.local/state/mycelium/other"
    "--mesh"
    "/home/someone/.local/state/pi/agentic-harness.pi/realms/other/mesh-workflow"
    "--steer"
    "/home/someone/.local/state/pi/agentic-harness.pi/realms/other/steer"
  ];

  declaring = {
    reach = [ "internet" ];
    probes.home = "192.0.2.1:53";
    probes.office = [
      "test"
      "-e"
      "/run/office"
    ];
    taints = [
      {
        key = "person-works";
        effect = "prefer_not";
        why = "its person works here";
      }
    ];
  };
  # What a declaration says, read as mycelium reads it. A fence's launcher
  # names its program in the store, which fromJSON refuses to read unless
  # the text forgets it was built from that path; the words are the same.
  read = text: builtins.fromJSON (builtins.unsafeDiscardStringContext text);
  declared = bare: read (bare { declares = declaring; }).xdg.configFile."mycelium/declared.json".text;
  # Whether a machine's node asks a-call-is-on by the root-written profile's
  # link, so a new store path for it restarts no node, and its account's
  # packages hold what the link names.
  callByLink =
    bare:
    let
      inherit ((bare { declares = declaring; }).home) packages username;
      isProbe = p: (p.meta.mainProgram or null) == "a-call-is-on";
    in
    lib.head (declared bare).probes.call.run == "/etc/profiles/per-user/${username}/bin/a-call-is-on"
    && lib.any isProbe packages;
  # A machine within another, and the host it runs in, each naming the other.
  declaredAs =
    extra: read (linux { declares = declaring // extra; }).xdg.configFile."mycelium/declared.json".text;
  inVm = declaredAs {
    within = {
      machine = "host-machine";
      file = "/run/host/said.json";
    };
  };
  # A machine whose strictly fenced sessions build remotely, and no other.
  strictly = declaredAs {
    fence.strict = {
      builders = [ "remote" ];
      forges = [ ];
      secrets = [ ];
    };
  };
  # An unfenced machine whose sessions carried to another may gain a secret.
  accepting = declaredAs {
    fence.none = {
      builders = [ ];
      forges = [ ];
      secrets = [ ];
      accepts.other-machine.secrets = [ "tokens" ];
    };
  };
  # The same allowance for a machine named as no realm names one.
  misnamed = builtins.tryEval (
    builtins.deepSeq (declaredAs {
      fence.none = {
        builders = [ ];
        forges = [ ];
        secrets = [ ];
        accepts."Other Machine".secrets = [ "tokens" ];
      };
    }) true
  );
  # The program that proves a surface, named as a module of the person's
  # names its own: the unit below their service manager and the link to
  # the program that only root writes.
  proving = {
    unit = "background.slice/agents.service";
    program = "/etc/profiles/per-user/someone/bin/agents";
  };
  # What a machine of `bare` that declares says, naming `surfaces` so.
  provenBy =
    bare: surfaces:
    saidBy (bare {
      declares = declaring;
      provesSurfaces = surfaces;
    });
  # Whether a machine of `bare` naming `surfaces` so can be read at all,
  # and whether a Linux one can.
  provenOn = bare: surfaces: builtins.tryEval (builtins.deepSeq (provenBy bare surfaces) true);
  proven = provenOn linux;
  # The same name under `mkIf`: dropped before it is read when false, so
  # it isn't refused, and refused when true, so the false one isn't let
  # through only because `mkIf` drops everything.
  misnamedIf =
    shown:
    builtins.tryEval (
      builtins.deepSeq (declaredAs {
        fence.none = {
          builders = [ ];
          forges = [ ];
          secrets = [ ];
          accepts."Other Machine" = lib.mkIf shown { secrets = [ "tokens" ]; };
        };
      }) true
    );
  # A machine fenced in the kinds it names, each opening no doors.
  fencedIn =
    bare: kinds: settings:
    bare (
      settings
      // {
        declares = declaring // {
          fence = lib.genAttrs kinds (_: {
            builders = [ ];
            forges = [ ];
            secrets = [ ];
          });
        };
      }
    );
  # A machine fenced every way whose pi fences each command itself.
  selfFenced =
    bare:
    bare {
      declares = declaring // {
        piFencesItself = true;
        fence = lib.genAttrs everyKind (_: {
          builders = [ ];
          forges = [ ];
          secrets = [ ];
        });
      };
    };
  saidBy = home: read home.xdg.configFile."mycelium/declared.json".text;
  refusesSelfFencing =
    home:
    lib.any (
      check: !check.assertion && lib.hasPrefix "jitsusama.mycelium.declares.piFencesItself" check.message
    ) home.assertions;
  # A machine fenced every way, and one whose agents' runs are turned off.
  launching = bare: kinds: launchingWith bare kinds { };
  launchingWith =
    bare: kinds: settings:
    read (fencedIn bare kinds settings).xdg.configFile."mycelium/declared.json".text;
  everyKind = [
    "none"
    "fence"
    "strict"
  ];
  # Whether every assertion a machine's account makes holds.
  evaluates = home: lib.all (check: check.assertion) home.assertions;
  # pi's own fence, strict, which an agent's run starts through, each
  # system's with its own build of pi-fence, whichever system checks it.
  # A Mac's strict, its sandbox-exec profile, reads the home folder but what
  # it hides, where Linux's reads only what it lists, so a secret it doesn't
  # name lies open. What it hides was probed by hand on a Mac; nothing here
  # runs it, since core's checks lay no fence on darwin.
  # Linux names it by its store path, where no switch starts a node again.
  # A Mac names it by the root-written profile's link, so a new build of it
  # moves no declared file and starts no node again, and its account's
  # packages hold core's own build of it, ahead of any other package that
  # holds a program of its name, and no other package that says pi-fence
  # is its program, so the link names that build.
  launcherBy = program: [
    program
    "--kind"
    "strict"
    "--"
  ];
  launcher = launcherBy (
    lib.getExe ((bareNixos [ ]).pkgs.callPackage ../pi/fence-run/package.nix { })
  );
  declaringMac = mac { declares = declaring; };
  macLauncher = launcherBy "/etc/profiles/per-user/${declaringMac.home.username}/bin/pi-fence";
  isFence = p: (p.meta.mainProgram or null) == "pi-fence";
  macFence = (bareDarwin [ ]).pkgs.callPackage ../pi/fence-run/package.nix { };
  macFences = lib.filter isFence declaringMac.home.packages;
  isAhead = p: (p.meta.priority or lib.meta.defaultPriority) < lib.meta.defaultPriority;
  macHoldsItsLauncher =
    lib.unique (map (p: p.outPath) macFences) == [ macFence.outPath ] && lib.all isAhead macFences;
  # Whether words lean on a build of pi-fence or of the harness's programs,
  # by the store paths they were written from.
  leansOnTheFence =
    words:
    lib.any (path: lib.hasInfix "pi-fence" path || lib.hasInfix "pi-harness-programs" path) (
      lib.attrNames (builtins.getContext words)
    );
  declaredText = home: home.xdg.configFile."mycelium/declared.json".text;
  # What a Mac's node is started from, its declared file and its own
  # words, leans on no such build, so a new one moves neither; Linux's
  # declared file does, which shows the reading sees one. By what the
  # words name themselves; mycelium-a-mac-starts-its-node-from-no-fence
  # holds it by everything building them reads.
  macStartsFromNoFence =
    let
      home = fencedIn mac everyKind links;
    in
    !(leansOnTheFence (declaredText home))
    && !(leansOnTheFence (toString home.launchd.agents.mycelium.config.ProgramArguments))
    && leansOnTheFence (declaredText (fencedIn linux everyKind { }));
  # Every derivation and source words were written from, a derivation as
  # the file it is, so a build given them has each there to read, with
  # those it names, and nothing of another system is built to tell.
  writtenFrom =
    words:
    lib.mapAttrsToList (
      path: _: builtins.appendContext (builtins.unsafeDiscardStringContext path) { ${path}.path = true; }
    ) (builtins.getContext words);
  # What a Mac's node is started from, whole: its declared file and every
  # word and variable its launch agents hold. And Linux's, the declared
  # file and its unit.
  macStartsFrom =
    let
      home = fencedIn mac everyKind links;
    in
    declaredText home
    + builtins.toJSON (
      lib.mapAttrs (_: agent: agent.config) (
        lib.filterAttrs (name: _: lib.hasPrefix "mycelium" name) home.launchd.agents
      )
    );
  linuxStartsFrom =
    let
      home = fencedIn linux everyKind links;
    in
    declaredText home + builtins.toJSON home.systemd.user.services.mycelium;
  # Whether a home is refused for its system's not linking its packages.
  refusedUnlinked =
    home:
    lib.any (
      check: lib.hasPrefix "jitsusama.mycelium names a-call-is-on" check.message && !check.assertion
    ) home.assertions;
  # A home told nothing of how its system links packages, as one with no
  # system to ask is.
  untold =
    { config, ... }:
    {
      home-manager.extraSpecialArgs.osConfig = removeAttrs config [ "home-manager" ];
    };
  unlinked =
    bare: role: modules:
    account (
      bare (
        [
          role
          { home-manager.users.someone.jitsusama.mycelium.declares = declaring; }
        ]
        ++ modules
      )
    );
  # A Mac whose system doesn't link its accounts' packages is refused, as
  # its launcher would name a file nothing writes, and so is one whose
  # home can't ask its system; a Linux home that can't is let by, and a
  # Mac whose system links them isn't refused.
  refusesAMacUnlinked =
    refusedUnlinked (
      unlinked bareDarwin self.darwinModules.workstation [
        { home-manager.useUserPackages = lib.mkForce false; }
      ]
    )
    && refusedUnlinked (unlinked bareDarwin self.darwinModules.workstation [ untold ])
    && !refusedUnlinked (unlinked bareNixos self.nixosModules.workstation [ untold ])
    && !refusedUnlinked declaringMac;
  hosting = declaredAs {
    hosts = [
      {
        machine = "guest-machine";
        file = "/var/host/said.json";
      }
    ];
  };
  # A machine at home naming the command its sessions there start with, or
  # one in a realm it doesn't join.
  saying =
    agents:
    linux {
      realm = "home";
      declares = declaring;
      inherit agents;
    };
  refusesAgents =
    home:
    lib.any (
      check: !check.assertion && lib.hasInfix "jitsusama.mycelium.agents" check.message
    ) home.assertions;
  # A machine in both realms, and one in the sending realm alone, keeping a
  # flow from other into home; and flows naming no realm a machine joins.
  flowing = {
    from = "other";
    to = "home";
  };
  bothFlowing = (linux (both // { flows = [ flowing ]; })).systemd.user.services;
  sendingOnly =
    toString
      (linux {
        realm = "other";
        flows = [ flowing ];
      }).systemd.user.services.mycelium.Service.ExecStart;
  refusesFlows =
    flows:
    lib.any (check: !check.assertion && lib.hasInfix "jitsusama.mycelium.flows" check.message)
      (linux (both // { inherit flows; })).assertions;
  # The check that the locked mycelium takes the words of the reader
  # NAME runs as READER, its unit's ExecStart, as the check of the
  # changes reader's words below says.
  readersWordsTaken =
    name: reader:
    let
      mycelium = lib.getExe (lockedFor pkgs.stdenv.hostPlatform.system);
      words = lib.filter (word: word != "") (
        lib.splitString " " (builtins.unsafeDiscardStringContext reader)
      );
      source = lib.elemAt words 1;
      realms = lib.concatLists (
        lib.imap0 (at: word: lib.optional (word == "--realm") (lib.elemAt words (at + 1))) words
      );
      asks = lib.concatMapStrings (
        realm:
        lib.concatMapStrings
          (act: ''
            ask ${
              lib.escapeShellArgs [
                "--realm"
                realm
                "receptors"
                act
                source
              ]
            }
          '')
          [
            "wants"
            "found"
          ]
        +
          lib.concatMapStrings
            (how: ''
              reached ${how} ${
                lib.escapeShellArgs [
                  "--realm"
                  realm
                  "receptors"
                  "wants"
                  source
                ]
              }
            '')
            [
              "quiet"
              "hangs-up"
            ]
        + lib.concatMapStrings (state: ''
          say ${state} ${
            lib.escapeShellArgs [
              "--realm"
              realm
              "receptors"
              "say"
              "slack"
              "--state"
              state
              "--every"
              "60"
              "--pid"
              "1"
            ]
          }
          own ${state} ${
            lib.escapeShellArgs [
              "--realm"
              realm
              "receptors"
              "say"
              source
              "--state"
              state
              "--every"
              "60"
              "--pid"
              "1"
            ]
          }
        '') standings
      ) realms;
      # How a reader may say it stands (sense-reader/src/stand.rs).
      standings = [
        "reading"
        "quiet"
        "failing"
        "off"
      ];
      # A node that is reached and gives no answer: it listens at the
      # socket it is given, says so by a file beside it, and takes each
      # ask, then hangs up where told to and otherwise holds the asker
      # without a word.
      standIn = ./tests/a-node-that-gives-no-answer.py;
    in
    assert lib.assertMsg (realms != [ ]) "the ${name} reader names no realm: ${reader}";
    # Kept in Nix because the locked mycelium and the reader's words come
    # from this evaluation, and a script of its own would only be handed
    # them back as words.
    pkgs.runCommandLocal "mycelium-takes-the-${name}-reader-s-words" { } ''
      # mycelium on the reader's words, in a home, state and runtime folder
      # of its own, where no node listens.
      run() {
        rm -rf home state runtime
        mkdir -p home state runtime
        ended=0
        HOME="$PWD/home" XDG_STATE_HOME="$PWD/state" XDG_RUNTIME_DIR="$PWD/runtime" \
          timeout -k 10 60 ${mycelium} "$@" < /dev/null > said 2> told \
          || ended=$?
      }
      # How the reader stands, said as the state $1: taken, it is in the
      # receptor's file with every count at none.
      say() {
        state=$1
        shift
        run "$@"
        if [ "$ended" != 0 ]; then
          echo "mycelium ended $ended on how the reader says it stands:" "$@"
          cat told
          exit 1
        fi
        file=state/mycelium/receptors/slack.json
        grep -q "\"state\":\"$state\"" "$file" \
          && grep -q '"counts":{"hour":0,"today":0,"addressed":0}' "$file" || {
          echo "mycelium took the reader's standing and didn't keep it as said, with no count:" "$@"
          cat said told "$file"
          exit 1
        }
      }
      # How the reader stands, said as the state $1 of its own source:
      # taken as the form is, or refused at once as a usage error with
      # no receptor's file written.
      own() {
        state=$1
        shift
        run "$@"
        file=state/mycelium/receptors/${source}.json
        case $ended in
          0)
            grep -q "\"state\":\"$state\"" "$file" \
              && grep -q '"counts":{"hour":0,"today":0,"addressed":0}' "$file" || {
              echo "mycelium took the reader's own standing and didn't keep it as said:" "$@"
              cat said told "$file"
              exit 1
            }
            ;;
          64)
            if [ -e state/mycelium/receptors ]; then
              echo "mycelium refused the reader's own standing and wrote of a receptor:" "$@"
              ls state/mycelium/receptors
              exit 1
            fi
            ;;
          124 | 137) echo "mycelium hung on the reader's own standing:" "$@"; cat told; exit 1 ;;
          *)
            echo "mycelium ended $ended on the reader's own standing, neither taking it nor" \
              "refusing it as a usage error:" "$@"
            cat told
            exit 1
            ;;
        esac
      }
      # One of the reader's asks of a node.
      ask() {
        run "$@"
        case $ended in
          1)
            head -n 1 told | grep -q '^mycelium: no node answers at ' || {
              echo "mycelium ended 1 on the reader's words, and not for want of a node:" "$@"
              cat told
              exit 1
            }
            ;;
          0) echo "mycelium found a node where none runs:" "$@"; cat said told; exit 1 ;;
          # timeout ends 124 on its TERM, and 137 once it kills a run that
          # ignored that.
          124 | 137) echo "mycelium hung, or was killed, on the reader's words:" "$@"; cat told; exit 1 ;;
          *) echo "mycelium ended $ended on the reader's words:" "$@"; cat told; exit 1 ;;
        esac
      }
      # One of the reader's asks of a node that is reached and gives no
      # answer, the way $1 says: quiet, or hangs-up. Where the node's
      # socket is, mycelium says itself, asked with none there.
      reached() {
        how=$1
        shift
        run "$@"
        socket=$(head -n 1 told | sed -n 's/^mycelium: no node answers at \(.*\): [^:]*$/\1/p')
        if [ -z "$socket" ]; then
          echo "mycelium didn't say where its node's socket is:" "$@"
          cat told
          exit 1
        fi
        mkdir -p "$(dirname "$socket")"
        ${lib.getExe pkgs.python3} ${standIn} "$socket" "$how" &
        node=$!
        waited=0
        until [ -e "$socket.listening" ]; do
          if [ "$waited" = 300 ] || ! kill -0 "$node" 2> /dev/null; then
            echo "the stand-in node never listened at $socket"
            exit 1
          fi
          waited=$((waited + 1))
          sleep 0.1
        done
        ended=0
        HOME="$PWD/home" XDG_STATE_HOME="$PWD/state" XDG_RUNTIME_DIR="$PWD/runtime" \
          timeout -k 10 60 ${mycelium} "$@" < /dev/null > said 2> told \
          || ended=$?
        kill "$node"
        wait "$node" 2> /dev/null || true
        case $how in
          quiet) gave="the node at [^ ]+ didn't answer within " ;;
          *) gave="the node (at [^ ]+ )?hung up " ;;
        esac
        case $ended in
          1)
            head -n 1 told | grep -Eq "^mycelium: $gave" || {
              echo "mycelium ended 1 on a node that $how, and not in the words round.rs" \
                "reads as a node that gave no answer:" "$@"
              cat told
              exit 1
            }
            ;;
          0)
            echo "mycelium took a node that $how as one that answered:" "$@"
            cat said told
            exit 1
            ;;
          124 | 137) echo "mycelium hung on a node that $how:" "$@"; cat told; exit 1 ;;
          *)
            echo "mycelium ended $ended on a node that $how, where round.rs takes only 1" \
              "as a node that gave no answer:" "$@"
            cat told
            exit 1
            ;;
        esac
      }
      ${asks}
      touch $out
    '';
in
# The Linux node's start script runs only on Linux: built for x86-64, it
# can't run on a Mac, whose own realpath then misreads every case.
onLinux {
  # A Linux node given a key starts as the build its own link names,
  # where a take pointed it at one, counting a start on trial and
  # pointing a second back before anything starts, as mycelium's
  # PROTOCOL.md asks of a unit, and one given no key starts as its
  # unit's own whatever the link names (starts-its-link.sh). The script
  # the home realm's unit runs is held to each case in
  # tests/starts-its-link.sh, with stand-in builds.
  mycelium-node-starts-its-link = pkgs.runCommandLocal "mycelium-node-starts-its-link" { } ''
    bash ${./tests/starts-its-link.sh} ${lib.head (lib.splitString " " linuxNode)}
    touch "$out"
  '';

  # A node given its kit by a link roots, as it starts, the folder that
  # link leads to, since no word of it names that folder and the node
  # goes on naming it to its runs for as long as it runs: the step
  # before a Linux node's start, and what a Mac's node is started
  # through, which then becomes the node (kits/roots-its-kit.sh). The program
  # a unit runs, over a stand-in store, is held to each case in
  # tests/roots-its-kit.sh: a kit that can't be rooted never keeps a
  # node down. That each unit runs it is read where the units are
  # (mycelium-lends-from-the-store, mycelium-carries-the-realms-kit).
  mycelium-node-roots-the-kit-its-link-leads-to =
    let
      # A store whose nix-store says what it was asked and fails on
      # request, in the real one's place.
      store = pkgs.writeShellScriptBin "nix-store" ''
        echo "$*" > "$STORE_SAID"
        [[ -z ''${STORE_FAILS:-} ]]
      '';
      roots = pkgs.callPackage ./kits/roots-its-kit.nix { nix = store; };
    in
    pkgs.runCommandLocal "mycelium-node-roots-the-kit-its-link-leads-to" { } ''
      bash ${./tests/roots-its-kit.sh} ${lib.getExe roots}
      touch "$out"
    '';

  # Everything a Mac's node is started from, its declared file and each
  # word and variable of its launch agents, is built reading no build of
  # pi-fence and none of the harness's programs: a Mac starts its node
  # again whenever any of that moves, so one read anywhere in building it
  # would end a Mac's sessions at each change to the harness. Read from
  # the derivations themselves, as files (tests/built-reading.sh), so
  # nothing of a Mac's is built here. What a Linux node is started from
  # does read both, which shows the reading sees them
  # (tests/a-mac-starts-from-no-fence.sh). Each list reaches the script
  # as a file, since one word of a command holds 128 KiB and no more.
  mycelium-a-mac-starts-its-node-from-no-fence =
    pkgs.runCommandLocal "mycelium-a-mac-starts-its-node-from-no-fence"
      {
        mac = writtenFrom macStartsFrom;
        linux = writtenFrom linuxStartsFrom;
        passAsFile = [
          "mac"
          "linux"
        ];
      }
      ''
        bash ${./tests/a-mac-starts-from-no-fence.sh} ${./tests/built-reading.sh} \
          "$linuxPath" "$macPath"
        touch "$out"
      '';

  # The hour's line is read whole before any of it is sent, ended with
  # how many machines the work needed, on standard input, to each group,
  # and an hour with nothing to say sends nothing and fails
  # (tells/paid.sh). The script the unit runs is held to each case in
  # tests/tells-paid.sh, with a stand-in mycelium.
  mycelium-tells-paid-reads-then-sends =
    pkgs.runCommandLocal "mycelium-tells-paid-reads-then-sends" { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        bash ${./tests/tells-paid.sh} ${lib.head (lib.splitString " " tellingStart)}
        touch "$out"
      '';

  # How many machines the work needed is said in one record, with what
  # an hour's line ends with and a notice's words in it, and a fault
  # prints none (tells/needed.sh). The program both scripts read is held
  # to each case in tests/tells-needed.sh, with a stand-in mycelium.
  mycelium-says-needed-in-one-record =
    pkgs.runCommandLocal "mycelium-says-needed-in-one-record" { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        bash ${./tests/tells-needed.sh} ${lib.getExe (import ./tells/needed.nix { inherit pkgs; })}
        touch "$out"
      '';

  # How many machines the work needed is worked out from two hours'
  # readings, and told, with a notice, only where more than two past it
  # were up, each once a day (tells/unneeded.sh, by tells/needed.sh). The
  # script the unit runs is held to each case in tests/tells-unneeded.sh,
  # with a stand-in mycelium and notify-send.
  mycelium-tells-unneeded-judges-then-tells =
    pkgs.runCommandLocal "mycelium-tells-unneeded-judges-then-tells"
      { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        bash ${./tests/tells-unneeded.sh} ${lib.head (lib.splitString " " tellingUnneeded)}
        touch "$out"
      '';

  # The hour's moves are read whole and their first line alone is sent,
  # on standard input, to each group; an hour with no move sends nothing
  # and fails nothing (tells/moved.sh). The script the unit runs is held
  # to each case in tests/tells-moved.sh, with a stand-in mycelium.
  mycelium-tells-moved-reads-then-sends =
    pkgs.runCommandLocal "mycelium-tells-moved-reads-then-sends" { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        bash ${./tests/tells-moved.sh} ${lib.head (lib.splitString " " tellingMoved)}
        touch "$out"
      '';

  # Each provider's program is handed to one read, what it found is
  # printed, and a machine two hours on no list is sent as a finding to
  # each group once, and again only once it left that list and came back
  # (tells/unlisted.sh). The script the unit runs is held to each case in
  # tests/tells-unlisted.sh, with a stand-in mycelium.
  mycelium-tells-unlisted-reads-then-tells =
    pkgs.runCommandLocal "mycelium-tells-unlisted-reads-then-tells" { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        bash ${./tests/tells-unlisted.sh} ${lib.head (lib.splitString " " askingUnlisted)}
        touch "$out"
      '';

  # Each wanted branch is read with one ls-remote of its repository and
  # said with its head, a branch the repository doesn't hold is left
  # unsaid, and a read that fails says nothing and waits twice its last
  # wait, asking nothing until it is over (readers/refs-git.sh). The script is
  # held to each case in tests/refs-git.sh with a stand-in git, which
  # the program the unit runs would put behind its own, so the script
  # is run as it is kept, and to those of a branch asked by its name
  # and a ref beside the branches in tests/refs-git-names.sh, the same
  # way: read by that one ls-remote, a named branch that isn't there
  # said with no commit, an answer that lists nothing a read that
  # failed, a unit above a ref beside the branches read as each the
  # machine names beneath it, and three hundred named branches read by
  # the same few programs as one. Then the program a machine's reader
  # is told for its word, with the real git, reads a repository made
  # here, at the path the machine named for it, as each ref's commit,
  # and the ref the machine names for a unit above it
  # (tests/refs-reads-a-repository.sh).
  mycelium-refs-git-reads-each-head =
    let
      # Read by a path from where the program runs, so the repository
      # made in the build's own folder is the one the machine names.
      running = linux (
        both
        // {
          senses.open = [ "refs/library" ];
          readers.refs.repositories.library = "library.git";
          readers.refs.others = [ "judged/main" ];
        }
      );
    in
    pkgs.runCommandLocal "mycelium-refs-git-reads-each-head"
      {
        nativeBuildInputs = [
          pkgs.git
          pkgs.jq
        ];
        reader = toString running.systemd.user.services.sense-reader-refs.Service.ExecStart;
      }
      ''
        bash ${./tests/refs-git.sh} ${./readers/refs-git.sh}
        bash ${./tests/refs-git-names.sh} ${./readers/refs-git.sh}
        bash ${./tests/refs-reads-a-repository.sh} "$reader"
        touch "$out"
      '';

  # A line the person typed to a wanted session is said once, with when,
  # how many characters, a sum naming that one line, keyed by a secret
  # the script keeps and held here to openssl's making of the same,
  # how it came and its quest, and never a word of it or its plain
  # sha256; a line that came another way, one
  # carried back, one typed too long ago or to a session nobody wanted is
  # passed by; and of two lines to one session the second waits for the
  # next round (readers/typed-lines.sh). The script is held to each case
  # in tests/typed-lines.sh over a record made there, which also holds
  # the marks it knows a carried line by to the harness's own. Then the
  # program a machine's reader is told for its word is held to reading
  # the home realm's record under that word, and to the same cases as the
  # machine packages it (tests/typed-reads-the-record.sh).
  mycelium-typed-reader-hands-on-what-was-typed =
    pkgs.runCommandLocal "mycelium-typed-reader-hands-on-what-was-typed"
      {
        nativeBuildInputs = [
          pkgs.jq
          pkgs.openssl
        ];
        reader = toString typedReading.systemd.user.services.sense-reader-typed.Service.ExecStart;
      }
      ''
        bash ${./tests/typed-lines.sh} ${./readers/typed-lines.sh} \
          ${../../harness/lib/mesh/line-need.ts}
        bash ${./tests/typed-reads-the-record.sh} "$reader" kestrel \
          /home/someone/.local/state/pi/agentic-harness.pi/own-lines \
          ${./tests/typed-lines.sh} ${../../harness/lib/mesh/line-need.ts}
        touch "$out"
      '';

  # A run a cell wants that its road has laid a file for is said as
  # passed, failed or stopped, with its code where it has one and when
  # it ended, and never a word of the file past those; one with no
  # file, or anything but a plain file that holds a line, is left
  # unsaid; a first line of another form is counted and not quoted; and
  # three hundred runs are read by the same two programs as one
  # (readers/runs-ended.sh). The script is held to each case in
  # readers/runs-ended-cases.sh over a folder made there. Then the program a
  # machine's reader is told for a road's word is held to reading the
  # folder the machine names, in every round, and to the same cases as
  # the machine packages it (readers/runs-reads-a-road.sh). And the units
  # that make its rounds, the path unit that starts one as the folder
  # moves among them, start at login in an order systemd keeps, read by
  # systemd's verify beside the manager's own units (readers/ordered.sh).
  mycelium-runs-reader-says-how-each-run-ended =
    let
      unit = name: runsReading.xdg.configFile."systemd/user/${name}".source;
    in
    pkgs.runCommandLocal "mycelium-runs-reader-says-how-each-run-ended"
      {
        nativeBuildInputs = [
          pkgs.gawk
          pkgs.jq
          pkgs.systemd
        ];
        reader = toString runsReading.systemd.user.services.sense-reader-runs.Service.ExecStart;
      }
      ''
        bash ${./readers/runs-ended-cases.sh} ${./readers/runs-ended.sh}
        bash ${./readers/runs-reads-a-road.sh} "$reader" hand /var/lib/kept-runs/ended \
          ${./readers/runs-ended-cases.sh}
        bash ${./readers/ordered.sh} ${
          lib.escapeShellArgs [
            "${pkgs.systemd}/example/systemd/user"
            (unit "sense-reader-runs-stands.service")
            (unit "sense-reader-runs.service")
            (unit "sense-reader-runs.timer")
            "runs"
            (unit "sense-reader-runs.path")
          ]
        }
        touch "$out"
      '';

  # The table a machine that senses the lines typed gives its node,
  # handed to the node of the mycelium locked here, started on it, with
  # a line as typed-lines hands one, typed and from outside, on a quest
  # and on none, and a line of the one shape with every field, plain and
  # at the longest address, quest and sum and the largest count. This
  # is where the grammar meets the mycelium a machine runs: a table the
  # locked node won't start on, or a field or a word it refuses, fails
  # here and not on a machine, where a node refusing its table shuts
  # every unit. Nothing but a time, a count, a sum, an address or a word
  # of the table's leaves for a cell by the node's own hand too: a line
  # of a field the table doesn't say, of words where the sum, the quest
  # or how it came belongs, of a quest's whole id, of another machine's
  # word or of a session named by no address must be refused, and the
  # node still take a sound line after
  # (../slack/tests/locked-node-takes-senses.sh says how it is run, and
  # what the build's sandbox must allow).
  mycelium-says-what-was-typed-as-the-locked-node-takes-it =
    let
      plain = {
        id = "3022594A";
        count = 1;
        time = "2026-12-16T12:00:00Z";
        hex = "b1e99324505bd32da0e1f85dcf5e19a09db0481e8a15f62c41eb320304a8e927";
      };
      inherit
        (import ./readers/lines.nix { inherit lib; } {
          beneath = [
            "typed"
            "kestrel"
          ];
          grammar = {
            units = [ [ "id" ] ];
            inherit (typedReading.jitsusama.mycelium.senses.sources.typed) fields;
          };
          inherit plain;
          longest = {
            id = lib.concatStrings (lib.replicate 32 "Z");
            hex = lib.concatStrings (lib.replicate 64 "f");
          };
        })
        said
        whole
        ;
      line = how: quest: {
        at = plain.time;
        chars = 12;
        sha = plain.hex;
        inherit how quest;
      };
      one = said "3022594A";
    in
    import ./readers/taken.nix { inherit lib pkgs self; } {
      name = "mycelium-says-what-was-typed-as-the-locked-node-takes-it";
      inherit (typedReading.systemd.user) services;
      source = "typed";
      reads = "the lines typed";
      sound = [
        (one (line "typed" "GVLPL9"))
        (said "ZJW0VK" (line "outside" "NONE"))
      ]
      ++ whole;
      # Lines no reader may hand on, each alone.
      unsound = [
        (one { words = "planted-words"; })
        (one { sha = "planted words"; })
        (one { how = "start"; })
        (one { how = "planted words"; })
        (one { quest = "QEST-20261216-GVLPL9"; })
        (one { quest = "planted words"; })
        (one { chars = "many"; })
        (said "3022594a" (line "typed" "NONE"))
        (said "3022594A/more" (line "typed" "NONE"))
        (builtins.toJSON {
          unit = "typed/osprey/3022594A";
          fields = line "typed" "NONE";
        })
      ];
    };

  # The refs reader's grammar is refs.nix's own, so it is held to the
  # node the same way: the node of the mycelium locked here, started on
  # the table a machine naming a repository gives it, takes a line of
  # the main branch, of a branch by its name of one part to four, with
  # a commit and with none, and of a ref beside the branches. A table
  # that node won't start on, as one saying a level it reads none of,
  # fails here and not on a machine, where it shuts every unit. And no
  # line of a branch deeper than the table says, of what is above every
  # branch, of a ref the machine didn't name, or holding no head is
  # taken, the node still taking a sound line after
  # (../slack/tests/locked-node-takes-senses.sh says how it is run, and
  # what the build's sandbox must allow).
  mycelium-says-the-refs-as-the-locked-node-takes-them =
    let
      head = "0123456789abcdef0123456789abcdef01234567";
      inherit
        (import ./readers/lines.nix { inherit lib; } {
          beneath = [
            "refs"
            "library"
          ];
          grammar = { };
          plain = { };
          longest = { };
        })
        said
        ;
      at = ref: said ref { inherit head; };
    in
    import ./readers/taken.nix { inherit lib pkgs self; } {
      name = "mycelium-says-the-refs-as-the-locked-node-takes-them";
      inherit (refsReading.systemd.user) services;
      source = "refs";
      reads = "the branch heads";
      sound = [
        (at "main")
        (at "judged/main")
        (at "heads/a-branch")
        (at "heads/someone/A_branch.2")
        (at "heads/one/two/three/${lib.concatStrings (lib.replicate 100 "n")}")
        (said "heads/someone/gone" { head = "0000000000000000000000000000000000000000"; })
      ];
      # Lines no reader may hand on, each alone.
      unsound = [
        (at "heads")
        (at "next")
        (at "judged/next")
        (at "heads/one/two/three/four/five")
        (said "heads/a-branch" { head = "planted words"; })
        (said "heads/a-branch" { branch = "a-branch"; })
        (builtins.toJSON {
          unit = "refs/archive/heads/a-branch";
          fields = { inherit head; };
        })
      ];
    };

  # The runs reader's grammar is runs.nix's own, so it is held to the
  # node the same way: the node of the mycelium locked here, started on
  # the table a machine naming a road gives it, takes a line of a run
  # by its name as runs-ended hands one, passed, failed and stopped,
  # with a code and with none, at a name's longest and the largest
  # code. A table that node won't start on fails here and not on a
  # machine, where it shuts every unit. And no line of the word alone,
  # of a unit deeper than a name, of another road's word, of a state
  # the table doesn't list, of words where the code or the time
  # belongs or of a field beside the three is taken, the node still
  # taking a sound line after.
  mycelium-says-the-runs-as-the-locked-node-takes-them =
    let
      ended = "2026-12-18T04:03:33Z";
      inherit
        (import ./readers/lines.nix { inherit lib; } {
          beneath = [
            "runs"
            "hand"
          ];
          grammar = { };
          plain = { };
          longest = { };
        })
        said
        ;
      passed = {
        state = "passed";
        code = 0;
        inherit ended;
      };
      one = said "j181aw-s2-787c45c8";
    in
    import ./readers/taken.nix { inherit lib pkgs self; } {
      name = "mycelium-says-the-runs-as-the-locked-node-takes-them";
      inherit (runsReading.systemd.user) services;
      source = "runs";
      reads = "how the runs ended";
      sound = [
        (one passed)
        (said "hgate-nocellabove16-a" {
          state = "failed";
          code = 1;
          inherit ended;
        })
        (said "A_run.2" {
          state = "stopped";
          inherit ended;
        })
        (said (lib.concatStrings (lib.replicate 100 "n")) {
          state = "failed";
          code = 999999999;
          ended = "9999-12-30T21:59:59Z";
        })
      ];
      # Lines no reader may hand on, each alone.
      unsound = [
        (builtins.toJSON {
          unit = "runs/hand";
          fields = passed;
        })
        (said "j181aw-s2-787c45c8/out" passed)
        (builtins.toJSON {
          unit = "runs/laid/j181aw-s2-787c45c8";
          fields = passed;
        })
        (one (passed // { state = "ended"; }))
        (one (passed // { state = "planted words"; }))
        (one (passed // { code = "planted words"; }))
        (one (passed // { ended = "planted words"; }))
        (one (passed // { out = "planted-words"; }))
      ];
    };

  # The link a Linux node is given its kit by leads where the system lays
  # it: the links a home adds to its packages, gathered by the paths the
  # system links as it gathers an account's, hold the realm's kit at
  # share/mycelium/kits, a link into the store whose bin holds mycelium.
  # That the node's start roots the folder such a link leads to is held
  # where its root step is read (mycelium-lends-from-the-store), and by
  # the program that roots it
  # (mycelium-node-roots-the-kit-its-link-leads-to), and that the system hands
  # the account's packages to that gathering is home-manager's and
  # NixOS's, read by no check here.
  mycelium-links-the-realms-kit =
    let
      laid = kitLinks (linux links);
      gathered = pkgs.buildEnv {
        name = "mycelium-kits-gathered";
        paths = laid;
        inherit ((bareNixos [ self.nixosModules.workstation ]).config.environment) pathsToLink;
      };
    in
    if laid == [ ] then
      holds "mycelium-links-the-realms-kit"
        "A Linux home whose system links its account's packages lays no links to its kits among them."
        false
    else
      pkgs.runCommandLocal "mycelium-links-the-realms-kit" { } ''
        bash ${./tests/kit-is-linked.sh} ${gathered} ${links.realm} ${builtins.storeDir}
        touch "$out"
      '';

  # The words a node is given for links held to their host keys hold SSH
  # itself to them, which no reading of the words shows: a real ssh dials
  # a real sshd on this machine with the very options a Mac's node is
  # given, which a Linux unit's are but for how systemd writes `%`
  # (mycelium-holds-a-link-to-its-far-end-s-key), the links file and the key
  # files as the account's configuration lays them. The account's own
  # SSH configuration there sends each name to another address and port
  # and takes any key, so each refusal is the words' own
  # (tests/holds-a-link-to-its-key.sh).
  mycelium-a-held-link-links-only-by-its-key =
    let
      home = mac held;
      folder = "${home.xdg.configHome}/mycelium/link-keys-personal";
      options = pkgs.writeText "a-held-link-s-ssh-options" (
        lib.concatLines (sshOptions home.launchd.agents.mycelium.config.ProgramArguments)
      );
      linksFile = pkgs.writeText "links-personal" home.xdg.configFile."mycelium/links-personal".text;
      laid = lib.filterAttrs (
        name: _: lib.hasPrefix "mycelium/link-keys-personal/" name
      ) home.xdg.configFile;
      keys = pkgs.linkFarm "link-keys-personal" (
        lib.mapAttrsToList (name: file: {
          name = baseNameOf name;
          path = pkgs.writeText "link-key" file.text;
        }) laid
      );
    in
    pkgs.runCommandLocal "mycelium-a-held-link-links-only-by-its-key"
      { nativeBuildInputs = [ pkgs.openssh ]; }
      ''
        bash ${./tests/holds-a-link-to-its-key.sh} ${linksFile} ${keys} ${folder} ${options}
        touch "$out"
      '';
}
// {
  # A link written with the name its machine says and the key its SSH
  # host answers with is dialled as a line of a file the node reads, which
  # names the machine that line reaches, with words said before any other
  # that have SSH take the key from that link's own file alone: so the
  # node holds the far end to the name, and SSH holds it to the key.
  # Nothing names a line without its key, since all three are asked for
  # and none has a default. The words are the node's for every dial it
  # makes over SSH, so a realm naming both kinds is refused as it is
  # built, saying the way through, rather than its bare names being
  # refused as they are dialled. A realm of bare names is given none of
  # it: the words it had, the options it had and no file. That the words
  # hold a real ssh is mycelium-a-held-link-links-only-by-its-key's.
  mycelium-holds-a-link-to-its-far-end-s-key =
    holds "mycelium-holds-a-link-to-its-far-end-s-key"
      "A link written with its name and host key isn't dialled as a named line of the file its realm's node reads, with each line's key in a file named for its host, or its node isn't told, before any other SSH option, the ten words that take a host key from that file alone, on Linux with systemd's own percent sign and on a Mac as written, in the home realm and a further one; a link naming no key, name or destination, or one SSH, systemd or a file's name could misread, evaluates; a realm naming both kinds, or one host twice, isn't refused saying the way through; or a realm of bare names alone is given any of it."
      (
        let
          linuxHeld = linux held;
          macHeld = mac held;
          linuxWords = toString linuxHeld.systemd.user.services.mycelium.Service.ExecStart;
          macWords = nodesOwn macHeld.launchd.agents.mycelium.config.ProgramArguments;
          config = home: home.xdg.configHome + "/mycelium";
          files = home: home.xdg.configFile;
          # The node's words for one link, and the files its account
          # lays for it, forced whole so a value the option's type
          # refuses fails here.
          linkNode =
            link:
            let
              home = linux {
                realm = "personal";
                links = [ link ];
              };
              words = toString home.systemd.user.services.mycelium.Service.ExecStart;
              laid = lib.filterAttrs (name: _: lib.hasPrefix "mycelium/link" name) (files home);
            in
            builtins.deepSeq [
              words
              (lib.mapAttrsToList (_: file: file.text) laid)
            ] words;
          one = lib.head heldLinks;
          # What a machine's account refuses of its links, in its words.
          refusedOf = home: map (check: check.message) (lib.filter (check: !check.assertion) home.assertions);
          mixed = refusedOf (
            linux (
              both
              // {
                alsoJoins.other.links = [ "two" ] ++ heldLinks;
              }
            )
          );
          twice = refusedOf (linux {
            realm = "personal";
            links = heldLinks ++ [ (one // { to = "another@far-one"; }) ];
          });
          further = linux (both // { alsoJoins.other.links = heldLinks; });
          furtherWords = toString further.systemd.user.services.mycelium-other.Service.ExecStart;
          withEnclave =
            (bareDarwin [
              self.darwinModules.workstation
              { home-manager.sharedModules = [ self.homeModules.secure-enclave-signing ]; }
              { home-manager.users.someone.jitsusama.mycelium = held; }
            ]).config.home-manager.users.someone;
          enclaveWords = sshOptions (nodesOwn withEnclave.launchd.agents.mycelium.config.ProgramArguments);
        in
        # The file, each line under it the name of the machine it reaches,
        # and each line's key in a file named for its host.
        (files linuxHeld)."mycelium/links-personal".text == ''
          far-one
          # far-one is named one
          someone@far-two.example
          # someone@far-two.example is named two
        ''
        && (files linuxHeld)."mycelium/link-keys-personal/far-one".text == "* ${heldKeys.one}\n"
        && (files linuxHeld)."mycelium/link-keys-personal/far-two.example".text == "* ${heldKeys.two}\n"
        &&
          (files macHeld)."mycelium/links-personal".text == (files linuxHeld)."mycelium/links-personal".text
        # A Mac's node is told the ten first, then the file, and dials no
        # word of its start.
        &&
          sshOptions macWords == holdsTo "${config macHeld}/link-keys-personal" "%n"
          ++ macHeld.jitsusama.signing.signer.agentSshOptions
        && lib.take 10 enclaveWords == holdsTo "${config withEnclave}/link-keys-personal" "%n"
        && lib.elem "IdentityAgent=none" (lib.drop 10 enclaveWords)
        && lib.hasInfix " --ssh-file ${config macHeld}/links-personal --waiting " (toString macWords)
        && !(lib.elem "--ssh" macWords)
        # Linux's is told the same, the percent sign doubled for systemd,
        # ahead of what sends it to its realm's key's agent.
        && lib.hasInfix (
          "--realm personal node "
          + lib.escapeShellArgs (
            lib.concatMap (option: [
              "--ssh-option"
              option
            ]) (holdsTo "${config linuxHeld}/link-keys-personal" "%%n")
          )
          + " --ssh-file ${config linuxHeld}/links-personal --waiting "
        ) linuxWords
        && lib.hasInfix "${ownAgent} --kit " linuxWords
        && !(lib.hasInfix "--ssh far-one" linuxWords)
        # A further realm's node is told its own, and the home realm's,
        # of bare names, none of it.
        && lib.hasInfix "UserKnownHostsFile=${config further}/link-keys-other/%%n" furtherWords
        && lib.hasInfix " --ssh-file ${config further}/links-other --waiting " furtherWords
        && (files further) ? "mycelium/link-keys-other/far-one"
        && !(lib.hasInfix "StrictHostKeyChecking" (
          toString further.systemd.user.services.mycelium.Service.ExecStart
        ))
        && !((files further) ? "mycelium/links-home")
        # A realm of bare names alone: the words and options it had, and
        # no file.
        && lib.hasInfix "--realm personal node --ssh one --ssh two --waiting " linuxNode
        && !(lib.hasInfix "--ssh-file" linuxNode)
        && lib.hasInfix "${ownAgent} --kit " linuxNode
        && lib.length (lib.splitString "--ssh-option" linuxNode) == 5
        && sshOptions (nodesOwn macNode) == (mac links).jitsusama.signing.signer.agentSshOptions
        && !(lib.any (name: lib.hasPrefix "mycelium/link" name) (lib.attrNames (files (linux links))))
        # No line is named without its key, and nothing SSH, systemd or
        # a file's name could misread is taken.
        && lib.hasInfix "--ssh-file" (linkNode one)
        && lib.all (wrong: !(builtins.tryEval (linkNode wrong)).success) [
          (removeAttrs one [ "hostKey" ])
          (removeAttrs one [ "named" ])
          (removeAttrs one [ "to" ])
          (one // { hostKey = ""; })
          (one // { hostKey = "@cert-authority ${heldKeys.one}"; })
          (one // { hostKey = "${heldKeys.one} someone@far-one"; })
          (one // { hostKey = "far-one ${heldKeys.one}"; })
          (one // { hostKey = "ssh-ed25519 AAAA%h"; })
          (one // { to = "-oProxyCommand=sh"; })
          (one // { to = "far one"; })
          (one // { to = "far-one/%n"; })
          (one // { to = "$HOME"; })
          (one // { to = "someone@"; })
          (one // { to = ".."; })
          (one // { to = "Far-One"; })
          (one // { named = "one two"; })
          (one // { named = "one.local"; })
          (one // { named = ""; })
        ]
        # A realm naming both kinds, and one naming a host twice, are
        # refused, each saying the way through.
        && refusedOf linuxHeld == [ ]
        && refusedOf further == [ ]
        && lib.length mixed == 1
        && lib.hasInfix "in the realm other" (lib.head mixed)
        && lib.hasSuffix "Give each of that realm's links its key, as a set of to, named and hostKey." (
          lib.head mixed
        )
        && lib.length twice == 1
        && lib.hasInfix "name the host far-one more than once" (lib.head twice)
        && lib.hasSuffix "Name each machine once." (lib.head twice)
      );

  # A flow is kept by both realms' nodes, one way: the sending realm's node
  # hands text into the other, and the receiving realm's takes it from the
  # first, neither naming the reverse. A machine in the sending realm alone
  # keeps it too, so what it sends waits for a link to carry it, and one
  # naming no flow keeps every realm apart. A flow into its own realm, or
  # between realms the machine joins neither of, is refused.
  mycelium-flows-one-way =
    holds "mycelium-flows-one-way"
      "A realm flow isn't kept one way by both realms' nodes, a machine in the sending realm alone doesn't keep it, a node names a flow nobody declared, or a flow into its own realm or between two realms the machine doesn't join is taken."
      (
        lib.hasInfix "node ${lib.escapeShellArgs otherApart} --flow-to home --ssh two" (
          toString bothFlowing.mycelium-other.Service.ExecStart
        )
        && lib.hasInfix "--realm home node --flow-from other --ssh one" (
          toString bothFlowing.mycelium.Service.ExecStart
        )
        && !lib.hasInfix "--flow-from" (toString bothFlowing.mycelium-other.Service.ExecStart)
        && !lib.hasInfix "--flow-to" (toString bothFlowing.mycelium.Service.ExecStart)
        && lib.hasInfix "--realm other node --flow-to home --waiting" sendingOnly
        && !lib.hasInfix "--flow" (toString bothLinux.mycelium.Service.ExecStart)
        && !lib.hasInfix "--flow" (toString bothLinux.mycelium-other.Service.ExecStart)
        && !refusesFlows [ flowing ]
        && refusesFlows [
          {
            from = "home";
            to = "home";
          }
        ]
        && refusesFlows [
          {
            from = "third";
            to = "fourth";
          }
        ]
      );

  # A workstation in a realm runs the node in it, dialling each machine it
  # names, over SSH or through a provider's program named by its path, in
  # its home realm and in each further one, and asks each provider's
  # program it names what it could make: a user service on Linux, an
  # agent on a Mac. A program named any other way, or a place it could take
  # for a flag or systemd would expand, doesn't evaluate. One that names
  # none runs it dialling nothing, since its node still holds its sessions
  # and starts what others ask of it, and one in no realm has neither a
  # realm nor a node. On Linux the node signs in with the agents' key,
  # which asks nothing, unless its realm names a key of its own, and asks
  # that key's agent, rather than one the account's SSH config names for
  # the machine it dials, never lending or adding to it; one with no key,
  # in the home realm or a further one, is given none of those; on a Mac
  # what it starts signs commits with that key, since nobody at another
  # machine can touch this one's sensor. A Mac's node finds the system's
  # ssh first and the account's programs after it, among them the
  # harness's pi-carry, which a carry runs by name.
  mycelium-links-what-a-machine-names =
    holds "mycelium-links-what-a-machine-names"
      "A machine's links, over SSH or through a provider's program, don't each get dialled in its realm, its providers' programs aren't each asked, a via or a provider naming its program by no path or a place it could misread evaluates, Linux's node signs in with a key that may ask for a PIN or not the one its realm names, or through an agent the account's SSH config names, a Mac's node starts sessions whose commits wait on its sensor or finds the system's ssh after the account's programs or none of them, Linux's node isn't given a soft 65536 and a hard 524288 open files, or a Mac's a soft 10240 and no hard limit of its own, the home realm's node doesn't write how it would ease the machine or a further realm's does, it doesn't name each machine lent for agents it may ease onto, or names one where none is set, in a further realm's node, or by a name it could misread, it asks the harness to park sessions or makes its carries though its machine doesn't say to or doesn't where it does, on Linux or a Mac, it isn't told the most it carries in a day as its machine set it, whether or not it carries, is told one where none is set or in a further realm's node, takes a count that is no whole number from 0 up, isn't warned and told all the same where its source names no such count, is warned where core's lock does, or the lock's own count a day isn't the 48 the option says, a machine in a realm naming none runs no node, or one in none runs one."
      (
        lib.hasInfix "--realm personal node --ssh one --ssh two" linuxNode
        && lib.hasInfix "--health-socket %t/daemons/system.sock --pace-shares ${(linux links).xdg.configHome}/mycelium/pace-shares.json --here-mark ${hereOf (linux links)} --eases" linuxNode
        && !(lib.hasInfix "--eases" otherNode)
        && !(lib.hasInfix "--eases" (
          toString
            (linux (
              both
              // {
                easesSleep = true;
                easesCarry = true;
                easesCarriesADay = 4;
                easesOnto = [ "tern" ];
              }
            )).systemd.user.services.mycelium-other.Service.ExecStart
        ))
        && !(lib.hasInfix "--eases-sleep" linuxNode)
        && !(lib.hasInfix "--eases-carry" linuxNode)
        && !(lib.hasInfix "--eases-carry" sleepingNode)
        && !(lib.hasInfix "--eases-onto" linuxNode)
        && lib.hasInfix "--eases --eases-onto tern-2 --eases-onto osprey" (ontoNode [
          "tern-2"
          "osprey"
        ])
        && lib.hasInfix "--eases-onto tern" (
          toString
            (mac (easing // { easesOnto = [ "tern" ]; })).launchd.agents.mycelium.config.ProgramArguments
        )
        && lib.all (wrong: !(builtins.tryEval (ontoNode [ wrong ])).success) [
          "Tern"
          "tern osprey"
          "--eases-carry"
          "tern%h"
        ]
        && lib.hasInfix "--eases --eases-carry --eases-sleep" carryingNode
        && !(lib.hasInfix "--eases-carries-a-day" carryingNode)
        && lib.hasInfix "--eases --eases-carry --eases-carries-a-day 4 --eases-sleep" (dailyNode easing 4)
        && lib.hasInfix "--eases --eases-carries-a-day 4 " (dailyNode links 4)
        && !(lib.elem "--eases-carry" (lib.splitString " " (dailyNode links 4)))
        && lib.hasInfix "--eases-carries-a-day 0 --eases-sleep" (dailyNode easing 0)
        && lib.all (wrong: !(builtins.tryEval (dailyNode easing wrong)).success) [
          (-1)
          "4"
          4.5
        ]
        && dailyWarned (linux (easing // { easesCarriesADay = 4; })) == [ ]
        && dailyWarned (withoutAs easing) == [ ]
        && map (lib.hasInfix "(stand-in-without)") (dailyWarned dailyWithout) == [ true ]
        && lib.hasInfix "--eases-carries-a-day 4 " (
          toString dailyWithout.systemd.user.services.mycelium.Service.ExecStart
        )
        && lib.elem "pub const DAILY: usize = 48;" (lockedLines "carry/ease.rs")
        && lib.hasInfix "--eases-carries-a-day 4 " (
          toString (mac (easing // { easesCarriesADay = 4; })).launchd.agents.mycelium.config.ProgramArguments
        )
        && lib.hasInfix "--eases --eases-carry" carryingAloneNode
        && !(lib.hasInfix "--eases-sleep" carryingAloneNode)
        && lib.elem "--eases-carry" macEasing
        && lib.hasInfix "--eases-sleep /Users/someone/.local/state/pi/agentic-harness.pi/park-workflow/ease" (
          toString macEasing
        )
        && lib.hasInfix "--eases --eases-sleep /home/someone/.local/state/pi/agentic-harness.pi/park-workflow/ease" sleepingNode
        && lib.hasInfix "--ssh one --ssh two --vias-file ${viasAt}-personal --waiting" (
          viaNode "/bin/cell:cell-1"
        )
        && lib.hasSuffix "\n/bin/cell:cell-1\n" (viaNode "/bin/cell:cell-1")
        && lib.all (wrong: !(builtins.tryEval (viaNode wrong)).success) [
          "cell:cell-1"
          "/bin/cell:"
          "/bin/cell:-c"
          "/bin/my cell:cell-1"
          "/bin/cell:cell 1"
          "/bin/cell:cell-%h"
          "/bin/cell:cell-$HOME"
        ]
        && lib.hasInfix "--ssh one --ssh two --provider /bin/cell --waiting" (providerNode "/bin/cell")
        && lib.all (wrong: !(builtins.tryEval (providerNode wrong)).success) [
          "cell"
          "/bin/my cell"
          "/bin/cell:make"
          "/bin/cell-%h"
        ]
        && lib.hasInfix "--ssh two --vias-file ${viasAt}-other --provider /bin/cell --waiting" (
          toString
            (linux (
              both
              // {
                alsoJoins.other = {
                  links = [ "two" ];
                  vias = [ "/bin/cell:cell-2" ];
                  providers = [ "/bin/cell" ];
                };
              }
            )).systemd.user.services.mycelium-other.Service.ExecStart
        )
        && linuxAgent == [ "SSH_AUTH_SOCK=%t/agent-signing.sock" ]
        &&
          agentOf
            (linux (links // { signsInWith = "personal-link"; }))
            .systemd.user.services.mycelium.Service.Environment == [ "SSH_AUTH_SOCK=%t/personal-link.sock" ]
        && lib.hasInfix "${ownAgent} --kit " linuxNode
        && lib.hasInfix "${ownAgent} --kit " otherNode
        && !(lib.hasInfix "--ssh-option" (
          toString (linux (links // { signsInWith = null; })).systemd.user.services.mycelium.Service.ExecStart
        ))
        && !(lib.hasInfix "--ssh-option" (
          toString
            (linux (both // { alsoJoins.other.signsInWith = null; }))
            .systemd.user.services.mycelium-other.Service.ExecStart
        ))
        &&
          lib.drop 1 (unkitted (nodesOwn macNode)) == [
            "--realm"
            "personal"
            "node"
          ]
          ++ enclaveOptions
          ++ ssh
          ++ [
            "--waiting"
            "${(mac links).xdg.stateHome}/mission/waiting"
            "--serves"
            "${(mac links).xdg.configHome}/mycelium/serves-personal.json"
            "--health-socket"
            "${(mac links).xdg.stateHome}/daemons/system.sock"
            "--pace-shares"
            "${(mac links).xdg.configHome}/mycelium/pace-shares.json"
            "--here-mark"
            (hereOf (mac links))
            "--eases"
          ]
        && (mac links).launchd.agents.mycelium.enable
        && (mac links).launchd.agents.mycelium.config.EnvironmentVariables.SIGN_AS == "agent"
        && (mac links).launchd.agents.mycelium.config.SoftResourceLimits.NumberOfFiles == 10240
        && (linux links).systemd.user.services.mycelium.Service.LimitNOFILE == "65536:524288"
        && (mac links).launchd.agents.mycelium.config.HardResourceLimits or null == null
        &&
          (mac links).launchd.agents.mycelium.config.EnvironmentVariables.PATH
          == "/usr/bin:/bin:${(mac links).home.profileDirectory}/bin"
        && lib.hasInfix "--realm personal node" (
          toString answering.systemd.user.services.mycelium.Service.ExecStart
        )
        && !(lib.elem "--ssh" (
          lib.splitString " " (toString answering.systemd.user.services.mycelium.Service.ExecStart)
        ))
        && (mac { realm = "personal"; }).launchd.agents.mycelium.enable
        && !(apart.systemd.user.services ? mycelium)
        && answering.home.sessionVariables.MYCELIUM_REALM == "personal"
        && !(apart.home.sessionVariables ? MYCELIUM_REALM)
        && lib.any (package: (package.pname or "") == "mycelium") apart.home.packages
      );

  # Core's own lock keeps carry-guards.nix's guard, so a lock moving to
  # a mycelium that wrote its line in a form the pattern doesn't accept
  # fails here, naming what it lacks, rather than every machine on core's
  # lock quietly ceasing to carry.
  mycelium-carry-guards-match-its-lock =
    holds "mycelium-carry-guards-match-its-lock"
      "Core's locked mycelium doesn't keep carry-guards.nix's guard, so every machine on core's lock would stop carrying: change the pattern there to the line it has, or lock a mycelium with it. What the switch would say: ${missing self.lib.mycelium}"
      (keepsThePersons self.lib.mycelium);

  # A Reopen reads three things of mycelium's as text
  # (modules/quickshell/SessionStarts.js): the two phrases its node
  # refuses a start in where the session stands already, each refusal
  # led by the session as it was asked, and how many windows a hold says
  # are joined to it. A lock moving to a mycelium that words or leads a
  # refusal another way would have the shell take it for a node that
  # began none, and begin a second pi on the session's log; one naming
  # `joined` another way would have each Reopen open another window. So
  # the lock's own source is held to the two phrases as it defines them,
  # to the lines that make the refusals a Reopen meets, led by the
  # session, and to the field; and the shell's to its reading. A source
  # with neither file, and one with both reworded and the phrases only in
  # comments, are each shown lacking every line. What it doesn't hold:
  # the name `joined` is written under in a listing, should it be renamed
  # as it is written, and the listing's `id` and `command`.
  a-reopen-reads-its-lock-s-words =
    let
      lacking = lib.filter (one: !(lib.hasInfix one.holds one.text));
      # "led" where `text` makes the being-reopened refusal, and what fills
      # its first place each time is a session as it was asked: a format
      # string kept word for word may yet be led by another thing.
      being = "\"{}{BEING_REOPENED}{} already\",";
      leads =
        text:
        let
          after = lib.tail (lib.splitString being text);
          first = piece: lib.trim (lib.head (lib.splitString "," (builtins.substring 0 120 piece)));
        in
        lib.optionalString (
          after != [ ] && lib.all (piece: lib.hasSuffix ".escape_debug()" (first piece)) after
        ) "led";
      shell = builtins.readFile ../quickshell/SessionStarts.js;
      said = map (one: one.said) (lacking (locked self.lib.mycelium ++ read));
      locked =
        source:
        let
          read =
            file: if builtins.pathExists "${source}/${file}" then builtins.readFile "${source}/${file}" else "";
        in
        [
          {
            said = "src/node/mod.rs has no \", so it isn't reopened\"";
            text = read "src/node/mod.rs";
            holds = "const NOT_REOPENED: &str = \", so it isn't reopened\";";
          }
          {
            said = "src/node/mod.rs has no \" is being reopened on \"";
            text = read "src/node/mod.rs";
            holds = "const BEING_REOPENED: &str = \" is being reopened on \";";
          }
          {
            said = "src/node/mod.rs no longer leads its held refusal with the session";
            text = read "src/node/mod.rs";
            holds = "format!(\"{shown} is held on {machine} already{NOT_REOPENED}\")";
          }
          {
            said = "src/node/mod.rs no longer leads its still-live refusal with the session";
            text = read "src/node/mod.rs";
            holds = "\"{shown} is still live on {machine}{NOT_REOPENED}\"";
          }
          {
            said = "src/node/mod.rs no longer leads its being-reopened refusal with the session";
            text = leads (read "src/node/mod.rs");
            holds = "led";
          }
          {
            said = "src/node/mod.rs no longer says a refused session as it was asked";
            text = read "src/node/mod.rs";
            holds = "let shown = asked.escape_debug();";
          }
          {
            said = "src/hold/mod.rs's hold has no `joined`";
            text = read "src/hold/mod.rs";
            holds = "pub joined: Option<u32>,";
          }
        ];
      read = [
        {
          said = "SessionStarts.js no longer reads the two refusals as written here";
          text = shell;
          holds = "/, so it isn't reopened$| is being reopened on /u";
        }
        {
          said = "SessionStarts.js no longer reads a hold's `joined`";
          text = shell;
          holds = "Number(held.joined) > 0";
        }
      ];
    in
    assert lib.assertMsg (lib.all (source: lib.length (lacking (locked source)) == 7) [
      ./tests/stale-mycelium/without
      ./tests/stale-mycelium/reworded-reopen
    ]) "a-reopen-reads-its-lock-s-words: a source with none of the seven was read as holding one";
    assert lib.assertMsg
      (
        leads "x ${being}\n    session.escape_debug(),\n y ${being} word.escape_debug(), z" == "led"
        && leads "x ${being}\n    session.escape_debug(),\n y ${being}\n self.machine, z" == ""
      )
      "a-reopen-reads-its-lock-s-words: a being-reopened refusal led by another thing was read as led by its session";
    holds "a-reopen-reads-its-lock-s-words"
      "A Reopen reads words core's locked mycelium no longer says, so it would begin a second pi on a session's log or open a window at each press: ${lib.concatStringsSep "; " said}. Each is held as a line of the lock's source, so one may be lacking for its layout alone: compare the refusal's words first, and where they still stand move this check's line; where they changed, change SessionStarts.js with it."
      (said == [ ]);

  # A machine's node carries only from a mycelium that keeps the person's
  # sessions in place. Each stand-in lacking the guard says how its file
  # lacks it, one naming it in line comments alone, so the pattern can't
  # be loosened unseen; the one keeping it in another form carries, so it
  # can't be made too strict. The switch
  # warns, in the system's own warnings on Linux and a Mac alike, naming
  # that mycelium and the file lacking the guard, and never where the
  # machine doesn't carry or runs no node.
  mycelium-carries-only-with-its-guards =
    holds "mycelium-carries-only-with-its-guards"
      "A machine's node is told to carry from a mycelium whose code lacks the guard that keeps the person's sessions, names it only in a line comment, or has no file to hold it, or the switch doesn't warn of it once in the system's warnings on Linux or a Mac, naming that mycelium and the file lacking it and how, or a node built from a mycelium keeping it in a form the pattern accepts doesn't carry, or a machine that doesn't carry, or runs no node, is warned, or the stand-ins' table doesn't name exactly the files carry-guards.nix's guards read."
      (
        keepsThePersons (standIn "reshaped")
        && carriesIn staleAccounts.reshaped
        && warnedOf staleAccounts.reshaped == [ ]
        && !(keepsThePersons { })
        && warnedOf easingLinux == [ ]
        && lib.hasInfix "--eases --eases-sleep " (
          toString stale.systemd.user.services.mycelium.Service.ExecStart
        )
        && lib.all (
          name:
          let
            warning = staleWarning name;
          in
          !(keepsThePersons (standIn name))
          && !(carriesIn staleAccounts.${name})
          && lib.length (warnedOf staleAccounts.${name}) == 1
          && lib.hasInfix "(stand-in-${name})" warning
          # The table must name the guards' files before its rows are read, so
          # a guard it lacks fails with this check's message, not a missing key.
          && lib.attrNames refusedSays.${name} == lib.attrNames guards
          && lib.all (file: lib.hasInfix refusedSays.${name}.${file} warning) (lib.attrNames guards)
        ) refused
        && warnsOfWithout staleMachines.without == 1
        && warnsOfWithout staleMac == 1
        && lib.length (warnedOf staleMacAccount) == 1
        && lib.all (lib.flip lib.elem staleMacArguments) [
          "--eases"
          "--eases-sleep"
        ]
        && !(lib.elem "--eases-carry" staleMacArguments)
        && warnedOf (withoutAs (easing // { easesCarry = false; })) == [ ]
        &&
          warnedOf (withoutAs {
            easesCarry = true;
          }) == [ ]
      );

  # A machine may name the mycelium its nodes start as, apart from the
  # one everything that asks them is built from. The node's start, on
  # Linux and a Mac, then names that build and not core's; what the
  # switch reads of a node's source is read there, so a source lacking
  # the guard is not told to carry, and one that names no mark of the
  # person's being here is handed none, though core's own has both; and
  # the command the account is given stays core's. A machine that names
  # none starts its nodes as core's build. The named build is a
  # stand-in never built, since a start is only read as text. The two
  # readers and the taints' file are read there too: a machine that
  # says all three is told each by core's source and none by a named
  # one that has no flag of theirs.
  mycelium-a-node-may-be-named =
    let
      named = pkgs.writeShellScriptBin "mycelium" "";
      from =
        source:
        source
        // {
          packages = lib.mapAttrs (_: _: { default = named; }) self.lib.mycelium.packages;
        };
      # A build as a start names it: its store path as a word of its own.
      word = build: " ${builtins.unsafeDiscardStringContext (toString build)} ";
      # What a source must name the flag of for its node to be told it.
      read = {
        recallsWith = [ "${builtins.storeDir}/a-reader" ];
        entriesWith = [ "${builtins.storeDir}/a-reader" ];
        viasTaints = "/a/taints";
      };
      flags = [
        "--recalls-with"
        "--entries-with"
        "--vias-taints"
      ];
      toldBy = start: flag: lib.hasInfix " ${flag} " start;
      coresStart = toString (linux (easing // read)).systemd.user.services.mycelium.Service.ExecStart;
      apart = linux (easing // read // { nodeFrom = from (standIn "without"); });
      apartStart = toString apart.systemd.user.services.mycelium.Service.ExecStart;
      macApart =
        (mac (links // { nodeFrom = from self.lib.mycelium; }))
        .launchd.agents.mycelium.config.ProgramArguments;
    in
    holds "mycelium-a-node-may-be-named"
      "A machine that names the mycelium its nodes start as has a node start as another build, has the switch read another source to choose a node's words, or is given that build as its command; or a machine that names none no longer starts its nodes as core's build."
      (
        lib.hasInfix (word keyedFor) linuxNode
        && lib.hasInfix (word named) apartStart
        && !(lib.hasInfix (word keyedFor) apartStart)
        && lib.head (nodesOwn macApart) == lib.getExe named
        && lib.elem keyedFor apart.home.packages
        && !(lib.elem named apart.home.packages)
        && carriesIn easingLinux
        && !(carriesIn apart)
        && lib.hasInfix " --here-mark " carryingNode
        && !(lib.hasInfix " --here-mark " apartStart)
        && lib.all (toldBy coresStart) flags
        && !(lib.any (toldBy apartStart) flags)
        && lib.length (warnedOf apart) == 1
        && lib.hasInfix "(stand-in-without)" (lib.concatStrings (warnedOf apart))
      );

  # A machine in a realm reads each minute how evenly the home realm's
  # machines carry its work, on Linux in the agents' slice, on a Mac as an
  # agent; only the home realm is read, and a machine in none reads nothing.
  mycelium-watches-its-balance =
    holds "mycelium-watches-its-balance"
      "A machine in a realm doesn't read its home realm's balance each minute, reads it outside the agents' slice on Linux, reads a further realm's, or one in no realm reads one."
      (
        let
          linuxBalance = bothLinux.mycelium-balance.Service;
          macBalance = (mac both).launchd.agents.mycelium-balance;
        in
        lib.hasSuffix "/bin/mycelium --realm home balance --follow" (toString linuxBalance.ExecStart)
        && linuxBalance.Slice == "agents.slice"
        && macBalance.enable
        &&
          lib.drop 1 macBalance.config.ProgramArguments == [
            "--realm"
            "home"
            "balance"
            "--follow"
          ]
        && !(bothLinux ? mycelium-other-balance)
        && !(apart.systemd.user.services ? mycelium-balance)
      );

  # A machine in a realm counts each minute its home realm's health, for
  # its node to serve as one record every surface reads, on Linux in the
  # agents' slice, on a Mac as an agent; only the home realm is counted,
  # and a machine in none counts nothing.
  mycelium-counts-its-vita =
    holds "mycelium-counts-its-vita"
      "A machine in a realm doesn't count its home realm's health each minute, counts it outside the agents' slice on Linux, counts a further realm's, or one in no realm counts one."
      (
        let
          linuxVita = bothLinux.mycelium-vita.Service;
          macVita = (mac both).launchd.agents.mycelium-vita;
        in
        lib.hasSuffix "/bin/mycelium --realm home vita --follow" (toString linuxVita.ExecStart)
        && linuxVita.Slice == "agents.slice"
        && linuxVita.Restart == "always"
        && macVita.enable
        &&
          lib.drop 1 macVita.config.ProgramArguments == [
            "--realm"
            "home"
            "vita"
            "--follow"
          ]
        && !(bothLinux ? mycelium-other-vita)
        && !(apart.systemd.user.services ? mycelium-vita)
      );

  # A machine naming groups to tell says, each hour, what its home realm's
  # machines that cost money carried over it, from the name it gives, in
  # the agents' slice; one naming none, or in no realm, has no such unit
  # or timer, so nothing is told by default.
  mycelium-tells-what-paid-machines-carried =
    holds "mycelium-tells-what-paid-machines-carried"
      "A machine naming groups to tell doesn't tell them each hour, from the name it gives, what its home realm's paid machines carried, tells them outside the agents' slice, or one naming none or in no realm has a unit or a timer that tells."
      (
        let
          service = telling.systemd.user.services.tells-paid-machines.Service;
          timer = telling.systemd.user.timers.tells-paid-machines;
          # Whether `home` is refused for naming groups nothing can tell.
          refused =
            home: lib.any (one: !one.assertion && lib.hasInfix "tellsPaid" one.message) home.assertions;
          named = {
            tellsPaid = [ "peer.kelp01" ];
          };
          words = lib.splitString " " tellingStart;
        in
        lib.hasSuffix "/bin/mycelium-tells-paid" (lib.head words)
        && lib.hasSuffix "/bin/mycelium" (lib.elemAt words 1)
        &&
          lib.drop 2 words == [
            "home"
            "FLEET"
            "peer.kelp01"
            "quest.reef"
          ]
        && service.Type == "oneshot"
        && service.Slice == "agents.slice"
        && service.TimeoutStartSec == "1min"
        && timer.Timer.OnCalendar == "hourly"
        && !(timer.Timer ? Persistent)
        && timer.Install.WantedBy == [ "timers.target" ]
        # No unit of the agents' slice named as a realm's node is.
        && !(telling.systemd.user.services ? mycelium-tells-paid)
        && !(bothLinux ? tells-paid-machines)
        && !(bothOn.systemd.user.timers ? tells-paid-machines)
        # The same machine tells the same groups, the same way, when more
        # of them were up than the work needed.
        && (
          let
            unneeded = lib.splitString " " tellingUnneeded;
            its = telling.systemd.user.services.tells-unneeded-machines.Service;
          in
          lib.hasSuffix "/bin/mycelium-tells-unneeded" (lib.head unneeded)
          && lib.elemAt unneeded 1 == lib.elemAt words 1
          && lib.hasSuffix "/bin/notify-send" (lib.elemAt unneeded 2)
          && lib.drop 3 unneeded == lib.drop 2 words
          && its.Type == "oneshot"
          && its.Slice == "agents.slice"
          && its.TimeoutStartSec == "1min"
        )
        && telling.systemd.user.timers.tells-unneeded-machines.Timer.OnCalendar == "hourly"
        && !(telling.systemd.user.timers.tells-unneeded-machines.Timer ? Persistent)
        && telling.systemd.user.timers.tells-unneeded-machines.Install.WantedBy == [ "timers.target" ]
        && !(bothLinux ? tells-unneeded-machines)
        && !(bothOn.systemd.user.timers ? tells-unneeded-machines)
        && !((linux named).systemd.user.services ? tells-unneeded-machines)
        && !refused telling
        && !refused bothOn
        && !((linux named).systemd.user.services ? tells-paid-machines)
        && refused (linux named)
        && refused (mac (both // named))
      );

  # The same machine tells the same groups each hour's moves, by a unit
  # of its own beside the first, given the same words; one naming no
  # group, or in no realm, has no such unit or timer.
  mycelium-tells-the-hours-moves =
    holds "mycelium-tells-the-hours-moves"
      "A machine naming groups to tell doesn't tell them each hour's moves by a unit of its own given the words its first is, tells them outside the agents' slice, or one naming none or in no realm has a unit or a timer that tells."
      (
        let
          service = telling.systemd.user.services.tells-moved-sessions.Service;
          timer = telling.systemd.user.timers.tells-moved-sessions;
          words = lib.splitString " " tellingMoved;
        in
        lib.hasSuffix "/bin/mycelium-tells-moved" (lib.head words)
        && lib.tail words == lib.tail (lib.splitString " " tellingStart)
        && service.Type == "oneshot"
        && service.Slice == "agents.slice"
        && service.TimeoutStartSec == "1min"
        && timer.Timer.OnCalendar == "hourly"
        && !(timer.Timer ? Persistent)
        && timer.Install.WantedBy == [ "timers.target" ]
        && !(bothLinux ? tells-moved-sessions)
        && !(bothOn.systemd.user.timers ? tells-moved-sessions)
        && !((linux { tellsPaid = [ "peer.kelp01" ]; }).systemd.user.services ? tells-moved-sessions)
      );

  # A machine that asks providers asks each, five minutes before each
  # hour and only on its charger, which machines it rents, and tells the
  # groups it names of one on no list, in the agents' slice; it asks with
  # no group named too, since what it finds is kept for the balance to
  # say, and one that asks no provider, or is in no realm, has no such
  # unit or timer.
  mycelium-asks-its-providers-what-they-rent =
    holds "mycelium-asks-its-providers-what-they-rent"
      "A machine that asks providers doesn't ask each of them, five minutes before each hour, on its charger alone and in the agents' slice, which machines it rents, doesn't hand its unit the realm, the sender, each group and, after `--`, each program, doesn't ask where it names no group, or one that asks no provider or is in no realm has a unit or a timer that asks."
      (
        let
          unit = asking.systemd.user.services.tells-unlisted-machines;
          timer = asking.systemd.user.timers.tells-unlisted-machines;
          words = lib.splitString " " askingUnlisted;
          ungrouped = linux (both // { providers = [ "/bin/cell" ]; });
          unrealmed = linux { providers = [ "/bin/cell" ]; };
        in
        lib.hasSuffix "/bin/mycelium-tells-unlisted" (lib.head words)
        && lib.hasSuffix "/bin/mycelium" (lib.elemAt words 1)
        &&
          lib.drop 2 words == [
            "home"
            "FLEET"
            "peer.kelp01"
            "quest.reef"
            "--"
            "/bin/cell"
            "/bin/tank"
          ]
        && unit.Unit.ConditionACPower
        && unit.Service.Type == "oneshot"
        && unit.Service.Slice == "agents.slice"
        && unit.Service.TimeoutStartSec == "2min"
        && timer.Timer.OnCalendar == "*:55"
        && !(timer.Timer ? Persistent)
        && timer.Install.WantedBy == [ "timers.target" ]
        &&
          lib.drop 2 (
            lib.splitString " " (
              toString ungrouped.systemd.user.services.tells-unlisted-machines.Service.ExecStart
            )
          ) == [
            "home"
            "BALANCE"
            "--"
            "/bin/cell"
          ]
        && !(telling.systemd.user.services ? tells-unlisted-machines)
        && !(telling.systemd.user.timers ? tells-unlisted-machines)
        && !(unrealmed.systemd.user.services ? tells-unlisted-machines)
      );

  # The pack loop's option went with the loop. A machine still naming
  # it, on or off, is told that and why, where the module system alone
  # would say only that no such option is, and one that never named it
  # is told nothing.
  mycelium-says-the-pack-loop-went =
    holds "mycelium-says-the-pack-loop-went"
      "A machine still naming the pack loop's option isn't told that the loop went, or one that never named it is."
      (
        let
          told =
            home:
            lib.any (
              one:
              !one.assertion
              && lib.hasInfix "jitsusama.mycelium.packs" one.message
              && lib.hasInfix "runs no pack loop now" one.message
            ) home.assertions;
        in
        told (linux (both // { packs = true; }))
        && told (linux (both // { packs = false; }))
        && told (mac (both // { packs = true; }))
        && !told bothOn
      );

  # Only a machine told a reader hands its home realm's node one, as the
  # one JSON list the node reads a command from. A machine told none
  # hands none, so its node answers each search of what sessions wrote as
  # unread, and a further realm's node is handed none either way; pi's
  # module tells a Linux workstation its own (../pi/recall-reader). A
  # reader named by no path is refused, as is a list of no words or a
  # word a unit or a shell would read as more than a word, and a node
  # built from a source that names no such flag isn't told, with the
  # switch warning of it. A word that names a path outside the store,
  # the system a switch built and the accounts' packages as the system
  # lays them, whole or after an `=`, or one that climbs out of any, is
  # warned of by name and handed all the same. It
  # proves what the node is handed, not that the reader runs or what it
  # reads.
  mycelium-recalls-only-where-told =
    holds "mycelium-recalls-only-where-told"
      "A machine told a reader of what its sessions wrote doesn't hand its home realm's node the reader's words as one JSON list, on Linux or on a Mac, a further realm's node is handed one, a machine told none hands one, a reader named by no absolute path isn't refused, a list of no words or a word a unit would rewrite is taken, a node built from a source that names no such flag is told all the same or the switch doesn't warn, a reader's path outside the store, the system a switch built and the accounts' packages as the system lays them goes unwarned or one inside any is warned of, or the locked mycelium names no such flag."
      (
        let
          reader = [
            "${builtins.storeDir}/a-node/bin/reader"
            "--a-word=said"
            "--a-file=${builtins.storeDir}/a-harness/a-file"
            "/run/current-system/sw/a-harness/pi-recall.ts"
            "/etc/profiles/per-user/someone/share/mycelium/readers/recalls"
          ];
          # A reader with words that name a path a session might write,
          # between words that name none.
          strays = [
            "/home/tern/harness/pi-recall.ts"
            "/run/current-system/../../home/tern/reader"
            "/etc/profiles/per-user/../../../home/tern/reader"
            "/etc/profiles/a-reader"
            "${builtins.storeDir}-beside/reader"
            "--a-file=/home/tern/a-file"
            "${builtins.storeDir}/a-harness/.."
          ];
          straying = linux (links // { recallsWith = reader ++ strays ++ [ "a/word" ]; });
          strayed =
            "recallsWith names "
            + lib.concatStringsSep ", " strays
            + ", outside ${builtins.storeDir} and /run/current-system.";
          told = {
            recallsWith = reader;
          };
          words = builtins.toJSON reader;
          recalling = linux (both // told);
          units = recalling.systemd.user.services;
          hands = lib.hasInfix "--recalls-with";
          refused =
            home:
            lib.any (
              one: !one.assertion && lib.hasInfix "jitsusama.mycelium.recallsWith " one.message
            ) home.assertions;
          warned = home: lib.filter (lib.hasInfix "recallsWith") home.warnings;
          # The home realm's node told `said`, forced whole so words the
          # option's type refuses fail here.
          nodeTold =
            said:
            let
              line =
                toString
                  (linux (links // { recallsWith = said; })).systemd.user.services.mycelium.Service.ExecStart;
            in
            builtins.deepSeq line line;
          # A node built from a source that names no such flag.
          without = withoutAs (links // told);
          macWords = (mac (both // told)).launchd.agents.mycelium.config.ProgramArguments;
          at = lib.lists.findFirstIndex (word: word == "--recalls-with") null macWords;
        in
        lib.hasInfix " --recalls-with ${lib.escapeShellArg words} " (
          toString units.mycelium.Service.ExecStart
        )
        && !(hands (toString units.mycelium-other.Service.ExecStart))
        && !refused recalling
        && warned recalling == [ ]
        && at != null
        && lib.elemAt macWords (at + 1) == words
        # pi tells a Linux workstation in a realm its own reader
        # (../pi/recall-reader), so one told none is one that says so.
        && !(hands (nodeTold null))
        && !(hands otherNode)
        && !(lib.elem "--recalls-with" macNode)
        && !refused (linux links)
        && refused (
          linux (
            links
            // {
              recallsWith = [
                "reader"
                "/a/file"
              ];
            }
          )
        )
        && lib.all (wrong: !(builtins.tryEval (nodeTold wrong)).success) [
          [ ]
          [ "/bin/a reader" ]
          [
            "/bin/reader"
            "%h/file"
          ]
          [
            "/bin/reader"
            "$HOME/file"
          ]
          [
            "/bin/reader"
            "a\"word"
          ]
          [
            "/bin/reader"
            "a\\word"
          ]
          "/bin/reader"
        ]
        && !(hands (toString without.systemd.user.services.mycelium.Service.ExecStart))
        && map (lib.hasInfix "(stand-in-without)") (warned without) == [ true ]
        && warned (withoutAs links) == [ ]
        && map (lib.hasInfix strayed) (warned straying) == [ true ]
        && hands (toString straying.systemd.user.services.mycelium.Service.ExecStart)
        && !refused straying
        && lib.any (line: builtins.match "[[:space:]]*recalls_with: Option<Words>,.*" line != null) (
          lockedLines "main.rs"
        )
      );

  # Only a machine told a reader of a session's entries hands its home
  # realm's node one, as the one JSON list the node reads a command
  # from, so the node says a session's entries to the portal that asks
  # (../portal). A machine told none hands none, so its node refuses
  # each such ask, and a further realm's node is handed none either
  # way; no module of core tells a machine one. The node told is built
  # from a stand-in whose source names the flag
  # (tests/stale-mycelium/reads-entries), so what is handed is held
  # whatever the lock's mycelium names; a node built from the locked
  # mycelium is handed the reader too, by the read of its main.rs
  # that home.nix itself makes (node-readers/told.nix), and that
  # main.rs names the flag's item as a list of words,
  # `entries_with: Option<Words>,`, which home.nix's read does not
  # hold; so a lock whose mycelium renamed, dropped or retyped the
  # flag fails here and not as a machine whose node is told nothing
  # with a warning. A
  # reader named by no path is refused, as is a list of no words, and
  # a node built from a source that names no such flag isn't told,
  # with the switch warning of it. A word that names a path outside
  # the store is warned of by name and handed all the same. What a
  # reader's words may be is
  # node-readers/told.nix's, shared with a search's reader, and held word by
  # word by mycelium-recalls-only-where-told. It proves what the node
  # is handed, not that the reader runs or what it says.
  mycelium-says-entries-only-where-told =
    holds "mycelium-says-entries-only-where-told"
      "A machine told a reader of a session's entries doesn't hand its home realm's node the reader's words as one JSON list, on Linux or on a Mac, hands them as a search's reader, a further realm's node is handed one, a machine told none hands one, a reader named by no absolute path isn't refused, a list of no words is taken, a node built from a source that names no such flag is told all the same or the switch doesn't warn of it, a reader's path outside the store goes unwarned, or a node built from the locked mycelium isn't handed the reader it is told, or the locked mycelium's src/main.rs no longer names the flag's item as entries_with: Option<Words>."
      (
        let
          reader = [
            "${builtins.storeDir}/a-node/bin/node"
            "--a-word=said"
            "${builtins.storeDir}/a-harness/scripts/pi-record.ts"
          ];
          stray = "/home/tern/harness/pi-record.ts";
          told = {
            entriesWith = reader;
          };
          words = builtins.toJSON reader;
          # An account whose node is built from a source that names
          # the flag, on either system.
          reading =
            bare: role: settings:
            account (machineFrom bare role (standIn "reads-entries") settings);
          onLinux = reading bareNixos self.nixosModules.workstation;
          start = home: toString home.systemd.user.services.mycelium.Service.ExecStart;
          hands = lib.hasInfix "--entries-with";
          entering = onLinux (both // told);
          refused =
            home:
            lib.any (
              one: !one.assertion && lib.hasInfix "jitsusama.mycelium.entriesWith " one.message
            ) home.assertions;
          warned = home: lib.filter (lib.hasInfix "entriesWith") home.warnings;
          macWords =
            (reading bareDarwin self.darwinModules.workstation (both // told))
            .launchd.agents.mycelium.config.ProgramArguments;
          at = lib.lists.findFirstIndex (word: word == "--entries-with") null macWords;
          # A node built from a source that names no such flag.
          without = withoutAs (links // told);
          # A node built from the locked mycelium, told the reader.
          locked = linux (links // told);
          straying = onLinux (links // { entriesWith = reader ++ [ stray ]; });
          # The node told `said`, forced whole so words the option's
          # type refuses fail here.
          nodeTold =
            said:
            let
              line = start (onLinux (links // { entriesWith = said; }));
            in
            builtins.deepSeq line line;
        in
        lib.hasInfix " --entries-with ${lib.escapeShellArg words} " (start entering)
        && !(lib.hasInfix "--recalls-with" (start entering))
        && !(hands (toString entering.systemd.user.services.mycelium-other.Service.ExecStart))
        && !refused entering
        && warned entering == [ ]
        && at != null
        && lib.elemAt macWords (at + 1) == words
        && !(hands (nodeTold null))
        && !(hands (start (linux links)))
        && refused (
          onLinux (
            links
            // {
              entriesWith = [
                "reader"
                "/a/file"
              ];
            }
          )
        )
        && !(builtins.tryEval (nodeTold [ ])).success
        && !(hands (start without))
        && map (lib.hasInfix "(stand-in-without)") (warned without) == [ true ]
        && map (lib.hasInfix "refuses each ask for a session's entries") (warned without) == [ true ]
        && warned (withoutAs links) == [ ]
        &&
          map (lib.hasInfix "entriesWith names ${stray}, outside ${builtins.storeDir} ") (warned straying)
          == [ true ]
        && hands (start straying)
        && !refused straying
        && lib.hasInfix " --entries-with ${lib.escapeShellArg words} " (start locked)
        && lib.any (line: builtins.match "[[:space:]]*entries_with: Option<Words>,.*" line != null) (
          lockedLines "main.rs"
        )
      );

  # A lending machine told tokens to feed hands its home realm's node a
  # store file of them beside its lend, and one feeding none hands no
  # such file; a machine told a command for the secrets other machines'
  # sessions ask hands its home realm's node the command's words as one
  # JSON list, and one told none hands none. A further realm's node is
  # handed neither. A command for secrets named by no absolute path is
  # refused, as is a list of no words or a word a unit would rewrite, and
  # a token's command of no words. It proves what the node is handed, not
  # what the commands mint or answer.
  mycelium-feeds-and-asks-where-told =
    holds "mycelium-feeds-and-asks-where-told"
      "A lending machine told tokens to feed doesn't hand its home realm's node a store file of them after --feeds, one feeding none hands one, a machine told a command for secrets doesn't hand its home realm's node its words as one JSON list after --secret-asks-with, one told none hands one, a further realm's node is handed either, a command for secrets named by no absolute path isn't refused, or a list of no words, a word a unit would rewrite or a token's command of no words is taken."
      (
        let
          asker = [
            "${builtins.storeDir}/a-node/bin/node"
            "${builtins.storeDir}/a-harness/scripts/pi-machine-ask.ts"
            "file"
          ];
          feeds = {
            forge.command = [
              "${builtins.storeDir}/a-mint/bin/mint"
              "token"
            ];
            gateway = {
              command = [
                "${builtins.storeDir}/a-dev/bin/dev"
                "tokens"
              ];
              every_s = 1800;
            };
          };
          told = both // {
            lend = lending // {
              inherit feeds;
            };
            secretAsksWith = asker;
          };
          units = (linux told).systemd.user.services;
          words = node: lib.splitString " " (toString node.Service.ExecStart);
          after =
            flag: node:
            let
              said = words node;
              at = lib.lists.findFirstIndex (word: word == flag) null said;
            in
            if at == null || at + 1 >= lib.length said then null else lib.elemAt said (at + 1);
          fed = after "--feeds" units.mycelium;
          hands = flag: node: lib.elem flag (words node);
          refused =
            home:
            lib.any (
              one: !one.assertion && lib.hasInfix "jitsusama.mycelium.secretAsksWith " one.message
            ) home.assertions;
          # The home realm's node told `said` for secrets, forced whole so
          # words the option's type refuses fail here.
          asksTold =
            said:
            let
              line =
                toString
                  (linux (links // { secretAsksWith = said; })).systemd.user.services.mycelium.Service.ExecStart;
            in
            builtins.deepSeq line line;
          feedsTold =
            said:
            let
              line =
                toString
                  (linux (
                    both
                    // {
                      lend = lending // {
                        feeds = said;
                      };
                    }
                  )).systemd.user.services.mycelium.Service.ExecStart;
            in
            builtins.deepSeq line line;
          lendingAlone = (linux (both // { lend = lending; })).systemd.user.services;
        in
        fed != null
        && lib.hasPrefix "${builtins.storeDir}/" fed
        && lib.hasSuffix "-mycelium-feeds.json" fed
        && hands "--lend" units.mycelium
        && lib.hasInfix " --secret-asks-with ${lib.escapeShellArg (builtins.toJSON asker)} " (
          toString units.mycelium.Service.ExecStart
        )
        && !(hands "--feeds" units.mycelium-other)
        && !(hands "--secret-asks-with" units.mycelium-other)
        && hands "--lend" lendingAlone.mycelium
        && !(hands "--feeds" lendingAlone.mycelium)
        && !(hands "--secret-asks-with" lendingAlone.mycelium)
        && !refused (linux told)
        && refused (
          linux (
            links
            // {
              secretAsksWith = [
                "node"
                "/a/file"
              ];
            }
          )
        )
        && lib.all (wrong: !(builtins.tryEval (asksTold wrong)).success) [
          [ ]
          [ "/bin/an asker" ]
          [
            "/bin/asker"
            "%h/file"
          ]
          [
            "/bin/asker"
            "a\"word"
          ]
        ]
        && !(builtins.tryEval (feedsTold {
          forge.command = [ ];
        })).success
      );

  # A machine's nodes say whether the person is at it only from a file
  # (here.nix): by default the one the harness keeps in its own state,
  # handed to the home realm's node and to each further realm's, since
  # the word is of the machine, on Linux and on a Mac. A machine that
  # names another file is handed that one, and one told to say none is
  # handed none; a node built from a source without the flag is handed
  # none, and the switch warns only where the machine named a file. A
  # name that is no whole path of plain words is refused, one a unit
  # would rewrite among them. It proves what a node is handed, not who
  # writes the file nor what a node reads of it.
  mycelium-says-here-by-the-harness-s-file =
    holds "mycelium-says-here-by-the-harness-s-file"
      "A machine doesn't hand each of its nodes --here-mark with the harness's own file, or with the file it names in its place; or one told to say none, or a node built from a source without the flag, is handed one; or a name that is no whole path of plain words is taken."
      (
        let
          hands = lib.hasInfix " --here-mark ";
          file = "/a/state/here";
          # Whether a node's words hand it `file`, wherever among them.
          handedThe = file: words: lib.hasInfix " --here-mark ${file} " " ${words} ";
          handed = handedThe file;
          # The harness's file, as a Linux account's node is told it.
          atHome = "/home/someone/.local/state/pi/agentic-harness.pi/away-workflow/here-mark";
          macWords = home: agent: toString home.launchd.agents.${agent}.config.ProgramArguments;
          start = home: unit: toString home.systemd.user.services.${unit}.Service.ExecStart;
          unsaid = linux (both // { hereMark = null; });
          named = both // {
            hereMark = file;
          };
          namedOn = linux named;
          namedMac =
            toString
              (mac (links // { hereMark = file; })).launchd.agents.mycelium.config.ProgramArguments;
          without = withoutAs named;
          warned = home: lib.filter (lib.hasInfix "hereMark") home.warnings;
          # Whether a machine naming `name` is refused as its node's
          # words are read.
          refused =
            name: !(builtins.tryEval (start (linux (both // { hereMark = name; })) "mycelium")).success;
        in
        handed (start namedOn "mycelium")
        && handed (start namedOn "mycelium-other")
        && handed namedMac
        && warned namedOn == [ ]
        && handedThe atHome (start bothOn "mycelium")
        && handedThe atHome otherNode
        && handedThe (hereOf (mac links)) (toString macNode)
        && handedThe (hereOf (mac both)) (macWords (mac both) "mycelium-other")
        && !(hands (macWords (mac (both // { hereMark = null; })) "mycelium"))
        && !(hands (macWords (mac (both // { hereMark = null; })) "mycelium-other"))
        && !(hands (start unsaid "mycelium"))
        && !(hands (start unsaid "mycelium-other"))
        && !(hands (start without "mycelium"))
        && !(hands (start (withoutAs both) "mycelium"))
        && map (lib.hasInfix "(stand-in-without)") (warned without) == [ true ]
        && warned (withoutAs both) == [ ]
        && lib.elem "    here_mark: Option<PathBuf>," (lockedLines "main.rs")
        && lib.all refused [
          "%t/here"
          "/a/%t/here"
          "a/state/here"
          "/a state/here"
          ""
        ]
      );

  # A machine whose account declares the desktop's shell tells each of
  # its nodes to begin no session again after a boot (home.nix's
  # `bootBeginsNone`), since that shell brings its person's sessions back
  # itself: the home realm's unit and each further realm's say
  # MYCELIUM_BOOT_BEGINS_NONE=1 in their environment, and no node's words
  # hold the flag, which a build from before it would end on. A Mac
  # whose account runs the sessions-come-back agent says the same in
  # each node's agent, since that agent starts again each pi session it
  # kept from before a boot: the Mac here is in the workstation role,
  # which loads it enabled, and the case reads that it does, so a role
  # that drops the agent fails here and the case is written again. A
  # Mac whose account turns that agent off names the variable nowhere,
  # so the default is tied to the agent and not to the system, and one
  # told the word there says it all the same. A Linux machine
  # without the shell names the variable nowhere, so its node brings
  # its sessions back; one that sets the option either way is taken at
  # its word, on Linux and on a Mac. The locked
  # mycelium's main.rs names that variable as the one a node's unit says
  # the word in, by the one line that sets it, so a lock whose mycelium
  # renamed it fails here and not as a node that begins sessions beside
  # the shell. It proves what a unit says and that the locked source
  # names it, not what a node told so does after a boot, which is
  # mycelium's own.
  mycelium-begins-none-after-a-boot-beside-the-shell =
    holds "mycelium-begins-none-after-a-boot-beside-the-shell"
      "A machine whose account declares the desktop's shell doesn't tell each of its nodes MYCELIUM_BOOT_BEGINS_NONE=1 in its unit's environment; or a Mac whose account runs the sessions-come-back agent doesn't tell each of its nodes the same, or the workstation role no longer loads that agent enabled, or a Mac whose account turns the agent off names the variable unasked; or a Linux machine without the shell names the variable unasked; or a machine's own word either way isn't taken; or a node's words hold --boot-begins-none; or the locked mycelium's src/main/unit_said.rs no longer sets BOOT_BEGINS_NONE_SAID to that name, so a node would read past what its unit says."
      (
        let
          word = "MYCELIUM_BOOT_BEGINS_NONE";
          # A workstation that takes the graphical role too, whose
          # account so declares the shell.
          desktop =
            settings:
            account (bareNixos [
              self.nixosModules.workstation
              self.nixosModules.graphical
              { home-manager.users.someone.jitsusama.mycelium = settings; }
            ]);
          unit = home: name: home.systemd.user.services.${name}.Service;
          # What a unit's environment says of the variable, each line
          # that names it, so one said as another word is no silence.
          named = home: name: lib.filter (lib.hasPrefix "${word}=") (unit home name).Environment;
          says = home: name: named home name == [ "${word}=1" ];
          silent = home: name: named home name == [ ];
          agent = home: name: home.launchd.agents.${name}.config;
          macNamed = home: name: (agent home name).EnvironmentVariables.${word} or null;
          flagged = lib.hasInfix "--boot-begins-none";
          nodes = [
            "mycelium"
            "mycelium-other"
          ];
          # Each machine once: with the shell, with it and told not to,
          # without it and told to, a Mac left alone and told not to,
          # and a Mac whose account turns the agent off, left alone
          # and told to.
          shelled = desktop both;
          shelledUnset = desktop (both // { bootBeginsNone = false; });
          plainSet = linux (both // { bootBeginsNone = true; });
          macPlain = mac both;
          macUnset = mac (both // { bootBeginsNone = false; });
          agentOff =
            settings:
            account (bareDarwin [
              self.darwinModules.workstation
              {
                home-manager.users.someone = {
                  jitsusama.mycelium = settings;
                  launchd.agents.sessions-come-back.enable = lib.mkForce false;
                };
              }
            ]);
          macOff = agentOff both;
          macOffSet = agentOff (both // { bootBeginsNone = true; });
        in
        lib.all (
          name:
          says shelled name
          && silent bothOn name
          && says plainSet name
          && silent shelledUnset name
          && macNamed macPlain name == "1"
          && macNamed macUnset name == null
          && macNamed macOff name == null
          && macNamed macOffSet name == "1"
          && !(flagged (toString (unit shelled name).ExecStart))
          && !(flagged (toString (unit plainSet name).ExecStart))
          && !(flagged (toString (agent macPlain name).ProgramArguments))
        ) nodes
        && (macPlain.launchd.agents.sessions-come-back.enable or false)
        && !macOff.launchd.agents.sessions-come-back.enable
        && lib.elem "const BOOT_BEGINS_NONE_SAID: &str = \"${word}\";" (lockedLines "main/unit_said.rs")
      );

  # A machine that says where its sessions' harness keeps its work
  # (harness-state.nix's `harnessState`) tells each of its nodes so, the home
  # realm's and each further realm's, as MYCELIUM_HARNESS_STATE in its
  # environment with the folder as it was written, once, on Linux and
  # on a Mac. One that says none names the variable nowhere, so its
  # nodes read their own account's state home as before the word, and
  # what else its units' environments say is what the machine that
  # says one says there too. A folder that is no whole path of plain
  # words is refused: one that doesn't begin at the root, is the root
  # alone, ends as a folder does, holds a part that is a dot or two,
  # or holds a space, a tab, a line's
  # end, a quote, a backslash or a percent sign, which systemd would
  # read as more than one word or as a specifier of its own. A node
  # built from a source that doesn't name the word is told all the
  # same, since it reads past a variable it doesn't know, and the
  # switch warns, shown by a stand-in with no such file; the locked
  # source names it. It proves what a unit says and that the locked
  # source holds the word's line, not what a node judges by it, which
  # is mycelium's own.
  mycelium-tells-each-node-where-the-harness-keeps-its-work =
    holds "mycelium-tells-each-node-where-the-harness-keeps-its-work"
      "A machine saying where its sessions' harness keeps its work doesn't tell each of its nodes that folder as MYCELIUM_HARNESS_STATE, once and as written; or one saying none names the variable, or says something else in a unit's environment than it did; or a folder that is no whole path, or holds a space, a quote, a backslash or a percent sign, is taken; or a node built from a source with no line naming the word isn't told it, or the switch doesn't warn of it once; or the locked mycelium doesn't name the word"
      (
        let
          word = "MYCELIUM_HARNESS_STATE";
          folder = "/a/state/a-harness";
          saying = said: both // { harnessState = said; };
          said = home: name: home.systemd.user.services.${name}.Service.Environment;
          named = home: name: lib.filter (lib.hasPrefix "${word}=") (said home name);
          macSaid = home: name: home.launchd.agents.${name}.config.EnvironmentVariables;
          nodes = [
            "mycelium"
            "mycelium-other"
          ];
          told = linux (saying folder);
          toldMac = mac (saying folder);
          untoldMac = mac both;
          # An account whose node is built from a source that holds no
          # src/place/harness.rs, so no line of it names the word.
          wordless =
            settings:
            account (machineFrom bareNixos self.nixosModules.workstation (standIn "flagless") settings);
          unread = wordless (saying folder);
          warns = home: lib.filter (lib.hasInfix "harnessState") home.warnings;
          taken =
            path: (builtins.tryEval (builtins.deepSeq (said (linux (saying path)) "mycelium") true)).success;
        in
        lib.all (
          name:
          named told name == [ "${word}=${folder}" ]
          && named bothOn name == [ ]
          && lib.subtractLists (named told name) (said told name) == said bothOn name
          && (macSaid toldMac name).${word} == folder
          && !((macSaid untoldMac name) ? ${word})
          && removeAttrs (macSaid toldMac name) [ word ] == macSaid untoldMac name
        ) nodes
        && warns told == [ ]
        && named unread "mycelium" == [ "${word}=${folder}" ]
        && map (lib.hasInfix "(stand-in-flagless)") (warns unread) == [ true ]
        && warns (wordless both) == [ ]
        && lib.elem "pub const HARNESS_STATE: &str = \"${word}\";" (lockedLines "place/harness.rs")
        && lib.all taken [
          folder
          "/home/some.one/.local/state/pi/a-harness.pi"
          "/var/lib/a_harness+2/state@1"
          "/srv/a=b:c,d/..e"
        ]
        && !(lib.any taken [
          "/"
          "/a/state/"
          "/a//state"
          "/."
          "/a/../state"
          "/a/state/."
          "/a/sta\tte"
          "/a/state\n"
          "a/state"
          "~/state"
          "%S/a-harness"
          "/a/%h/state"
          "/a folder/state"
          "/a/\"state\""
          "/a/'state'"
          "/a/state\\"
          ""
        ])
      );

  # The home realm's node reads taints only from a file a machine names
  # (placement/taints.nix), so a line written there holds a machine out of
  # placement with no switch: it alone is handed the file, on Linux and
  # on a Mac, and no further realm's node is. A machine that names none
  # hands none, since a file in a folder others may write would keep
  # work off every machine; a node built from a source without the flag
  # is handed none and the switch warns, shown by a stand-in whose
  # main.rs names the flag only in a comment and by a longer name. A
  # name that is no whole path of plain words, or that ends as a folder
  # does, is refused. It proves what a node is handed, not what a node
  # reads of the file nor that its folder is fit; that the locked node
  # takes the flag is mycelium-node-takes-its-flags'.
  mycelium-hands-the-home-node-a-taints-file =
    holds "mycelium-hands-the-home-node-a-taints-file"
      "A machine naming a taints file doesn't hand it to its home realm's node alone; or one naming none, or a node built from a source without the flag, is handed one; or the switch doesn't warn of that source; or a name that is no whole path of plain words is taken; or the locked mycelium names no such flag."
      (
        let
          file = "/a/config/mycelium/taints";
          hands = lib.hasInfix " --vias-taints ";
          handed = words: lib.hasInfix " --vias-taints ${file} " " ${words} ";
          naming = name: both // { viasTaints = name; };
          # A node's words, by its unit on Linux and its agent on a Mac.
          byUnit = home: unit: toString home.systemd.user.services.${unit}.Service.ExecStart;
          byAgent = home: agent: toString home.launchd.agents.${agent}.config.ProgramArguments;
          told = linux (naming file);
          toldMac = mac (naming file);
          untoldMac = mac both;
          # An account whose node is built from a source with a main.rs
          # that has no line of code naming the flag.
          flagless =
            settings:
            account (machineFrom bareNixos self.nixosModules.workstation (standIn "flagless") settings);
          lacking = flagless (naming file);
          warns = home: lib.filter (lib.hasInfix "viasTaints") home.warnings;
          taken = name: (builtins.tryEval (byUnit (linux (naming name)) "mycelium")).success;
        in
        handed (byUnit told "mycelium")
        && handed (byAgent toldMac "mycelium")
        && !(hands (byUnit told "mycelium-other"))
        && !(hands (byAgent toldMac "mycelium-other"))
        && warns told == [ ]
        && !(hands (byUnit bothOn "mycelium"))
        && !(hands (byAgent untoldMac "mycelium"))
        && !(hands (byUnit lacking "mycelium"))
        && map (lib.hasInfix "(stand-in-flagless)") (warns lacking) == [ true ]
        && warns (flagless both) == [ ]
        && lib.elem "    vias_taints: Option<PathBuf>," (lockedLines "main.rs")
        && taken file
        && !(lib.any taken [
          "%h/taints"
          "/a/%t/taints"
          "a/taints"
          "/a folder/taints"
          "/a/folder/"
          "/a//taints"
          "/"
          ""
        ])
      );

  # A machine names the networks its home realm's node guards
  # (placement/guards.nix), and core names none: that node alone is
  # told each once as `--guards NAME`, in the order named and a network
  # named twice told once, on Linux and on a Mac, and no further
  # realm's node is. A machine that names none says the word nowhere,
  # never with an empty name after it. The node told is built from a
  # stand-in whose source names the word as mycelium's own is to
  # (tests/stale-mycelium/reads-entries), so what is told is held
  # whatever the lock's mycelium names; a node built from a source that
  # names it only in a comment and by a longer name isn't told, and the
  # switch warns once, naming the networks and the source. A node built
  # from the locked mycelium is told exactly where that source's
  # main.rs holds the line, and where it doesn't the switch warns or
  # is refused, one of the two, by what that source guards by itself:
  # the lock at 9239eae0 holds one network there by name and lacks
  # the word, by its main.rs searched for the field and for the
  # flag's name, so naming two others is refused, where the lock
  # before it was warned. What such a source guards by itself is
  # read here from its `const ALWAYS` line, the one line of code
  # that says so, by a looser eye than the module's on how the line
  # opens: named alone it is warned of by its name, and named
  # beside another the switch is refused by the other's name, so a
  # line the module stops reading fails here, as does a source
  # with two such lines or one that names nothing. That line is
  # asked for only while the lock lacks the word: a lock that takes
  # it is asked that the module alone lets two networks by with no
  # warning, whatever its source holds by itself. So the lock taking the
  # word changes what a machine's node hears and not whether this
  # passes; that the locked
  # node takes the word once told is mycelium-node-takes-its-flags'. A
  # machine that names the mycelium its nodes start as is judged by that
  # source and not core's. The warning says such a source guards one
  # network by itself and no other; where the source says which, by a
  # line of code and never a comment, naming that one alone is warned
  # and naming another is refused by its name; a source that holds none
  # by itself and lacks the word, or that can't be read, is refused,
  # since its node would guard nothing; and a machine in no realm,
  # which runs no node, is warned of that alone. A name that is no plain word throughout, or that opens with
  # a dash, is refused. Six machines are evaluated and no more: the
  # twice-named network, the machine naming none, the one in no realm,
  # the refused source and the refused names are asked of the module
  # alone, since each machine evaluated costs the check seconds. It
  # proves what a node is told, not what a node does for a network it
  # guards.
  mycelium-says-what-it-guards =
    holds "mycelium-says-what-it-guards"
      "A machine naming the networks its node guards doesn't tell its home realm's node alone each once as --guards NAME, in order, on Linux and on a Mac; or one naming none says the word; or a node built from a source without the word is told it or the switch doesn't warn that such a source guards one network alone; or a source that lacks the word isn't refused for each network it doesn't guard by itself, or is for one it does; or a machine in no realm isn't warned; or a node named apart is judged by core's source; or the locked node is told otherwise than its main.rs holds the line; or a locked source that lacks the word holds its own network in other than one line of code, or the module warns of that network or refuses another otherwise than that line names; or a name that is no plain word throughout is taken."
      (
        let
          naming = networks: both // { guards = networks; };
          # A node's words, by its unit on Linux and its agent on a Mac.
          byUnit = home: unit: toString home.systemd.user.services.${unit}.Service.ExecStart;
          byAgent = home: agent: toString home.launchd.agents.${agent}.config.ProgramArguments;
          # An account whose node is built from the stand-in `name`, on
          # either system.
          from =
            name: bare: role: settings:
            account (machineFrom bare role (standIn name) settings);
          two = [
            "moor"
            "a.net_2"
          ];
          told = from "reads-entries" bareNixos self.nixosModules.workstation (naming two);
          toldMac = from "reads-entries" bareDarwin self.darwinModules.workstation (naming two);
          lacking = from "flagless" bareNixos self.nixosModules.workstation (naming two);
          unheld = from "holds-no-network" bareNixos self.nixosModules.workstation (naming two);
          # Whether an account's switch is refused for the networks it
          # names.
          refused =
            home:
            lib.any (
              one: !one.assertion && lib.hasPrefix "jitsusama.mycelium.guards names" one.message
            ) home.assertions;
          locked = linux (naming two);
          lockedKnows = lib.elem "    guards: Vec<String>," (lockedLines "main.rs");
          # The lines of the locked source that hold a network it
          # guards by itself: each that says `const ALWAYS` and that
          # no `//` opens, however else it opens.
          alwaysLines = lib.filter (
            line: lib.hasInfix "const ALWAYS" line && !lib.hasPrefix "//" (lib.trim line)
          ) (lockedLines "guarded.rs");
          # The network each holds between its first quotes, as a
          # name and no longer a piece of a file in the store; a
          # line with no quoted word gives none, so it is counted
          # below and stops no evaluation.
          lockedAlways = lib.concatMap (
            line:
            let
              parts = lib.splitString "\"" line;
            in
            lib.optional (lib.length parts > 2) (builtins.unsafeDiscardStringContext (lib.elemAt parts 1))
          ) alwaysLines;
          ofLocked = aloneOf "here" self.lib.mycelium;
          # A machine whose nodes start as a source that parts from
          # core's on the word, whichever way core's lock stands.
          apart = linux (
            naming two // { nodeFrom = standIn (if lockedKnows then "flagless" else "reads-entries"); }
          );
          says = lib.hasInfix "--guards";
          # Whether `words` tell both networks, each once and in order,
          # and say the word no third time.
          toldTwo =
            words:
            lib.hasInfix " --guards moor --guards a.net_2 " " ${words} "
            && lib.length (lib.splitString "--guards" words) == 3;
          warns = home: lib.filter (lib.hasInfix "jitsusama.mycelium.guards") home.warnings;
          # What the module alone gives a machine in `realm`, or in none,
          # naming `networks`, whose node is built from the stand-in
          # `name`, with no machine evaluated around it.
          aloneOf =
            realm: mycelium: networks:
            import ./placement/guards.nix {
              inherit lib mycelium;
              config.jitsusama.mycelium = {
                inherit realm;
                guards = networks;
              };
            };
          aloneIn = realm: name: aloneOf realm (standIn name);
          alone = aloneIn "here";
          # What a switch is refused with, each refusal's words.
          refusals = given: map (one: one.message) (lib.filter (one: !one.assertion) given.assertions);
          taken = (alone "reads-entries" [ ]).options.guards.type.nestedTypes.elemType.check;
          # Whether the module refuses no switch of what it was given.
          allowed = given: lib.all (one: one.assertion) given.assertions;
        in
        toldTwo (byUnit told "mycelium")
        && toldTwo (byAgent toldMac "mycelium")
        && !(says (byUnit told "mycelium-other"))
        && !(says (byAgent toldMac "mycelium-other"))
        && warns told == [ ]
        &&
          (alone "reads-entries" (two ++ [ "moor" ])).args == [
            "--guards"
            "moor"
            "--guards"
            "a.net_2"
          ]
        && (alone "reads-entries" [ ]).args == [ ]
        && (alone "reads-entries" [ ]).warnings == [ ]
        && (alone "flagless" [ ]).warnings == [ ]
        && !(says (byUnit lacking "mycelium"))
        && map (lib.hasInfix "moor, a.net_2") (warns lacking) == [ true ]
        && map (lib.hasInfix "(stand-in-flagless)") (warns lacking) == [ true ]
        && map (lib.hasInfix "and no other") (warns lacking) == [ true ]
        && says (byUnit locked "mycelium") == lockedKnows
        && (
          if lockedKnows then
            warns locked == [ ] && !(refused locked)
          else
            (warns locked == [ ]) == refused locked
        )
        && (
          if lockedKnows then
            allowed (ofLocked two) && (ofLocked two).warnings == [ ]
          else
            lib.length alwaysLines == 1
            && lib.length lockedAlways == 1
            && allowed (ofLocked lockedAlways)
            &&
              map (lib.hasInfix "guards ${lib.head lockedAlways} by itself") (ofLocked lockedAlways).warnings
              == [ true ]
            &&
              map (lib.hasInfix "guards none of a.net_2 by itself") (
                refusals (ofLocked (lockedAlways ++ [ "a.net_2" ]))
              ) == [ true ]
        )
        && says (byUnit apart "mycelium") == !lockedKnows
        && allowed (alone "flagless" two)
        && allowed (alone "reads-entries" two)
        && !(allowed (alone "holds-no-network" two))
        && !(allowed (alone "holds-no-network" [ "a-network" ]))
        && !(allowed (aloneOf "here" { } two))
        && allowed (alone "holds-one-network" [ "moor" ])
        &&
          map (lib.hasInfix "guards moor by itself") (alone "holds-one-network" [ "moor" ]).warnings
          == [ true ]
        &&
          map (lib.hasInfix "guards none of a.net_2 by itself") (refusals (alone "holds-one-network" two))
          == [ true ]
        && refused unheld
        && !(refused told)
        && !(refused lacking)
        && allowed (alone "holds-no-network" [ ])
        && allowed (aloneIn null "holds-no-network" two)
        && (alone "holds-no-network" two).warnings == [ ]
        && map (lib.hasInfix "in no realm") (aloneIn null "reads-entries" two).warnings == [ true ]
        && map (lib.hasInfix "in no realm") (aloneIn null "flagless" two).warnings == [ true ]
        && (aloneIn null "flagless" [ ]).warnings == [ ]
        && taken "moor"
        && !(lib.any taken [
          ""
          "-moor"
          "--guards"
          "a net"
          "%h"
          "moor%h"
          "a/net"
          "a$net"
          "a'net"
          "a\"net"
          "a,net"
          "a;net"
          "a\nnet"
          "moor\n"
        ])
      );

  # A machine may hold its home realm's node to a file of the only
  # machines it eases a session onto (eases.nix), which the node reads
  # at each look and which, while it names none, lets it carry nowhere:
  # that node alone is handed the path, once, on Linux and on a Mac,
  # and then no name `easesOnto` lists, since the file stands in their
  # place. The path alone turns no carry on, and a machine that carries
  # is told the file ahead of the word to. Core lays nothing there: no
  # file of the account's, on Linux or a Mac, ends as the path does and
  # no tmpfiles rule names it, since a file laid at a switch would wipe
  # a name a hand wrote. A node built from a source without the flag,
  # shown by a stand-in whose main.rs names it only in a comment and by
  # a longer name, is told all the same and the switch warns, since one
  # that went on without the file would carry wherever its own terms
  # let it; the script a Linux node starts by names the flag nowhere,
  # so it leaves it unsaid for no build. The locked node reads a file
  # it can't read as naming no machine. A name that is no whole path of
  # plain words is refused. It proves what a node is handed, not what a
  # node does with the file, nor that an activation script or another
  # module writes nothing there.
  mycelium-holds-easing-to-a-file-where-told =
    holds "mycelium-holds-easing-to-a-file-where-told"
      "A machine naming a file of the machines its node may ease onto doesn't hand it once to its home realm's node alone; or that node is still told a name easesOnto lists; or one naming none is handed one; or the path turns a carry on; or a machine that carries isn't told the file; or core lays a file there; or a node built from a source without the flag goes untold or unwarned; or the script a Linux node starts by names the flag; or the locked node no longer reads a file it can't read as naming no machine; or a name that is no whole path of plain words is taken."
      (
        let
          file = "/home/someone/.config/mycelium/eases-onto";
          lent = both // {
            easesOnto = [ "tern" ];
          };
          naming = name: lent // { easesOntoFile = name; };
          # A node's words, by its unit on Linux and its agent on a Mac.
          byUnit = home: unit: toString home.systemd.user.services.${unit}.Service.ExecStart;
          byAgent = home: agent: toString home.launchd.agents.${agent}.config.ProgramArguments;
          told = linux (naming file);
          toldMac = mac (naming file);
          said = words: lib.splitString " " words;
          handed = words: lib.hasInfix " --eases --eases-onto-file ${file} " " ${words} ";
          flagless =
            settings:
            account (machineFrom bareNixos self.nixosModules.workstation (standIn "flagless") settings);
          lacking = flagless (naming file);
          carrying = linux (naming file // { easesCarry = true; });
          # Whether the account lays a file whose path ends as this one.
          lays =
            home:
            lib.any (laid: lib.hasSuffix "mycelium/eases-onto" laid.target) (lib.attrValues home.home.file);
          starter = builtins.readFile ./starts-its-link.sh;
          warns = home: lib.filter (lib.hasInfix "easesOntoFile") home.warnings;
          taken = name: (builtins.tryEval (byUnit (linux (naming name)) "mycelium")).success;
        in
        handed (byUnit told "mycelium")
        && handed (byAgent toldMac "mycelium")
        && lib.count (word: word == "--eases-onto-file") (said (byUnit told "mycelium")) == 1
        && !(lib.elem "--eases-onto" (said (byUnit told "mycelium")))
        && !(lib.elem "--eases-onto" (said (byAgent toldMac "mycelium")))
        && lib.hasInfix " --eases --eases-onto tern " " ${byUnit (linux lent) "mycelium"} "
        && !(lib.hasInfix "--eases-onto-file" (byUnit (linux lent) "mycelium"))
        && !(lib.hasInfix "--eases-onto-file" (byAgent (mac lent) "mycelium"))
        && !(lib.hasInfix "--eases-onto" (byUnit told "mycelium-other"))
        && !(lib.hasInfix "--eases-onto" (byAgent toldMac "mycelium-other"))
        && !(lib.hasInfix "--eases-carry" (byUnit told "mycelium"))
        && lib.hasInfix " --eases --eases-onto-file ${file} --eases-carry " " ${byUnit carrying "mycelium"} "
        && told.home.file != { }
        && !(lays told)
        && !(lays toldMac)
        && !(lib.any (lib.hasInfix file) told.systemd.user.tmpfiles.rules)
        && lib.hasInfix "\nlate=(" starter
        && !(lib.hasInfix "--eases-onto-file" starter)
        && warns told == [ ]
        && handed (byUnit lacking "mycelium")
        && map (lib.hasInfix "(stand-in-flagless)") (warns lacking) == [ true ]
        && warns (flagless lent) == [ ]
        && lib.elem "    eases_onto_file: Option<PathBuf>," (lockedLines "main.rs")
        && lib.elem "        let only = named.unwrap_or_default();" (lockedLines "node/eases_onto.rs")
        && taken file
        && !(lib.any taken [
          "%h/eases-onto"
          "/a/%t/eases-onto"
          "a/eases-onto"
          "/a folder/eases-onto"
          "/a/folder/"
          "/a//eases-onto"
          "/a/$HOME/eases-onto"
          "--eases-carry"
          "/"
          ""
        ])
      );

  # The home realm's node on Linux shows the Nix builders nix-offload's
  # lists name beside the machines, the lent one among them, by the folder
  # its lender keeps its health in; a further realm's node shows none, as
  # they are the machine's, and a Mac's, with no lists, is given none.
  mycelium-shows-the-builders =
    holds "mycelium-shows-the-builders"
      "Linux's home realm node isn't given nix-offload's standing, beside and lent lists and the lent builder's health, a further realm's node is, or a Mac's node is."
      (
        lib.hasInfix (lib.escapeShellArgs [
          "--builders"
          "standing=/run/nix-offload-lines/machines-with-standing"
          "--builders"
          "beside=/run/nix-offload-lines/machines-beside"
          "--lent-builders"
          "lent=/run/nix-offload-lines/machines-for-anything"
          "--lent-health"
          "/run/{host}/health.json"
        ]) linuxNode
        && !(lib.hasInfix "--builders" otherNode)
        && !(lib.elem "--builders" macNode)
        && !(lib.elem "--lent-builders" macNode)
      );

  # A Mac's node signs its links in with the agents' key from the Secure
  # Enclave, through that key's own library and no agent, since the login
  # session's one may ask for an approval nobody is there to give; one
  # without that key's module passes no such options, and Linux's node is
  # given none of them, even from a signer that names them.
  mycelium-signs-a-macs-links-with-the-enclave =
    holds "mycelium-signs-a-macs-links-with-the-enclave"
      "A Mac's node signs its links in through whatever agent the login holds, or not with the agents' key from the Secure Enclave, a Mac without that key's module is given options for it, or Linux's node is given a Mac's options."
      (
        let
          enclave = {
            home-manager.sharedModules = [ self.homeModules.secure-enclave-signing ];
          };
          withEnclave =
            (bareDarwin [
              self.darwinModules.workstation
              enclave
              { home-manager.users.someone.jitsusama.mycelium = links; }
            ]).config.home-manager.users.someone;
          words = withEnclave.launchd.agents.mycelium.config.ProgramArguments;
          # A Linux account whose signer names options as a Mac's does, so
          # only the node's own gate keeps them out.
          linuxSigned =
            toString
              (account (bareNixos [
                self.nixosModules.workstation
                {
                  home-manager.users.someone = {
                    jitsusama.mycelium = links;
                    jitsusama.signing.signer.agentSshOptions = [
                      "IdentityAgent=none"
                      "IdentitiesOnly=yes"
                    ];
                  };
                }
              ])).systemd.user.services.mycelium.Service.ExecStart;
        in
        lib.elem "IdentityFile=/Users/someone/.ssh/agent-signing" words
        && lib.elem "SecurityKeyProvider=/usr/lib/ssh-keychain.dylib" words
        && lib.elem "IdentityAgent=none" words
        && lib.elem "IdentitiesOnly=yes" words
        && lib.elem "--ssh-option" words
        && !(lib.hasInfix "IdentityAgent=none" linuxSigned)
        && !(lib.hasInfix "IdentitiesOnly=yes" linuxSigned)
      );

  # A machine joining a further realm runs a node of its own for it, apart
  # as another machine's would be: its own state, and the mesh and steer
  # folders the harness keeps for a realm that isn't home. Its links sign in
  # with that realm's own key, never the agents' key every session reaches,
  # and the home realm's node is as it was. Its pis know which realm is home.
  mycelium-keeps-each-realm-apart =
    holds "mycelium-keeps-each-realm-apart"
      "A further realm's node shares the home realm's state, mesh, steer folders or key, the home realm's node changes, or a pi isn't told its home realm."
      (
        lib.hasInfix (lib.escapeShellArgs (
          [
            "--realm"
            "other"
            "node"
          ]
          ++ otherApart
          ++ [
            "--ssh"
            "two"
          ]
        )) otherNode
        && agentOf bothLinux.mycelium-other.Service.Environment == [ "SSH_AUTH_SOCK=%t/other-link.sock" ]
        && bothLinux.mycelium-other.Unit.Wants == [ "other-link.socket" ]
        && lib.hasInfix "--realm home node --ssh one --waiting /home/someone/.local/state/mission/waiting --serves /home/someone/.config/mycelium/serves-home.json --health-socket %t/daemons/system.sock" (
          toString bothLinux.mycelium.Service.ExecStart
        )
        && agentOf bothLinux.mycelium.Service.Environment == [ "SSH_AUTH_SOCK=%t/agent-signing.sock" ]
        && lib.hasInfix "/.local/state/pi/agentic-harness.pi/realms/other/steer --ssh-option " (
          toString (mac both).launchd.agents.mycelium-other.config.ProgramArguments
        )
        && lib.hasInfix " --ssh two --waiting " (
          toString (mac both).launchd.agents.mycelium-other.config.ProgramArguments
        )
        && (linux both).home.sessionVariables.PI_HOME_REALM == "home"
        && (linux both).home.sessionVariables.MYCELIUM_REALM == "home"
      );

  # Every realm's node paces the files it shares, at 20 MB a minute, a
  # quarter of a home line's upload, while Joel is there and 40 MB a
  # minute while he's away,
  # told he's there by swayidle-away's mark where the account's uid names
  # its runtime folder, by rhythm's minutes and by the calls; a Mac keeps
  # no mark and no minutes, so it shares at the rate for while he's there.
  # An away rate of null leaves it out, so shares go unpaced while he's
  # away. A machine setting no rate paces nothing. The settings are
  # read where every node's line names: one place in the account's
  # configuration, the same whatever the settings, so a running node,
  # which reads its pace again, takes a switch's. That holds only of a
  # mycelium that reads it again, so the locked one's source is asked
  # for the read, last of all, and a lock without it fails here: its
  # Mac's node would take no new pace at all. A real switch reaching
  # a running node is vm-a-switch-paces-a-running-node's. A Mac's
  # agent is the same at any pace, so a new one restarts none of its
  # nodes, and every key kept is one the locked mycelium reads, since
  # it refuses settings with a key it doesn't know. A machine that
  # sets its own rates has those in the file, a Mac the one for while
  # he's there twice, and its own wait, so the file follows the options
  # rather than happening to equal their defaults. A Linux machine in a
  # realm paced faster while he's there than while he's away is warned
  # at the switch, naming both rates, as one that set only an away rate
  # under the default is; a Mac, given one rate, a machine in no realm,
  # which runs no node, and one that says it means to, never are. A
  # null pace beside an away rate someone set is warned of too, and
  # beside the default isn't. What decides the warnings is asked of
  # pace.nix itself, which reads only the realm, the rates and whether
  # the away rate was set, and whole machines show only that the
  # switch says them, and tells a rate set from the default.
  mycelium-paces-its-shares =
    let
      pacedAt =
        words:
        let
          at = lib.lists.findFirstIndex (word: word == "--pace-shares") null words;
        in
        if at == null then null else lib.elemAt words (at + 1);
      linuxPaced =
        services: realm: pacedAt (lib.splitString " " (toString services.${realm}.Service.ExecStart));
      numberedOn = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.users.someone.jitsusama.mycelium = both;
          users.users.someone.uid = 1000;
        }
      ]);
      numbered = numberedOn.systemd.user.services;
      unpacedOn = linux (both // { paceShares.bytesPerMinute = null; });
      macUnpaced = mac (both // { paceShares.bytesPerMinute = null; });
      # Each Mac evaluated once, since the clauses below read the same few.
      macBoth = mac both;
      unpaced = unpacedOn.systemd.user.services;
      unawayOn = linux (both // { paceShares.awayBytesPerMinute = null; });
      # Where an account keeps the settings, under its configuration.
      kept = "mycelium/pace-shares.json";
      seen = "/home/someone/.local/state/rhythm/seen";
      call = [ "/etc/profiles/per-user/someone/bin/a-call-is-on" ];
      # Rates and a wait no default is, and the rates unlike each other,
      # so a file holding a default or the wrong one of the two tells.
      set = both // {
        paceShares = {
          bytesPerMinute = 7000000;
          awayBytesPerMinute = 9000000;
          afterSeconds = 900;
        };
      };
      setOn = linux set;
      macSet = mac set;
      expectedAt =
        afterSeconds: here: away: mark:
        {
          bytesPerMinute = here;
          inherit afterSeconds seen call;
        }
        // lib.optionalAttrs (away != null) { awayBytesPerMinute = away; }
        // lib.optionalAttrs (mark != null) { inherit mark; };
      expectedAway = expectedAt 600 20000000;
      expected = expectedAway 40000000;
      expectedMac = afterSeconds: here: {
        bytesPerMinute = here;
        awayBytesPerMinute = here;
        inherit afterSeconds call;
      };
      macPaced = home: agent: pacedAt home.launchd.agents.${agent}.config.ProgramArguments;
      # Each node's line, by a name a failure can say, beside the account
      # whose settings it is to read.
      lines = {
        "Linux's home realm's" = {
          told = linuxPaced numbered "mycelium";
          home = numberedOn;
        };
        "Linux's further realm's" = {
          told = linuxPaced numbered "mycelium-other";
          home = numberedOn;
        };
        "that of a Linux machine setting its own rates" = {
          told = linuxPaced setOn.systemd.user.services "mycelium";
          home = setOn;
        };
        "a Mac's home realm's" = {
          told = macPaced macBoth "mycelium";
          home = macBoth;
        };
        "a Mac's further realm's" = {
          told = macPaced macBoth "mycelium-other";
          home = macBoth;
        };
      };
      untold = lib.attrNames (
        lib.filterAttrs (_: line: line.told != "${line.home.xdg.configHome}/${kept}") lines
      );
      # What a machine set never to pace still has of a pace.
      stillPaced =
        lib.optional (linuxPaced unpaced "mycelium" != null) "its home realm's node is told a pace"
        ++ lib.optional (
          linuxPaced unpaced "mycelium-other" != null
        ) "its further realm's node is told a pace"
        ++ lib.optional (unpacedOn.xdg.configFile ? ${kept}) "its account keeps settings"
        # A Mac's switch between a pace and none starts each node again
        # only as the argument leaves its agent; one left there with no
        # file would have the node end at every start.
        ++ lib.optional (
          macPaced macUnpaced "mycelium" != null || macPaced macUnpaced "mycelium-other" != null
        ) "a Mac's node is told a pace"
        ++ lib.optional (macUnpaced.xdg.configFile ? ${kept}) "a Mac's account keeps settings";
      # A Mac's agent, as launchd is given it. launchd loads an agent
      # anew where its file changed, so a new pace restarts no Mac's
      # node only while nothing of its agent follows the pace.
      agentOf = home: agent: builtins.toJSON home.launchd.agents.${agent}.config;
      restarted = lib.filter (agent: agentOf macBoth agent != agentOf macSet agent) [
        "mycelium"
        "mycelium-other"
      ];
      # Whether the locked mycelium reads a node's pace again as it runs,
      # every two seconds as the options say, started where the node takes
      # its pace. Without it a place that never changes would tell a
      # running node nothing: a Linux node would keep the pace it started
      # with, as before, and a Mac's, which a changed pace no longer
      # restarts, would never take one. So this fails until the lock holds
      # a mycelium that does, and the change that keeps the pace in one
      # place can't land ahead of it. It reads the source for what
      # mycelium names, not for what runs: the interval and the function
      # mycelium makes public, and that a line of main.rs's code calls
      # it, however the call is written. Each line is read up to its
      # first `//`, so a comment naming the call isn't one, alone on its
      # line or after other code; text in a block comment, in a string
      # or in code compiled out still counts, since the lines are read
      # as text, and a call after a `//` inside a string on its line is
      # missed, which fails here. A mycelium that renames or moves one
      # fails here though it still reads again, so the failure says
      # which it looked for. That the read runs is
      # vm-a-switch-paces-a-running-node's on Linux, and nothing's here
      # on a Mac.
      callsTheRead = lib.any (
        line: lib.hasInfix "share_pace::read_again(" (lib.head (lib.splitString "//" line))
      );
      # A main.rs whose call went and whose comment stayed, which must
      # not pass for one that reads again, and the call itself, which
      # must, a comment after it or none.
      commentPasses = lib.any (line: callsTheRead [ line ]) [
        "    // share_pace::read_again(&pace, settings),"
        "    let pace = start(settings); // was share_pace::read_again(&pace, settings)"
      ];
      callMissed =
        !lib.all (line: callsTheRead [ line ]) [
          "        share_pace::read_again(&pace, settings),"
          "        share_pace::read_again(&pace, settings), // every two seconds"
        ];
      readAgain = {
        "the line `pub const READ_AGAIN_EVERY: Duration = Duration::from_secs(2);` in src/link/share_pace.rs" =
          lib.any (line: lib.trim line == "pub const READ_AGAIN_EVERY: Duration = Duration::from_secs(2);") (
            lockedLines "link/share_pace.rs"
          );
        "a `pub fn read_again(` in src/link/share_pace.rs" = lib.any (lib.hasPrefix "pub fn read_again(") (
          lockedLines "link/share_pace.rs"
        );
        "a call of `share_pace::read_again(` in a line of src/main.rs's code" = callsTheRead (
          lockedLines "main.rs"
        );
      };
      unread = lib.attrNames (lib.filterAttrs (_: found: !found) readAgain);
      # The settings are read by whichever build of mycelium is running,
      # not the one a switch brings: a Linux node runs on across switches.
      # mycelium refuses settings with a key it doesn't know, so a key
      # written ahead of the locked mycelium reading it would have every
      # node keep its last pace. Each key written must be one the locked
      # one reads; a node older than the lock is pace.nix's to speak of.
      read = rust.structIn (lockedLines "link/share_pace.rs") "Settings";
      camel =
        name:
        let
          words = lib.splitString "_" name;
        in
        lib.concatStrings (
          [ (lib.head words) ]
          ++ map (word: lib.toUpper (lib.substring 0 1 word) + lib.substring 1 (-1) word) (lib.tail words)
        );
      readKeys = if read == null then [ ] else map (field: camel field.name) read.fields;
      # Each word of serde attributes' words SAID, one by one, without
      # the comma rustfmt may leave after the last of a spread one.
      serdeWords =
        said:
        let
          bare = word: lib.removeSuffix "," (lib.trim word);
        in
        map bare (lib.concatMap (lib.splitString ", ") said);
      # The keys are the fields' names in camel case only while the
      # struct says so, and a key it doesn't know is refused only while
      # it says that too, so each is asked of it rather than assumed,
      # and any other word over it, or a serde word inside a cfg_attr,
      # is one this hasn't weighed.
      camelCased = "rename_all = \"camelCase\"";
      denies = "deny_unknown_fields";
      overOf =
        read:
        if read == null then
          [ ]
        else
          let
            words = line: lib.removeSuffix ")]" (lib.removePrefix "#[serde(" line);
          in
          serdeWords (map words read.serde);
      unweighedOf =
        read:
        lib.filter (word: word != camelCased && word != denies) (overOf read)
        ++ lib.optional (
          read != null
          && lib.any (line: lib.hasInfix "serde(" line && !lib.hasPrefix "#[serde" line) read.over
        ) "a serde word inside a cfg_attr";
      over = overOf read;
      unweighed = unweighedOf read;
      # Four structs to hold that reading: the two words the other way
      # round are both found and nothing more, a third word is one not
      # weighed, so is a serde word inside a cfg_attr, and the two spread
      # a line each, as rustfmt leaves a long attribute with a comma
      # after its last word, are found as they are on one.
      wordsPlanted =
        map
          (
            attributes:
            let
              found = rust.structIn (
                [
                  ""
                  "#[derive(Deserialize)]"
                ]
                ++ attributes
                ++ [
                  "pub struct Settings {"
                  "    pub rate: u64,"
                  "}"
                ]
              ) "Settings";
            in
            {
              over = overOf found;
              unweighed = unweighedOf found;
            }
          )
          [
            [ "#[serde(deny_unknown_fields, rename_all = \"camelCase\")]" ]
            [ "#[serde(rename_all = \"camelCase\", deny_unknown_fields, default)]" ]
            [
              "#[cfg_attr(test, serde(default))]"
              "#[serde(rename_all = \"camelCase\", deny_unknown_fields)]"
            ]
            [
              "#[serde("
              "    rename_all = \"camelCase\","
              "    deny_unknown_fields,"
              ")]"
            ]
          ];
      wordsExpected = [
        {
          over = [
            denies
            camelCased
          ];
          unweighed = [ ];
        }
        {
          over = [
            camelCased
            denies
            "default"
          ];
          unweighed = [ "default" ];
        }
        {
          over = [
            camelCased
            denies
          ];
          unweighed = [ "a serde word inside a cfg_attr" ];
        }
        {
          over = [
            camelCased
            denies
          ];
          unweighed = [ ];
        }
      ];
      # What a change to the keys written costs, said with each failure
      # that asks for one.
      keysCost = "A Linux node running an older mycelium refuses a file whose keys it doesn't know and keeps its last pace until it is started again, so say that with the change.";
      # What to do where the lock is going back to a mycelium from
      # before the read, which an earlier failure than the last may be
      # what says so.
      wayBack = "Where the lock is going back to a mycelium that doesn't read a pace again, revert the change that keeps the pace in one place (modules/mycelium/pace.nix) with it, and restart each Linux node after.";
      # Whether a file must name FIELD: serde fills in one that says
      # `default`, bare or naming a function, and an Option it reads as
      # it reads any, which a reader of its own isn't.
      mustBeNamed =
        field:
        let
          words = serdeWords field.serde;
          ownReader = lib.any (
            word: lib.hasPrefix "deserialize_with" word || lib.hasPrefix "with " word
          ) words;
        in
        !(
          lib.any (word: builtins.match "default( = \"[^\"]*\")?" word != null) words
          || (lib.hasPrefix "Option<" field.type && !ownReader)
        );
      # The words over a field this has weighed, which are those
      # mustBeNamed reads: they say whether a file must name the field
      # and nothing of whether the lock reads its key. What one is
      # given is one quoted string and no more, so a second word that
      # the split left behind it, as source rustfmt didn't lay out
      # could, is not taken for part of it.
      fieldWeighed = word: builtins.match "(default|deserialize_with|with)( = \"[^\"]*\")?" word != null;
      # Each word over a field of READ that isn't one of those, behind
      # the field it is over. A bare `skip` has serde never read the
      # field's key, so a node refuses a file that names it, where this
      # would take the key for one the lock reads and ask it of every
      # file; another may change what is read some other way.
      fieldsUnweighedOf =
        read:
        if read == null then
          [ ]
        else
          lib.concatMap (
            field:
            map (word: "${field.name}: ${word}") (
              lib.filter (word: !fieldWeighed word) (serdeWords field.serde)
            )
          ) read.fields;
      fieldsUnweighed = fieldsUnweighedOf read;
      # The fields of READ a file must name. Each file kept leaves some
      # keys out, a Mac's the mark and the minutes, so a field the lock
      # comes to require would have a node refuse the file that lacks it.
      mustNameOf =
        read:
        let
          named = field: camel field.name;
        in
        if read == null then [ ] else map named (lib.filter mustBeNamed read.fields);
      mustName = mustNameOf read;
      # A struct with one field of each kind, to hold that reading: the
      # three a file must name are the plain one and the Options with a
      # reader of their own, said either way, and no word over any is
      # one not weighed.
      plantedFields = rust.structIn [
        ""
        "#[derive(Deserialize)]"
        "pub struct Settings {"
        "    pub must_be: u64,"
        "    #[serde(default)]"
        "    pub filled_in: u64,"
        "    #[serde(default = \"after\")]"
        "    pub filled_by: u64,"
        "    pub may_be: Option<u64>,"
        "    #[serde(deserialize_with = \"own\")]"
        "    pub own_read: Option<u64>,"
        "    #[serde(with = \"own\")]"
        "    pub own_way: Option<u64>,"
        "}"
      ] "Settings";
      planted = mustNameOf plantedFields;
      plantedWeighed = fieldsUnweighedOf plantedFields;
      mustNamePlanted = [
        "mustBe"
        "ownRead"
        "ownWay"
      ];
      # And one whose fields carry words not weighed, alone, beside
      # one that is and crammed behind what one is given with no space
      # to split them at: each is named behind its field.
      plantedUnweighed = fieldsUnweighedOf (
        rust.structIn [
          ""
          "#[derive(Deserialize)]"
          "pub struct Settings {"
          "    #[serde(skip)]"
          "    pub never_read: u64,"
          "    #[serde(default, skip_serializing_if = \"Option::is_none\")]"
          "    pub half_weighed: Option<u64>,"
          "    #[serde(default = \"after\",skip)]"
          "    pub crammed: u64,"
          "}"
        ] "Settings"
      );
      fieldsUnweighedPlanted = [
        "never_read: skip"
        "half_weighed: skip_serializing_if = \"Option::is_none\""
        "crammed: default = \"after\",skip"
      ];
      # The settings each account keeps beside those its machine set.
      settings = {
        marked = {
          home = numberedOn;
          expected = expected "/run/user/1000/someone-at-the-machine";
        };
        unmarked = {
          home = bothOn;
          expected = expected null;
        };
        unaway = {
          home = unawayOn;
          expected = expectedAway null null;
        };
        set = {
          home = setOn;
          expected = expectedAt 900 7000000 9000000 null;
        };
        mac = {
          home = macBoth;
          expected = expectedMac 600 20000000;
        };
        setMac = {
          home = macSet;
          expected = expectedMac 900 7000000;
        };
      };
      # One keeping no settings at all is misread too, said here rather
      # than as an attribute the evaluation misses.
      misread = lib.attrNames (
        lib.filterAttrs (
          _: of:
          let
            text = of.home.xdg.configFile.${kept}.text or null;
          in
          text == null || builtins.fromJSON text != of.expected
        ) settings
      );
      # The keys any of them writes that the locked mycelium doesn't read.
      unreadKeys = lib.unique (
        lib.concatMap (of: lib.filter (key: !lib.elem key readKeys) (lib.attrNames of.expected)) (
          lib.attrValues settings
        )
      );
      # The keys the locked mycelium must be given that some file kept
      # leaves out.
      unnamedKeys = lib.unique (
        lib.concatMap (of: lib.filter (key: !(of.expected ? ${key})) mustName) (lib.attrValues settings)
      );
      # The warnings among these that are of the pace.
      ofThePace = lib.filter (lib.hasInfix "mycelium.paceShares.");
      # What pace.nix warns a machine of this system, in this realm and
      # at these rates, its away rate set by someone or left at the
      # default, asked of the file itself: its warnings read nothing
      # else, so no machine is evaluated for a case.
      warnedFor =
        isLinux: realm: awaySet: paceShares:
        (import ./pace.nix {
          inherit lib isLinux;
          config.jitsusama.mycelium = {
            inherit realm;
            paceShares = {
              fasterWhileThere = false;
            }
            // paceShares;
          };
          options.jitsusama.mycelium.paceShares.awayBytesPerMinute.highestPrio =
            if awaySet then (lib.mkDefault null).priority else (lib.mkOptionDefault null).priority;
          osConfig = { };
          callIsOn = "a-call-is-on";
        }).warnings;
      # A whole machine's warnings of the pace with these settings.
      warnedAtTheSwitch =
        paceShares:
        ofThePace
          (bareNixos [
            self.nixosModules.workstation
            {
              home-manager.users.someone.jitsusama.mycelium = both // {
                inherit paceShares;
              };
            }
          ]).config.warnings;
      backwards = {
        bytesPerMinute = 9000000;
        awayBytesPerMinute = 7000000;
      };
      # A machine that set only an away rate, under the default pace, as
      # the one that met this did: the system's own warnings, which are
      # what a switch prints, say it once though it runs two nodes.
      awayOnly = warnedAtTheSwitch { awayBytesPerMinute = 10000000; };
      # A machine that set an away rate and no pace, which the option's
      # own priorities tell from one that left the away rate alone.
      awayBesideNone = warnedAtTheSwitch {
        bytesPerMinute = null;
        awayBytesPerMinute = 10000000;
      };
      once = says: warned: lib.length warned == 1 && lib.all (lib.hasInfix says) warned;
      warnedBackwards = warnedFor true "home" true backwards;
      none = backwards // {
        bytesPerMinute = null;
      };
      warnedBesideNone = warnedFor true "home" true none;
      # Words that would send someone to restart a node.
      restarting = [
        "restart"
        "systemctl"
        "mycelium-<realm>"
      ];
      # Each way the warning could be wrong, and whether it is.
      wrongly = {
        "a Linux machine paced faster while he's there isn't warned once, naming both rates" =
          !once "bytesPerMinute (9000000) is above awayBytesPerMinute (7000000)" warnedBackwards;
        "the warning doesn't say which rate to move, or how a machine that means it says so" =
          !once "lower bytesPerMinute" warnedBackwards || !once "paceShares.fasterWhileThere" warnedBackwards;
        "a warning names a unit or a restart, though a running node takes the switch's pace" = lib.any (
          warning: lib.any (word: lib.hasInfix word warning) restarting
        ) (warnedBackwards ++ warnedBesideNone);
        "one that says it means to share faster while he's there is warned" =
          warnedFor true "home" true (backwards // { fasterWhileThere = true; }) != [ ];
        "one paced slower while he's there is warned" =
          warnedFor true "home" true {
            bytesPerMinute = 7000000;
            awayBytesPerMinute = 9000000;
          } != [ ];
        "one paced the same either way is warned" =
          warnedFor true "home" true (backwards // { awayBytesPerMinute = 9000000; }) != [ ];
        "one with no away rate is warned" =
          warnedFor true "home" true (backwards // { awayBytesPerMinute = null; }) != [ ];
        "one with no pace and an away rate someone set isn't warned once, naming the rate" =
          !once "awayBytesPerMinute (7000000) is set beside a null bytesPerMinute" warnedBesideNone;
        "that warning doesn't say both ways out, a pace or an away rate of null" =
          !once "Set bytesPerMinute to pace them, or set awayBytesPerMinute to null" warnedBesideNone;
        # A plain null beside a rate a shared module set plainly is two
        # definitions at one priority, null and not, which the option's
        # type refuses: the way out has to be one that evaluates.
        "that warning doesn't say how an away rate a shared module set is made null" =
          !once "lib.mkForce null" warnedBesideNone;
        "one with no pace and the away rate left alone is warned" = warnedFor true "home" false none != [ ];
        # The way out the warning names for a machine whose away rate a
        # module it shares set: the guard on a null away rate is what
        # makes it one.
        "one that took the warning's way out, an away rate of null beside no pace, is warned" =
          warnedFor true "home" true (none // { awayBytesPerMinute = null; }) != [ ];
        "one in no realm, which runs no node, is warned" =
          warnedFor true null true backwards != [ ] || warnedFor true null true none != [ ];
        "a Mac is warned" =
          warnedFor false "home" true backwards != [ ] || warnedFor false "home" true none != [ ];
        "a machine that set an away rate and no pace isn't warned once at its switch" =
          !once "awayBytesPerMinute (10000000) is set beside a null bytesPerMinute" awayBesideNone;
        "a machine that set no pace and left the away rate alone is warned at its switch" =
          ofThePace unpacedOn.warnings != [ ];
        "a machine that set only an away rate under the default isn't warned once at its switch" =
          !once "bytesPerMinute (20000000) is above awayBytesPerMinute (10000000)" awayOnly;
        "a machine at the defaults is warned at its switch" = ofThePace bothOn.warnings != [ ];
        "one paced slower while he's there is warned at its switch" = ofThePace setOn.warnings != [ ];
      };
      wrong = lib.attrNames (lib.filterAttrs (_: failed: failed) wrongly);
    in
    if untold != [ ] then
      holds "mycelium-paces-its-shares"
        "Not told to pace its shares from where its account keeps the settings: ${lib.concatStringsSep ", " untold} node."
        false
    else if stillPaced != [ ] then
      holds "mycelium-paces-its-shares"
        "Of a machine set never to pace: ${lib.concatStringsSep ", " stillPaced}."
        false
    else if wrong != [ ] then
      holds "mycelium-paces-its-shares"
        "Of what the switch warns about the pace: ${lib.concatStringsSep "; " wrong}."
        false
    else if misread != [ ] then
      holds "mycelium-paces-its-shares"
        "The settings kept aren't what the machine set, for: ${lib.concatStringsSep ", " misread}."
        false
    else if restarted != [ ] then
      holds "mycelium-paces-its-shares"
        "A Mac's agent follows the pace, so a switch to a new one starts its node again: ${lib.concatStringsSep ", " restarted}."
        false
    else if wordsPlanted != wordsExpected then
      holds "mycelium-paces-its-shares"
        "Of four structs planted, the serde words over Settings read as ${builtins.toJSON wordsPlanted}, not ${builtins.toJSON wordsExpected}: the two words this asks for would be missed written the other way round or spread a line each, or a third word or one inside a cfg_attr pass unweighed. This reading is the check's own, so it is what went wrong, not the lock."
        false
    else if planted != mustNamePlanted then
      holds "mycelium-paces-its-shares"
        "Of a struct with one field of each kind, the fields a file must name read as ${lib.concatStringsSep ", " planted}, not ${lib.concatStringsSep ", " mustNamePlanted}: a field serde fills in would be asked of every file, or one it requires of none. This reading is the check's own, so it is what went wrong, not the lock."
        false
    else if plantedWeighed != [ ] || plantedUnweighed != fieldsUnweighedPlanted then
      holds "mycelium-paces-its-shares"
        "Of two structs planted, the words over a field not weighed read as ${builtins.toJSON plantedWeighed} and ${builtins.toJSON plantedUnweighed}, not none and ${builtins.toJSON fieldsUnweighedPlanted}: a default or a reader of a field's own would fail as not weighed, or a skip pass as a key the lock reads, alone or crammed behind what a weighed word is given. This reading is the check's own, so it is what went wrong, not the lock."
        false
    else if unreadKeys != [ ] then
      holds "mycelium-paces-its-shares"
        "The settings kept name ${lib.concatStringsSep ", " unreadKeys}, which the locked mycelium's Settings (src/link/share_pace.rs) doesn't read, or it isn't found there${
          lib.optionalString (read == null)
            ", as it isn't where a field of it is renamed, aliased, flattened or skipped as it is read, which a newer mycelium reads the same: this check is then what to change"
        }: a node refuses settings with a key it doesn't know and keeps its last pace. Move the lock to a mycelium that reads it first. ${wayBack}"
        false
    else if !lib.elem camelCased over then
      holds "mycelium-paces-its-shares"
        "The locked mycelium's Settings (src/link/share_pace.rs) no longer says ${camelCased} in one serde attribute over it, so the keys kept, its fields' names in camel case, may not be the ones it reads. Write the keys as it now reads them, in pace.nix and here. ${keysCost} ${wayBack}"
        false
    else if !lib.elem denies over then
      holds "mycelium-paces-its-shares"
        "The locked mycelium's Settings (src/link/share_pace.rs) no longer says ${denies} in one serde attribute over it. The keys kept are still read; what moved is what this check and pace.nix's comment hold of a key a node doesn't know, that it refuses the file: say there what it now does with one, and if it reads on past one, drop the failure that holds each key kept to those the lock reads."
        false
    else if unweighed != [ ] then
      holds "mycelium-paces-its-shares"
        "The locked mycelium's Settings (src/link/share_pace.rs) carries ${lib.concatStringsSep ", " unweighed} over it, which this check hasn't weighed: a default over the whole struct changes which fields a file must name, and another word may change what is read. Read what it does to the files pace.nix keeps, then name it here."
        false
    else if fieldsUnweighed != [ ] then
      holds "mycelium-paces-its-shares"
        "The locked mycelium's Settings (src/link/share_pace.rs) carries ${lib.concatStringsSep ", " fieldsUnweighed} over a field, which this check hasn't weighed: a skip has serde never read the field's key, so a node refuses a file naming it, and another word may change what is read or which fields a file must name. Read what it does to the files pace.nix keeps, then name it here."
        false
    else if unnamedKeys != [ ] then
      holds "mycelium-paces-its-shares"
        "The locked mycelium's Settings (src/link/share_pace.rs) must be given ${lib.concatStringsSep ", " unnamedKeys}, which some settings kept leave out: a node refuses a file lacking a field it requires. Write it in every file pace.nix keeps, a Mac's too. ${keysCost} ${wayBack}"
        false
    else if commentPasses || callMissed then
      holds "mycelium-paces-its-shares"
        "Of the lines planted, a comment naming share_pace::read_again( passes for a call of it, or a call of it doesn't: a main.rs whose call went and whose comment stayed would read as reading again, or one that calls it as not."
        false
    else
      holds "mycelium-paces-its-shares"
        "The locked mycelium's source lacks ${lib.concatStringsSep "; " unread}, which is how this tells that it reads a node's pace again every two seconds as it runs. Without the read a pace kept in one place wouldn't reach a running node, and a Mac's would never take a new one. Where mycelium only renamed or moved it, name it anew here; otherwise move the lock to a mycelium that reads again first. ${wayBack}"
        (unread == [ ]);

  # Each realm's node serves the harness's files of its realm, as the
  # harness keeps them: the home realm's in the harness's usual folders, a
  # further realm's in its own, and the machine's waiting and verdicts on
  # the home realm's node alone, so nothing is heard twice.
  # The node wakes with every session it carries, so it runs in their
  # slice, every realm's alike, rather than among Joel's programs.
  # The locked node takes each flag its service is given, so a flag set
  # ahead of the mycelium that reads it fails here, not as the node starts.
  # It reads only the command's help, from the locked package, which runs no
  # tests (mycelium-is-tested-on-core-s-nixpkgs holds it so), so on
  # x86_64-linux this fetches what mycelium's gate built, and elsewhere builds
  # it untested. The flags are words alone, so the nodes' lines give them
  # without their store paths, which would bring the Linux node's whole build
  # into a Mac's check. Each line also says which of its flags take a value,
  # those a word other than a flag follows, and the help must say the same,
  # since a switch the node reads as taking one would swallow the next flag
  # and stop the node starting. It proves names and values, not that the
  # node honours them, nor that two flags may go together.
  mycelium-node-takes-its-flags =
    let
      lines = map (line: lib.filter (word: word != "") (lib.splitString " " line)) (
        map builtins.unsafeDiscardStringContext [
          linuxNode
          otherNode
          stimulatingNode
          sensingNode
          lendingNode
          sleepingNode
          carryingNode
          carryingAloneNode
          (dailyNode easing 4)
          (ontoNode [ "tern" ])
          apartAgentsNode
          (lib.head (lib.splitString "\n" (viaNode "/bin/cell:cell-1")))
          (providerNode "/bin/cell")
          (toString bothFlowing.mycelium.Service.ExecStart)
          (toString bothFlowing.mycelium-other.Service.ExecStart)
          (toString
            (linux (links // { declares = declaring; })).systemd.user.services.mycelium.Service.ExecStart
          )
          # The node of a machine told a reader of what its sessions wrote.
          (toString
            (linux (links // { recallsWith = [ "/bin/reader" ]; }))
            .systemd.user.services.mycelium.Service.ExecStart
          )
          # The node of a machine told a reader of a session's entries,
          # whose line names the flag since the lock's mycelium does
          # (node-readers/entries.nix).
          (toString
            (linux (links // { entriesWith = [ "/bin/reader" ]; }))
            .systemd.user.services.mycelium.Service.ExecStart
          )
          # The node of a machine that names a taints file.
          (toString
            (linux (links // { viasTaints = "/a/taints"; })).systemd.user.services.mycelium.Service.ExecStart
          )
          # The node of a machine that names the file it eases onto.
          (toString
            (linux (links // { easesOntoFile = "/a/eases-onto"; }))
            .systemd.user.services.mycelium.Service.ExecStart
          )
          # The node of a machine that names a network it guards, whose
          # line names the flag once the lock's mycelium does
          # (placement/guards.nix), so the lock that takes the word is
          # held to a node that takes it, with a value.
          (toString
            (linux (links // { guards = [ "a-network" ]; })).systemd.user.services.mycelium.Service.ExecStart
          )
        ]
      );
      # Each flag of a line, with whether a value follows it there.
      said =
        words:
        lib.concatLists (
          lib.imap0 (
            at: word:
            # A Linux line opens with its start script's words, which `--`
            # ends, so that is no flag of the node's.
            lib.optional (lib.hasPrefix "--" word && word != "--") {
              flag = word;
              valued = at + 1 < lib.length words && !(lib.hasPrefix "--" (lib.elemAt words (at + 1)));
            }
          ) words
        );
      flagged = lib.unique (lib.concatMap said lines);
      flags = lib.unique (map (one: one.flag) flagged);
      valued = map (one: one.flag) (lib.filter (one: one.valued) flagged);
      bare = map (one: one.flag) (lib.filter (one: !one.valued) flagged);
      locked = self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
      mycelium = lib.getExe locked;
    in
    # Kept in Nix because its flags and node come from this evaluation,
    # and a script of its own would only be handed them back as words.
    pkgs.runCommandLocal "mycelium-node-takes-its-flags" { } ''
      { ${mycelium} node --help && ${mycelium} --help; } > help # the root's lists what every command takes
      for flag in ${lib.escapeShellArgs flags}; do
        # The whole flag, so one dropped beside a longer one, as --ssh
        # beside --ssh-option, isn't taken as there.
        grep -q -E -e "(^|[[:space:]])$flag([[:space:]=,]|\$)" help \
          || { echo "mycelium node doesn't take $flag"; exit 1; }
      done
      # clap's help names a flag's value after it, as --flag <VALUE>, and one
      # it takes only after an =, as --flag=<VALUE>, which a line can't give.
      for flag in ${lib.escapeShellArgs valued}; do
        grep -q -E -e "(^|[[:space:]])$flag \[?<" help \
          || { echo "mycelium node takes no value after $flag, which is given one"; exit 1; }
      done
      for flag in ${lib.escapeShellArgs bare}; do
        ! grep -q -E -e "(^|[[:space:]])$flag[ =]<" help \
          || { echo "mycelium node wants a value after $flag, which is given none"; exit 1; }
      done
      touch $out
    '';

  # Each Linux node's unit tells its start script the node's own state
  # folder, a further realm's its own, the build it holds, the take key
  # the account sets, or none, and the store a build it starts must be
  # an entry of, so the service manager's environment can't name another.
  # A key is refused where the node's own build would say no revision:
  # core's own build says none, and a node judges each take by its own,
  # so it would take any signed build however old and never let a
  # taken one go for what a switch brings.
  mycelium-unit-gives-its-node-its-link-and-key =
    let
      wordsOf = node: lib.splitString " " node;
      home = (linux links).home.homeDirectory;
      keyed =
        toString
          (linux (links // { takeKey = "cache-1:key="; })).systemd.user.services.mycelium.Service.ExecStart;
      # The keys beside the first follow it in the one word, a space
      # between them; with no first they are refused, since a node with
      # no first key takes no build.
      startOf = given: toString (linux (links // given)).systemd.user.services.mycelium.Service.ExecStart;
      alsoKeyed = startOf {
        takeKey = "cache-1:key=";
        takeKeysAlso = [
          "cache-2:key="
          "cache-3:key="
        ];
      };
      refusesAlso =
        given:
        lib.any (check: !check.assertion && lib.hasPrefix "jitsusama.mycelium.takeKeysAlso" check.message)
          (linux (links // given)).assertions;
      alsoAlone = refusesAlso { takeKeysAlso = [ "cache-2:key=" ]; };
      alsoBeside = refusesAlso {
        takeKey = "cache-1:key=";
        takeKeysAlso = [ "cache-2:key=" ];
      };
      # A key asks a build that says its commit: refused with none named
      # for the nodes and with core's own named, which says none, and
      # taken with one a core names by its commit, or with no key.
      refusesKey =
        given:
        lib.any (
          check: !check.assertion && lib.hasPrefix "jitsusama.mycelium.takeKey is set" check.message
        ) (linux (links // given)).assertions;
      keyAlone = refusesKey { takeKey = "cache-1:key="; };
      keyUnnamed = refusesKey {
        takeKey = "cache-1:key=";
        nodeFrom = self.lib.mycelium;
      };
      keyNamed = refusesKey {
        takeKey = "cache-1:key=";
        nodeFrom = self.lib.myceliumNamed;
      };
      noKey = refusesKey { };
      # The date is read, not only found: a node named at a count that
      # is no date says no revision either, and one that is, is taken.
      keyUndated = refusesKey {
        takeKey = "cache-1:key=";
        nodeFrom = self.lib.mycelium // {
          lastModified = 0;
        };
      };
      keyDated = refusesKey {
        takeKey = "cache-1:key=";
        nodeFrom = self.lib.mycelium // {
          lastModified = 1700000000;
        };
      };
      # Where no node is given the key, nothing is refused: a Mac's
      # node is handed none, and an account in no realm runs no node.
      refusesKeyOf =
        account:
        lib.any (
          check: !check.assertion && lib.hasPrefix "jitsusama.mycelium.takeKey is set" check.message
        ) account.assertions;
      keyOnAMac = refusesKeyOf (mac (links // { takeKey = "cache-1:key="; }));
      keyInNoRealm = refusesKeyOf (linux {
        takeKey = "cache-1:key=";
      });
      locked = self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
      # Each start opens with the script, then the node's state folder,
      # its own build and its key, and roots that build: its string
      # context still names the locked build's derivation.
      opens =
        node: state: key:
        lib.hasSuffix "/bin/starts-its-link" (lib.head (wordsOf node))
        &&
          lib.drop 1 (lib.take 5 (wordsOf node)) == [
            state
            "${locked}"
            key
            "--"
          ]
        && builtins.getContext node ? ${builtins.unsafeDiscardStringContext locked.drvPath};
    in
    holds "mycelium-unit-gives-its-node-its-link-and-key"
      "A Linux node's unit gave its start script another state folder, build, take key or store than its own, no longer roots its own build, took keys beside no first key, or took a key where its own build says no commit."
      (
        lib.elem "STARTS_ITS_LINK_STORE=${builtins.storeDir}" (linux links)
        .systemd.user.services.mycelium.Service.Environment
        && opens linuxNode "%S/mycelium" "''"
        && opens otherNode "${home}/.local/state/mycelium/other" "''"
        && opens keyed "%S/mycelium" "'cache-1:key='"
        && lib.hasInfix " 'cache-1:key= cache-2:key= cache-3:key=' -- " alsoKeyed
        && alsoAlone
        && !alsoBeside
        && keyAlone
        && keyUnnamed
        # Core's named build says a commit only where one dates the tree.
        && keyNamed == !coreDated
        && !noKey
        && keyUndated
        && !keyDated
        && !keyOnAMac
        && !keyInNoRealm
      );

  # A take key is one key as nix writes it, NAME:KEY, so a key with a
  # space, a second key beside it, or a word systemd's ExecStart would
  # rewrite (% and $) is refused before any unit is written, and the
  # key it takes is taken, so the refusals aren't of every key.
  mycelium-takes-one-key-as-nix-writes-it =
    let
      starts =
        key:
        (builtins.tryEval (
          builtins.deepSeq (toString
            (linux (links // { takeKey = key; })).systemd.user.services.mycelium.Service.ExecStart
          ) true
        )).success;
      startsAlso =
        key:
        (builtins.tryEval (
          builtins.deepSeq (toString
            (linux (
              links
              // {
                takeKey = "cache-1:key=";
                takeKeysAlso = [ key ];
              }
            )).systemd.user.services.mycelium.Service.ExecStart
          ) true
        )).success;
      # A key beside the first is held to the same shape, since a word
      # with a space among them would read as one key more.
      alsoLetIn = lib.filter startsAlso [
        "cache-2:key= "
        "cache-2:key= cache-3:key="
        "cache%2:key="
        "cache-2:$key="
        "cache-2"
        ""
      ];
      letIn = lib.filter starts [
        "cache-1:key= "
        "cache-1:key= cache-2:key="
        "cache-1:key=,cache-2:key="
        "cache%1:key="
        "cache-1:$key="
        "cache-1"
      ];
    in
    holds "mycelium-takes-one-key-as-nix-writes-it"
      "A take key not one key as nix writes it was let into the node's unit, first or beside the first, or the one it takes was refused: ${
        lib.concatStringsSep ", " (letIn ++ map (key: "beside the first, ${key}") alsoLetIn)
      }"
      (
        letIn == [ ]
        && alsoLetIn == [ ]
        && starts "cache-1:key="
        && starts "cache.example.org-1:6NCHdD59X431o0gWypbM+rAU/bJ16ZPMQFGspcDShjY="
        && startsAlso "cache.example.org-2:6NCHdD59X431o0gWypbM+rAU/bJ16ZPMQFGspcDShjY="
      );

  # Every act Joel takes on his cells is on all four of his surfaces, the
  # mycelium command, a pi session, the map and the launcher, or owed by a
  # cell by a time, or waived for a reason (surfaces/acts.toml): Joel,
  # 2026-11-24, "any interface i'm in should be directly engagable to a
  # meaningful level". Where the table says a surface has an act, the file
  # it names holds its words, or the locked mycelium's help for the command
  # says them; a pi tool is taken by its name, since the harness isn't an
  # input. Where a surface lists its acts in a file, an act there the table
  # doesn't name fails, so one a surface gains is seen; the launcher's
  # session row and the map's ways out of a cell are read. So it can't pass by reading nothing,
  # each way of straying is shown to fail first, beside a clean act that
  # passes, so each fails on its own fault alone. It proves
  # each act's words are where the table says, not that the code offers or
  # works it, nor that an act is worded alike on each surface.
  mycelium-surfaces-stay-even =
    let
      table = ./surfaces/acts.toml;
      read = builtins.fromTOML (builtins.readFile table);
      acts = read.act;
      named = lib.unique (
        lib.concatMap (
          act:
          lib.concatMap (
            surface:
            let
              has = act.${surface}.has or { };
            in
            lib.optional (has ? file) has.file
          ) (lib.attrNames act)
        ) acts
        ++ map (offered: offered.file) (read.offered or [ ])
        # The strays' own files, named here so they don't rest on the table;
        # nowhere.ts is never there, so the gone stray goes through kept.
        ++ [
          "modules/mycelium/site/opened.ts"
          "modules/mycelium/site/nowhere.ts"
          "modules/quickshell/launcher/words/agents.json"
        ]
      );
      # Only the files the table names, so an edit elsewhere rebuilds nothing.
      # One renamed away is left out rather than stopping evaluation, so the
      # check says which is gone.
      kept = file: lib.fileset.maybeMissing (../.. + "/${file}");
      root = lib.fileset.toSource {
        root = ../..;
        fileset = lib.fileset.unions (map kept named);
      };
      locked = self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
      check = "${lib.getExe pkgs.python3} ${./surfaces/stays-even.py}";
      # An act on each surface, with what one of them says in place of the
      # rest, as a table of one act gives it. Only the wayless act leaves
      # out the way to it every surface takes. The clean act, which strays
      # nowhere, must pass, so each stray fails on its own fault alone.
      clean = act "clean" ''
        [act.cli]
        waived = "no window to raise"
        [act.launcher]
        waived = "none"
      '';
      act =
        name: says:
        pkgs.writeText "${name}.toml" ''
          [[act]]
          name = "go"
          says = "go to a cell"
          ${lib.optionalString (name != "wayless") ''through = "the launcher's go"''}
          [act.session.has]
          tool = "mesh_read"
          [act.map.has]
          file = "modules/mycelium/site/opened.ts"
          holds = "its window"
          ${says}
        '';
      # A help that wraps inside the phrase its act holds, as mycelium's
      # 60 columns may, so the check must read across the line.
      wrapped = act "wrapped" ''
        [act.cli.has]
        command = "steer"
        holds = "pause, resume, stop or close"
        [act.launcher]
        waived = "none"
      '';
      wraps = pkgs.writeShellScript "mycelium" ''
        printf '%s\n' 'Or it does something, as its act: pause, resume,' '  stop or close; fill, putting its text'
      '';
      # Each way of straying the check has to catch, with what it says.
      strays = [
        {
          table = act "gone" ''
            [act.cli]
            waived = "no window to raise"
            [act.launcher.has]
            file = "modules/mycelium/site/nowhere.ts"
            holds = "Go"
          '';
          says = "go on the launcher: modules/mycelium/site/nowhere.ts isn't there";
        }
        {
          table = act "ownerless" ''
            [act.cli]
            waived = "no window to raise"
            [act.launcher.owed]
            by = "soon"
            due = "2026-11-24 17:00"
          '';
          says = "go on the launcher is owed by no cell's address";
        }
        {
          table = act "helpless" ''
            [act.cli.has]
            command = "flies"
            holds = "to the moon"
            [act.launcher]
            waived = "none"
          '';
          says = "go on the mycelium command: mycelium flies --help failed, exited";
        }
        {
          table = act "whyless" ''
            [act.cli]
            waived = "no window to raise"
            [act.launcher.owed]
            by = "KP0L6A"
            due = "2026-11-24 17:00"
          '';
          says = "go on the launcher is owed with no why";
        }
        {
          table = act "unpadded" ''
            [act.cli]
            waived = "no window to raise"
            [act.launcher.owed]
            by = "KP0L6A"
            due = "2026-11-24 9:00"
            why = "soon"
          '';
          says = "go on the launcher is owed with no due time";
        }
        {
          table = act "unoffered" ''
            [act.cli]
            waived = "no window to raise"
            [act.launcher]
            waived = "none"
            [[offered]]
            surface = "launcher"
            file = "modules/quickshell/launcher/words/agents.json"
            pattern = '"id": "verb:agent:([a-z-]+)"'
            [offered.acts]
            switch = "go"
            take-back = "go"
            pause = "go"
            resume = "go"
            wake = "go"
            stop = "go"
            close = "go"
          '';
          says = "what the launcher lists: talk is no act of the table, nor set apart";
        }
        {
          table = act "unlisted" ''
            [act.cli]
            waived = "no window to raise"
            [act.launcher]
            waived = "none"
            [[offered]]
            surface = "launcher"
            file = "modules/quickshell/launcher/words/agents.json"
            pattern = '"id": "verb:agent:([a-z-]+)"'
            [offered.acts]
            switch = "go"
            talk = "go"
            take-back = "go"
            pause = "go"
            resume = "go"
            wake = "go"
            stop = "go"
            close = "go"
            gone = "go"
          '';
          says = "launcher/words/agents.json no longer lists gone";
        }
        {
          table = act "misaimed" ''
            [act.cli]
            waived = "no window to raise"
            [act.launcher]
            waived = "none"
            [[offered]]
            surface = "launcher"
            file = "modules/quickshell/launcher/words/agents.json"
            pattern = '"id": "verb:agent:([a-z-]+)"'
            [offered.acts]
            switch = "went"
            talk = "go"
            take-back = "go"
            pause = "go"
            resume = "go"
            wake = "go"
            stop = "go"
            close = "go"
          '';
          says = "switch is said to be went, no act of the table";
        }
        {
          table = act "unmatched" ''
            [act.cli]
            waived = "no window to raise"
            [act.launcher]
            waived = "none"
            [[offered]]
            surface = "launcher"
            file = "modules/quickshell/launcher/words/agents.json"
            pattern = '"id": "verb:nobody:([a-z-]+)"'
          '';
          says = "agents.json lists no act, as";
        }
        {
          table = act "left-out" ''
            [act.cli]
            waived = "no window to raise"
          '';
          says = "go on the launcher: the table leaves it out";
        }
        {
          table = act "not-held" ''
            [act.cli]
            waived = "no window to raise"
            [act.launcher.has]
            file = "modules/mycelium/site/opened.ts"
            holds = "Never Said Anywhere"
          '';
          says = ''go on the launcher: modules/mycelium/site/opened.ts doesn't hold "Never'';
        }
        {
          table = act "not-helped" ''
            [act.cli.has]
            command = "steer"
            holds = "flies to the moon"
            [act.launcher]
            waived = "none"
          '';
          says = ''go on the mycelium command: mycelium steer --help doesn't say "flies'';
        }
        {
          table = act "undue" ''
            [act.cli]
            waived = "no window to raise"
            [act.launcher.owed]
            by = "KP0L6A"
            why = "soon"
          '';
          says = "go on the launcher is owed with no due time";
        }
        {
          table = act "twice" ''
            [act.cli]
            waived = "no window to raise"
            owed = { by = "KP0L6A", due = "2026-11-24 17:00", why = "soon" }
            [act.launcher]
            waived = "none"
          '';
          says = "go on the mycelium command says owed and waived, not one";
        }
        {
          table = act "reasonless" ''
            [act.cli]
            waived = ""
            [act.launcher]
            waived = "none"
          '';
          says = "go on the mycelium command: its waived is malformed or gives no reason";
        }
        {
          table = act "elsewhere" ''
            [act.cli]
            waived = "no window to raise"
            [act.launcher]
            waived = "none"
            [act.phone]
            waived = "none"
          '';
          says = "go names phone, which isn't a surface";
        }
        {
          table = act "wayless" ''
            [act.cli]
            waived = "no window to raise"
            [act.launcher]
            waived = "none"
          '';
          says = "go doesn't say the way to it every surface takes";
        }
      ];
    in
    # Kept in Nix because each line runs the check on a table Nix wrote, or
    # loops over the strays Nix lists, so the script is only their glue.
    pkgs.runCommandLocal "mycelium-surfaces-stay-even" { } ''
      strays() {
        if ${check} "$1" ${root} ${lib.getExe locked} > said; then
          echo "The surfaces check passed on $1, which strays."
          exit 1
        fi
        if ! grep -qF -- "$2" said; then
          echo "On $1 the surfaces check didn't say: $2"
          cat said
          exit 1
        fi
      }
      if ! ${check} ${clean} ${root} ${lib.getExe locked} > said; then
        echo "The surfaces check refused the clean act, so no stray shows its own fault."
        cat said
        exit 1
      fi
      if ! ${check} ${wrapped} ${root} ${wraps} > said; then
        echo "The surfaces check refused a phrase its help wraps across a line."
        cat said
        exit 1
      fi
      ${lib.concatMapStrings (stray: ''
        strays ${stray.table} ${lib.escapeShellArg stray.says}
      '') strays}
      ${check} ${table} ${root} ${lib.getExe locked}
      touch $out
    '';

  # The swarm's teams complete in a real zsh, asked of a stand-in node
  # (tests/completion.zsh).
  mycelium-completes-its-teams-in-zsh =
    pkgs.runCommandLocal "mycelium-completes-its-teams-in-zsh" { nativeBuildInputs = [ pkgs.zsh ]; }
      ''
        export HOME=$PWD
        zsh -f ${./tests/completion.zsh} ${./completion.zsh}
        touch $out
      '';

  # Every realm's node runs among the sessions, and what it swaps out stays
  # compressed in memory rather than going to disk, as the sessions' kitty's
  # does, so a wake after a quiet spell faults back from memory. On
  # 2026-11-26 a node held 1.43 GB in swap, 25 KB of it in zswap, the kernel
  # having reclaimed it past its floor 3,986,771 times; while the disk was
  # busiest, 12 of 41 calls to it took 1.8 to 44 s. With writeback off, 38
  # of 40 calls took under 0.7 s through the same load, and none hung. The
  # machine's own node keeps a hard floor there, which agents.slice's own
  # hard floor covers, or the kernel would keep none of it: on 2026-11-28
  # the sessions filled their ceiling and the node was reclaimed with them.
  # A further realm's node keeps none.
  mycelium-runs-among-the-sessions =
    let
      machine =
        (bareNixos [
          self.nixosModules.workstation
          self.nixosModules.slices
          { home-manager.users.someone.jitsusama.mycelium = both; }
        ]).config;
      agents = machine.systemd.user.slices.agents.sliceConfig;
      mib =
        size:
        if lib.hasSuffix "G" size then
          lib.toInt (lib.removeSuffix "G" size) * 1024
        else
          lib.toInt (lib.removeSuffix "M" size);
    in
    holds "mycelium-runs-among-the-sessions"
      "A mycelium node runs outside agents.slice, where its wakeups preempt Joel's programs, or writes its swapped memory out to disk, where a wake waits to read it back, or the machine's own node keeps no hard floor agents.slice covers."
      (
        (bothLinux.mycelium.Service.MemoryMin or null) == "2560M"
        && (bothLinux.mycelium.Service.MemoryLow or null) == "3G"
        && !(bothLinux.mycelium-other.Service ? MemoryMin)
        && mib agents.MemoryMin >= mib bothLinux.mycelium.Service.MemoryMin + 3 * 512
        &&
          lib.all
            (
              node:
              (node.Service.Slice or null) == "agents.slice"
              && (node.Service.MemoryZSwapWriteback or true) == false
            )
            [
              bothLinux.mycelium
              bothLinux.mycelium-other
            ]
      );

  mycelium-serves-the-harness-files =
    holds "mycelium-serves-the-harness-files"
      "A realm's node doesn't serve its realm's open and ended quests, restore list, runs, landings, needs and talks from that realm's folders, the machine's waiting, verdicts, queue, the void's answers, the balance's latest reading and the vita's latest count aren't served by the home realm's node alone, a node reads its cells' waits from any folder but the waiting one the home realm's node serves, or a node on a Mac doesn't restart when what it serves changes."
      (
        let
          state = "/home/someone/.local/state";
          serves = realm: builtins.fromJSON (linux both).xdg.configFile."mycelium/serves-${realm}.json".text;
        in
        serves "home" == {
          quest = {
            file = "${state}/pi/agentic-harness.pi/quest-workflow/quests.json";
            records = "quests";
            key = "id";
          };
          ended-quest = {
            file = "${state}/pi/agentic-harness.pi/quest-workflow/ended.json";
            records = "quests";
            key = "id";
          };
          restore = {
            file = "${state}/pi/restore.json";
            records = "sessions";
            key = "id";
          };
          run = {
            folder = "${state}/pi/agentic-harness.pi/mesh-workflow/runs";
            records = "runs";
            key = "id";
          };
          landing = {
            file = "${state}/pi/agentic-harness.pi/mesh-workflow/landings.json";
            records = "landings";
            key = "key";
          };
          need = {
            file = "${state}/pi/agentic-harness.pi/mesh-workflow/needs.json";
            records = "needs";
            key = "need";
          };
          talk.talks = "${state}/pi/agentic-harness.pi/steer";
          waiting = {
            folder = "${state}/mission/waiting";
            records = "items";
            key = "id";
            or = "title";
            by = "quest";
          };
          verdict = {
            file = "${state}/mission/verdicts.json";
            records = "items";
          };
          job = {
            file = "jobs/queue.json";
            within = "runtime";
            records = "jobs";
            key = "id";
          };
          queue = {
            file = "jobs/queue.json";
            within = "runtime";
            whole = true;
          };
          void-answers = {
            file = "${state}/void/answers.jsonl";
            whole = true;
          };
          balance = {
            file = "${state}/mycelium/balance/now.json";
            whole = true;
          };
          vita = {
            file = "${state}/mycelium/vita/now.json";
            whole = true;
          };
        }
        &&
          serves "other" == {
            quest = {
              file = "${state}/pi/agentic-harness.pi/realms/other/quest-workflow/quests.json";
              records = "quests";
              key = "id";
            };
            ended-quest = {
              file = "${state}/pi/agentic-harness.pi/realms/other/quest-workflow/ended.json";
              records = "quests";
              key = "id";
            };
            restore = {
              file = "${state}/pi/agentic-harness.pi/realms/other/restore.json";
              records = "sessions";
              key = "id";
            };
            run = {
              folder = "${state}/pi/agentic-harness.pi/realms/other/mesh-workflow/runs";
              records = "runs";
              key = "id";
            };
            landing = {
              file = "${state}/pi/agentic-harness.pi/realms/other/mesh-workflow/landings.json";
              records = "landings";
              key = "key";
            };
            need = {
              file = "${state}/pi/agentic-harness.pi/realms/other/mesh-workflow/needs.json";
              records = "needs";
              key = "need";
            };
            talk.talks = "${state}/pi/agentic-harness.pi/realms/other/steer";
          }
        # Each realm's node reads its cells' waits, for their forages, from
        # the one folder the launcher writes and the home node serves.
        && lib.hasInfix "--waiting ${state}/mission/waiting --serves /home/someone/.config/mycelium/serves-other.json --health-socket %t/daemons/system.sock" otherNode
        && !(apart.xdg.configFile ? "mycelium/serves-home.json")
        # A Linux node reads its serves file only as it starts, which no
        # switch does (units.nix): what it serves changes at its next
        # start, a restart someone asks for. On a Mac, launchd reloads an
        # agent only when its own file changes, so what the node serves is
        # written into it.
        &&
          lib.all
            (
              realm:
              (mac both).launchd.agents.${
                if realm == "home" then "mycelium" else "mycelium-${realm}"
              }.config.EnvironmentVariables.MYCELIUM_SERVES or null
              == builtins.hashString "sha256" (mac both).xdg.configFile."mycelium/serves-${realm}.json".text
            )
            [
              "home"
              "other"
            ]
      );

  # Each of a machine's nodes carries in its machine record what the system
  # daemon says of the machine, so every machine of the realm sees how it
  # stands: on Linux from the runtime folder, and on a Mac, which has none,
  # from the account's state folder. A machine naming none carries nothing.
  mycelium-says-how-its-machine-stands =
    holds "mycelium-says-how-its-machine-stands"
      "A machine's node, in its home realm or a further one, isn't given the system daemon's socket where that machine's daemon serves, or a machine naming none is given one anyway."
      (
        let
          health = [
            "--health-socket"
            "%t/daemons/system.sock"
          ];
          linuxWords = service: lib.splitString " " (toString service.Service.ExecStart);
          macSocket = "${(mac links).xdg.stateHome}/daemons/system.sock";
        in
        lib.hasInfix (lib.concatStringsSep " " health) linuxNode
        && lib.hasInfix (lib.concatStringsSep " " health) otherNode
        && lib.hasInfix "--health-socket ${macSocket}" (toString macNode)
        && lib.hasInfix "--health-socket ${macSocket}" (
          toString (mac both).launchd.agents.mycelium-other.config.ProgramArguments
        )
        && !(lib.elem "--health-socket" (
          linuxWords (linux (links // { healthSocket = null; })).systemd.user.services.mycelium
        ))
        && lib.hasInfix "--health-socket /run/elsewhere.sock" (
          toString
            (linux (links // { healthSocket = "/run/elsewhere.sock"; }))
            .systemd.user.services.mycelium.Service.ExecStart
        )
      );

  # Each of a machine's nodes is given its realm's kit, the tools every
  # session and run it starts finds first on its path: the shared ones, and
  # whatever the machine adds, as one folder in the store, since its tools go
  # first for agents too and nothing an agent writes may change them. A
  # node whose system links its account's packages, a Mac's as a Linux
  # machine's, is given the kit by the link that system writes to the
  # folder, a path only root repoints: a switch that changes the kit
  # moves the link and no word of the node, so a session the node holds,
  # which is told the kit by that path, finds the tools laid since, and
  # a Mac's node, which a switch starts again when a word of it moves, is
  # started again by no change to a kit. A Mac's node so given is started
  # through what roots the folder its link leads to, in its own state
  # folder, and then becomes the node. A node whose home can't ask its
  # system is given the folder itself.
  mycelium-carries-the-realms-kit =
    holds "mycelium-carries-the-realms-kit"
      "A machine's node, in its home realm or a further one, isn't given its realm's kit last among its words (a node whose system links its account's packages, on Linux or on a Mac, by the link under /etc/profiles/per-user, and any other by the kit's folder in the store), the system of either doesn't link the folder the kits' links lie in, a changed kit moves a word of a linked node or leaves its links as they were, a Mac's node given a link isn't started through what roots the folder that link leads to in its own state folder under its agent's name, the kit lacks the shared tools (a curl speaking wss:// among them) or what the machine adds, it takes git or gh from an account that may wrap its own, or a machine emptying its kit gives one anyway."
      (
        let
          stored = realm: "${builtins.storeDir}/[a-z0-9]{32}-mycelium-kit-${realm}";
          linked = realm: "/etc/profiles/per-user/someone/share/mycelium/kits/${realm}";
          kitted = at: words: builtins.match ".* --kit ${at}" words != null;
          start = home: toString home.systemd.user.services.mycelium.Service.ExecStart;
          # The links to its kits a home lays among its packages, by
          # where the store holds them.
          laid = home: map (build: build.outPath) (kitLinks home);
          # A machine whose home asks its system nothing, and one whose
          # kit holds a tool more.
          asksNothing = account (bareNixos [
            self.nixosModules.workstation
            { home-manager.users.someone.jitsusama.mycelium = links; }
            untold
          ]);
          holdsMore = linux (links // { kit = [ pkgs.hello ]; });
          macHoldsMore = mac (links // { kit = [ pkgs.hello ]; });
          macStart = home: agent: home.launchd.agents.${agent}.config.ProgramArguments;
          # What a Mac's node given its kit by a link is started
          # through: the program that roots what the link leads to, the
          # root in the node's state folder under its agent's name, the
          # link, and then the node's own words.
          rootsFirst =
            home: agent: realm:
            let
              words = macStart home agent;
            in
            lib.hasPrefix "${builtins.storeDir}/" (lib.head words)
            && lib.hasSuffix "/bin/roots-its-kit" (lib.head words)
            &&
              lib.take 3 (lib.tail words) == [
                "${home.xdg.stateHome}/mycelium/${agent}.kit"
                (linked realm)
                "--"
              ]
            && lib.hasSuffix "/bin/mycelium" (lib.elemAt words 4);
          linuxSystem = bareNixos [
            self.nixosModules.workstation
            { home-manager.users.someone.jitsusama.mycelium = links; }
          ];
          macSystem = bareDarwin [
            self.darwinModules.workstation
            { home-manager.users.someone.jitsusama.mycelium = links; }
          ];
          # Tools by name, since the machines here are Linux ones whatever
          # system runs the checks, so a Mac's own packages never match.
          names = map lib.getName;
          # mycelium itself by what it is, since nixpkgs holds another program
          # of that name.
          shares =
            system: kit:
            lib.elem self.lib.mycelium.packages.${system}.default kit
            && lib.all (tool: lib.elem tool (names kit)) [
              "jq"
              "ripgrep"
              "websocat"
            ]
            # A curl speaking wss://, which a Mac's websocat can't over TLS 1.3.
            && lib.any (
              tool: lib.getName tool == "curl" && lib.elem "--enable-websockets" (tool.configureFlags or [ ])
            ) kit
            && !(lib.any (tool: lib.elem tool (names kit)) [
              "gh"
              "git"
              "git-lfs"
            ]);
          adding = linux (
            both
            // {
              kit = [ pkgs.hello ];
              alsoJoins.other = {
                links = [ "two" ];
                kit = [ pkgs.cowsay ];
              };
            }
          );
        in
        kitted (linked "personal") linuxNode
        && kitted (linked "other") otherNode
        && kitted (linked "personal") (toString macNode)
        && kitted (linked "other") (toString (macStart (mac both) "mycelium-other"))
        && rootsFirst (mac links) "mycelium" "personal"
        && rootsFirst (mac both) "mycelium-other" "other"
        && kitted (stored "personal") (start asksNothing)
        && lib.elem "/share/mycelium" linuxSystem.config.environment.pathsToLink
        && lib.elem "/share/mycelium" macSystem.config.environment.pathsToLink
        && start holdsMore == linuxNode
        && macStart macHoldsMore "mycelium" == macNode
        && laid (linux links) != [ ]
        && laid holdsMore != laid (linux links)
        && laid (mac links) != [ ]
        && laid macHoldsMore != laid (mac links)
        && laid asksNothing == [ ]
        && shares "x86_64-linux" (linux links).jitsusama.mycelium.kit
        && shares "aarch64-darwin" (mac links).jitsusama.mycelium.kit
        && shares "x86_64-linux" (linux both).jitsusama.mycelium.alsoJoins.other.kit
        && shares "x86_64-linux" adding.jitsusama.mycelium.kit
        && lib.elem "hello" (names adding.jitsusama.mycelium.kit)
        && lib.elem "cowsay" (names adding.jitsusama.mycelium.alsoJoins.other.kit)
        && !(lib.elem "cowsay" (names adding.jitsusama.mycelium.kit))
        && !(lib.hasInfix "--kit" (
          toString
            (linux (links // { kit = lib.mkForce [ ]; })).systemd.user.services.mycelium.Service.ExecStart
        ))
      );

  # A machine that names a build for its nodes apart from the core its
  # modules come from (`nodeFrom`) means its nodes to stay as they are
  # while core moves: a Mac's node is started again by any switch that
  # moves a word of it, and whatever starts a Linux node again at a
  # switch reads its unit to tell whether it moved. So a move of the
  # modules that changes neither the node's build nor what it declares
  # leaves the unit of each node as it was, whole: here the modules are
  # built from a mycelium whose command is another build, as every change
  # to the crate makes it, with a tool more in each kit, and the node is
  # told pi's reader by the link the system lays, as such a machine says
  # it. On a Mac no word of the node names the store but what roots its
  # kit, its own build and what it declares. A machine whose home can't
  # ask its system is given each by its store path and is moved, which
  # shows the move is one. What a move of the harness does to the reader
  # is read from its words alone, which name no store path, and a move
  # of nixpkgs, which moves the programs a unit runs, is no part of this.
  mycelium-a-module-move-starts-no-named-node =
    holds "mycelium-a-module-move-starts-no-named-node"
      "A machine that names a build for its nodes, built from modules whose own mycelium command is another build and whose kits hold a tool more, has another unit for its home realm's node or a further one's than before, on Linux or on a Mac, though the node's build and what it declares are as they were; a Mac's node there names the store in a word that isn't what roots its kit, its own build or what it declares; the kits laid are no others, so nothing moved; or a machine whose home can't ask its system, given each by its store path, keeps its start."
      (
        let
          # The modules' own mycelium with its command another build on
          # every system, as a change to the crate leaves it.
          moved = self.lib.mycelium // {
            packages = lib.mapAttrs (
              _: builds:
              builds
              // {
                default = builds.default.overrideAttrs (_: {
                  MOVED = "1";
                });
              }
            ) self.lib.mycelium.packages;
          };
          reader = [ "/etc/profiles/per-user/someone/share/mycelium/readers/recalls" ];
          # What a machine holding its nodes apart says: the build, and
          # the reader by the link.
          named = both // {
            nodeFrom = self.lib.mycelium;
            recallsWith = reader;
            declares = declaring;
          };
          # The same with a tool more in each realm's kit.
          more = named // {
            kit = [ pkgs.hello ];
            alsoJoins.other = both.alsoJoins.other // {
              kit = [ pkgs.cowsay ];
            };
          };
          before = bare: role: account (machineFrom bare role self.lib.mycelium named);
          after = bare: role: account (machineFrom bare role moved more);
          linuxBefore = before bareNixos self.nixosModules.workstation;
          linuxAfter = after bareNixos self.nixosModules.workstation;
          macBefore = before bareDarwin self.darwinModules.workstation;
          macAfter = after bareDarwin self.darwinModules.workstation;
          # A machine whose home asks its system nothing, before and after.
          alone =
            input: settings:
            account (bareNixos [
              self.nixosModules.workstation
              {
                home-manager.users.someone = {
                  disabledModules = [ (toString ./home.nix) ];
                  imports = [ (lib.modules.importApply ./home.nix { mycelium = input; }) ];
                  jitsusama.mycelium = settings;
                };
              }
              untold
            ]);
          laid = home: map (build: build.outPath) (kitLinks home);
          unit = home: name: home.systemd.user.services.${name};
          agent = home: name: home.launchd.agents.${name}.config;
          # Each word of a Mac's node that names the store, by what it is.
          stored =
            home: name:
            map (
              word:
              if lib.hasSuffix "/bin/roots-its-kit" word then
                "roots"
              else if lib.hasSuffix "/bin/mycelium" word then
                "node"
              else if lib.hasSuffix "-mycelium-declared.json" word then
                "declared"
              else
                word
            ) (lib.filter (lib.hasInfix "${builtins.storeDir}/") (agent home name).ProgramArguments);
        in
        unit linuxBefore "mycelium" == unit linuxAfter "mycelium"
        && unit linuxBefore "mycelium-other" == unit linuxAfter "mycelium-other"
        && agent macBefore "mycelium" == agent macAfter "mycelium"
        && agent macBefore "mycelium-other" == agent macAfter "mycelium-other"
        && lib.elem (builtins.toJSON reader) (agent macAfter "mycelium").ProgramArguments
        && lib.hasInfix " --recalls-with ${lib.escapeShellArg (builtins.toJSON reader)} " (
          toString (unit linuxAfter "mycelium").Service.ExecStart
        )
        &&
          stored macAfter "mycelium" == [
            "roots"
            "node"
            "declared"
          ]
        && laid linuxBefore != [ ]
        && laid macBefore != [ ]
        && laid linuxBefore != laid linuxAfter
        && laid macBefore != laid macAfter
        &&
          (unit (alone self.lib.mycelium named) "mycelium").Service.ExecStart
          != (unit (alone moved more) "mycelium").Service.ExecStart
      );

  # The tools of the kit a machine of this system is given build here and
  # hold what its sessions reach for, so a tool one system lacks fails on
  # that system's checks, the Mac's included, before a machine of it
  # switches. Core's checks run on these two systems alone.
  mycelium-kit-builds-here =
    let
      machine = if pkgs.stdenv.hostPlatform.isDarwin then mac else linux;
      kit = pkgs.buildEnv {
        name = "mycelium-kit-here";
        paths = (machine links).jitsusama.mycelium.kit;
        pathsToLink = [ "/bin" ];
      };
    in
    pkgs.runCommandLocal "mycelium-kit-builds-here" { } ''
      bash ${./tests/kit-builds-here.sh} ${kit}
      touch "$out"
    '';

  # A kit says when the sources its programs are built from were made,
  # for work that weighs kits to be placed by: the later of the one its
  # machine says of its own inputs and the date of the mycelium it
  # names for its nodes, held to core's own where a node is named
  # ahead of core, as the one line of a plain file `made` at its root,
  # which is how mycelium's node reads it. The mycelium core holds,
  # which the kit's command is built from, says no date, and one it
  # is handed is never said. A count from before 2020
  # began is no date, as an input with edits says 0 or 1, and a kit
  # with none that counts lays no file. Built for this system's
  # machine, since a kit is read where it stands. A count no seconds
  # of this age could be, as one in milliseconds is, is refused as the
  # machine is read, never laid for a kit to outrank every other by.
  # That the node reads the file is held by lines of the locked
  # mycelium's src/facts/kit.rs, not by a run: `made_at` opens `made` at a
  # kit's root, takes its first line and wants digits alone, and one
  # line fills a kit's `made` from it. A lock whose file lacks one of
  # the five stops here, for its reader to be read again.
  mycelium-kit-says-when-its-sources-were-made =
    let
      inherit (pkgs.stdenv.hostPlatform) isDarwin;
      bare = if isDarwin then bareDarwin else bareNixos;
      role = if isDarwin then self.darwinModules.workstation else self.nixosModules.workstation;
      # The kit of the home realm's node on a machine whose core was
      # made at `core`, which names for its nodes a mycelium made at
      # `named`, null for none named, and says `said` of its own
      # inputs. The mycelium core holds is handed a date, which no kit
      # may say: the kit's command is built from it and it says none.
      kitOf =
        core: named: said:
        let
          home = account (bare [
            role
            {
              home-manager.users.someone = {
                disabledModules = [ (toString ./home.nix) ];
                imports = [
                  (lib.modules.importApply ./home.nix {
                    mycelium = self.lib.mycelium // {
                      lastModified = 1900000000;
                    };
                    coreMade = core;
                  })
                ];
                jitsusama.mycelium = links // {
                  kitSourcesMade = said;
                  nodeFrom = if named == null then null else self.lib.mycelium // { lastModified = named; };
                };
              };
            }
          ]);
        in
        kitIn home;
      # The kit a node's start names, its last word: the kit's own
      # folder, or where a home lays links to its kits among its
      # packages, the one of them a node given a link is led to.
      kitIn =
        home:
        let
          laid = kitLinks home;
        in
        if laid != [ ] then
          "${lib.head laid}/share/mycelium/kits/${links.realm}"
        else
          lib.last (
            if isDarwin then
              home.launchd.agents.mycelium.config.ProgramArguments
            else
              lib.splitString " " (toString home.systemd.user.services.mycelium.Service.ExecStart)
          );
      # The kit of a machine built by core's own module, as the flake
      # hands it core's date, naming a node made before core was: it
      # says the node's date where this core says its own, and none
      # where it doesn't, as a tree no commit dates.
      kitHere = kitIn (
        (if isDarwin then mac else linux) (
          links
          // {
            nodeFrom = self.lib.mycelium // {
              lastModified = 1700000000;
            };
          }
        )
      );
      refused = !(builtins.tryEval (kitOf 1900000000 null 1800000000000)).success;
      reads = lib.all (line: lib.elem line (lockedLines "facts/kit.rs")) [
        "    fn made_at(root: &Path) -> Option<i64> {"
        "        let file = root.join(\"made\");"
        "        let line = said.split('\\n').next()?;"
        "            || !line.bytes().all(|byte| byte.is_ascii_digit())"
        "        made: Kit::made_at(&path),"
      ];
      # Each kit beside the date it must say, `none` where it lays no
      # file: core's date, its named node's, what the machine says.
      cases = lib.concatStringsSep " " [
        "${kitOf 1900000000 1700000000 null} 1700000000"
        "${kitOf 1900000000 1700000000 1800000000} 1800000000"
        "${kitOf 1900000000 1800000000 1700000000} 1800000000"
        "${kitOf 1700000000 1800000000 null} 1700000000"
        "${kitOf 1900000000 1 null} none"
        "${kitOf null 1700000000 null} none"
        "${kitOf 1900000000 null 1577836799} none"
        "${kitOf 1900000000 null 1577836800} 1577836800"
        "${kitOf 1900000000 null null} none"
        "${kitHere} ${if coreDated then "1700000000" else "none"}"
      ];
    in
    pkgs.runCommandLocal "mycelium-kit-says-when-its-sources-were-made"
      {
        # What was judged as this was evaluated, for the script to say
        # in its own words where one is not so.
        millisecondsRefused = lib.boolToString refused;
        lockedReaderStands = lib.boolToString reads;
      }
      ''
        bash ${./tests/kit-says-when-made.sh} ${cases}
        touch "$out"
      '';

  # A machine that declares what its node can't measure has it written where
  # mycelium reads it, in mycelium's words; Linux's held sessions outlive
  # their window, the node and a suspend, and a Mac claims none yet. A fenced
  # or strict fence names its system's launcher for an agent's run, which
  # runs pi's strict profile; whether every start goes through it is
  # mycelium's to keep, not this check's. An unfenced one says none, so mycelium
  # refuses it. A machine kept lively says its ceiling, which
  # mycelium-reads-a-lively-ceiling pins to what the lock reads.
  # One that declares nothing has no file, which mycelium reads as unknown.
  mycelium-declares-what-a-machine-says =
    holds "mycelium-declares-what-a-machine-says"
      "What a machine declares, its probes of either kind included, isn't written in mycelium's shape, its node doesn't say whether a call is on there with a-call-is-on asked about that machine alone and named by the root-written profile's link, which holds it, rather than a store path, a held session's outlives isn't each system's, a fence it doesn't say is written, whether pi fences itself isn't written only when a Mac says so beside its fences or isn't refused on Linux, doors it accepts for another machine aren't or take a machine no realm could name, an agent's run in a fenced or strict fence isn't said to start through its system's launcher, Linux's named by its store path and a Mac's by the root-written profile's link, an unfenced one's is, one is when runs are refused, a Mac's account doesn't hold core's own build of it ahead of every other package or holds another package that says pi-fence is its program, a Mac's node is started from words that name a build of it, a Mac whose system doesn't say it links its accounts' packages or whose home can't ask it isn't refused, a Linux home that can't ask or a Mac whose system links them is, a machine of either system can't declare every fence, a machine kept lively doesn't say its ceiling, a memory_full or io_full of 0 and the groups io_full is read from included, one not kept lively says one or one naming no groups names some, or a machine declaring nothing gets a file anyway."
      (
        declared linux == {
          reach = [ "internet" ];
          probes.home.connect = "192.0.2.1:53";
          probes.office.run = declaring.probes.office;
          probes.call.run = (declared linux).probes.call.run;
          outlives = [
            "window_close"
            "node_restart"
            "sleep"
          ];
          costs_money = false;
          inherit (declaring) taints;
          takes_bulk = true;
        }
        &&
          map baseNameOf (declared linux).probes.call.run == [
            "a-call-is-on"
            "--here"
          ]
        &&
          map baseNameOf (declared mac).probes.call.run == [
            "a-call-is-on"
            "--here"
          ]
        && callByLink linux
        && callByLink mac
        && macHoldsItsLauncher
        && macStartsFromNoFence
        && refusesAMacUnlinked
        && (declared mac).outlives == [ ]
        && !((declared linux) ? within)
        && !((declared linux) ? hosts)
        && !((declared linux) ? fence)
        && !((declared linux) ? pi_fences_itself)
        && !((declared linux) ? kept_lively)
        && (declaredAs { keptLively.cpu = 28; }).kept_lively or null == { cpu = 28; }
        && (
          (declaredAs {
            keptLively = {
              cpu = 28;
              memoryAvailable = 1024;
            };
          }).kept_lively or null == {
            cpu = 28;
            memory_available = 1024;
          }
        )
        && (
          (declaredAs {
            keptLively = {
              cpu = 28;
              memoryFull = 3;
            };
          }).kept_lively or null == {
            cpu = 28;
            memory_full = 3;
          }
        )
        # Core writes a memory_full of 0 rather than dropping it as it drops
        # a null, so a ceiling of no memory stall at all is held to.
        && (
          (declaredAs {
            keptLively = {
              cpu = 28;
              memoryAvailable = 1024;
              memoryFull = 0;
            };
          }).kept_lively or null == {
            cpu = 28;
            memory_available = 1024;
            memory_full = 0;
          }
        )
        && (
          (declaredAs {
            keptLively = {
              cpu = 28;
              ioFull = 1;
            };
          }).kept_lively or null == {
            cpu = 28;
            io_full = 1;
          }
        )
        # Core writes an io_full of 0 rather than dropping it, as for
        # memory_full, and leaves out a list naming no groups.
        && (
          (declaredAs {
            keptLively = {
              cpu = 28;
              ioFull = 0;
              ioFullFrom = [ ];
            };
          }).kept_lively or null == {
            cpu = 28;
            io_full = 0;
          }
        )
        && (
          (declaredAs {
            keptLively = {
              cpu = 28;
              ioFull = 1;
              ioFullFrom = [ "agents.slice" ];
            };
          }).kept_lively or null == {
            cpu = 28;
            io_full = 1;
            io_full_from = [ "agents.slice" ];
          }
        )
        && !((launching mac everyKind) ? pi_fences_itself)
        && (saidBy (selfFenced mac)).pi_fences_itself or false
        && (saidBy (selfFenced mac)).fence.strict.runs or null == macLauncher
        && evaluates (selfFenced mac)
        && refusesSelfFencing (selfFenced linux)
        && !refusesSelfFencing (fencedIn linux everyKind { })
        && (
          strictly.fence or null == {
            strict = {
              builders = [ "remote" ];
              forges = [ ];
              secrets = [ ];
              runs = launcher;
            };
          }
        )
        && (
          accepting.fence.none.accepts or null == {
            other-machine = {
              builders = [ ];
              forges = [ ];
              secrets = [ "tokens" ];
            };
          }
        )
        && !misnamed.success
        && (misnamedIf false).success
        && !(misnamedIf true).success
        && (launching linux everyKind).fence.fence.runs or null == launcher
        && (launching linux everyKind).fence.strict.runs or null == launcher
        && !((launching linux everyKind).fence.none ? runs)
        && (launching mac everyKind).fence.fence.runs or null == macLauncher
        && (launching mac everyKind).fence.strict.runs or null == macLauncher
        && !((launching mac everyKind).fence.none ? runs)
        && evaluates (fencedIn mac everyKind { })
        && evaluates (fencedIn linux everyKind { })
        && lib.all (kind: !((launchingWith linux everyKind { fenceRuns = null; }).fence.${kind} ? runs)) [
          "fence"
          "strict"
        ]
        && (
          inVm.within or null == {
            machine = "host-machine";
            file = "/run/host/said.json";
          }
        )
        && (
          hosting.hosts or null == [
            {
              machine = "guest-machine";
              file = "/var/host/said.json";
            }
          ]
        )
        && !(apart.xdg.configFile ? "mycelium/declared.json")
        &&
          (read (saying { home = "an-agent"; }).xdg.configFile."mycelium/declared.json".text).agents == {
            home = "an-agent";
          }
        && !refusesAgents (saying {
          home = "an-agent";
        })
        && refusesAgents (saying {
          elsewhere = "an-agent";
        })
      );

  # A machine says its node takes a bulk stream only where the end a link
  # key's `bulk` ask reaches lands one: a session carried to a machine
  # that says so packs its scratch in parts, and a road that ended in a
  # refusal there would leave them nowhere. So the word is read from the
  # sources of the two builds, never said by a machine's own option: the
  # one its nodes start as and the one its link keys run, core's where
  # it names none. Core's own source is one of the cases, so a change to
  # the arm declaration.nix looks for fails here rather than leaving
  # every machine silent.
  mycelium-declares-that-its-node-takes-a-bulk-stream =
    let
      # What a workstation's account declares where its system says
      # `system` of mycelium.
      under =
        bare: role: system:
        saidBy (
          account (bare [
            role
            { home-manager.users.someone.jitsusama.mycelium.declares = declaring; }
            { jitsusama.mycelium = system; }
          ])
        );
      nixos = under bareNixos self.nixosModules.workstation;
      darwin = under bareDarwin self.darwinModules.workstation;
      # What one declares whose nodes start as `source`.
      started =
        bare: source:
        saidBy (bare {
          declares = declaring;
          nodeFrom = source;
        });
      says = said: said.takes_bulk or null == true;
      silent = said: !(said ? takes_bulk);
      before = [
        (standIn "asks-no-bulk")
        (standIn "older")
      ];
    in
    holds "mycelium-declares-that-its-node-takes-a-bulk-stream"
      "A machine whose nodes and link keys run core's own mycelium doesn't declare that its node takes a bulk stream, on Linux or on a Mac, or one that names for its nodes or for its link keys a source whose ssh.rs lets no bulk ask through, or holds the arm only in a comment, or that has no such file, declares it all the same."
      (
        says (declared linux)
        && says (declared mac)
        && says (nixos { })
        && says (nixos {
          linkEndFrom = self.lib.myceliumNamed;
        })
        && says (started linux self.lib.myceliumNamed)
        && lib.all (
          source:
          silent (started linux source)
          && silent (started mac source)
          && silent (nixos {
            linkEndFrom = source;
          })
          && silent (darwin {
            linkEndFrom = source;
          })
        ) before
      );

  # A machine names, with what it declares, the one unit whose asking
  # carries a session off it. The node compares it letter for letter
  # with the unit of whoever asks and reads no other shape as a unit
  # named, so a path, a space or a line break in it, an empty name and
  # one past 128 characters are refused here, where its writer reads
  # why, rather than written and passed over there.
  mycelium-declares-the-unit-its-sessions-leave-by =
    let
      left =
        bare: unit:
        saidBy (bare {
          declares = declaring // {
            leavesBy = unit;
          };
        });
      taken = bare: unit: (builtins.tryEval (builtins.deepSeq (left bare unit) true)).success;
    in
    holds "mycelium-declares-the-unit-its-sessions-leave-by"
      "The unit a machine says its sessions leave by isn't written with what it declares as mycelium reads it, on Linux or on a Mac, is written where the machine names none, or is taken as a path, with a space or a line break in it, empty or past 128 characters, on Linux or on a Mac."
      (
        (left linux "mover.service").leaves_by or null == "mover.service"
        && (left mac "mover.service").leaves_by or null == "mover.service"
        && !((declared linux) ? leaves_by)
        && !((declared mac) ? leaves_by)
        && taken linux (lib.concatStrings (lib.genList (_: "a") 128))
        && lib.all (unit: !taken linux unit && !taken mac unit) [
          "jobs.slice/mover.service"
          "mover .service"
          "mover\n.service"
          ""
          (lib.concatStrings (lib.genList (_: "a") 129))
        ]
      );

  # A machine names the program its node takes for a surface of the
  # person's apart from what it declares, so a module may name its own
  # program and make no machine declare by it. The node holds both words
  # whole against what the kernel says of whoever asks and reads no other
  # shape as a program named, so a unit with a slash at either end, a
  # program that is no whole path or ends with a slash, and a line break
  # in either are refused here, where its writer reads why, rather than
  # written and passed over there. A program in the store is refused too:
  # its path changes at each switch, under a node that still runs. A
  # Mac's node proves no surface by it, and a Mac is taken and refused
  # as Linux is.
  mycelium-declares-what-proves-a-surface =
    holds "mycelium-declares-what-proves-a-surface"
      "The program a machine says proves a surface of the person's isn't written with what it declares as mycelium reads it, on Linux or on a Mac, is written where the machine names none, gives a machine that declares nothing a file or fails one of its account's assertions, or is taken with a unit that opens or ends with a slash, a program that is no whole path, ends with a slash or stands in the store, a line break or nothing in either, or either word missing, on Linux or on a Mac."
      (
        (provenBy linux proving).proves_surfaces or null == proving
        && (provenBy mac proving).proves_surfaces or null == proving
        && !((declared linux) ? proves_surfaces)
        && !((linux { provesSurfaces = proving; }).xdg.configFile ? "mycelium/declared.json")
        && evaluates (linux {
          provesSurfaces = proving;
        })
        && evaluates (mac {
          declares = declaring;
          provesSurfaces = proving;
        })
        && (proven proving).success
        && (provenOn mac proving).success
        && lib.all (misshapen: !(proven misshapen).success && !(provenOn mac misshapen).success) [
          (proving // { unit = "/background.slice/agents.service"; })
          (proving // { unit = "background.slice/agents.service/"; })
          (proving // { unit = "background.slice/agents.service\n"; })
          (proving // { unit = ""; })
          (proving // { program = "bin/agents"; })
          (proving // { program = "${proving.program}/"; })
          (proving // { program = "${proving.program}\n"; })
          (proving // { program = ""; })
          (proving // { program = "/"; })
          (proving // { program = "${builtins.storeDir}/an-agents/bin/agents"; })
          { inherit (proving) unit; }
          { inherit (proving) program; }
        ]
      );

  # The locked mycelium reads the ceiling a machine kept lively says (as
  # above) into kept_lively, an Option<Lively>, whose fields are those core
  # writes by name and type, in any order since serde reads a struct's
  # fields by name: the held ones, then memory_full, io_full and
  # io_full_from from the lock that first has each; a field serde skips
  # is never read, so it is none of them. Lively may be read whole as a
  # value, each part taken from it by name and read strictly where
  # misshapen, but then its PARTS must name each field it reads. Beside
  # that, no serde attribute may stand over Declared or Lively, a
  # cfg_attr's included, as rename_all, try_from or transparent would read core's
  # words otherwise and deny_unknown_fields would make a lock from before
  # a part drop a ceiling naming it; nor may kept_lively or a field of
  # Lively take a serde word off its list, as skip, with, from or another
  # reader would. A lock that drops a part still passes, since core can't
  # tell which lock is meant to have which part. Copies of today's source,
  # each with one change, show the pin refuses each for its own reason.
  mycelium-reads-a-lively-ceiling =
    holds "mycelium-reads-a-lively-ceiling"
      "The locked mycelium doesn't read kept_lively as an Option<Lively> of the fields core writes, by name and type in any order, a serde attribute but from serde_json::Value stands over Declared or Lively, Lively read from a value has a PARTS not naming each field it reads, kept_lively or a field of Lively takes a serde word off its list, or a copy of today's source with one such change isn't refused for its own reason."
      (
        let
          held = [
            {
              name = "cpu";
              type = "u32";
            }
            {
              name = "memory_available";
              type = "Option<u64>";
            }
          ];
          newest = held ++ [
            {
              name = "memory_full";
              type = "Option<u32>";
            }
            {
              name = "io_full";
              type = "Option<u32>";
            }
            {
              name = "io_full_from";
              type = "Vec<String>";
            }
          ];
          byName = lib.sort (one: other: one.name < other.name);
          # Each shape a lock has read it in, by name: the held fields, then
          # each the one before with the next part it gained.
          shapes = map (count: byName (lib.take count newest)) (
            lib.range (lib.length held) (lib.length newest)
          );
          # The serde words kept_lively and Lively's fields may take; any
          # other would read core's words otherwise or not at all.
          keptWords = [
            "default"
            "skip_serializing_if = \"Option::is_none\""
            "deserialize_with = \"lively_or_none\""
          ];
          fieldWords = [
            "default"
            "skip_serializing_if = \"Option::is_none\""
            "skip_serializing_if = \"Vec::is_empty\""
            "deserialize_with = \"whole_or_none\""
            "deserialize_with = \"groups_or_none\""
          ];
          # Each word of serde attributes' words SAID, one by one.
          wordsOf = said: lib.concatMap (lib.splitString ", ") said;
          # Whether each word of SAID is among WORDS.
          allowed = words: said: lib.all (word: lib.elem word words) (wordsOf said);
          # Whether item FOUND has no serde attribute over it, as itself or
          # within a cfg_attr.
          plain = found: found.serde == [ ] && !lib.any (lib.hasInfix "serde(") found.over;
          # The one serde attribute Lively may have: read whole as a value
          # and its parts taken from it by name, as PARTS names them.
          fromValue = "#[serde(from = \"serde_json::Value\")]";
          # The part names LINES' PARTS lists, or null where it has none or
          # a line of it isn't one name.
          partsIn =
            lines:
            let
              from = lib.lists.findFirstIndex (
                line: builtins.match "const PARTS: [[]&str; [0-9]+[]] = [[]" line != null
              ) null lines;
              rest = lib.drop (from + 1) lines;
              to = lib.lists.findFirstIndex (line: line == "];") null rest;
              names = map (builtins.match "    \"([a-z_]+)\",") (lib.take to rest);
            in
            if from == null || to == null || lib.any (name: name == null) names then
              null
            else
              map lib.head names;
          # What in LINES, a declared.rs, keeps the ceiling from being read
          # as core writes it, by name: none where nothing does, and only
          # that it can't be read where the scan reads null.
          refusals =
            lines:
            let
              declaration = rust.structIn lines "Declared";
              lively = rust.structIn lines "Lively";
              kept = lib.findFirst (field: field.name == "kept_lively") null declaration.fields;
              # Lively's fields serde reads, a skipped one never being.
              read = lib.filter (field: field.serde != [ "skip" ]) lively.fields;
              ceiling = byName (map (field: { inherit (field) name type; }) read);
              # The words over each field core writes, skipped or not, so
              # one it writes skipped is refused, though the shape left
              # would be an older lock's.
              written = lib.filter (field: lib.elem field.name (map (part: part.name) newest)) lively.fields;
              fieldSerde = lib.concatMap (field: field.serde) written;
              whole = lib.elem fromValue lively.serde;
              unwhole =
                found:
                found
                // {
                  serde = lib.remove fromValue found.serde;
                  over = lib.remove fromValue found.over;
                };
              parts = partsIn lines;
            in
            if declaration == null || lively == null then
              [ "unread" ]
            else
              lib.attrNames (
                lib.filterAttrs (_: passes: !passes) {
                  declared-plain = plain declaration;
                  lively-plain = plain (unwhole lively);
                  parts-read = !whole || parts != null && lib.all (field: lib.elem field.name parts) read;
                  kept-type = kept.type or null == "Option<Lively>";
                  kept-words = allowed keptWords (kept.serde or [ ]);
                  field-words = allowed fieldWords fieldSerde;
                  fields = lib.elem ceiling shapes;
                }
              );
          # Today's Declared and Lively as the newest lock reading them
          # has them, each doc line cut to one.
          today = ''

            /// What a machine says of itself.
            #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
            #[cfg_attr(test, derive(Default))]
            pub struct Declared {
                /// How lightly it is kept loaded.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                pub kept_lively: Option<Lively>,
            }

            /// The ceiling a machine kept lively holds its load to.
            #[derive(Debug, Clone, Eq, Serialize, Deserialize)]
            #[serde(from = "serde_json::Value")]
            pub struct Lively {
                /// The processor pressure it stays at or under.
                pub cpu: u32,
                /// The memory it keeps available at least.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub memory_available: Option<u64>,
                /// The memory pressure it stays at or under.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub memory_full: Option<u32>,
                /// The disk pressure it stays at or under.
                #[serde(skip_serializing_if = "Option::is_none")]
                pub io_full: Option<u32>,
                /// The groups whose disk pressure is read.
                #[serde(skip_serializing_if = "Vec::is_empty")]
                pub io_full_from: Vec<String>,
                /// Each part not in the shape this build reads.
                #[serde(skip)]
                pub misshapen: Vec<String>,
            }

            /// The parts of a ceiling this build reads.
            const PARTS: [&str; 5] = [
                "cpu",
                "memory_available",
                "memory_full",
                "io_full",
                "io_full_from",
            ];
          '';
          # Today's source with each of FROM changed to the TO in its place.
          # A FROM not there changes nothing, so the copy is today's.
          copy = from: to: builtins.replaceStrings from to today;
          refusedAs = from: to: refusals (lib.splitString "\n" (copy from to));
          # The refusals of today's source with ATTRIBUTE over ITEM's line.
          over = attribute: item: refusedAs [ item ] [ "${attribute}\n${item}" ];
          livelyLine = "pub struct Lively {";
          declaredLine = "pub struct Declared {";
          cpu = "    /// The processor pressure it stays at or under.\n    pub cpu: u32,\n";
          last = "    #[serde(skip_serializing_if = \"Vec::is_empty\")]\n    pub io_full_from: Vec<String>,\n";
          # Lively's fields with cpu moved last, which serde reads the same.
          moving = [
            cpu
            last
          ];
          moved = [
            ""
            "${last}${cpu}"
          ];
        in
        refusals (lockedLines "declared.rs") == [ ]
        && refusals (lib.splitString "\n" today) == [ ]
        && copy moving moved != today
        && refusedAs moving moved == [ ]
        && over "#[serde(rename_all = \"camelCase\")]" livelyLine == [ "lively-plain" ]
        && over "#[serde(rename_all = \"camelCase\")]" declaredLine == [ "declared-plain" ]
        && over "#[serde(deny_unknown_fields)]" livelyLine == [ "lively-plain" ]
        && over "#[cfg_attr(test, serde(deny_unknown_fields))]" livelyLine == [ "lively-plain" ]
        &&
          over "    #[serde(skip)]" "    pub cpu: u32," == [
            "field-words"
            "fields"
          ]
        &&
          refusedAs
            [ "skip_serializing_if = \"Vec::is_empty\")]\n    pub io_full_from" ]
            [ "skip)]\n    pub io_full_from" ] == [ "field-words" ]
        && refusedAs [ "\"Vec::is_empty\")]" ] [ "\"Vec::is_empty\", other)]" ] == [ "field-words" ]
        && refusedAs [ "pub cpu: u32," ] [ "pub cpu: f64," ] == [ "fields" ]
        &&
          refusedAs [ "pub memory_full:" ] [ "pub memory_stall:" ] == [
            "fields"
            "parts-read"
          ]
        && refusedAs [ "    \"io_full\",\n" ] [ "" ] == [ "parts-read" ]
        && refusedAs [ "    \"io_full\",\n" ] [ "    io_full,\n" ] == [ "parts-read" ]
        && refusedAs [ "serde_json::Value\")]" ] [ "Other\")]" ] == [ "lively-plain" ]
        && over "    #[serde(skip)]" "    pub kept_lively: Option<Lively>," == [ "kept-words" ]
        && refusedAs [ "Option<Lively>," ] [ "Option<Ceiling>," ] == [ "kept-type" ]
        && over "    #[serde(rename = \"memory\")]" "    pub memory_full:" == [ "unread" ]
      );

  # What work begun in some folders or naming some words needs is written
  # in mycelium's words, each need as mycelium reads it from the words
  # `--need` takes, and left out where nothing is said. A need mycelium
  # couldn't read fails here rather than reading as none. The kinds are
  # read from the locked mycelium's own Need, so one it gains, loses or
  # renames fails here, as does a line of it the scan can't read. Its
  # declaration must take fields it doesn't know, or a node on the lock
  # would refuse the whole file, and once it reads needs_in, its field
  # names and its rule's are pinned to those written here.
  mycelium-declares-what-work-needs =
    holds "mycelium-declares-what-work-needs"
      "What a machine declares work begun in some folders or naming some words needs isn't written in mycelium's words, a cloud or trees need isn't written alone or a kind=value one as its kind keyed to its value, one is written where nothing is said, the kinds the locked mycelium's Need has, read from a scan failing on any line it can't read, aren't those taken, alone or followed by cores, memory and other, which only a run asks and are refused here, the locked declaration refuses fields it doesn't know or reads needs_in or its rule by other names, or a need mycelium can't match, a machine no realm could name, a rule naming no folder or word, a folder from ~ or $, with an empty, . or .. part or space at an end, or an empty word is taken."
      (
        let
          rule = {
            folders = [ "src/inner" ];
            words = [ "forge.example" ];
            needs = [
              "reach=inner"
              "system=linux"
              "arch=x86_64"
              "machine=box-1"
              "tool=gcloud"
              "accelerator=gpu"
              "cloud"
              "trees"
            ];
          };
          taken =
            extra:
            (builtins.tryEval (builtins.deepSeq (declaredAs { needsIn = [ (rule // extra) ]; }) true)).success;
          need = rust.enumIn (lockedLines "placement.rs") "Need";
          accelerators = rust.enumIn (lockedLines "facts.rs") "AcceleratorKind";
          declaration = rust.structIn (lockedLines "declared.rs") "Declared";
          # needs_in's field, or null on a lock from before it.
          needsIn = lib.findFirst (field: field.name == "needs_in") null (declaration.fields or [ ]);
          rule' = rust.structIn (lockedLines "declared.rs") "NeedsIn";
          kinds = map (variant: variant.name) (need.variants or [ ]);
          # Rust's lines as a fixture gives them.
          fixture = text: lib.splitString "\n" text;
          # A field and an enum the reader takes, each changed by one line
          # in the cases below to show it refuses what it can't read.
          fields = over: body: ''

            ${over}
            pub struct Rule {
                /// Its folders.
            ${body}
                pub needs: Vec<Need>,
            }
          '';
          variants = over: body: ''

            ${over}
            pub enum Need {
                /// A network.
                Reach(String),
            ${body}
            }
          '';
          derived = "#[derive(Debug, Deserialize)]";
          words = "    pub words: Vec<String>,";
          read = over: body: rust.structIn (fixture (fields over body)) "Rule";
          readEnum = over: body: rust.enumIn (fixture (variants over body)) "Need";
          said =
            kind:
            if
              lib.elem kind [
                "cloud"
                "trees"
              ]
            then
              kind
            else
              "${kind}=${if kind == "accelerator" then "gpu" else "a"}";
        in
        (declaredAs { needsIn = [ rule ]; }).needs_in or null == [
          {
            inherit (rule) folders words;
            needs = [
              { reach = "inner"; }
              { system = "linux"; }
              { arch = "x86_64"; }
              { machine = "box-1"; }
              { tool = "gcloud"; }
              { accelerator = "gpu"; }
              "cloud"
              "trees"
            ];
          }
        ]
        # Every kind the type takes, no more and no fewer, each holding what
        # the declaration writes of it, cloud nothing, and each taken. A
        # source may also have cores, memory and other after them, and
        # keeps_unattended after those, which only a start asks and a
        # declaration's rule is refused naming, so they're refused here
        # too.
        && need.serde or null == [ "#[serde(rename_all = \"snake_case\")]" ]
        && lib.elem (lib.drop 8 (need.variants or [ ])) [
          [ ]
          [
            {
              name = "cores";
              holds = "std::num::NonZeroU32";
            }
            {
              name = "memory";
              holds = "std::num::NonZeroU32";
            }
            {
              name = "other";
              holds = "String";
            }
          ]
          [
            {
              name = "cores";
              holds = "std::num::NonZeroU32";
            }
            {
              name = "memory";
              holds = "std::num::NonZeroU32";
            }
            {
              name = "other";
              holds = "String";
            }
            {
              name = "keeps_unattended";
              holds = null;
            }
          ]
        ]
        && !taken { needs = [ "cores=2" ]; }
        && !taken { needs = [ "memory=2" ]; }
        && !taken { needs = [ "other=box-1" ]; }
        && !taken { needs = [ "keeps_unattended" ]; }
        &&
          lib.take 8 (need.variants or [ ]) == [
            {
              name = "machine";
              holds = "String";
            }
            {
              name = "system";
              holds = "String";
            }
            {
              name = "arch";
              holds = "String";
            }
            {
              name = "reach";
              holds = "String";
            }
            {
              name = "accelerator";
              holds = "AcceleratorKind";
            }
            {
              name = "tool";
              holds = "String";
            }
            {
              name = "cloud";
              holds = null;
            }
            {
              name = "trees";
              holds = null;
            }
          ]
        && lib.all (kind: taken { needs = [ (said kind) ]; }) (lib.take 8 kinds)
        && accelerators.serde or null == [ "#[serde(rename_all = \"lowercase\")]" ]
        &&
          accelerators.variants or null == [
            {
              name = "gpu";
              holds = null;
            }
            {
              name = "npu";
              holds = null;
            }
          ]
        && taken { needs = [ "accelerator=npu" ]; }
        # A lock from before needs_in takes it unread only while nothing
        # over Declared refuses a field; one with it names it, its type
        # and its rule's fields and types as written here, which pins them
        # from the lock that first does.
        && declaration != null
        && !lib.any (lib.hasInfix "deny_unknown_fields") declaration.over
        && (needsIn == null) == (rule' == null)
        && (needsIn == null || needsIn.type == "Vec<NeedsIn>")
        && (
          rule' == null
          ||
            map (field: { inherit (field) name type; }) rule'.fields == [
              {
                name = "folders";
                type = "Vec<PathBuf>";
              }
              {
                name = "words";
                type = "Vec<String>";
              }
              {
                name = "needs";
                type = "Vec<Need>";
              }
            ]
        )
        # The reader reads what it's shown, multi-line attributes joined,
        # and gives null for each kind of line it can't read.
        &&
          read derived "    #[serde(\n        default,\n    )]\n    pub folders: Vec<PathBuf>," == {
            over = [ derived ];
            serde = [ ];
            fields = [
              {
                name = "folders";
                type = "Vec<PathBuf>";
                serde = [ "default," ];
              }
              {
                name = "needs";
                type = "Vec<Need>";
                serde = [ ];
              }
            ];
          }
        &&
          (read "#[serde(\n    deny_unknown_fields,\n)]\n${derived}" words).serde or null == [
            "#[serde(deny_unknown_fields,)]"
          ]
        && read derived words != null
        && read "#[derive(Debug)]" words == null
        && read "// a note\n${derived}" words == null
        && read "#[repr(C)]\n${derived}" words == null
        && read derived "    #[serde(\n        default," == null
        && read derived "    #[serde(rename = \"dirs\")]\n    pub folders: Vec<PathBuf>," == null
        && read derived "    #[serde(alias = \"dirs\")]\n    pub folders: Vec<PathBuf>," == null
        && read derived "    folders: Vec<PathBuf>," == null
        && read derived "    pub folders:\n        Vec<PathBuf>," == null
        && read derived "    // a note" == null
        &&
          (readEnum derived "    Cloud,").variants or null == [
            {
              name = "reach";
              holds = "String";
            }
            {
              name = "cloud";
              holds = null;
            }
          ]
        && readEnum "#[derive(Debug)]" "    Cloud," == null
        && readEnum derived "    #[serde(skip)]\n    Cloud," == null
        && readEnum derived "    Cloud { at: String }," == null
        && readEnum derived "    Cloud(String, String)," == null
        && readEnum derived "    cloudRoom," == null
        &&
          (readEnum derived "    CloudRoom,").variants or null == [
            {
              name = "reach";
              holds = "String";
            }
            {
              name = "cloud_room";
              holds = null;
            }
          ]
        &&
          (readEnum derived "    Cores(std::num::NonZeroU32),").variants or null == [
            {
              name = "reach";
              holds = "String";
            }
            {
              name = "cores";
              holds = "std::num::NonZeroU32";
            }
          ]
        && readEnum derived "    Cores(std::num::NonZeroU32, u8)," == null
        && !((declared linux) ? needs_in)
        && taken { }
        && taken { words = [ ]; }
        && taken { folders = [ ]; }
        && !taken {
          folders = [ ];
          words = [ ];
        }
        && !taken { needs = [ "reach" ]; }
        && !taken { needs = [ "colour=blue" ]; }
        && !taken { needs = [ "reach=" ]; }
        && !taken { needs = [ "reach=a=b" ]; }
        && !taken { needs = [ "reach=Inner" ]; }
        && !taken { needs = [ "reach=inner net" ]; }
        && !taken { needs = [ "accelerator=tpu" ]; }
        && taken { needs = [ "reach=office_vpn" ]; }
        && !taken { needs = [ "machine=box_1" ]; }
        && !taken { needs = [ "machine=-box" ]; }
        && !taken { needs = [ "system=Linux" ]; }
        && taken { folders = [ "/srv/inner" ]; }
        && taken { folders = [ "src/an inner" ]; }
        && !taken { folders = [ "." ]; }
        && !taken { folders = [ "./src/inner" ]; }
        && !taken { folders = [ "src/../inner" ]; }
        && !taken { folders = [ "src//inner" ]; }
        && !taken { folders = [ "src/inner/." ]; }
        && !taken { folders = [ "$HOME/src/inner" ]; }
        && !taken { folders = [ "src/$HOME" ]; }
        && !taken { folders = [ " src/inner" ]; }
        && !taken { needs = [ ]; }
        && !taken { folders = [ "" ]; }
        && !taken { folders = [ "~/src/inner" ]; }
        && !taken { folders = [ "src/inner/" ]; }
        && !taken { folders = [ "/" ]; }
        && !taken { words = [ "" ]; }
      );

  # What work begun in some folders or naming some words would rather a
  # machine were is written in mycelium's words, each preference as a need
  # is, with only what is said, and left out where nothing is. The locked
  # mycelium reads prefers_in, and its field and its rule's are pinned to
  # those written here, so a lock that renames, retypes or drops them fails
  # here rather than leaving the rules unread on every machine.
  mycelium-declares-where-work-would-go =
    holds "mycelium-declares-where-work-would-go"
      "What a machine declares work begun in some folders or naming some words would rather isn't written in mycelium's words or in its rules' order, a preference isn't written as a need is, what isn't said is written, one is written where nothing is said, the locked declaration doesn't read prefers_in or reads it or its rule by other names or types, under serde attributes over the rule, with a serde word on its fields or prefers_in that the locked mycelium doesn't use, or requiring a field left out, or a rule naming no folder or word, naming an empty word, preferring nothing or what no need could be, beginning in a folder from ~ or the root alone, or telling an empty word is taken; or one of its own cases of how it reads serde's words, which no lock moves, fails."
      (
        let
          rule = {
            folders = [ "src/repo" ];
            words = [ "forge.example/repo" ];
            prefers = [
              "machine=box-1"
              "cloud"
              "reach=gateway"
            ];
            beginsIn = "src/repo/trees";
            told = "Cut a tree of your own.";
          };
          taken =
            extra:
            (builtins.tryEval (builtins.deepSeq (declaredAs { prefersIn = [ (rule // extra) ]; }) true))
            .success;
          declaration = rust.structIn (lockedLines "declared.rs") "Declared";
          # prefers_in's field, or null where the lock doesn't read it.
          prefersIn = lib.findFirst (field: field.name == "prefers_in") null (declaration.fields or [ ]);
          rule' = rust.structIn (lockedLines "declared.rs") "PrefersIn";
          # Each word of a field's serde attributes, one by one, without
          # the comma rustfmt may leave after the last of a spread one.
          wordsOf =
            field:
            let
              bare = word: lib.removeSuffix "," (lib.trim word);
            in
            map bare (lib.concatMap (lib.splitString ", ") field.serde);
          # The only serde words the rules' fields and prefers_in may carry,
          # so one that skips a field or reads it otherwise, as `skip` or
          # `with` would, fails here rather than leaving it unread.
          ruleWords = [
            "default"
            "skip_serializing_if = \"Vec::is_empty\""
            "skip_serializing_if = \"Option::is_none\""
            "deserialize_with = \"some_preferred\""
            "deserialize_with = \"downward\""
            "deserialize_with = \"preferences_read\""
          ];
          known = field: lib.all (word: lib.elem word ruleWords) (wordsOf field);
          # Whether serde fills FIELD in where the declaration leaves it
          # out: it says `default`, bare or naming a function, or it is an
          # Option read as serde reads one, which a reader of its own isn't.
          fills =
            field:
            let
              words = wordsOf field;
              ownReader = lib.any (
                word: lib.hasPrefix "deserialize_with" word || lib.hasPrefix "with " word
              ) words;
            in
            lib.any (word: builtins.match "default( = .*)?" word != null) words
            || (lib.hasPrefix "Option<" field.type && !ownReader);
          # A field of TYPE under the serde attribute words SAID.
          fieldOf = type: said: {
            inherit type;
            serde = [ said ];
          };
          pinned = field: {
            inherit (field) name type;
            defaulted = fills field;
          };
        in
        (declaredAs { prefersIn = [ rule ]; }).prefers_in or null == [
          {
            inherit (rule) folders words told;
            prefers = [
              { machine = "box-1"; }
              "cloud"
              { reach = "gateway"; }
            ];
            begins_in = "src/repo/trees";
          }
        ]
        &&
          (declaredAs {
            prefersIn = [
              {
                words = [ "forge.example" ];
                prefers = [ "cloud" ];
              }
            ];
          }).prefers_in or null == [
            {
              words = [ "forge.example" ];
              prefers = [ "cloud" ];
            }
          ]
        &&
          (declaredAs {
            prefersIn = [
              {
                folders = [ "src/repo" ];
                prefers = [ "cloud" ];
              }
            ];
          }).prefers_in or null == [
            {
              folders = [ "src/repo" ];
              prefers = [ "cloud" ];
            }
          ]
        # Two rules are written in their order, since only the first
        # naming work applies.
        &&
          map (one: one.prefers) (
            (declaredAs {
              prefersIn = [
                {
                  words = [ "forge.example" ];
                  prefers = [ "cloud" ];
                }
                {
                  folders = [ "src/repo" ];
                  prefers = [ "machine=box-1" ];
                }
              ];
            }).prefers_in or [ ]
          ) == [
            [ "cloud" ]
            [ { machine = "box-1"; } ]
          ]
        && !((declared linux) ? prefers_in)
        && declaration != null
        && prefersIn != null
        && prefersIn.type == "Vec<PrefersIn>"
        # Every machine declaring no rule leaves prefers_in out.
        && fills prefersIn
        && known prefersIn
        # What serde fills in, as the fill test reads it.
        && fills (fieldOf "Option<PathBuf>" "default, deserialize_with = \"downward\"")
        && fills (fieldOf "Vec<PathBuf>" "default,")
        && fills (fieldOf "Vec<PathBuf>" "default = \"none\"")
        && fills (fieldOf "Option<String>" "skip_serializing_if = \"Option::is_none\"")
        && !fills (fieldOf "Option<PathBuf>" "deserialize_with = \"downward\"")
        && !fills (fieldOf "Option<PathBuf>" "with = \"folder\"")
        && !fills (fieldOf "Vec<Need>" "deserialize_with = \"some_preferred\"")
        # Only an Option is filled in with no word saying so.
        && !fills (fieldOf "Vec<PathBuf>" "skip_serializing_if = \"Vec::is_empty\"")
        # Words are read one by one, from one attribute or several.
        && fills (fieldOf "Vec<PathBuf>" "skip_serializing_if = \"Vec::is_empty\", default")
        && known (fieldOf "Vec<PathBuf>" "default, skip_serializing_if = \"Vec::is_empty\"")
        && fills {
          type = "Vec<PathBuf>";
          serde = [
            "skip_serializing_if = \"Vec::is_empty\""
            "default"
          ];
        }
        && !known {
          type = "Vec<PathBuf>";
          serde = [
            "default"
            "skip"
          ];
        }
        # A word the locked mycelium doesn't use is refused.
        && !known (fieldOf "Option<String>" "skip")
        && !known (fieldOf "Option<PathBuf>" "default, with = \"folder\"")
        && !known (fieldOf "Vec<Need>" "deserialize_with = \"any_preferred\"")
        # Every field the declaration may leave out is one serde fills in,
        # so a lock requiring one refuses no declared.json unseen.
        && (
          rule' != null
          # No serde attribute over the rule, as itself or within a
          # cfg_attr, renames its fields or refuses what they leave out.
          && rule'.serde == [ ]
          && !lib.any (lib.hasInfix "serde(") rule'.over
          && lib.all known rule'.fields
          &&
            map pinned rule'.fields == [
              {
                name = "folders";
                type = "Vec<PathBuf>";
                defaulted = true;
              }
              {
                name = "words";
                type = "Vec<String>";
                defaulted = true;
              }
              {
                name = "prefers";
                type = "Vec<Need>";
                defaulted = false;
              }
              {
                name = "begins_in";
                type = "Option<PathBuf>";
                defaulted = true;
              }
              {
                name = "told";
                type = "Option<String>";
                defaulted = true;
              }
            ]
        )
        && taken { folders = [ ]; }
        && taken { words = [ ]; }
        && taken { beginsIn = "/srv/trees"; }
        && !taken {
          folders = [ ];
          words = [ ];
        }
        && !taken { prefers = [ ]; }
        && !taken { prefers = [ "colour=blue" ]; }
        && !taken { beginsIn = "~/src/repo"; }
        && !taken { beginsIn = "/"; }
        && !taken { folders = [ "src/../repo" ]; }
        && !taken { words = [ "" ]; }
        && !taken { told = ""; }
      );

  # Each realm's node on either system reads what its machine declares from
  # the store, where only root writes, never from the account's config
  # folder, whose link anything running as the account could repoint; it
  # holds the very words the account's commands read there. A machine
  # declaring nothing names no file.
  mycelium-node-reads-its-declaration-from-the-store =
    holds "mycelium-node-reads-its-declaration-from-the-store"
      "A node of a machine that declares itself, on NixOS or nix-darwin and in each realm it joins, isn't given the store file holding what its config folder's declared.json says, or one declaring nothing is given a file."
      (
        let
          declaringLinks = both // {
            declares = declaring;
          };
          # Each machine whole, for its own pkgs, and its account.
          machine = {
            linux = declaringOn bareNixos self.nixosModules.workstation;
            mac = declaringOn bareDarwin self.darwinModules.workstation;
          };
          declaringOn =
            bare: role:
            bare [
              role
              { home-manager.users.someone.jitsusama.mycelium = declaringLinks; }
            ];
          home = lib.mapAttrs (_: account) machine;
          onLinux = home.linux.systemd.user.services;
          onMac = home.mac.launchd.agents;
          # The word after --declared, as the unit has it.
          given =
            words:
            let
              at = lib.lists.findFirstIndex (word: word == "--declared") null words;
            in
            if at == null then null else builtins.elemAt words (at + 1);
          linuxWords = service: lib.splitString " " (toString service.Service.ExecStart);
          # The store file, built as the machine's own, holding what its
          # account's config folder says.
          holding =
            system:
            let
              words = home.${system}.xdg.configFile."mycelium/declared.json".text;
            in
            "${machine.${system}.pkgs.writeText "mycelium-declared.json" words}";
        in
        given (linuxWords onLinux.mycelium) == holding "linux"
        && given (linuxWords onLinux.mycelium-other) == holding "linux"
        && given onMac.mycelium.config.ProgramArguments == holding "mac"
        && given onMac.mycelium-other.config.ProgramArguments == holding "mac"
        && given (linuxWords bothLinux.mycelium) == null
        && given (linuxWords bothLinux.mycelium-other) == null
        && given macNode == null
        && given (mac both).launchd.agents.mycelium-other.config.ProgramArguments == null
      );

  # The person's table of which receptors speak reaches every realm's node
  # from the store, as the declaration does, since the node refuses a table
  # any account but root could write. A machine naming no source names no
  # file, so every source stays silent, and a source mycelium has no
  # receptor for is refused.
  mycelium-node-reads-its-stimuli-from-the-store =
    holds "mycelium-node-reads-its-stimuli-from-the-store"
      "A node of a machine naming sources in its table, on NixOS or nix-darwin and in each realm it joins, isn't given the store file saying those sources, one naming none is given a file, or a source mycelium has no receptor for is taken."
      (
        let
          said = [
            "github"
            "slack"
          ];
          stimulating = both // {
            stimuli = said;
          };
          # Each machine whole, for its own pkgs, and its account.
          machine = {
            linux = stimulatingOn bareNixos self.nixosModules.workstation;
            mac = stimulatingOn bareDarwin self.darwinModules.workstation;
          };
          stimulatingOn =
            bare: role:
            bare [
              role
              { home-manager.users.someone.jitsusama.mycelium = stimulating; }
            ];
          home = lib.mapAttrs (_: account) machine;
          onLinux = home.linux.systemd.user.services;
          onMac = home.mac.launchd.agents;
          # The word after --stimuli, as the unit has it.
          given =
            words:
            let
              at = lib.lists.findFirstIndex (word: word == "--stimuli") null words;
            in
            if at == null then null else builtins.elemAt words (at + 1);
          linuxWords = service: lib.splitString " " (toString service.Service.ExecStart);
          # The store file, built as the machine's own, saying the sources.
          holding =
            system:
            "${machine.${system}.pkgs.writeText "mycelium-stimuli.json" (builtins.toJSON { say = said; })}";
          # A node whose table names a source mycelium doesn't know, forced
          # whole so the option's type is what refuses it.
          unknown =
            let
              words =
                toString
                  (linux (both // { stimuli = [ "pager" ]; })).systemd.user.services.mycelium.Service.ExecStart;
            in
            builtins.tryEval (builtins.deepSeq words words);
        in
        given (linuxWords onLinux.mycelium) == holding "linux"
        && given (linuxWords onLinux.mycelium-other) == holding "linux"
        && given onMac.mycelium.config.ProgramArguments == holding "mac"
        && given onMac.mycelium-other.config.ProgramArguments == holding "mac"
        && given (linuxWords bothLinux.mycelium) == null
        && given (linuxWords bothLinux.mycelium-other) == null
        && given macNode == null
        && given (mac both).launchd.agents.mycelium-other.config.ProgramArguments == null
        && !unknown.success
      );

  # The person's desks reach every realm's node in that same store file,
  # each for a review asked, its repositories left out where it names
  # none, since the node refuses the whole table over a desk saying them
  # empty, and `starts` said only of a desk that starts its cells, since
  # a node from before starts refuses a table naming it. A machine naming no desk is given the table as it was, which
  # the check above holds. A desk naming no author, an author that is no
  # person's login and no address as another host gives one, a quest or
  # a repository out of shape, or the source that says its authors left
  # unsaid (GitHub for a login, reviews for an address), is refused as
  # the machine is built, since the node would fall silent over it with
  # nothing failing.
  mycelium-node-reads-its-desks-from-the-store =
    holds "mycelium-node-reads-its-desks-from-the-store"
      "A node of a machine naming desks isn't given them in the store file saying its sources, each for a review asked, with no empty list of repositories and `starts` only where a desk starts its cells, or a desk the node would refuse is built."
      (
        let
          desk = {
            quest = "QEST-20260101-ABC123";
            by = [
              "osprey-dev"
              "Heron7"
            ];
          };
          # A desk whose node starts its cells where none runs.
          narrowed = {
            quest = "QEST-20260102-DEF456";
            by = [ "osprey-dev" ];
            "in" = [
              "jsama/tern"
              "kestrel-co/tool.kit"
            ];
            starts = true;
          };
          # A desk naming an author of another host beside GitHub's.
          addressed = desk // {
            by = [
              "Heron.Dev+tern@Harbour.example"
              "osprey-dev"
            ];
          };
          elsewhere = desk // {
            by = [ "heron@harbour.example" ];
          };
          longest = "${lib.concatStrings (lib.genList (_: "a") 64)}@${
            lib.concatStrings (lib.genList (_: "b") 181)
          }.example";
          desked =
            desks:
            both
            // {
              stimuli = [ "github" ];
              inherit desks;
            };
          machine = bareNixos [
            self.nixosModules.workstation
            {
              home-manager.users.someone.jitsusama.mycelium = desked [
                desk
                narrowed
              ];
            }
          ];
          services = (account machine).systemd.user.services;
          # The table a node is started with, as the unit names it.
          tableOf =
            service:
            let
              words = lib.splitString " " (toString service.Service.ExecStart);
            in
            lib.findFirst (lib.hasSuffix "-mycelium-stimuli.json") null words;
          # The store file, built as the machine's own, naming both desks.
          holding = "${machine.pkgs.writeText "mycelium-stimuli.json" (
            builtins.toJSON {
              say = [ "github" ];
              desks = [
                (desk // { reason = "review-asked"; })
                (narrowed // { reason = "review-asked"; })
              ];
            }
          )}";
          # Whether a machine naming `desks` builds its node's words,
          # forced whole so the option's type is what refuses one.
          built =
            desks:
            let
              words = toString (linux (desked desks)).systemd.user.services.mycelium.Service.ExecStart;
            in
            (builtins.tryEval (builtins.deepSeq words words)).success;
          ungithubbed =
            (linux (
              desked [ desk ]
              // {
                stimuli = [ "slack" ];
              }
            )).assertions;
          # Whether a machine saying `stimuli` and naming `desks` is
          # refused by an assert of the desks' own.
          unsaid =
            stimuli: desks:
            lib.any (one: !one.assertion && lib.hasPrefix "jitsusama.mycelium.desks " one.message)
              (linux (desked desks // { inherit stimuli; })).assertions;
          eachHost = [
            "github"
            "reviews"
          ];
        in
        tableOf services.mycelium == holding
        && tableOf services.mycelium-other == holding
        && built [ desk ]
        && !built [ (desk // { by = [ ]; }) ]
        && !built [ (removeAttrs desk [ "by" ]) ]
        && !built [ (desk // { by = [ "osprey_dev" ]; }) ]
        && !built [ (desk // { by = [ "-osprey" ]; }) ]
        && !built [ (desk // { by = [ "os--prey" ]; }) ]
        && !built [ (desk // { by = [ "dependabot[bot]" ]; }) ]
        && !built [ (desk // { by = [ (lib.concatStrings (lib.genList (_: "a") 40)) ]; }) ]
        && !built [ (desk // { quest = "no quest"; }) ]
        && !built [ (desk // { "in" = [ "tern" ]; }) ]
        && !built [ (desk // { "in" = [ "jsama/.." ]; }) ]
        && lib.any (one: !one.assertion) ungithubbed
        && built [ addressed ]
        && built [ (desk // { by = [ "a@b" ]; }) ]
        && built [ (desk // { by = [ longest ]; }) ]
        && !built [ (desk // { by = [ "a${longest}" ]; }) ]
        && !built [ (desk // { by = [ "heron@" ]; }) ]
        && !built [ (desk // { by = [ "@harbour.example" ]; }) ]
        && !built [ (desk // { by = [ "heron@harbour@example" ]; }) ]
        && !built [ (desk // { by = [ "-heron@harbour.example" ]; }) ]
        && !built [ (desk // { by = [ "heron.@harbour.example" ]; }) ]
        && !built [ (desk // { by = [ "heron@harbour.example." ]; }) ]
        && !built [ (desk // { by = [ "heron dev@harbour.example" ]; }) ]
        && !built [ (desk // { by = [ "heron/dev@harbour.example" ]; }) ]
        && !unsaid eachHost [ addressed ]
        && !unsaid [ "github" ] [ desk ]
        && !unsaid [ "reviews" ] [ elsewhere ]
        && unsaid [ "github" ] [ addressed ]
        && unsaid [ "reviews" ] [ addressed ]
        && unsaid [ "github" ] [ elsewhere ]
      );

  # The person's table of which units of outside sources this machine's
  # cells may sense reaches every realm's node from the store, as the
  # stimuli table does, since the node shuts every unit where any account
  # but root could write the file. A machine opening nothing names no file,
  # and what is no unit by mycelium's grammar is refused as the machine is
  # built: the node would shut the whole table over it, with nothing failing.
  # Each list stays an option of its own, a list of strings by its type,
  # which a repository built on core reads before it sets one.
  mycelium-node-reads-its-senses-from-the-store =
    holds "mycelium-node-reads-its-senses-from-the-store"
      "A node of a machine opening units to its cells' senses, on NixOS or nix-darwin and in each realm it joins, isn't given the store file holding its three lists, one opening nothing is given a file, what mycelium reads as no unit is taken, or a list is no longer an option of its own typed a list of strings."
      (
        let
          opened = {
            open = [ "changes/git.example/jsama/tern" ];
            fenced = [ "changes/git.example/jsama" ];
            unfenced = [ "changes/forge.example" ];
          };
          machine = {
            linux = sensingOn bareNixos self.nixosModules.workstation;
            mac = sensingOn bareDarwin self.darwinModules.workstation;
          };
          sensingOn =
            bare: role:
            bare [
              role
              {
                home-manager.users.someone.jitsusama.mycelium = both // {
                  senses = opened;
                };
              }
            ];
          home = lib.mapAttrs (_: account) machine;
          onLinux = home.linux.systemd.user.services;
          onMac = home.mac.launchd.agents;
          # The word after --senses, as the unit has it.
          given =
            words:
            let
              at = lib.lists.findFirstIndex (word: word == "--senses") null words;
            in
            if at == null then null else builtins.elemAt words (at + 1);
          linuxWords = service: lib.splitString " " (toString service.Service.ExecStart);
          # The store file, built as the machine's own, holding the lists.
          holding =
            system: "${machine.${system}.pkgs.writeText "mycelium-senses.json" (builtins.toJSON opened)}";
          # Whether a machine opening SAID to the unfenced is refused, by
          # the assertion that names it.
          refused =
            said:
            lib.any (
              check:
              !check.assertion
              && lib.hasPrefix "jitsusama.mycelium.senses names what mycelium reads as no unit" check.message
              && lib.hasInfix ": ${said}. " check.message
            ) (linux (both // { senses.unfenced = [ said ]; })).assertions;
          # The lists as a repository built on core finds them: it sets one
          # only where it is declared an option under `senses` whose type
          # says it is a list of strings, so a table declared as one option
          # would leave that repository's units shut with nothing failing.
          lists = (machine.linux.options.home-manager.users.type.getSubOptions [ ]).jitsusama.mycelium.senses;
        in
        lib.all
          (list: lib.isOption (lists.${list} or null) && lists.${list}.type.description == "list of string")
          [
            "open"
            "fenced"
            "unfenced"
          ]
        && given (linuxWords onLinux.mycelium) == holding "linux"
        && given (linuxWords onLinux.mycelium-other) == holding "linux"
        && given onMac.mycelium.config.ProgramArguments == holding "mac"
        && given onMac.mycelium-other.config.ProgramArguments == holding "mac"
        && given (linuxWords bothLinux.mycelium) == null
        && given (linuxWords bothLinux.mycelium-other) == null
        && given macNode == null
        # A source alone, a part of only dots, one opening with a dash, a
        # source of other than lowercase letters, a part of nothing, a ninth
        # part and a 257th byte are each no unit to mycelium.
        && lib.all refused [
          "changes"
          "changes/.."
          "changes/-tern"
          "Changes/git.example"
          "changes/git.example/"
          "changes/a/b/c/d/e/f/g/h/i"
          "changes/${lib.concatStringsSep "/" (lib.genList (_: lib.fixedWidthString 84 "a" "") 3)}"
        ]
        && !refused "changes/a/b/c/d/e/f/g/h"
      );

  # A source no build of the node knows is said to it in the same table,
  # by the module that reads it: the shapes its units take and the fields
  # a reader may say of one. The table holds `sources` only where the
  # machine says one, since a mycelium from before it read the word takes
  # no table holding it, and saying a source opens nothing. A source the
  # node would refuse is refused as the machine is built, each fault by
  # its name, since the node takes a table whole or shuts every unit.
  mycelium-node-is-told-the-sources-a-machine-says =
    holds "mycelium-node-is-told-the-sources-a-machine-says"
      "A node of a machine saying a source isn't given the store file holding it beside the three lists, a machine saying none is given a table with the word in it, a source said with no unit opened gives a node a table, a source by a name, with a shape or with a field mycelium takes no table with isn't refused by an assertion naming it, or one it takes is, or a word said to stay isn't written once into its source in the table alone, one that opens no unit of a said source isn't refused by an assertion naming the source, or a machine saying one whose nodes start as a mycelium that reads none is built."
      (
        let
          opened = {
            open = [ "threads/harbour/channels" ];
            fenced = [ ];
            unfenced = [ ];
          };
          threads = {
            units = [
              [
                [ "harbour" ]
                [ "channels" ]
                "id"
              ]
              [
                [ "harbour" ]
                [ "channels" ]
                "id"
                "stamp"
              ]
            ];
            fields = {
              latest = "stamp";
              replies = "count";
              state = [
                "open"
                "shut"
              ];
            };
          };
          # A machine whole, for its own pkgs, with `senses` as its table.
          machineOf =
            senses:
            bareNixos [
              self.nixosModules.workstation
              {
                home-manager.users.someone.jitsusama.mycelium = both // {
                  inherit senses;
                };
              }
            ];
          machine = machineOf (opened // { sources = { inherit threads; }; });
          plain = machineOf opened;
          # A machine saying its source and that the source's first word
          # stays, twice, as two modules that each say it would.
          staying = bareNixos [
            self.nixosModules.workstation
            {
              home-manager.users.someone.jitsusama.mycelium = both // {
                senses = opened // {
                  sources = { inherit threads; };
                };
                stays.threads = [
                  "harbour"
                  "harbour"
                ];
              };
            }
          ];
          # Whether a machine saying the source and `settings` beside it
          # is refused by an assertion that opens with `opens` and says
          # `why`.
          refusedFor =
            settings: opens: why:
            lib.any
              (check: !check.assertion && lib.hasPrefix opens check.message && lib.hasInfix why check.message)
              (linux (
                both
                // {
                  senses = opened // {
                    sources = { inherit threads; };
                  };
                }
                // settings
              )).assertions;
          # Whether a machine saying the words `stays` stay is refused,
          # by the assertion of what stays, saying `why`, which names the
          # source.
          strays =
            stays:
            refusedFor { inherit stays; } "jitsusama.mycelium.stays says what mycelium takes no table with";
          # Whether a machine saying `settings` is refused for nodes that
          # read no `stays`.
          unread =
            settings:
            refusedFor settings "jitsusama.mycelium.stays keeps units of threads on this machine"
              "(jitsusama.mycelium.nodeFrom) reads no `stays` in a table of senses";
          kept = {
            stays.threads = [ "harbour" ];
          };
          words = service: lib.splitString " " (toString service.Service.ExecStart);
          given =
            said:
            let
              at = lib.lists.findFirstIndex (word: word == "--senses") null said;
            in
            if at == null then null else builtins.elemAt said (at + 1);
          services = (account machine).systemd.user.services;
          holding = from: table: "${from.pkgs.writeText "mycelium-senses.json" (builtins.toJSON table)}";
          saying =
            senses:
            linux (
              both
              // {
                inherit senses;
              }
            );
          # Whether a machine saying `sources` is refused, by the assertion
          # that names each of `faults`.
          refused =
            sources: faults:
            lib.any (
              check:
              !check.assertion
              && lib.hasPrefix "jitsusama.mycelium.senses.sources says what mycelium takes no table" check.message
              && lib.all (fault: lib.hasInfix fault check.message) faults
            ) (saying (opened // { inherit sources; })).assertions;
          shape = "says a shape of unit mycelium takes none of";
          field = "says a field mycelium takes none of";
          name = "is no name a table may say a source by";
          # `threads` with one of its parts said otherwise.
          with' = part: { threads = threads // part; };
          levels = count: lib.genList (_: "id") count;
          # `count` names, each of its own letter after `stem`.
          lettered =
            stem: count:
            lib.genList (at: "${stem}${lib.elemAt (lib.stringToCharacters "abcdefghijklmnopq") at}") count;
          letters = count: lib.concatStrings (lib.genList (_: "a") count);
          fieldsOf = names: lib.genAttrs names (_: "count");
        in
        given (words services.mycelium) == holding machine (opened // { sources = { inherit threads; }; })
        && given (words services.mycelium-other) == given (words services.mycelium)
        # The table every build of the node reads, where no source is said.
        && given (words (account plain).systemd.user.services.mycelium) == holding plain opened
        # Saying a source opens nothing, and a table opening nothing is none.
        && given (words (saying { sources = { inherit threads; }; }).systemd.user.services.mycelium) == null
        && !refused { inherit threads; } [ ]
        && !refused (with' { units = [ (levels 8) ]; }) [ ]
        # Each limit's upper edge is taken: eight shapes, sixteen words in
        # a level and in a field, a word of 32 characters, sixteen fields,
        # a field named in sixteen letters and sixteen sources.
        && lib.all (part: !refused (with' part) [ ]) [
          { units = lib.genList (at: levels (at + 1)) 8; }
          { units = [ [ (lettered "room" 16) ] ]; }
          { units = [ [ [ "r${letters 31}" ] ] ]; }
          { fields.state = lettered "state" 16; }
          { fields.state = [ "s${letters 31}" ]; }
          { fields = fieldsOf (lettered "field" 16); }
          { fields = fieldsOf [ (letters 16) ]; }
        ]
        && !refused (lib.genAttrs (lettered "source" 16) (_: threads)) [ ]
        # A name the node keeps for itself, one of other than lowercase
        # letters, and one past 16 of them.
        && refused { changes = threads; } [ "changes ${name}" ]
        && refused { Threads = threads; } [ "Threads ${name}" ]
        && refused { abcdefghijklmnopq = threads; } [ "abcdefghijklmnopq ${name}" ]
        && refused { sensed = threads; } [ "sensed ${name}" ]
        && refused { mycelium = threads; } [ "mycelium ${name}" ]
        # No shape, a ninth shape, a shape of no level, a ninth level, a
        # kind no level is of, a word of capitals, one opening with a
        # digit, one of 33 characters, seventeen words and a word said
        # twice.
        && lib.all (units: refused (with' { inherit units; }) [ "threads ${shape}" ]) [
          [ ]
          (lib.genList (at: levels (at + 1)) 8 ++ [ [ [ "rooms" ] ] ])
          [ [ ] ]
          [ (levels 9) ]
          [ [ "count" ] ]
          [ [ [ "Harbour" ] ] ]
          [ [ [ "7rooms" ] ] ]
          [ [ [ "r${letters 32}" ] ] ]
          [ [ (lettered "room" 17) ] ]
          [
            [
              [
                "rooms"
                "rooms"
              ]
            ]
          ]
        ]
        # No field, a seventeenth, the field a sense's own word is, one
        # named in capitals or in seventeen letters, a kind the node has
        # none of, and a field of no word, of seventeen, of a word of 33
        # characters or of one opening with a digit.
        && lib.all (fields: refused (with' { inherit fields; }) [ "threads ${field}" ]) [
          { }
          (fieldsOf (lettered "field" 17))
          { on = "count"; }
          { Latest = "count"; }
          { ${letters 17} = "count"; }
          { latest = "text"; }
          { state = [ ]; }
          { state = lettered "state" 17; }
          { state = [ "s${letters 32}" ]; }
          { state = [ "7open" ]; }
        ]
        # Each fault is named, not only the first.
        &&
          refused
            {
              threads = threads // {
                units = [ ];
              };
              node = threads;
            }
            [
              "threads ${shape}"
              "node ${name}"
            ]
        # A seventeenth source.
        && refused (lib.genAttrs (lettered "source" 17) (_: threads)) [ "more than 16 sources" ]
        # A word said to stay is written into its source, once however
        # often it is said, in the table alone, so a machine saying none
        # is given the table as it was, which a node built before the
        # word reads.
        &&
          given (words (account staying).systemd.user.services.mycelium) == holding staying (
            opened
            // {
              sources.threads = threads // {
                stays = [ "harbour" ];
              };
            }
          )
        && !strays kept.stays ""
        # A word no unit of the source opens with, a later part's word,
        # no word, what is no word and a source the table doesn't say:
        # each would leave what should stay told to a made machine, or
        # shut every unit, and each is refused naming the source.
        && strays { threads = [ "harbor" ]; } "threads holds a word no unit of threads opens with"
        && strays { threads = [ "channels" ]; } "threads holds a word no unit of threads opens with"
        && strays { threads = [ ]; } "threads holds no word"
        && strays { threads = [ "Harbour" ]; } "threads holds no word, more than 16 or what is no word"
        && strays { rooms = [ "harbour" ]; } "rooms is no source"
        # A node built before `stays` takes no table that says it, so a
        # machine whose nodes start as a mycelium that reads none is
        # refused where a word stays, and built where none does or its
        # nodes start as core's own.
        && unread (kept // { nodeFrom = standIn "without"; })
        && !unread kept
        && !unread { nodeFrom = standIn "without"; }
      );

  # A machine this one made says in its own table what this one's says,
  # so its cells are open to the same, and a repository that builds such
  # a machine writes its table from one read of this machine's rather
  # than a copy kept by hand. What stays here is cut by the rule the node
  # answers by: a row beneath a word that stays, at any depth, and that
  # word in each shape that opens with it, a shape or a source left with
  # no word going whole. A shape that opens with a kind holds no word to
  # stay, and a word that only looks like one that stays is kept.
  mycelium-says-what-a-made-machine-may-sense =
    holds "mycelium-says-what-a-made-machine-may-sense"
      "jitsusama.mycelium.madeSenses isn't the machine's three lists and sources as it says them where no word stays, says `sources` where the machine says none or every one is cut, keeps a row beneath a word that stays or that word in a shape, drops a row, a shape or a source no word that stays opens, or says `stays`."
      (
        let
          threads = {
            units = [
              [
                [
                  "harbour"
                  "quay"
                ]
                [ "channels" ]
                "id"
              ]
              [
                [ "harbour" ]
                [ "mentions" ]
                "id"
              ]
              [ [ "harbour-near" ] ]
            ];
            fields = {
              latest = "stamp";
              replies = "count";
            };
          };
          lines = {
            units = [
              [
                [ "kestrel" ]
                "id"
              ]
            ];
            fields.at = "time";
          };
          # A source whose units open with a kind, which no word of
          # `stays` can name.
          heads = {
            units = [
              [
                "id"
                [ "main" ]
              ]
            ];
            fields.head = "hex";
          };
          senses = {
            open = [
              "threads/quay/channels"
              "heads/library/main"
            ];
            fenced = [
              "threads/harbour/mentions"
              "threads/harbour-near"
            ];
            unfenced = [
              "threads/harbour"
              "threads/harbour/channels/C1"
              "lines/kestrel"
              "changes/forge.example"
            ];
            sources = { inherit threads lines heads; };
          };
          made = settings: (linux (both // settings)).jitsusama.mycelium.madeSenses;
          plain = {
            open = [ "changes/git.example/jsama" ];
            fenced = [ ];
            unfenced = [ ];
          };
        in
        made { inherit senses; } == senses
        && made { senses = plain; } == plain
        &&
          made {
            inherit senses;
            stays = {
              threads = [ "harbour" ];
              lines = [ "kestrel" ];
            };
          } == {
            inherit (senses) open;
            fenced = [ "threads/harbour-near" ];
            unfenced = [ "changes/forge.example" ];
            sources = {
              threads = threads // {
                units = [
                  [
                    [ "quay" ]
                    [ "channels" ]
                    "id"
                  ]
                  [ [ "harbour-near" ] ]
                ];
              };
              inherit heads;
            };
          }
        &&
          made {
            senses = {
              open = [ "lines/kestrel" ];
              sources = { inherit lines; };
            };
            stays.lines = [ "kestrel" ];
          } == {
            open = [ ];
            fenced = [ ];
            unfenced = [ ];
          }
      );

  # What reads each host's changes is the machine's to say, in a shape the
  # repositories built on core set, so the shape is held: a host names its
  # programs and may name a credential and how often it is read, a round is
  # never under a minute, and a host no unit could hold is refused, since a
  # reader told of one would never be asked for it.
  mycelium-changes-reader-takes-its-programs =
    holds "mycelium-changes-reader-takes-its-programs"
      "jitsusama.mycelium.readers.changes doesn't take a host naming its programs alone with no credential and a minute between reads, takes a round under a minute, a program by a relative path or a host no unit can hold, or its options changed their types."
      (
        let
          program = pkgs.writeShellScript "forge-changes-1.0" "exit 2";
          reading =
            changes:
            linux (
              both
              // {
                readers.changes = changes;
              }
            );
          told =
            (reading {
              hosts."git.example".programs = [ "${program}" ];
              hosts.forge = {
                programs = [
                  "${program}"
                  "/run/current-system/sw/bin/forge-advice"
                ];
                credential = "forge-token";
                every = 300;
              };
            }).jitsusama.mycelium.readers.changes;
          # Refused by the option's type, forced whole.
          typeRefuses =
            changes:
            let
              read = (reading changes).jitsusama.mycelium.readers.changes;
            in
            !(builtins.tryEval (builtins.deepSeq read read)).success;
          # Refused by the assertion that names the host.
          refusesHost =
            name:
            lib.any
              (
                check:
                !check.assertion
                && lib.hasPrefix "jitsusama.mycelium.readers.changes.hosts names a host no unit can hold: ${name}. " check.message
              )
              (reading {
                hosts.${name}.programs = [ "${program}" ];
              }).assertions;
          # What each option's type says it is, which a repository built on
          # core reads before setting one.
          options =
            ((bareNixos [ self.nixosModules.workstation ]).options.home-manager.users.type.getSubOptions [ ])
            .jitsusama.mycelium.readers.changes;
          host = options.hosts.type.getSubOptions [ ];
        in
        told.every == 60
        &&
          told.hosts."git.example" == {
            programs = [ "${program}" ];
            credential = null;
            every = 60;
          }
        && told.hosts.forge.credential == "forge-token"
        && told.hosts.forge.every == 300
        && lib.length told.hosts.forge.programs == 2
        && removeAttrs (reading { }).jitsusama.mycelium.readers.changes.hosts [ "github.com" ] == { }
        &&
          lib.all (check: check.assertion)
            (reading { hosts."git.example".programs = [ "${program}" ]; }).assertions
        && typeRefuses { every = 59; }
        && !typeRefuses { every = 60; }
        && typeRefuses { hosts.forge.programs = [ "bin/forge-changes" ]; }
        && typeRefuses {
          hosts.forge = {
            programs = [ ];
            every = 0;
          };
        }
        && typeRefuses {
          hosts.forge = {
            programs = [ ];
            credential = "../forge";
          };
        }
        && lib.all refusesHost [
          "Git.example"
          ".."
          "-forge"
          "forge:8443"
        ]
        && options.every.type.description == "integer between 60 and 86400 (both inclusive)"
        && options.hosts.type.description == "attribute set of (submodule)"
        && host.programs.type.description == "list of absolute path"
        &&
          host.credential.type.description == "null or string matching the pattern [A-Za-z0-9][A-Za-z0-9._-]*"
        && host.every.type.description == "positive integer, meaning >0"
      );

  # The reader makes its rounds from a timer, on a Linux machine that opens
  # a change to a cell's senses: while none is open no node takes a sense
  # of one, so nothing is read and no machine carries a unit it can't use.
  # The reader is told its hosts from the store, asks every realm's node,
  # and runs outside every slice agents run in, since a node takes what
  # was found from the person's own login alone. A host's credential is
  # loaded by name, never written anywhere, and GitHub's own program comes
  # first for github.com wherever the machine has the broker it asks
  # through. The timer counts from a round's end, so a host due every
  # round is never a moment early for one. A unit beside the rounds'
  # stands while the reader does and, stopped, says the reader off to
  # every realm's node in the rounds' own words, so a reader taken away
  # isn't read as failing for as long as the login lasts. The rounds and
  # their timer are part of that unit and the rounds ordered after it
  # and needing it, so systemd ends a round in flight before the off is
  # said and starts none after, and a switch that only changes the unit
  # keeps it standing, so a reader that stays is never
  # said off. That is what systemd and sd-switch do given those words,
  # which nothing here runs (readers/default.nix says where each was read), so
  # the unit is held to what they rest on: no word of its own lets
  # another unit's stop or restart take it down, its stop is given at
  # least as long as saying the reader off can take, by the reader's own
  # source, and the timer names no switch method, so a switch that
  # stopped it starts it again.
  mycelium-changes-reader-makes-its-rounds =
    holds "mycelium-changes-reader-makes-its-rounds"
      "A Linux machine opening a change to its cells' senses has no reader on a timer begun a minute after its units start and counted from its last round's end, the reader isn't told its hosts from the store or doesn't ask every realm's node, runs in a slice agents run in, doesn't load a host's credential by name, no unit started with the account's says the reader off to every realm's node as it stops, the rounds aren't stopped before that unit is or start without it, their timer isn't stopped with it or is ordered after anything, a switch that changes that unit restarts it or another unit's stop or restart takes it down, its stop is given less time than saying the reader off can take, the timer names a switch method, GitHub's program isn't first for github.com on a machine with the broker or is named on a Mac, a machine opening no change, one with no node, or a Mac, has a reader, or the switch doesn't warn of exactly the hosts it opens that no program reads."
      (
        let
          forge = "/run/current-system/sw/bin/forge-changes";
          sensing = both // {
            senses.open = [ "changes/git.example/jsama" ];
            readers.changes = {
              every = 120;
              hosts.forge = {
                programs = [ forge ];
                credential = "forge-token";
              };
              hosts."git.example".credential = "forge-token";
              hosts."github.com".programs = [ forge ];
            };
          };
          # The machine whole, for its own pkgs, and its account.
          machine = bareNixos [
            self.nixosModules.workstation
            { home-manager.users.someone.jitsusama.mycelium = sensing; }
          ];
          home = account machine;
          inherit (home.systemd.user) services timers;
          service = services.sense-reader-changes.Service;
          stands = services.sense-reader-changes-stands;
          # Whom the reader speaks to and how often its rounds are made,
          # the same for a round and for saying it off.
          spoken = [
            "--mycelium"
            (lib.getExe (lockedFor machine.pkgs.stdenv.hostPlatform.system))
            "--realm"
            "home"
            "--realm"
            "other"
            "--every"
            "120"
          ];
          built = path: lib.getExe (machine.pkgs.callPackage path { });
          github = built ./changes-github/package.nix;
          hosts = home.jitsusama.mycelium.readers.changes.hosts;
          told = machine.pkgs.writeText "sense-reader-changes.json" (
            builtins.toJSON {
              hosts = {
                forge = {
                  programs = [ forge ];
                  credential = "forge-token";
                  every = 60;
                };
                "git.example" = {
                  programs = [ ];
                  credential = "forge-token";
                  every = 60;
                };
                "github.com" = {
                  programs = [
                    github
                    forge
                  ];
                  credential = null;
                  every = 60;
                };
              };
            }
          );
          unread = settings: (linux settings).systemd.user;
          hasReader =
            user:
            user.services ? sense-reader-changes
            || user.services ? sense-reader-changes-stands
            || (user.timers or { }) ? sense-reader-changes;
          # What the switch says of the hosts an account opens and nothing
          # reads.
          warnedOf = account: lib.filter (lib.hasInfix "which no program reads") account.warnings;
          # A unit no switch stops or restarts and that says none of
          # the words by which another unit's stop or restart takes it
          # down (`stoppedWithAnother`), as `kept` holds of a node in
          # mycelium-lends-from-the-store.
          stays =
            unit:
            unit.X-SwitchMethod or null == "keep-old"
            && unit.X-Restart-Triggers or [ ] == [ ]
            && lib.all (word: !(unit ? ${word})) stoppedWithAnother;
          # The milliseconds the one line of FILE that opens as NAMED
          # gives, more than any stop is given where no line or several
          # do.
          span =
            file: named:
            let
              said = "${named}Duration::from_(secs|millis)\\(([0-9]+)\\)[,;]";
              lines = lib.splitString "\n" (builtins.readFile file);
              found = lib.filter (words: words != null) (map (builtins.match said) lines);
              given = lib.head found;
            in
            if lib.length found == 1 then
              lib.toInt (lib.elemAt given 1) * (if lib.head given == "secs" then 1000 else 1)
            else
              86400000;
          # How long saying the reader off can take, in milliseconds:
          # each of the two realms' nodes in turn, given the reader's
          # patience for a saying, then its grace to be ended in, then
          # as long again as each of its two outputs is still listened
          # to.
          off =
            2
            * (
              span ./sense-reader/src/round.rs " *saying: "
              + span ./sense-reader/src/run.rs "const GRACE: Duration = "
              + 2 * span ./sense-reader/src/run.rs "const LINGER: Duration = "
            );
          # Whether TEXT, the reader's main, makes each of its rounds
          # with the patience `off` reads and says the word nowhere
          # else: as many lines give the field its default as open a
          # round, one at least, and no other line names it. So a
          # patience handed in by the field's name alone, set after, or
          # a round made with none said here, is refused, not passed
          # for want of a line to judge.
          patient =
            text:
            let
              lines = lib.splitString "\n" text;
              saying = infix: lib.length (lib.filter (lib.hasInfix infix) lines);
              given = saying "patience: Patience::default(),";
            in
            given > 0 && given == saying "Round {" && given == saying "patience";
          main = builtins.readFile ./sense-reader/src/main.rs;
          # The reader's main with a line OF its own in place of each
          # that gives the patience, which `patient` must refuse.
          impatient = of: !patient (lib.replaceStrings [ "patience: Patience::default()," ] [ of ] main);
          # The same with OF in place of the first such line alone, a
          # later round keeping its default: refused by the counts,
          # some line still giving the default.
          impatientAtOne =
            of:
            let
              given = "patience: Patience::default(),";
              parts = lib.splitString given main;
            in
            lib.length parts > 2
            && !patient (lib.head parts + of + lib.concatStringsSep given (lib.tail parts));
        in
        home.systemd.user.sockets ? github-broker
        &&
          lib.splitString " " (toString service.ExecStart) == [
            (built ./sense-reader/package.nix)
            "changes"
            "--hosts"
            "${told}"
          ]
          ++ spoken
        # Stopped as a switch takes the reader away or the account's units
        # stop, it says the reader off to both realms' nodes, each given
        # 30 s to take it.
        &&
          lib.splitString " " (toString stands.Service.ExecStop) == [
            (built ./sense-reader/package.nix)
            "changes"
            "--off"
          ]
          ++ spoken
        && stands.Service.Type == "oneshot"
        && stands.Service.RemainAfterExit
        && stands.Service.TimeoutStopSec == "90s"
        && off <= 90 * 1000
        && patient main
        && impatient "patience: Patience { saying: LONG, ..Patience::default() },"
        && impatient "patience,"
        && impatient ""
        && impatientAtOne "patience: Patience { saying: LONG, ..Patience::default() },"
        && impatientAtOne "patience,"
        && impatientAtOne ""
        && !patient ""
        && !patient (main + "    let other = Round {\n")
        && !patient (main + "    round.patience.saying = Duration::from_secs(300);\n")
        && stands.Service.Slice == "background.slice"
        && stands.Install.WantedBy == [ "default.target" ]
        # A round in flight stops before the off is said, whatever begins
        # the stop, and none starts after; the timer stops with it, after
        # nothing (../readers/ordered.sh); a switch that only changes the
        # unit leaves it standing.
        && services.sense-reader-changes.Unit.PartOf == [ "sense-reader-changes-stands.service" ]
        && services.sense-reader-changes.Unit.After == [ "sense-reader-changes-stands.service" ]
        && services.sense-reader-changes.Unit.Requisite == [ "sense-reader-changes-stands.service" ]
        && timers.sense-reader-changes.Unit.PartOf == [ "sense-reader-changes-stands.service" ]
        && !(timers.sense-reader-changes.Unit ? After)
        && stays stands.Unit
        && !stays (removeAttrs stands.Unit [ "X-SwitchMethod" ])
        && !stays (stands.Unit // { X-SwitchMethod = "restart"; })
        && !stays (stands.Unit // { X-Restart-Triggers = [ "/nix/store/reader" ]; })
        && !stays (stands.Unit // { PartOf = [ "other.service" ]; })
        && !stays (stands.Unit // { BindsTo = [ "other.service" ]; })
        && !stays (stands.Unit // { Requires = [ "other.service" ]; })
        && !stays (stands.Unit // { RequiresMountsFor = [ "/mnt" ]; })
        && !stays (stands.Unit // { Requisite = [ "other.service" ]; })
        && !stays (stands.Unit // { Conflicts = [ "other.service" ]; })
        && !stays (stands.Unit // { StopPropagatedFrom = [ "other.service" ]; })
        && !stays (stands.Unit // { StopWhenUnneeded = true; })
        # A switch to an account from before that unit stops it, and the
        # timer with it; sd-switch starts the timer again only as a
        # unit that names no method of its own.
        && !(timers.sense-reader-changes.Unit ? X-SwitchMethod)
        &&
          hosts."github.com".programs == [
            github
            forge
          ]
        && service.Type == "oneshot"
        && service.LoadCredential == [ "forge-token" ]
        && service.StateDirectory == "sense-reader/changes"
        && service.StateDirectoryMode == "0700"
        && service.Slice == "background.slice"
        # Two realms' nodes to ask, hand what was found and tell how the
        # reader stands, and three programs to run.
        && service.TimeoutStartSec == "375s"
        # The first round a minute after the account's units start, which
        # nothing else would begin, and each after from the last one's end.
        && timers.sense-reader-changes.Timer.OnStartupSec == "1min"
        && timers.sense-reader-changes.Timer.OnUnitInactiveSec == "120s"
        && timers.sense-reader-changes.Timer.AccuracySec == "1s"
        && timers.sense-reader-changes.Install.WantedBy == [ "timers.target" ]
        && !(services.sense-reader-changes ? Install)
        # Nothing of `changes` open, or another source's units alone.
        && !hasReader (unread both)
        && !hasReader (unread (both // { senses.unfenced = [ "mail/inbox" ]; }))
        && hasReader (unread (both // { senses.fenced = [ "changes/forge" ]; }))
        # A machine with no node has nobody to ask what its cells sense.
        && !hasReader (unread {
          inherit (sensing) senses readers;
        })
        # git.example is opened and named with no program, so the switch
        # says it is unread, and says nothing of a host a program reads, of
        # a machine with no node, or of a Mac, where no reader runs.
        && map (lib.hasInfix "changes of git.example to") (warnedOf home) == [ true ]
        && warnedOf (linux (both // { senses.open = [ "changes/github.com/jsama/tern" ]; })) == [ ]
        &&
          warnedOf (linux {
            inherit (sensing) senses readers;
          }) == [ ]
        && warnedOf (mac sensing) == [ ]
        # A Mac runs no reader, so GitHub's program isn't named on one.
        && (mac sensing).jitsusama.mycelium.readers.changes.hosts."github.com".programs == [ forge ]
        && !((mac sensing).launchd.agents ? sense-reader-changes)
      );

  # A machine naming a repository says the `refs` source to its node, a
  # unit for each word with `main`, each ref it names beside the
  # branches and, where its nodes read a name, a branch by a name of one
  # part to four, the head its one field, and reads it with the changes
  # reader's rounds while a cell
  # may sense it; their timer begins each round on the second of the
  # minute the machine's identity sets rather than on the minute's edge,
  # so many machines reading one repository don't ask it at once. One
  # naming none says and reads nothing, so no machine's units change
  # until it names one. One whose nodes are built from a mycelium that
  # reads no name says no branch by its name, which that node would
  # shut every unit over, and is warned at its switch, whether that
  # source lacks the file or holds the line only in a comment. One
  # naming the most refs beside the branches says the eight shapes a
  # table may say of one source, and no more.
  mycelium-refs-reader-reads-the-heads-named =
    holds "mycelium-refs-reader-reads-the-heads-named"
      "A Linux machine naming a repository and opening it to its cells' senses doesn't say the refs source as a unit for each word with main, each ref named beside the branches and a branch by a name of one part to four, and a hex head, one naming three refs beside the branches doesn't say eight shapes, one whose nodes read no name says a branch by its name or isn't warned, a ref beside the branches that is no two words, is under heads, is named twice or is a fourth isn't refused, has no reader of its own state on a timer each minute at a second its identity sets, or one naming none says the source or has a reader, one opening none has a reader, a Mac has one, a word no table takes or a URL holding a password or token isn't refused, or an ssh user or a plain URL is, or a minute isn't the least between reads."
      (
        let
          inherit (refsReading.systemd.user) services timers;
          named = settings: linux (both // settings);
          library.readers.refs.repositories.library = "https://git.example/someone/library.git";
          hasReader =
            home:
            home.systemd.user.services ? sense-reader-refs
            || home.systemd.user.services ? sense-reader-refs-stands
            || (home.systemd.user.timers or { }) ? sense-reader-refs;
          refusesWord =
            word:
            lib.any (
              check:
              !check.assertion
              && lib.hasPrefix "jitsusama.mycelium.readers.refs.repositories names a word no table takes: ${word}. " check.message
            ) (named { readers.refs.repositories.${word} = "https://git.example/a.git"; }).assertions;
          refusesSecret =
            url:
            lib.any (
              check:
              !check.assertion
              && lib.hasPrefix "jitsusama.mycelium.readers.refs.repositories gives a URL holding a password or token for library:" check.message
            ) (named { readers.refs.repositories.library = url; }).assertions;
          refusesOthers =
            others:
            lib.any (
              check:
              !check.assertion
              && lib.hasPrefix "jitsusama.mycelium.readers.refs.others names what no table takes as a ref beside the branches: " check.message
            ) (withOthers others).assertions;
          # The library's machine naming `others` beside its repository.
          withOthers =
            others:
            named {
              readers.refs = library.readers.refs // {
                inherit others;
              };
            };
          fullest = withOthers [
            "a/b"
            "c/d"
            "e-2/f"
          ];
          # A machine whose nodes are built from a source that reads no
          # name: what it says of the library, and whether it is warned.
          older = name: named (library // { nodeFrom = standIn name; });
          warned = home: lib.any (lib.hasInfix "reads no level said as `name`") home.warnings;
          typeRefuses =
            refs:
            let
              read = (named { readers.refs = refs; }).jitsusama.mycelium.readers.refs;
            in
            !(builtins.tryEval (builtins.deepSeq read read)).success;
        in
        refsReading.jitsusama.mycelium.senses.sources.refs.units == [
          [
            [ "library" ]
            [ "main" ]
          ]
          [
            [ "library" ]
            [ "judged" ]
            [ "main" ]
          ]
        ]
        ++ lib.genList (
          at:
          [
            [ "library" ]
            [ "heads" ]
          ]
          ++ lib.genList (_: "name") (at + 1)
        ) 4
        &&
          lib.all
            (
              name:
              (older name).jitsusama.mycelium.senses.sources.refs.units == [
                [
                  [ "library" ]
                  [ "main" ]
                ]
              ]
              && warned (older name)
            )
            [
              "without"
              "reads-no-name"
            ]
        && !warned refsReading
        && !warned bothOn
        && lib.all refusesOthers [
          [ "judged" ]
          [ "judged/main/more" ]
          [ "Judged/main" ]
          [ "heads/main" ]
          [
            "judged/main"
            "judged/main"
          ]
          [
            "a/b"
            "c/d"
            "e/f"
            "g/h"
          ]
        ]
        && lib.all (check: check.assertion) fullest.assertions
        && lib.length fullest.jitsusama.mycelium.senses.sources.refs.units == 8
        && refsReading.jitsusama.mycelium.senses.sources.refs.fields == { head = "hex"; }
        && services.sense-reader-refs.Service.StateDirectory == "sense-reader/refs"
        && lib.hasInfix "sense-reader-refs.json" (toString services.sense-reader-refs.Service.ExecStart)
        && services ? sense-reader-refs-stands
        &&
          timers.sense-reader-refs.Timer == {
            OnCalendar = "*:*:00";
            RandomizedOffsetSec = "59s";
            AccuracySec = "1s";
          }
        && lib.all (check: check.assertion) refsReading.assertions
        # Naming none says nothing and reads nothing; naming one that no
        # cell may sense says it and reads nothing.
        && !(bothOn.jitsusama.mycelium.senses.sources ? refs)
        && !hasReader bothOn
        && (named library).jitsusama.mycelium.senses.sources ? refs
        && !hasReader (named library)
        && !(
          (mac (both // library // { senses.open = [ "refs/library" ]; })).launchd.agents ? sense-reader-refs
        )
        && refusesWord "Library"
        && lib.all refusesSecret [
          "https://someone:secret@git.example/library.git"
          "https://TOKEN@git.example/library.git"
          "http://someone@git.example/library.git"
          "ssh://git:secret@git.example/library.git"
        ]
        && !refusesSecret "ssh://git@git.example/library.git"
        && !refusesSecret "git@git.example:library.git"
        && !refusesSecret "https://git.example/someone/library.git"
        && refusesWord "lib.rary"
        && !refusesWord "library-2"
        && typeRefuses { every = 59; }
      );

  # A machine giving itself a word says the `typed` source to its node,
  # a unit for each session's address beneath the word with the five
  # fields a line is said by, none of a kind that holds a sentence, and
  # reads it with the changes reader's rounds while a cell may sense it:
  # for the home realm's node alone, since the record read is the home
  # realm's, a round half a minute after the last ended, so a line is
  # told inside the minute it was typed in. One giving no word says and
  # reads nothing, so no machine's units change until it gives one, and
  # a unit opened beneath another word is warned of, since nothing
  # reads it. A machine that names another's word says it in the source
  # beside its own and is not warned of a row opened for it, which holds
  # what that machine's node asks open, where one unnamed would be
  # answered shut.
  mycelium-typed-reader-reads-where-the-machine-says =
    let
      named = settings: linux (both // settings);
      worded.readers.typed.word = "kestrel";
      strayed = named (
        worded
        // {
          senses.unfenced = [
            "typed/kestrel/3022594A"
            "typed/osprey"
            "typed/kestrels"
          ];
        }
      );
      # A machine that made another, whose node asks it of `typed/osprey`.
      making = named {
        readers.typed = {
          word = "kestrel";
          elsewhere = [
            "osprey"
            "kestrel"
            "osprey"
          ];
        };
        senses.unfenced = [
          "typed/kestrel"
          "typed/osprey"
          "typed/tern"
        ];
      };
      wordless = named { senses.unfenced = [ "typed/kestrel" ]; };
      realmless = linux (worded // { senses.unfenced = [ "typed/kestrel" ]; });
      onMac = mac (both // worded // { senses.unfenced = [ "typed/kestrel" ]; });
      warned = at: lib.filter (lib.hasInfix "the lines typed are read for cells only") at.warnings;
      source = at: at.jitsusama.mycelium.senses.sources.typed or null;
      hasReader =
        home:
        home.systemd.user.services ? sense-reader-typed
        || home.systemd.user.services ? sense-reader-typed-stands
        || (home.systemd.user.timers or { }) ? sense-reader-typed;
      typeRefuses =
        word:
        let
          read = (named { readers.typed.word = word; }).jitsusama.mycelium.readers.typed;
        in
        !(builtins.tryEval (builtins.deepSeq read read)).success;
      inherit (typedReading.systemd.user) services timers;
      round = services.sense-reader-typed;
      started = lib.splitString " " (toString round.Service.ExecStart);
      after = flag: lib.elemAt started (lib.lists.findFirstIndex (word: word == flag) null started + 1);
      said = {
        units = [
          [
            [ "kestrel" ]
            "id"
          ]
        ];
        # Each field's kind, the one a word list last.
        fields = {
          at = "time";
          chars = "count";
          quest = "id";
          sha = "hex";
          how = [
            "typed"
            "outside"
          ];
        };
      };
      held = {
        "a machine that gives itself a word doesn't say the lines typed as the reader hands them" =
          source typedReading == said && source (named worded) == said && source strayed == said;
        "one that senses has no reader of the lines typed with a state folder of its own" =
          lib.hasInfix "/bin/sense-reader typed --hosts /nix/store/" (toString round.Service.ExecStart)
          && lib.hasInfix "-sense-reader-typed.json --mycelium /nix/store/" (toString round.Service.ExecStart)
          && round.Service.StateDirectory == "sense-reader/typed"
          && round.Service.StateDirectoryMode == "0700";
        "its reader asks another realm's node than the home realm's, whose record it reads" =
          lib.count (word: word == "--realm") started == 1 && after "--realm" == "home";
        "its reader isn't said the source's receptor, or has no unit to say it off" =
          after "--every" == "30" && services ? sense-reader-typed-stands;
        "its rounds don't come half a minute after the last ended" =
          timers.sense-reader-typed.Timer.OnUnitInactiveSec == "30s"
          && lib.elem "timers.target" timers.sense-reader-typed.Install.WantedBy;
        "a sound machine is refused or warned" =
          lib.all (check: check.assertion) typedReading.assertions && warned typedReading == [ ];
        "one giving no word says the source or has a reader" =
          source bothOn == null && !hasReader bothOn && source wordless == null && !hasReader wordless;
        "one opening no unit of its word, or with no node, or a Mac, has a reader" =
          !hasReader (named worded) && !hasReader realmless && !(onMac.launchd.agents ? sense-reader-typed);
        "one opening a session of its word alone has no reader" = hasReader strayed;
        "one opening units of the lines typed outside its word isn't warned of exactly those" =
          map (lib.hasInfix "opens typed/osprey, typed/kestrels, which nothing on") (warned strayed) == [
            true
          ]
          && map (lib.hasInfix "opens typed/kestrel, which nothing on") (warned wordless) == [ true ];
        "one naming another machine's word doesn't say it once beside its own, is warned of its row" =
          (source making).units == [
            [
              [
                "kestrel"
                "osprey"
              ]
              "id"
            ]
          ]
          && map (lib.hasInfix "opens typed/tern, which nothing on") (warned making) == [ true ];
        "one naming another machine's word, with none of its own, says a source" =
          source (named {
            readers.typed.elsewhere = [ "osprey" ];
          }) == null;
        "a machine's own word isn't the one word of the lines typed that stays on it, or one giving no word says one stays" =
          typedReading.jitsusama.mycelium.stays == {
            typed = [ "kestrel" ];
          }
          && making.jitsusama.mycelium.stays == { typed = [ "kestrel" ]; }
          && bothOn.jitsusama.mycelium.stays == { }
          && wordless.jitsusama.mycelium.stays == { };
        "a word no table takes isn't refused, or one a table takes is" =
          typeRefuses "Kestrel"
          && typeRefuses "kes.trel"
          && typeRefuses "v2s-machine-name-of-thirty-five-bytes"
          && !typeRefuses "kestrel-2";
      };
      wrong = lib.attrNames (lib.filterAttrs (_: holding: !holding) held);
    in
    holds "mycelium-typed-reader-reads-where-the-machine-says"
      "Of what a machine says of sensing the lines typed: ${lib.concatStringsSep "; " wrong}."
      (wrong == [ ]);

  # A machine naming a road says the `runs` source to its node, a unit
  # for each run's name beneath the road's word with the three fields an
  # end is said by, none of a kind that holds a sentence, and reads it
  # with the changes reader's rounds while a cell may sense it: a round
  # as soon as the road's folder moves, by a path unit that goes with
  # the reader's stand as its timer does, and half a minute after the
  # last ended. One naming none says and reads nothing, so no machine's
  # units change until it names one, and no other reader gains a path
  # unit. One whose nodes are built from a mycelium that reads no name
  # says no source, which that node would shut every unit over, is
  # warned at its switch, and is refused where it opens a run all the
  # same. A word no table takes and a folder that is no whole path of
  # plain parts are refused.
  mycelium-runs-reader-reads-the-roads-named =
    let
      named = settings: linux (both // settings);
      road.readers.runs.roads.hand = "/var/lib/kept-runs/ended";
      two = named {
        senses.open = [ "runs/hand" ];
        readers.runs.roads = {
          hand = "/var/lib/kept-runs/ended";
          laid = "/var/lib/laid/ended";
        };
      };
      onMac = mac (both // road // { senses.open = [ "runs/hand" ]; });
      older = name: settings: named (road // settings // { nodeFrom = standIn name; });
      source = at: at.jitsusama.mycelium.senses.sources.runs or null;
      warned = home: lib.any (lib.hasInfix "so no run is sensed by its name here") home.warnings;
      hasReader =
        home:
        home.systemd.user.services ? sense-reader-runs
        || home.systemd.user.services ? sense-reader-runs-stands
        || (home.systemd.user.timers or { }) ? sense-reader-runs
        || (home.systemd.user.paths or { }) ? sense-reader-runs;
      refuses =
        opening: roads:
        lib.any (check: !check.assertion && lib.hasPrefix opening check.message)
          (named { readers.runs.roads = roads; }).assertions;
      refusesWord =
        word:
        refuses "jitsusama.mycelium.readers.runs.roads names a word no table takes" {
          ${word} = "/var/lib/kept-runs/ended";
        };
      refusesFolder =
        folder:
        refuses "jitsusama.mycelium.readers.runs.roads gives what is no folder by its whole path for hand:"
          {
            hand = folder;
          };
      inherit (runsReading.systemd.user) services timers paths;
      round = services.sense-reader-runs;
      started = lib.splitString " " (toString round.Service.ExecStart);
      after = flag: lib.elemAt started (lib.lists.findFirstIndex (word: word == flag) null started + 1);
      said = words: {
        units = [
          [
            words
            "name"
          ]
        ];
        fields = {
          code = "count";
          ended = "time";
          state = [
            "passed"
            "failed"
            "stopped"
          ];
        };
      };
      held = {
        "a machine that names a road doesn't say the runs as the reader hands them" =
          source runsReading == said [ "hand" ]
          && source (named road) == said [ "hand" ]
          &&
            source two == said [
              "hand"
              "laid"
            ];
        "one that senses has no reader of the runs with a state folder of its own" =
          lib.hasInfix "/bin/sense-reader runs --hosts /nix/store/" (toString round.Service.ExecStart)
          && lib.hasInfix "-sense-reader-runs.json --mycelium /nix/store/" (toString round.Service.ExecStart)
          && round.Service.StateDirectory == "sense-reader/runs"
          && round.Service.StateDirectoryMode == "0700";
        "its reader isn't said the source's receptor, or has no unit to say it off" =
          after "--every" == "30" && services ? sense-reader-runs-stands;
        "its rounds don't come half a minute after the last ended" =
          timers.sense-reader-runs.Timer.OnUnitInactiveSec == "30s"
          && lib.elem "timers.target" timers.sense-reader-runs.Install.WantedBy;
        "no round starts as a road's folder moves, or the unit that starts it stays once the reader is said off" =
          paths.sense-reader-runs.Path == {
            PathChanged = [ "/var/lib/kept-runs/ended" ];
            Unit = "sense-reader-runs.service";
          }
          &&
            two.systemd.user.paths.sense-reader-runs.Path.PathChanged == [
              "/var/lib/kept-runs/ended"
              "/var/lib/laid/ended"
            ]
          && paths.sense-reader-runs.Unit.PartOf == [ "sense-reader-runs-stands.service" ]
          && !(paths.sense-reader-runs.Unit ? After)
          && lib.elem "paths.target" paths.sense-reader-runs.Install.WantedBy;
        "a reader of a source no folder's moving starts has a path unit" =
          !((refsReading.systemd.user.paths or { }) ? sense-reader-refs)
          && !((typedReading.systemd.user.paths or { }) ? sense-reader-typed);
        "a sound machine is refused or warned" =
          lib.all (check: check.assertion) runsReading.assertions
          && lib.all (check: check.assertion) two.assertions
          && !warned runsReading;
        "one naming no road says the source or has a reader" = source bothOn == null && !hasReader bothOn;
        "one opening no run, or a Mac, has a reader" =
          !hasReader (named road) && !(onMac.launchd.agents ? sense-reader-runs);
        "one whose nodes read no name says the source, has a reader or isn't warned" =
          lib.all
            (name: source (older name { }) == null && !hasReader (older name { }) && warned (older name { }))
            [
              "without"
              "reads-no-name"
            ];
        "one whose nodes read no name opens a run and isn't refused" = lib.any (
          check:
          !check.assertion
          && lib.hasPrefix "jitsusama.mycelium.senses opens runs/hand, and the mycelium" check.message
        ) (older "without" { senses.open = [ "runs/hand" ]; }).assertions;
        "a word no table takes isn't refused, or one a table takes is" =
          refusesWord "Hand" && refusesWord "ha.nd" && !refusesWord "hand-2";
        "a folder that is no whole path of plain parts isn't refused, or one that is, is" =
          lib.all refusesFolder [
            "ended"
            "/var/lib/kept runs"
            "/var/lib/../ended"
            "/var/lib/ended/"
            "/var/%i/ended"
            "/"
          ]
          && !refusesFolder "/var/lib/kept-runs/ask_sh/ended.2";
      };
      wrong = lib.attrNames (lib.filterAttrs (_: holding: !holding) held);
    in
    holds "mycelium-runs-reader-reads-the-roads-named"
      "Of what a machine says of sensing how its runs ended: ${lib.concatStringsSep "; " wrong}."
      (wrong == [ ]);

  # A module outside this one says a source to the node and names what
  # reads it, and gets the changes reader's rounds of that source with
  # no file of this module: while the machine opens a unit of it, on
  # Linux, for the nodes of the realms the source names or of every
  # realm. A source nothing opens has no reader, so naming one changes
  # no machine's units until a cell may sense it. What would leave a
  # cell's sense taken and told nothing is said at the switch: a first
  # part opened that no program reads is warned of, and a source no
  # table says, one a reader of core's own reads, a first part no unit
  # can hold and a realm the machine has no node in are refused. Such a
  # module is also told whether the machine's nodes read a level said
  # as `name`, so it says a shape holding one only where they do.
  mycelium-reads-a-source-a-module-says =
    let
      grammar.senses.sources.builds = {
        units = [
          [
            [
              "harbour"
              "quay"
            ]
            "name"
            "id"
          ]
        ];
        fields = {
          number = "count";
          state = [
            "running"
            "passed"
          ];
        };
      };
      reader = {
        reads = "the builds a build service ran";
        readsShort = "the builds";
        hosts.harbour = {
          programs = [ "/bin/harbour-builds" ];
          credential = "harbour-token";
        };
      };
      # A machine saying the source and naming the reader, with what
      # else it says of mycelium, opening the units given.
      machine =
        others: settings: opened:
        linux (
          both
          // others
          // {
            readers.sources.builds = reader // settings;
            senses = grammar.senses // {
              unfenced = opened;
            };
          }
        );
      named = machine { };
      # The sound machine whole, for its own pkgs, and its account.
      sound = bareNixos [
        self.nixosModules.workstation
        {
          home-manager.users.someone.jitsusama.mycelium = both // {
            readers.sources.builds = reader;
            senses = grammar.senses // {
              unfenced = [ "builds/harbour" ];
            };
          };
        }
      ];
      reading = account sound;
      narrowed = named {
        realms = [ "other" ];
        every = 300;
      } [ "builds/harbour/ship" ];
      unopened = named { } [ ];
      strayed = named { } [
        "builds/harbour"
        "builds/quay/ship"
      ];
      onMac = mac (
        both
        // {
          readers.sources.builds = reader;
          senses = grammar.senses // {
            unfenced = [ "builds/harbour" ];
          };
        }
      );
      hasReader =
        home:
        home.systemd.user.services ? sense-reader-builds
        || home.systemd.user.services ? sense-reader-builds-stands
        || (home.systemd.user.timers or { }) ? sense-reader-builds;
      warned = home: lib.filter (lib.hasInfix "which no program reads") home.warnings;
      # The messages of what a machine naming the reader so is refused
      # for.
      refused =
        settings: said:
        map (check: check.message) (
          lib.filter (check: !check.assertion)
            (linux (
              both
              // said
              // {
                readers.sources = settings;
              }
            )).assertions
        );
      refusedFor =
        words: settings: said:
        map (lib.hasInfix words) (refused settings said) == [ true ];
      typeRefuses =
        settings:
        let
          read = (named settings [ ]).jitsusama.mycelium.readers.sources;
        in
        !(builtins.tryEval (builtins.deepSeq read read)).success;
      round = home: home.systemd.user.services.sense-reader-builds;
      started = home: lib.splitString " " (toString (round home).Service.ExecStart);
      after =
        home: flag:
        lib.elemAt (started home) (lib.lists.findFirstIndex (word: word == flag) null (started home) + 1);
      realmsOf =
        home:
        map (at: lib.elemAt (started home) (at + 1)) (
          lib.filter (at: lib.elemAt (started home) at == "--realm") (
            lib.range 0 (lib.length (started home) - 2)
          )
        );
      # The file the sound machine's reader is to be told, made as the
      # module makes its own and held to it by its path: reading the
      # file would build it inside the evaluation.
      told = sound.pkgs.writeText "sense-reader-builds.json" (
        builtins.toJSON {
          hosts.harbour = {
            programs = [ "/bin/harbour-builds" ];
            credential = "harbour-token";
            every = 60;
          };
        }
      );
      held = {
        "a machine opening a unit of a source a module reads has no reader of it with a state folder of its own" =
          lib.hasInfix "/bin/sense-reader builds --hosts /nix/store/" (
            toString (round reading).Service.ExecStart
          )
          && (round reading).Service.StateDirectory == "sense-reader/builds"
          && reading.systemd.user.services ? sense-reader-builds-stands
          && lib.elem "timers.target" reading.systemd.user.timers.sense-reader-builds.Install.WantedBy;
        "its reader isn't told the programs, credential and pace the module names for each first part" =
          after reading "--hosts" == "${told}"
          && lib.any (lib.hasPrefix "harbour-token") (
            lib.toList ((round reading).Service.LoadCredential or [ ])
          );
        "its reader doesn't ask the node of every realm the machine has, a round a minute after the last" =
          lib.sort lib.lessThan (realmsOf reading) == [
            "home"
            "other"
          ]
          && after reading "--every" == "60"
          && reading.systemd.user.timers.sense-reader-builds.Timer.OnUnitInactiveSec == "60s";
        "one naming a realm and a pace isn't read for that realm's node alone, at that pace" =
          realmsOf narrowed == [ "other" ]
          && after narrowed "--every" == "300"
          && narrowed.systemd.user.timers.sense-reader-builds.Timer.OnUnitInactiveSec == "300s";
        "a sound machine is refused or warned" =
          lib.all (check: check.assertion) reading.assertions && warned reading == [ ];
        "one opening no unit of the source, or a Mac, has a reader" =
          !hasReader unopened
          && !hasReader bothOn
          && !(onMac.launchd.agents ? sense-reader-builds)
          && warned unopened == [ ];
        "one opening a first part no program reads isn't warned of exactly that part" =
          hasReader strayed
          && map (lib.hasInfix "opens builds of quay to this machine's cells") (warned strayed) == [ true ];
        "a source no table says isn't refused" = refusedFor "names a source no table says: builds." {
          builds = reader;
        } { };
        "a source a reader of core's own reads isn't refused" =
          refusedFor "names a source a reader of core's own reads: changes."
            {
              changes = reader;
            }
            { };
        "a first part no unit can hold isn't refused" =
          refusedFor "names a first part no unit can hold: builds/Harbour."
            {
              builds = {
                inherit (reader) reads;
                hosts.Harbour = { };
              };
            }
            grammar;
        "a realm the machine has no node in isn't refused" =
          refusedFor "names a realm this machine has no node in: elsewhere."
            {
              builds = reader // {
                realms = [
                  "home"
                  "elsewhere"
                ];
              };
            }
            grammar;
        "a pace under a minute, or a program by no absolute path, isn't refused" =
          typeRefuses { every = 59; }
          && !typeRefuses { every = 60; }
          && typeRefuses { hosts.harbour.programs = [ "bin/harbour-builds" ]; };
        "a machine doesn't say whether its nodes read a level said as a name" =
          reading.jitsusama.mycelium.readers.readsNames
          &&
            lib.all
              (name: !(machine { nodeFrom = standIn name; } { } [ ]).jitsusama.mycelium.readers.readsNames)
              [
                "without"
                "reads-no-name"
              ];
      };
      wrong = lib.attrNames (lib.filterAttrs (_: holding: !holding) held);
    in
    holds "mycelium-reads-a-source-a-module-says"
      "Of a source a module says and names a reader for: ${lib.concatStringsSep "; " wrong}. A sound machine is refused for: ${
        builtins.toJSON (
          map (check: check.message) (lib.filter (check: !check.assertion) reading.assertions)
        )
      }; warned: ${builtins.toJSON (warned reading)}."
      (wrong == [ ]);

  # The owners a machine names for it are read through gh's own sign-in,
  # by the gh its account holds, and gh is named to the reader nowhere a
  # machine names none, so it is never asked there; there both words are
  # unset, so one left in the user manager's environment never reaches
  # the reader either. The owners are joined
  # by commas into one word, since home-manager writes each item unquoted
  # and systemd splits an unquoted one at whitespace.
  mycelium-changes-reader-asks-gh-for-the-owners-named-alone =
    holds "mycelium-changes-reader-asks-gh-for-the-owners-named-alone"
      "A machine naming owners for GitHub's changes to be read through gh doesn't hand the reader exactly those owners and its account's gh, or one naming none hands it either or leaves either to the user manager's own environment, or either leaves it a word of a tool gateway."
      (
        let
          sensing = both // {
            senses.open = [ "changes/github.com/jsama" ];
          };
          named = linux (
            sensing
            // {
              readers.changes.githubThroughGh = [
                "Someone"
                "other-one"
              ];
            }
          );
          service = home: home.systemd.user.services.sense-reader-changes.Service;
          environment = home: (service home).Environment or [ ];
          unset = home: (service home).UnsetEnvironment or [ ];
          gateway = [
            "CHANGES_GITHUB_THROUGH_GATEWAY"
            "CHANGES_GITHUB_GATEWAY"
            "CHANGES_GITHUB_GATEWAY_TOKEN"
          ];
        in
        environment named == [
          "CHANGES_GITHUB_THROUGH_GH=Someone,other-one"
          "CHANGES_GITHUB_GH=${lib.getExe named.programs.gh.package}"
        ]
        && unset named == gateway
        && environment (linux sensing) == [ ]
        &&
          unset (linux sensing) == [
            "CHANGES_GITHUB_THROUGH_GH"
            "CHANGES_GITHUB_GH"
          ]
          ++ gateway
      );

  # What a machine lends reaches its home realm's node from the store, as the
  # declaration does: an agent runs as the account, so a file in its config
  # folder could raise a machine's cap or send its requests elsewhere. Its
  # names are the locked mycelium's own, read from its source, since the
  # node refuses a file with a name it doesn't know, and its budget kinds
  # are the lender's words, so a kind core writes is one it takes. A lend
  # leaving its defaults unsaid is written with them. A budget with no key
  # says none, a further realm's node lends nothing, and what mycelium
  # would refuse or read wider than meant is refused as the machine builds.
  mycelium-lends-from-the-store =
    holds "mycelium-lends-from-the-store"
      "A lending NixOS machine doesn't evaluate, its home realm node isn't given its lend as a store file holding it, a switch may stop or restart a running Linux node or anything restarts one in its place or a unit it requires, a kept node doesn't root a file holding its start word for word and, after it, the links to its kits a node given one by a link is led by, given up after 30 s and killed 5 s on, or let that root go as it stops, a unit is ordered after a node, a lending node's stop timeout isn't a minute past its drain or the locked mycelium doesn't read the drain in seconds, the lend's fields aren't the locked mycelium's own by name and type, from structs serde reads plainly and the lender parses the file into, the lender doesn't make of a lend saying a prefix alone a lend for that prefix with every other field as said, or doesn't lend a machine by the one lend whose prefix is the longest that starts its name and refuse one that no prefix or more than one lend's does, wherever its main file or its look at a hand asks, a lend that names a machine whole is its own where its name was only said, a line of those two files says whether a make booked it, or that it was proved, and is neither a line of code held whole nor a comment saying it once in a way counted, the reading of those lines takes a run with a line added, moved or missing, a count that is off or such a line, the lender doesn't join a relative upstream onto its runtime folder, the struct scan takes a struct serde reads otherwise, the kind scan takes an enum serde reads otherwise, the budget kinds lend.nix takes or its default aren't the words serde takes for the lender's Kind, a lend leaving a machine's also and a budget's kind unsaid, beside a forge budget a machine names, isn't written with their defaults, a lend capping no spend and pricing no model isn't written without them and warned of, its prices aren't read as defaulted, a budget naming no spend-watch budget or pricing none isn't warned of, a priced one or a machine lending only a forge is warned of, a model priced at nothing is taken, a budget with no key says one, a further realm's node or a machine lending nothing is given a lend, a Mac's lend isn't refused and kept from its node, a lend with plain prefixes, dotted paths or a key package is refused, a machine handed a budget with no usd_a_day is taken, or a lend with no realm, naming a budget it lacks, with overlapping or empty prefixes, a key outside the store, climbing out of it, named as text or empty, a whole upstream or one with a dot part, a host with a scheme, a header with a space, a budget of a kind the lender has none of, or a path lending everything or nothing is taken."
      (
        let
          # The machine whole, for its own pkgs, and its account.
          machine = bareNixos [
            self.nixosModules.workstation
            {
              home-manager.users.someone.jitsusama.mycelium = both // {
                lend = lending;
              };
            }
          ];
          home = account machine;
          # A Mac lending, which only Linux may.
          onMac = mac (both // { lend = lending; });
          macRefusal = "jitsusama.mycelium.lend is set on a Mac";
          refusesOnMac = check: !check.assertion && lib.hasPrefix macRefusal check.message;
          # The word after --lend, of the unit's words.
          after =
            words:
            let
              at = lib.lists.findFirstIndex (word: word == "--lend") null words;
            in
            if at == null then null else builtins.elemAt words (at + 1);
          # What the node of NAME in the account HOME is given to lend. It
          # must be the store file itself: mycelium reads a lend only where
          # root alone could write each folder and link on its way, so a
          # link in the account's home would refuse every lend.
          given =
            home: name:
            let
              words = toString home.systemd.user.services.${name}.Service.ExecStart;
            in
            after (lib.splitString " " words);
          drainingNode = home.systemd.user.services.mycelium;
          # How long the node waits for calls in flight, and how long
          # systemd waits for its stop, each in seconds, or null when the
          # unit doesn't say, which fails the check rather than its
          # evaluation.
          drainOf =
            node:
            let
              words = lib.splitString " " (toString node.Service.ExecStart);
              at = lib.lists.findFirstIndex (word: word == "--lends-drain-within") null words;
              word = lib.removeSuffix "'" (lib.removePrefix "'" (builtins.elemAt words (at + 1)));
            in
            if at == null || at + 1 >= lib.length words || builtins.match "[0-9]+" word == null then
              null
            else
              lib.toInt word;
          stopsIn =
            node:
            let
              said = node.Service.TimeoutStopSec or "";
              seconds = builtins.match "([0-9]+)s" said;
            in
            if seconds == null then null else lib.toInt (builtins.head seconds);
          # The stop outlasts the drain by a minute for the links' ends.
          drainFits =
            node:
            let
              drain = drainOf node;
              stop = stopsIn node;
            in
            drain != null && stop != null && stop >= drain + 60;
          # The locked mycelium reads --lends-drain-within as seconds, read
          # line by line, since a match over the whole file overflows the
          # evaluator's stack.
          inSeconds =
            let
              main = builtins.readFile "${self.lib.mycelium}/src/main.rs";
              mainLines = lib.splitString "\n" main;
              taken = line: lib.trim line == "lends_drain_within: u64,";
              at = lib.lists.findFirstIndex taken null mainLines;
              secs = "LENDS_DRAIN_WITHIN.as_secs()";
              said = "#[arg(long, value_name = \"SECS\", default_value_t = ${secs})]";
            in
            at != null && at > 0 && lib.trim (builtins.elemAt mainLines (at - 1)) == said;
          # No switch stops or restarts a running Linux node, whatever it
          # changes: sd-switch reads keep-old from the unit it installs, and
          # X-RestartIfChanged says the same in the older word. Nothing
          # restarts it in a switch's place: no restart triggers, and no
          # unit it requires or whose restart or stop it is bound to.
          kept =
            services: name:
            let
              node = services.${name};
            in
            node.Unit.X-SwitchMethod or null == "keep-old"
            && node.Unit.X-RestartIfChanged or null == false
            && node.Unit.X-Restart-Triggers or [ ] == [ ]
            && lib.all (word: !(node.Unit ? ${word})) stoppedWithAnother;
          # A kept node roots what its start names, under its own name in
          # the state folder, from a file holding its start word for word,
          # so every store path the start names is kept; where its words
          # name its kit by a link, a second step roots the folder that
          # link leads to then, under its own name too, and names the
          # link alone, so no kit laid since moves a word of the unit; a
          # failed or stuck root never stops it starting, and its stop
          # lets each root go.
          roots =
            services: name:
            let
              service = services.${name}.Service;
              words = toString service.ExecStart;
              steps = lib.toList (service.ExecStartPre or [ ]);
              root = if steps == [ ] then "" else lib.head steps;
              free = toString (service.ExecStopPost or "");
              running = "%S/mycelium/${name}.running";
              kept = "%S/mycelium/${name}.kit";
              link = builtins.match ".* --kit (/etc/profiles/per-user/[^ ]+)" words;
              start = machine.pkgs.writeText "${name}-holds" words;
              said = "/bin/nix-store --add-root ${running} --realise ${start}";
              kit = builtins.match "-${builtins.storeDir}/[a-z0-9]{32}-roots-its-kit/bin/roots-its-kit (.*)" (
                lib.last steps
              );
            in
            lib.hasPrefix "-/nix/store/" root
            && lib.hasInfix "/bin/timeout -k 5 30 /nix/store/" root
            && lib.hasSuffix said root
            && lib.hasPrefix "-/nix/store/" free
            && (
              if link == null then
                lib.length steps == 1 && lib.hasSuffix "/bin/rm -f ${running}" free
              else
                lib.length steps == 2
                && kit == [ "${kept} ${lib.head link}" ]
                && lib.hasSuffix "/bin/rm -f ${running} ${kept}" free
            );
          # The node's service with ITS words over its own, which `roots`
          # must refuse, so it is shown to read each step it is given.
          unrooted =
            its:
            let
              services = home.systemd.user.services;
              node = services.mycelium;
            in
            !roots (
              services
              // {
                mycelium = node // {
                  Service = its node.Service;
                };
              }
            ) "mycelium";
          # The node's root step rewritten by EDIT, which `roots` must refuse.
          unrootedFrom =
            edit:
            let
              rooting =
                node:
                node
                // {
                  ExecStartPre = [ (edit (lib.head node.ExecStartPre)) ] ++ lib.tail node.ExecStartPre;
                };
            in
            unrooted rooting;
          # The same of the step that roots its kit, the last.
          unrootedKitFrom =
            edit:
            let
              rooting =
                node:
                node
                // {
                  ExecStartPre = lib.init node.ExecStartPre ++ [ (edit (lib.last node.ExecStartPre)) ];
                };
            in
            unrooted rooting;
          # The node's unit with ITS words over its own, which `kept` must
          # refuse, so it is shown to read each word it is given.
          unkept =
            its:
            let
              services = home.systemd.user.services;
              node = services.mycelium;
            in
            !kept (
              services
              // {
                mycelium = node // {
                  Unit = its node.Unit;
                };
              }
            ) "mycelium";
          # No unit waits on a node's start: one ordered after a node that
          # is restarting waits for its drain, past sd-switch's 120 s. The
          # state folder's mover is ordered before the nodes, as it must
          # be, so a switch changing the mover may still wait on a node's
          # drain as the mover stops, which a restart someone asks for
          # covers, since it drains first.
          unordered = services: lib.all waitsOnNoNode (lib.attrValues services);
          waitsOnNoNode = unit: lib.intersectLists nodes (unit.Unit.After or [ ]) == [ ];
          nodes = [
            "mycelium.service"
            "mycelium-other.service"
          ];
          # The store file, built as the machine's own: the budget with no
          # key is written with none.
          holding = "${machine.pkgs.writeText "mycelium-lend.json" (builtins.toJSON lending)}";
          # The lender's main file with the ten its code left for:
          # seven at 4e38c2d1, mycelium's 1628th main (`refactor(lend):
          # take a lend's answering out`), and three more, what a
          # lender is handed and holds of it, at 17e1b8fdc, in its
          # 1640th (`refactor(lend): move a lender's methods by
          # subject`). They are
          # read as one in this order, as the link's files are below:
          # a run is held whole wherever of the eleven it stands, and
          # a count is of all eleven. Which of them a line stands in
          # is not held, but for these: the lines that mount each and
          # bring its names to the main file, read whole in `besides`;
          # `pub(super)`, which the main file alone (`mainAlone`) says
          # nowhere; the lender's `impl` of written.rs and of cuts.rs,
          # each read from its opening line to its close in that file
          # (`parses`); `Vm` and `Written` of written.rs (`says`); and
          # the three lines that bring a word's spelling, each in its
          # own file.
          # Whether the lender's, the link's and the share's lines are
          # asked for one by one (`joins`, `parses`, `says`,
          # `reaches`). A reader read them at the lock 9239eae0, and
          # each list below stands as read there. From the day
          # mycelium's source is this tree's own it moves with each
          # head, and a list read at one lock holds no later source:
          # the first head to move a line of the link would stop here
          # for a line nobody read again, and a list mended by copying
          # what the tree says is no reading. So the four stand
          # unasked from that day, and leave this file by 14 December
          # 2026, by when what they held is in mycelium's own tests or
          # is let go. What reads a struct or an enum by its shape is
          # asked as before.
          readAtTheLock = false;
          lenderMoved = [
            "allowed.rs"
            "answering.rs"
            "cuts.rs"
            "day.rs"
            "handed.rs"
            "held.rs"
            "past.rs"
            "refusal.rs"
            "relay.rs"
            "written.rs"
          ];
          mainFile = "mod.rs with the ten files its code left for";
          source = lib.concatMapStringsSep "\n" (
            file: builtins.readFile "${self.lib.mycelium}/src/lend/lender/${file}"
          ) ([ "mod.rs" ] ++ lenderMoved);
          lines = lib.splitString "\n" source;
          mainAlone = lib.splitString "\n" (builtins.readFile "${self.lib.mycelium}/src/lend/lender/mod.rs");
          # The lender's file that says whom a lend is for, which holds
          # the struct each lend is read as.
          saying = lib.splitString "\n" (builtins.readFile "${self.lib.mycelium}/src/lend/lender/named.rs");
          # The lender's file that looks once at what a machine is handed.
          looking = lib.splitString "\n" (builtins.readFile "${self.lib.mycelium}/src/lend/lender/looked.rs");
          # The lender's file that reads what may be lent, and the one
          # that keeps its cuts: each holds one `impl` of the lender's,
          # read whole in that file alone, where the line that opens it
          # stands once.
          writing = lib.splitString "\n" (
            builtins.readFile "${self.lib.mycelium}/src/lend/lender/written.rs"
          );
          cutting = lib.splitString "\n" (builtins.readFile "${self.lib.mycelium}/src/lend/lender/cuts.rs");
          reads = readsIn lines;
          # Whether LINES hold the first of WANTED, and the rest in order
          # within SIZE lines after it.
          readsIn =
            lines: size: wanted:
            let
              at = lib.lists.findFirstIndex (line: line == lib.head wanted) null lines;
              follows =
                rest: from:
                let
                  next = lib.lists.findFirstIndex (line: line == lib.head rest) null from;
                in
                rest == [ ] || next != null && follows (lib.tail rest) (lib.drop (next + 1) from);
            in
            at != null && follows (lib.tail wanted) (lib.take size (lib.drop (at + 1) lines));
          # The lender joins a relative upstream onto the runtime folder
          # place::login_runtime finds, refusing the request where there is
          # none, which is all that keeps the type's relative upstream in
          # the account's own folder; and it reads the file as Said, the
          # struct the scan reads, each lend of it then held as a Vm, by
          # the one function read and so written take it from.
          joins =
            reads 14 [
              "    let upstream = if budget.upstream.is_absolute() {"
              "    } else {"
              "        lender"
              "            .runtime"
              "            .join(&budget.upstream)"
            ]
            && lib.any (lib.hasInfix "crate::place::login_runtime())") lines;
          unfolds = [
            "    pub(super) fn of_text(text: &[u8]) -> Result<(serde_json::Value, Self), String> {"
            "        let raw: serde_json::Value ="
            "            serde_json::from_slice(text).map_err(|error| unparsed(&error))?;"
            "        // A lend is read of the JSON, as it always was, so what is"
            "        // taken is unchanged; what is read so has no place in the text,"
            "        // so a fault is found again in the text for where it is. The"
            "        // JSON keeps the last of a key said twice, where the text is"
            "        // read with each as it comes: so the text holds what the lend"
            "        // was read of only where no object in it says a key twice."
            "        // There the first fault the text's reading meets is one of the"
            "        // lend's, whichever the JSON's reading met first, and its"
            "        // place is said; past a key said twice it may be a fault of"
            "        // what the lend was never read with, so that key's place is"
            "        // said in its stead."
            "        let said = Said::deserialize(&raw).map_err(|unplaced| {"
            "            let fault = unparsed(&unplaced);"
            "            let (also, at) = match said_twice(text) {"
            "                Some(twice) => (\", and a key is said twice\", Some(twice)),"
            "                None => ("
            "                    \"\","
            "                    serde_json::from_slice::<Said>(text)"
            "                        .err()"
            "                        .filter(|at| at.line() > 0)"
            "                        .map(|at| (at.line(), at.column())),"
            "                ),"
            "            };"
            "            match at {"
            "                Some((line, column)) => format!(\"{fault}{also} at line {line}, column {column}\"),"
            "                None => fault,"
            "            }"
            "        })?;"
            "        Self::held(said).map(|written| (raw, written))"
            "    }"
          ];
          gathers = [
            "    fn held(said: Said) -> Result<Self, String> {"
            "        let vms = said"
            "            .vms"
            "            .into_iter()"
            "            .enumerate()"
            "            .map(|(before, vm)| {"
            "                Vm::held(vm).map_err(|why| {"
            "                    format!("
            "                        \"it isn't a lend: of its vms, entry {} counting from 1 {why}\","
            "                        before + 1"
            "                    )"
            "                })"
            "            })"
            "            .collect::<Result<_, _>>()?;"
            "        Ok(Self {"
            "            vms,"
            "            budgets: said.budgets,"
            "        })"
            "    }"
          ];
          # What a request's lends are taken from: the lender's own file,
          # by the one function that reads it, or what it was handed where
          # it has no file. Both functions are read whole, each from its
          # first line to its last, so neither takes another file nor
          # falls back on another lend. What `handed_written` and `held`
          # do for a lender with no file is not read. Since 17e1b8fdc
          # the two are all of the lender's `impl` in written.rs, which
          # `parses` reads in that file alone from the line that opens
          # it to the line that closes it, so no third function stands
          # before, between or after them there.
          sourced = [
            "    /// What may be lent, as the file says now. Why it isn't taken goes to"
            "    /// this machine's log alone, since the asker is another machine's"
            "    /// agent, and says where it doesn't parse but never what it found."
            "    pub(super) fn written(&self) -> Result<Written, Refusal> {"
            "        let Source::File(file, _) = &self.source else {"
            "            let Some(hands) = self.held() else {"
            "                return Err(refused_elsewhere("
            "                    503,"
            "                    \"this machine holds no lend handed it now\","
            "                ));"
            "            };"
            "            // Checked as it was handed, so this fails only as no lend."
            "            return handed_written(&hands, self.runtime.as_deref())"
            "                .map_err(|why| refused(503, why));"
            "        };"
            "        self.read().map_err(|why| {"
            "            said!("
            "                \"mycelium: this machine's lend, {}, isn't taken: {why}\","
            "                file.display()"
            "            );"
            "            refused("
            "                503,"
            "                \"this machine's lend isn't taken; its node's log says why\".to_owned(),"
            "            )"
            "        })"
            "    }"
            ""
            "    /// What may be lent, as the file says now, or why it isn't taken: where"
            "    /// it doesn't parse, only what kind of fault and where, never what it"
            "    /// found, so it may be said beyond the log. Only a plain file is"
            "    /// read, so a pipe put in its place can't hold the node's health. A"
            "    /// lender handed its lend reads no file, and says so."
            "    pub(super) fn read(&self) -> Result<Written, String> {"
            "        let Source::File(file, declarers) = &self.source else {"
            "            return Err(\"this machine lends what it is handed, and reads no file\".to_owned());"
            "        };"
            "        lend_of(file, declarers).map(|(_, written)| written)"
            "    }"
            "}"
          ];
          # A machine the lender's cuts cut off is refused, and handed
          # nothing, before its lend is asked: the function both ask,
          # read whole, which since 17e1b8fdc is all of the lender's
          # `impl` in cuts.rs: `parses` reads it in that file alone
          # from the line that opens it to the line that closes it.
          # How a folder's cuts are read is not read.
          cuts = [
            "    /// Why `machine` is cut off, as the cuts say now, where it is: cuts"
            "    /// that can't be read say so, and cut every machine off, since a"
            "    /// lend can't be told apart from one meant to have ended; why goes"
            "    /// to this machine's log."
            "    pub(super) fn cut_off_why(&self, machine: &str) -> Option<String> {"
            "        std::iter::once(&self.folder)"
            "            .chain(&self.cut_beside)"
            "            .find_map(|folder| cut_off_in(folder, machine))"
            "    }"
            "}"
          ];
          # The file those functions read is the one the lender was made
          # with: the one place a lender is made of a file holds it as it
          # was given, and the main file sets a lender's source in no
          # other line but where one is made of what it is handed. Which
          # file its callers make it of is not read.
          made = [
            "    pub fn new("
            "        file: PathBuf,"
            "        declarers: Vec<u32>,"
            "        folder: PathBuf,"
            "        runtime: Option<PathBuf>,"
            "    ) -> Self {"
            "        Self {"
            "            source: Source::File(file, declarers),"
          ];
          # The one place a lender is made of what it is handed, from its
          # function's first line: it takes no lender, so none made of a
          # file is made again as handed there.
          handedMade = [
            "    fn handed_keeping("
            "        folder: PathBuf,"
            "        cut_beside: PathBuf,"
            "        runtime: Option<PathBuf>,"
            "        keeps: bool,"
            "    ) -> Self {"
            "        let kept = runtime"
            "            .as_deref()"
            "            .filter(|_| keeps)"
            "            .map(kept::Keeps::within);"
            "        let held = kept"
            "            .as_ref()"
            "            .and_then(|kept| held_again(kept, runtime.as_deref()));"
            "        Self {"
            "            source: Source::Handed(Mutex::new(held)),"
          ];
          # The two that call it, each read whole: neither takes a
          # lender, so none made of a file reaches it by them. Who calls
          # those two is not read.
          handedIn = [
            "    pub fn handed_in(folder: PathBuf, cut_beside: PathBuf, runtime: Option<PathBuf>) -> Self {"
            "        Self::handed_keeping(folder, cut_beside, runtime, true)"
            "    }"
          ];
          handedHere = [
            "    pub fn handed(unattended: bool, apart: bool) -> Self {"
            "        let runtime = crate::place::login_runtime();"
            "        let unkept = match (unattended, apart) {"
            "            (true, true) => None,"
            "            (false, _) => Some(\"a person works on this machine\"),"
            "            (true, false) => Some(\"its sessions run as its own account\"),"
            "        };"
            "        if !cfg!(test)"
            "            && let (Some(why), Some(runtime)) = (unkept, runtime.as_deref())"
            "        {"
            "            let before = kept::Keeps::within(runtime);"
            "            if fs::symlink_metadata(before.file()).is_ok() {"
            "                before.removed(why);"
            "            }"
            "        }"
            "        Self::handed_keeping("
            "            folder().join(\"handed\"),"
            "            folder(),"
            "            runtime,"
            "            unkept.is_none() && !cfg!(test),"
            "        )"
            "    }"
          ];
          # The look takes the function that reads a lend's file from
          # the main file, by name.
          borrows = [
            "use super::{"
            "    Hands, Key, LENDS_NOTHING_TO, Lender, Source, Unhanded, Written, key, lend_of, name_only_said,"
            "    spend_watch_allows,"
            "};"
          ];
          # The lender's type, from the enum above it to the field that
          # holds its source: no attribute stands over it, so none derives
          # a way to make one that names no source.
          typed = [
            "/// Where a lender reads what may be lent."
            "enum Source {"
            "    /// A sealed file, read again at every lend, and the accounts that"
            "    /// may seal it."
            "    File(PathBuf, Vec<u32>),"
            "    /// What the machine that made this one handed it last, if it handed"
            "    /// anything yet, which it hands again as it changes."
            "    Handed(Mutex<Option<Held>>),"
            "}"
            ""
            "/// This machine's lend: what may be lent, and where it keeps its counts"
            "/// and cuts."
            "pub struct Lender {"
            "    /// Where it reads what may be lent."
            "    source: Source,"
          ];
          parses =
            runsIn "written.rs" writing ([ "impl Lender {" ] ++ sourced)
            && reading (countScan "written.rs" writing "impl " 1)
            && runsIn "cuts.rs" cutting ([ "impl Lender {" ] ++ cuts)
            && reading (countScan "cuts.rs" cutting "impl " 1)
            && runsIn mainFile lines made
            && runsIn mainFile lines handedMade
            && runsIn mainFile lines handedIn
            && runsIn mainFile lines handedHere
            && runsIn mainFile lines typed
            # The handed maker is named where it stands and in those two,
            # and in no line of the look's file or the function's own.
            && reading (countScan mainFile lines "handed_keeping" 3)
            && reading (countScan "looked.rs" looking "handed_keeping" 0)
            && reading (countScan "named.rs" saying "handed_keeping" 0)
            && runsIn "looked.rs" looking borrows
            && runsIn mainFile lines [
              "pub(super) fn lend_of("
              "    file: &Path,"
              "    declarers: &[u32],"
              ") -> Result<(serde_json::Value, Written), String> {"
              "    text_of(file, declarers).and_then(|text| Written::of_text(&text))"
              "}"
              ""
              "/// The sealed `file`'s text. Only a plain file is read, so a pipe put"
              "/// in its place can't hold the node."
              "pub(super) fn text_of(file: &Path, declarers: &[u32]) -> Result<Vec<u8>, String> {"
              "    crate::declared::sealed(file, declarers)"
              "        .and_then(|()| plain_file::read(file).map_err(|error| error.to_string()))"
              "}"
            ]
            && runsIn "named.rs" saying unfolds
            && runsIn "named.rs" saying gathers
            # The function that reads a lend's file is named, in any
            # spelling, where it stands, in `read`, and in the look's run
            # and the line that takes it; the one that reads its text
            # where it stands and in that function; each line in a run
            # read here. Since 376b1744 both stand in a file of their
            # own, each open to the lender's module and no further, and
            # the main file's line that brings them from it says each
            # once more, in the run `besides` reads.
            && reading (countScan mainFile lines "lend_of" 3)
            && reading (countScan "looked.rs" looking "lend_of" 2)
            && reading (countScan "named.rs" saying "lend_of" 0)
            && reading (countScan mainFile lines "of_text" 1)
            && reading (countScan "looked.rs" looking "of_text" 0)
            && reading (countScan "named.rs" saying "of_text" 2)
            # The one that reads a file's text under its seal, since the
            # 519th a function of its own: named where it stands and in
            # the function that reads a lend, and in neither other file.
            && reading (countScan mainFile lines "text_of" 3)
            && reading (countScan "looked.rs" looking "text_of" 0)
            && reading (countScan "named.rs" saying "text_of" 0)
            # Each function read whole is so spelled once in the main
            # file and nowhere in the look's or the function's own, and
            # no line of conditional compiling is added to the three:
            # the main file's eight are its tests' and what it does
            # under test, and the look's one stands over the look that
            # takes a name as booked unasked. Since the 519th that
            # look and the main file's answer that does the same are
            # each a test's alone, read whole below with that line
            # over them.
            && reading (countScan mainFile lines "fn written(" 1)
            && reading (countScan mainFile lines "fn read(" 1)
            && reading (countScan mainFile lines "fn cut_off_why(" 1)
            && reading (countScan "looked.rs" looking "fn written(" 0)
            && reading (countScan "looked.rs" looking "fn read(" 0)
            && reading (countScan "looked.rs" looking "fn cut_off_why(" 0)
            && reading (countScan "named.rs" saying "fn written(" 0)
            && reading (countScan "named.rs" saying "fn read(" 0)
            && reading (countScan "named.rs" saying "fn cut_off_why(" 0)
            && reading (countScan mainFile lines "cfg" 8)
            # Each of those nine spelled whole, so none of them is
            # an attribute that builds a line under a feature or
            # for one target, which the three letters alone would
            # count as readily.
            && reading (countScan mainFile lines "#[cfg(test)]" 6)
            && reading (countScan mainFile lines "cfg!(test)" 2)
            && reading (countScan "looked.rs" looking "#[cfg(test)]" 1)
            && reading (countScan "looked.rs" looking "cfg" 1)
            && reading (countScan "named.rs" saying "cfg" 0)
            # Every line of the three that says a lender's source is
            # held by what it says. The main file's fifteen: the field,
            # the line that makes one of a file, the line that makes
            # one of what it is handed, the two in the functions above,
            # and ten that only read it, eight asking what was handed,
            # one whether anything was and one which it is. The look's
            # one is in its run; the function's own file has none. So
            # none sets it but the two that make a lender.
            && reading (countScan mainFile lines "source" 15)
            && reading (countScan mainFile lines "    source: Source," 1)
            && reading (countScan mainFile lines "source: Source::File(file, declarers)," 1)
            && reading (countScan mainFile lines "source: Source::Handed(Mutex::new(held))," 1)
            && reading (countScan mainFile lines "let Source::File(file" 2)
            && reading (countScan mainFile lines "let Source::Handed(held) = &self.source else {" 8)
            && reading (countScan mainFile lines "matches!(self.source, Source::Handed(_))" 1)
            && reading (countScan mainFile lines "match &self.source {" 1)
            && reading (countScan "looked.rs" looking "source" 1)
            && reading (countScan "named.rs" saying "source" 0);
          # Whether FILE's LINES hold WANTED as one run from the first line
          # that is its first, no line between; and where they don't, the
          # first wanted line not in its place and what stands there, so
          # a lock that moves one says which.
          runScan =
            file: lines: wanted:
            let
              first = lib.head wanted;
              at = lib.lists.findFirstIndex (line: line == first) null lines;
              held = lib.take (lib.length wanted) (lib.drop at lines);
              stray = lib.lists.findFirstIndex (
                place: place >= lib.length held || lib.elemAt held place != lib.elemAt wanted place
              ) null (lib.range 0 (lib.length wanted - 1));
              stands = if stray < lib.length held then "'${lib.elemAt held stray}'" else "its end";
            in
            if at == null then
              { failed = "lender's ${file} has no line '${first}'"; }
            else if stray != null then
              {
                failed = "lender's ${file} has, at line ${toString stray} after '${first}', ${stands} where this check reads '${lib.elemAt wanted stray}'";
              }
            else
              { read = true; };
          runsIn =
            file: lines: wanted:
            reading (runScan file lines wanted);
          # Whether WANTED of FILE's LINES hold INFIX, and how many do
          # where not.
          countScan =
            file: lines: infix: wanted:
            let
              found = lib.count (lib.hasInfix infix) lines;
            in
            if found == wanted then
              { read = true; }
            else
              {
                failed = "lender's ${file} has '${infix}' in ${toString found} lines where this check reads ${toString wanted}";
              };
          # As countScan, of the lines no `//` opens: so a comment that
          # says a name, written or dropped, moves no count of the code
          # that says it, and none dropped pays for a line of code more.
          codeScan =
            file: lines:
            countScan "${lib.removeSuffix "," file}, comments apart," (
              lib.filter (line: !lib.hasPrefix "//" (lib.trim line)) lines
            );
          # Whether the lines of FILE's LINES that say WORD are WANTED's,
          # each whole and in WANTED's order; and where not, how many
          # say it and the first that is none of WANTED's.
          saysScan =
            file: lines: word:
            foundScan file "'${word}'" (lib.filter (lib.hasInfix word) lines);
          # Whether FOUND, the lines of FILE that say WHAT, are WANTED's.
          foundScan =
            file: what: found: wanted:
            let
              stray = lib.findFirst (line: !lib.elem line wanted) null found;
              gone = lib.findFirst (line: !lib.elem line found) null wanted;
              first =
                if stray != null then
                  "the first unread '${stray}'"
                else if gone != null then
                  "none of them new and '${gone}' gone"
                else
                  "the same lines in another order or number";
            in
            if found == wanted then
              { read = true; }
            else
              {
                failed = "${file} says ${what} in ${toString (lib.length found)} lines where this check reads ${toString (lib.length wanted)}, ${first}";
              };
          # As saysScan, of the lines no `//` opens.
          codeSays =
            file: lines:
            saysScan "${file}, comments apart," (lib.filter (line: !lib.hasPrefix "//" (lib.trim line)) lines);
          # As codeSays, of the lines that say WORD as a word of its
          # own, no letter, digit or `_` against it on either side:
          # so `booked` is read where `name_booked` is not, however
          # the line comes to say it, a field filled or taken apart by
          # shorthand among them.
          wordSays =
            file: lines: word:
            foundScan "${file}, comments apart," "'${word}' as a word of its own" (
              lib.filter (
                line:
                !lib.hasPrefix "//" (lib.trim line)
                && builtins.match "(.*[^A-Za-z0-9_])?${lib.escapeRegex word}([^A-Za-z0-9_].*)?" line != null
              ) lines
            );
          # Whether no line of FILES, each a name and its lines, that
          # no `//` opens says any of SAID, each what it is called and
          # how a line is known to say it; and where one does, the
          # file, what it says and the line, with ONLY, where this
          # check reads such a line. Each file is read by the line: a
          # search of one whole overflows the stack on a long file. A
          # file's tests are read with the rest, so a test that says
          # one stops a lock for a person to read.
          strayScan =
            only: files: said:
            let
              strays = lib.concatMap (
                { file, lines }:
                lib.concatMap (
                  { what, says }:
                  map (line: "${file}, comments apart, says ${what} in '${line}', ${only}") (
                    lib.filter (line: !lib.hasPrefix "//" (lib.trim line) && says line) lines
                  )
                ) said
              ) files;
            in
            if strays == [ ] then { read = true; } else { failed = lib.head strays; };
          # What strayScan is handed for a line that holds WORD.
          lineHolding = word: {
            what = "'${word}'";
            says = lib.hasInfix word;
          };
          # What strayScan is handed for a line that would make a
          # file elsewhere part of a module: an attribute on its line
          # that names a `path`, a line that opens by setting one, as
          # an attribute broken over lines has, or an `include!`
          # whatever bracket follows. `include_str!` holds text and
          # is none.
          mountsElsewhere = [
            {
              what = "a `path` an attribute sets";
              says =
                line:
                builtins.match ".*#!?\\[.*path.*" line != null
                || builtins.match "[[:space:]]*path[[:space:]]*=.*" line != null;
            }
            (lineHolding "include!")
          ];
          # FILE of src/link's HELD lines above its tests, where a line
          # `mod tests {` alone opens them under `#[cfg(test)]` and
          # every line under it but the `}` that ends the file is
          # empty or indented, so the tests' module runs to the file's
          # end and no line under those read is shipped.
          linkShipped =
            file: held:
            let
              at = lib.lists.findFirstIndex (line: line == "mod tests {") null held;
              under = lib.drop (at + 1) held;
              inner = lib.take (lib.length under - 2) under;
            in
            if at == null || at == 0 || lib.elemAt held (at - 1) != "#[cfg(test)]" then
              {
                failed = "src/link/${file} has no '#[cfg(test)]' line with 'mod tests {' under it, where this check reads its tests begin";
              }
            else if
              lib.drop (lib.length inner) under != [
                "}"
                ""
              ]
              || !lib.all (line: line == "" || lib.hasPrefix "    " line) inner
            then
              {
                failed = "src/link/${file} has, under its 'mod tests {', a line neither empty nor indented before the '}' that ends the file, where this check reads that module end the file";
              }
            else
              { read = lib.take (at - 1) held; };
          # Whether each of FILE's LINES that says WORD, in letters small
          # or capital, is read: a comment, a line `//` opens, saying it
          # once and holding exactly one of NOTED's ways; any other line
          # being, whole, one of CODED's lines. WORD's letters count
          # wherever they stand, within a longer word too. And each way or
          # line stands as many times as it is given. The first line
          # that is off is given where not, with how it was read, or
          # else the first way or line whose count is, and no more.
          oneWayScan =
            file: lines: word: noted: coded:
            let
              low = lib.toLower word;
              times = line: lib.length (lib.splitString low (lib.toLower line)) - 1;
              saying = lib.filter (line: times line > 0) lines;
              comment = line: lib.hasPrefix "//" (lib.trim line);
              held = line: lib.count (way: lib.hasInfix way line) (lib.attrNames noted);
              stray = lib.filter (
                line: if comment line then times line != 1 || held line != 1 else !(coded ? ${line})
              ) saying;
              counts =
                given: stands:
                lib.mapAttrsToList (way: wanted: {
                  inherit way wanted;
                  found = lib.count (stands way) saying;
                }) given;
              miscounted = lib.filter (way: way.found != way.wanted) (
                counts noted (way: line: comment line && lib.hasInfix way line)
                ++ counts coded (way: line: line == way)
              );
              first = lib.head stray;
              read =
                if comment first then
                  "a comment, the word in it ${toString (times first)} and its ways ${toString (held first)}"
                else
                  "code, and none of the lines this check reads whole";
              count = lib.head miscounted;
            in
            if stray != [ ] then
              {
                failed = "lender's ${file} says '${word}' in a line this check reads no one way: '${first}', read as ${read}";
              }
            else if miscounted != [ ] then
              {
                failed = "lender's ${file} has '${count.way}' in ${toString count.found} lines where this check reads ${toString count.wanted}";
              }
            else
              { read = true; };
          # A lend handed to the lender, with no file, is held as one read
          # from a file is. The comment over it is the one other line
          # that names the function reading a lend's text, read as it
          # stands.
          handedOf = [
            "    /// What `raw` lends, where it is a lend and each of its lends says"
            "    /// a prefix or a name; why otherwise, as [`Self::of_text`] says it"
            "    /// with no place, JSON read already having none."
            "    pub(super) fn of(raw: &serde_json::Value) -> Result<Self, String> {"
            "        Said::deserialize(raw)"
            "            .map_err(|error| unparsed(&error))"
            "            .and_then(Self::held)"
            "    }"
          ];
          # The one other place the function's file reads the lends: why a
          # file that doubles a name or a prefix is unhealthy, which the
          # node's health asks and which chooses no machine's lend.
          doubles = [
            "    pub(super) fn doubled(&self) -> Option<String> {"
            "        self.vms.iter().find_map(|vm| {"
            "            let lends = self"
            "                .vms"
            "                .iter()"
            "                .filter(|other| other.whom == vm.whom)"
            "                .count();"
            "            (lends > 1).then(|| match &vm.whom {"
            "                Whom::Name(name) => Doubled {"
            "                    lends,"
            "                    prefix: None,"
            "                }"
            "                .why(name),"
            "                Whom::Prefix(prefix) => format!("
            "                    \"{lends} lends here say the prefix {prefix:?}, so a machine it is the \\"
            "                     longest for is lent by none\""
            "                ),"
            "            })"
            "        })"
            "    }"
          ];
          # The one other thing of the function's file serde reads: a
          # struct that holds nothing, read whole with both its impls,
          # the one serde's reader calls and the one that visits what is
          # read, which fails at a key an object says twice and keeps
          # nothing of the rest. The function that reads a lend's text
          # asks it only where the JSON was no lend, for where that key
          # stands; health.rs's `read_placed` asks it of every file it
          # reads, for a place alone, in the line read there. What is
          # lent is
          # read of the JSON alone, in the run named unfolds above,
          # whose closure asks the function read whole in twices below
          # where a key is said twice and, where none is, reads the text
          # as Said for its fault's place alone. Those two runs read
          # whole are what hold the text to a refusal's words.
          #
          # Since the 519th the one line that reads the text as it
          # stands in a function of its own, which gives a place and
          # nothing of what was read: the end of the key's second
          # saying, walked back from where the reading stood.
          twices = [
            "pub(super) fn said_twice(text: &[u8]) -> Option<(usize, usize)> {"
            "    let twice = serde_json::from_slice::<SaidOnce>(text).err()?;"
            "    // The reading stood past the key and any white space after it when"
            "    // it was asked where it was: so what it had read is walked back to"
            "    // the key, and its lines and the last one's length counted again."
            "    let lines_before: usize = text"
            "        .split_inclusive(|byte| *byte == b'\\n')"
            "        .take(twice.line().checked_sub(1)?)"
            "        .map(<[u8]>::len)"
            "        .sum();"
            "    let read = text.get(..lines_before + twice.column())?;"
            "    let key = read"
            "        .iter()"
            "        .rposition(|byte| !matches!(byte, b' ' | b'\\t' | b'\\n' | b'\\r'))?;"
            "    let read = &read[..=key];"
            "    Some(("
            "        read.split(|byte| *byte == b'\\n').count(),"
            "        read.iter().rev().take_while(|byte| **byte != b'\\n').count(),"
            "    ))"
            "}"
          ];
          onces = [
            "struct SaidOnce;"
            ""
            "impl<'de> Deserialize<'de> for SaidOnce {"
            "    fn deserialize<D: Deserializer<'de>>(reading: D) -> Result<Self, D::Error> {"
            "        reading.deserialize_any(Self)"
            "    }"
            "}"
            ""
            "impl<'de> Visitor<'de> for SaidOnce {"
            "    type Value = Self;"
            ""
            "    fn expecting(&self, saying: &mut fmt::Formatter<'_>) -> fmt::Result {"
            "        saying.write_str(\"JSON\")"
            "    }"
            ""
            "    fn visit_bool<E>(self, _: bool) -> Result<Self, E> {"
            "        Ok(self)"
            "    }"
            ""
            "    fn visit_i64<E>(self, _: i64) -> Result<Self, E> {"
            "        Ok(self)"
            "    }"
            ""
            "    fn visit_u64<E>(self, _: u64) -> Result<Self, E> {"
            "        Ok(self)"
            "    }"
            ""
            "    fn visit_f64<E>(self, _: f64) -> Result<Self, E> {"
            "        Ok(self)"
            "    }"
            ""
            "    fn visit_str<E>(self, _: &str) -> Result<Self, E> {"
            "        Ok(self)"
            "    }"
            ""
            "    fn visit_unit<E>(self) -> Result<Self, E> {"
            "        Ok(self)"
            "    }"
            ""
            "    fn visit_seq<A: SeqAccess<'de>>(self, mut each: A) -> Result<Self, A::Error> {"
            "        while each.next_element::<Self>()?.is_some() {}"
            "        Ok(self)"
            "    }"
            ""
            "    fn visit_map<A: MapAccess<'de>>(self, mut each: A) -> Result<Self, A::Error> {"
            "        let mut keys = HashSet::new();"
            "        while let Some(key) = each.next_key::<String>()? {"
            "            if !keys.insert(key) {"
            "                return Err(serde::de::Error::custom(\"a key said twice\"));"
            "            }"
            "            each.next_value::<Self>()?;"
            "        }"
            "        Ok(self)"
            "    }"
            "}"
          ];
          # The struct serde reads each lend as, whole: the attribute over
          # its prefix and its name is all that reads a key left out as
          # left out, the type's own reading making a null of it without,
          # which the lender refuses. Core leaves the name out of every
          # lend, so the attribute going would refuse each of them.
          asked = [
            "/// A lend as its file says it, before it is held to saying a prefix or"
            "/// a name ([`Vm`])."
            "#[derive(Debug, Deserialize)]"
            "#[serde(deny_unknown_fields)]"
            "struct VmSaid {"
            "    /// The start of the names of the machines it is for."
            "    #[serde(default)]"
            "    prefix: Stated,"
            "    /// The whole name of the one machine it is for."
            "    #[serde(default)]"
            "    name: Stated,"
            "    /// As [`Vm`] keeps it."
            "    budget: String,"
            "    /// As [`Vm`] keeps it."
            "    #[serde(default)]"
            "    also: Vec<String>,"
            "    /// As [`Vm`] keeps it."
            "    requests_a_day: u64,"
            "    /// As [`Vm`] keeps it."
            "    #[serde(default)]"
            "    usd_a_day: Option<f64>,"
            "    /// As [`Vm`] keeps it."
            "    #[serde(default)]"
            "    hands: Option<String>,"
            "}"
          ];
          # The lender's other files, the tests apart, and how many lines
          # of each say the lends' word, `vms`, in any spelling: the field
          # that holds them, the JSON's key for them, a pointer to it.
          # None names the choosing function or reads a `raw`. health.rs
          # alone says the word, in the one line of `unkept`, read whole,
          # that reads the lends; its tests say it freely, so it is
          # counted above them, where `shippedScan` shows they begin.
          lenderFolder = "${self.lib.mycelium}/src/lend/lender";
          besideCounts = {
            "drain.rs" = 0;
            "feeds.rs" = 0;
            "health.rs" = 1;
            "kept.rs" = 0;
            "noted.rs" = 0;
            "plain_file.rs" = 0;
            "spend.rs" = 0;
          };
          # The lines of the seven that say a lender's source, each read
          # as it stands: two comments and health.rs's three readings
          # of it, for the file's name as health says it and as the
          # node's start does, and for the file its placed read takes
          # the text of. None sets it.
          besideSources = {
            "feeds.rs" = [
              "    /// names a source, the file read afresh: `refused` with why while the"
            ];
            "health.rs" = [
              "    /// source: `refused` with why while its file isn't taken, its cuts"
              "        let file = match &self.source {"
              "                if let Source::File(file, _) = &self.source {"
              "        let Source::File(file, declarers) = &self.source else {"
            ];
          };
          # health.rs's one reading of a lend's text, since the 519th:
          # the text under the file's seal, by the function the lend's
          # own read takes it by, read as a lend by the function that
          # read does, and asked where it says a key twice. It gives
          # what is lent and a place, to health and the node's start
          # alone, and chooses no machine's lend.
          placing = [
            "    fn read_placed(&self) -> Result<(Written, Option<(usize, usize)>), String> {"
            "        let Source::File(file, declarers) = &self.source else {"
            "            return self.read().map(|written| (written, None));"
            "        };"
            "        let text = text_of(file, declarers)?;"
            "        let (_, written) = Written::of_text(&text)?;"
            "        Ok((written, named::said_twice(&text)))"
            "    }"
          ];
          # Why a lend naming a budget its file doesn't keep is unhealthy:
          # health.rs's one reading of the lends, which chooses no
          # machine's lend.
          unkeeps = [
            "fn unkept(written: &Written) -> Option<String> {"
            "    written.vms.iter().find_map(|vm| {"
            "        let mut named = std::iter::once(&vm.budget).chain(&vm.also);"
            "        named"
            "            .find(|budget| !written.budgets.contains_key(*budget))"
            "            .map(|budget| match &vm.whom {"
            "                Whom::Prefix(prefix) => {"
            "                    format!("
            "                        \"the machines {prefix}* name the budget {budget}, which it doesn't keep\""
            "                    )"
            "                }"
            "                Whom::Name(name) => {"
            "                    format!(\"the machine {name} names the budget {budget}, which it doesn't keep\")"
            "                }"
            "            })"
            "    })"
            "}"
          ];
          # The look's one reading of the file's JSON, for a budget, and
          # its one saying of the key for the lends, where it writes what
          # it hands of the lend already chosen.
          budgeted = [ "        let mut budget = raw[\"budgets\"][name].clone();" ];
          handing = [
            "        let lend = json!({"
            "            \"vms\": [{"
            "                \"prefix\": machine,"
            "                \"budget\": name,"
            "                \"requests_a_day\": vm.requests_a_day,"
            "                \"usd_a_day\": vm.usd_a_day,"
            "            }],"
            "            \"budgets\": {name.as_str(): budget},"
            "        });"
          ];
          # Whether the folder holds the files this check reads or counts,
          # its tests' file and their folder, the page that says what
          # each file holds, which is no code, and nothing else of any
          # kind, so a file, a folder or a link added beside them, which
          # may ask the choosing function or read the lends unseen, fails
          # here by name. What lies in the tests' folder is not read.
          folderWanted =
            lib.genAttrs (
              lib.attrNames besideCounts
              ++ lenderMoved
              ++ [
                "README.md"
                "looked.rs"
                "mod.rs"
                "named.rs"
                "tests.rs"
              ]
            ) (_: "regular")
            // {
              tests = "directory";
            };
          folderScan =
            found:
            let
              kindIn = held: name: held.${name} or "nothing";
              differs = lib.filter (name: kindIn found name != kindIn folderWanted name) (
                lib.attrNames (found // folderWanted)
              );
              differing =
                name: "${name} (${kindIn found name} where this check reads ${kindIn folderWanted name})";
            in
            if differs == [ ] then
              { read = true; }
            else
              {
                failed = "lender's folder holds ${lib.concatMapStringsSep ", " differing differs}";
              };
          # FILE's HELD lines above its tests, where its one test module
          # runs to the file's last line, so that no line under those
          # read is shipped.
          shippedScan =
            file: held:
            let
              until = stops: lines: lib.take (lib.lists.findFirstIndex stops (lib.length lines) lines) lines;
              shipped = until (line: line == "#[cfg(test)]") held;
              under = lib.drop (lib.length shipped) held;
              # A test's text written raw, from an indented line that
              # says `r#"{` alone to the next that is `}"#,` alone,
              # is its test's too, whatever its lines' indent:
              # health.rs holds one since the 519th, a lend of every
              # kind of JSON. Rust ends such a text at its first
              # `"#`, so the first line that holds those two letters
              # ends it here too, and is refused where it isn't that
              # line whole; one that never ends is refused as well,
              # each saying the line the text opened at.
              below = lib.drop 2 under;
              lineOf = count: lib.length shipped + 2 + count;
              tests =
                let
                  step =
                    at: line:
                    if at.done then
                      at
                    else if at.raw then
                      at
                      // {
                        count = at.count + 1;
                        raw = !lib.hasInfix "\"#" line;
                        done = lib.hasInfix "\"#" line && line != "}\"#,";
                        strayed = lib.hasInfix "\"#" line && line != "}\"#,";
                      }
                    else if line == "" || lib.hasPrefix "    " line then
                      at
                      // {
                        count = at.count + 1;
                        raw = lib.trim line == "r#\"{";
                        opened = if lib.trim line == "r#\"{" then lineOf (at.count + 1) else at.opened;
                      }
                    else
                      at // { done = true; };
                in
                lib.foldl' step {
                  count = 0;
                  raw = false;
                  done = false;
                  strayed = false;
                  opened = 0;
                } below;
              inner = lib.take tests.count below;
              ends = lib.drop (2 + lib.length inner) under;
            in
            if
              lib.take 2 under != [
                "#[cfg(test)]"
                "mod tests {"
              ]
            then
              {
                failed = "lender's ${file} has no '#[cfg(test)]' line with 'mod tests {' under it, where this check reads its tests begin";
              }
            else if tests.strayed then
              {
                failed = "lender's ${file} has, in its tests, a raw text opened at line ${toString tests.opened} that ends at line ${toString (lineOf tests.count)} in '${
                  lib.elemAt below (tests.count - 1)
                }', where this check reads such a text end in a line '}\"#,' alone";
              }
            else if tests.raw then
              {
                failed = "lender's ${file} has, in its tests, a raw text opened at line ${toString tests.opened} that no line holding '\"#' ends";
              }
            else if
              ends != [
                "}"
                ""
              ]
            then
              {
                failed = "lender's ${file} has, from line ${
                  toString (lib.length shipped + 3 + lib.length inner)
                }, more than the '}' that ends its tests' module, where this check reads that module end the file";
              }
            else
              { read = shipped; };
          besides =
            reading (folderScan (builtins.readDir lenderFolder))
            # The tests' file and folder are the lender's only under
            # test, and each other file is the lender's by a line with
            # none over it but another's: the main file's lines that
            # mount its files, bring names from them and hand names
            # out of the folder, one run read whole. So a file of the
            # eleven left unmounted, or mounted for a test or a target
            # alone, its lines still read here, is a line astray; and
            # the lender's answers leave the folder by one line.
            && runsIn mainFile lines [
              "mod allowed;"
              "mod answering;"
              "mod cuts;"
              "mod day;"
              "mod drain;"
              "pub mod feeds;"
              "mod handed;"
              "mod health;"
              "mod held;"
              "mod kept;"
              "mod looked;"
              "mod named;"
              "mod noted;"
              "mod past;"
              "mod plain_file;"
              "mod refusal;"
              "mod relay;"
              "mod spend;"
              "#[cfg(test)]"
              "mod tests;"
              "mod written;"
              ""
              "use std::collections::{BTreeMap, BTreeSet};"
              "use std::fs;"
              "use std::io;"
              "use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};"
              "use std::path::{Path, PathBuf};"
              "use std::sync::{Arc, Mutex, OnceLock};"
              "use std::time::Duration;"
              ""
              "use serde::Deserialize;"
              ""
              "use crate::lend::{Hands, Key};"
              ""
              "use cuts::cuts;"
              "use day::Limits;"
              "use drain::Lends;"
              "use handed::HandedBy;"
              "use held::Held;"
              "use named::Whom;"
              "use refusal::{LENDS_NOTHING_TO, LENT_BY_NONE, Refusal, name_only_said, refused};"
              "use relay::{key, printed};"
              "use spend::{Meter, spend_watch_allows};"
              "use written::{Written, lend_of, text_of, unparsed, unparsed_as};"
              ""
              "pub use answering::{answer_beside, answer_handed, answer_named};"
              "pub use cuts::{Cut, cut, uncut};"
              "pub use refusal::refuses_its_machine;"
            ]
            # The three files that took the main file's line bringing
            # `spelt` each bring it by one line, read whole there.
            &&
              lib.all
                (
                  file:
                  runsIn file (lib.splitString "\n" (builtins.readFile "${lenderFolder}/${file}")) [
                    "use super::answering::spelt;"
                  ]
                )
                [
                  "handed.rs"
                  "held.rs"
                  "past.rs"
                ]
            # None of the eleven holds a test of its own or a line built
            # for a test's run alone but the main file's six, counted
            # in `parses`. A test is marked in three spellings in the
            # locked source, the third with words after it
            # (`#[tokio::test(start_paused = true)]`).
            && reading (countScan mainFile lines "#[test]" 0)
            && reading (countScan mainFile lines "::test]" 0)
            && reading (countScan mainFile lines "::test(" 0)
            && reading (countScan mainFile lines "mod tests" 1)
            && lib.all (
              file:
              let
                held = lib.splitString "\n" (builtins.readFile "${lenderFolder}/${file}");
                above = file == "health.rs";
                counted = if above then reading (shippedScan file held) else held;
                label = if above then "${file}, above its tests," else file;
              in
              reading (countScan label counted "names(" 0)
              && reading (countScan label counted "raw[" 0)
              && reading (countScan label counted "vms" besideCounts.${file})
              # A lend's prefix or name, which health.rs alone of these
              # reads, in `unkept` and the line that takes its type.
              && reading (countScan label counted "whom" (if above then 1 else 0))
              && reading (countScan label counted "Whom" (if above then 3 else 0))
              # None says whether a make booked a name, nor that a
              # name was proved, as the word was before the 519th, in
              # letters small or capital; the first line that does is
              # given.
              && reading (oneWayScan label counted "booked" { } { })
              && reading (oneWayScan label counted "proved" { } { })
              # None reads a lend's file, and none its text but
              # health.rs, in the one function read whole as placing:
              # the line that takes the text's reader and the three
              # of that function.
              && reading (countScan label counted "lend_of" 0)
              && reading (countScan label counted "of_text" (if above then 1 else 0))
              && reading (countScan label counted "text_of" (if above then 2 else 0))
              && reading (countScan label counted "said_twice" (if above then 1 else 0))
              # None names the function that makes a handed lender.
              && reading (countScan label counted "handed_keeping" 0)
              # None calls a function that takes the booked word, or
              # one that hands it on as true, nor names one of the
              # five whose name is no plain word: the five lines of
              # spend.rs that hold `lent(` each hold it in
              # `silent(`, and the one line of code in each of two
              # that says `answering` says it as a state's word.
              # Comments are apart from each count.
              && lib.all (at: reading (codeScan label counted at.name ((at.beside or { }).${file} or 0))) (
                takers
                ++ [
                  {
                    name = "silent(";
                    beside = {
                      "spend.rs" = 5;
                    };
                  }
                ]
              )
              # None says a lender's source but in the lines read here,
              # found among the lines counted, so each counted is one.
              && (
                let
                  said = besideSources.${file} or [ ];
                in
                reading (countScan label counted "source" (lib.length said))
                && lib.all (line: runsIn label counted [ line ]) said
              )
              && unmounted file held
              # health.rs holds one raw text, its tests', and no
              # comment that runs over lines: so no second text is
              # there for the reading above to end at, and no line
              # that only looks to open one. These counts read
              # lines, not Rust: a plain string open over lines,
              # whose text held the test mark or the raw text's
              # opening, would move where this takes the tests to
              # begin, and is counted by none of them. That is
              # taken on trust of mycelium's own review, as is all
              # this file reads there; what these lines are for is
              # a lock that moves, saying which line of the
              # lender's moved with it.
              && (
                !above
                ||
                  reading (countScan file held "r#" 1)
                  && reading (countScan file held "\"#" 1)
                  && reading (countScan file held "/*" 0)
              )
              && (!above || runsIn file held unkeeps)
              && (!above || runsIn file held placing)
            ) (lib.attrNames besideCounts);
          # How serde reads a lend's prefix and name: a string as said and
          # a null as neither; a key left out is left out by the attribute
          # over the field, which `asked` holds, and the default here.
          stated = [
            "#[derive(Debug, Default)]"
            "enum Stated {"
            "    /// The lend doesn't say the key."
            "    #[default]"
            "    LeftOut,"
            "    /// It says it as `null`."
            "    Null,"
            "    /// It says it, so."
            "    Said(String),"
            "}"
            ""
            "impl<'de> Deserialize<'de> for Stated {"
            "    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {"
            "        Option::<String>::deserialize(from).map(|said| said.map_or(Self::Null, Self::Said))"
            "    }"
            "}"
          ];
          # What the lender makes of a lend serde read, its impl whole, so
          # a line added to it, as a refusal of what core writes would be,
          # fails here: one saying a prefix and leaving the name out is
          # for that prefix, and every other field is kept as said.
          converts = [
            "impl Vm {"
            "    /// A lend says a prefix or a name: one that says both can't say"
            "    /// which it means, and one that says neither, or a name that is"
            "    /// empty, is for no machine. A `null` is neither said nor left"
            "    /// out, so it is refused rather than read as either. Why is what"
            "    /// the lend says wrong, to follow which lend it is"
            "    /// ([`Written::of`])."
            "    fn held(said: VmSaid) -> Result<Self, &'static str> {"
            "        let whom = match (said.prefix, said.name) {"
            "            (Stated::Null, _) | (_, Stated::Null) => return Err(SAYS_NULL),"
            "            (Stated::Said(prefix), Stated::LeftOut) => Whom::Prefix(prefix),"
            "            (Stated::LeftOut, Stated::Said(name)) if !name.is_empty() => Whom::Name(name),"
            "            (Stated::LeftOut, Stated::Said(_)) => return Err(SAYS_NO_NAME),"
            "            (Stated::Said(_), Stated::Said(_)) => return Err(SAYS_BOTH),"
            "            (Stated::LeftOut, Stated::LeftOut) => return Err(SAYS_NEITHER),"
            "        };"
            "        Ok(Self {"
            "            whom,"
            "            budget: said.budget,"
            "            also: said.also,"
            "            requests_a_day: said.requests_a_day,"
            "            usd_a_day: said.usd_a_day,"
            "            hands: said.hands,"
            "        })"
            "    }"
            "}"
          ];
          # Which lend is a machine's, the function whole: the one naming
          # it whole, which core never writes, and where none does, of the
          # prefixes that start its name, none where there is none, the
          # longest where one lend says it, and none where more than one
          # does.
          chooses = [
            "    pub(super) fn names(&self, machine: &str) -> Named<'_> {"
            "        let mut whole = self"
            "            .vms"
            "            .iter()"
            "            .filter(|vm| matches!(&vm.whom, Whom::Name(name) if name == machine));"
            "        match (whole.next(), whole.count()) {"
            "            (Some(vm), 0) => return Named::By(vm),"
            "            (Some(_), more) => {"
            "                return Named::BySeveral(Doubled {"
            "                    lends: more + 1,"
            "                    prefix: None,"
            "                });"
            "            }"
            "            (None, _) => {}"
            "        }"
            "        // The longest prefix that starts its name, the first lend that"
            "        // says it, and how many do."
            "        let mut own: Option<(&str, &Vm, usize)> = None;"
            "        for vm in &self.vms {"
            "            let Whom::Prefix(prefix) = &vm.whom else {"
            "                continue;"
            "            };"
            "            if !machine.starts_with(prefix.as_str()) {"
            "                continue;"
            "            }"
            "            own = match own {"
            "                Some((longest, ..)) if longest.len() > prefix.len() => own,"
            "                Some((longest, first, lends)) if longest.len() == prefix.len() => {"
            "                    Some((longest, first, lends + 1))"
            "                }"
            "                Some(_) | None => Some((prefix, vm, 1)),"
            "            };"
            "        }"
            "        match own {"
            "            None => Named::ByNone,"
            "            Some((_, vm, 1)) => Named::By(vm),"
            "            Some((prefix, _, lends)) => Named::BySeveral(Doubled {"
            "                lends,"
            "                prefix: Some(prefix),"
            "            }),"
            "        }"
            "    }"
          ];
          # What the lender does with that answer, each place it asks: a
          # request is refused where no lend or more than one is the
          # machine's, and in its look at a hand a machine is handed
          # nothing, or the file said unread, there too. A lend that
          # names the machine whole is its own only where the function
          # is told a make booked its name: told it was only said, the
          # request is refused and the look hands nothing. That
          # refusal falls on no lend by prefix, the one kind core
          # writes, which these lines ask no proof of the name for;
          # what else either function refuses is not read. Each run
          # is read from its function's first line, so the name asked
          # of is the one the function is given, as given. Where its
          # caller has that name from, and how it knows a make booked
          # it, is not read by any line here; the look and the answer
          # that are told neither take the name as booked, and each
          # is built under test alone, by the line read over it. As
          # mycelium stood at a305ba31, where these lines were read,
          # the lender is told booked only where a make of the
          # lending node's booked that very name and the way's pin
          # held it before the hello; a key the link came in by
          # proves no name to it, which it did at 09580ab9, an
          # earlier cut of the change that brought the 519th, which
          # main never held: main's lock went from 3397dfbf to
          # a305ba31. Of that reading these lines hold its last
          # step as it is written: the word a link tells the lender
          # is one value, `name_booked`, which src/link/mod.rs says
          # in the sixteen lines of `toldBooked` and no other, the
          # first of them the one that sets it, from a name a make
          # booked that the way's pin held ahead. Ten of them carry
          # it to the lender. Five hand it to no lender, since the
          # lock at 5e529f18, in place of the one `if` line the
          # lock at 11769b2e brought: the second as the file has
          # them hands it to `fences_of`, and four are of that
          # function, two of its comment, the word among what it
          # is handed and its `if`. There what a room says of the
          # fence each of its units' cells runs in is handed on to
          # this machine's node where the link's end releases and
          # the word is true, or one of two things more is, which
          # the record over `frame Senses` says; and otherwise
          # dropped, so the node judges every unit at the
          # strictest. The fourth as the file has them,
          # which the lock at 18b1dd1a brought, hands it to none
          # either: it keeps the word in what a link's end holds
          # of carries back, `carrying_back`, a `CarryingBack`, as
          # its `booked`. That holder is read as the word is, in the
          # file's code above its tests: the four lines that make
          # it, as one run, so the word alone fills it there; the
          # eleven lines that say `carrying_back`, each whole, so
          # one that takes the holder under another name is a line
          # more; the five that say `CarryingBack`, the line that
          # brings it to the main file among them since the lock at
          # 868c1bfc, so a second
          # make of one by that name is; the three that say
          # `.booked`, so a read of it more is; and the eleven that
          # say `booked` as a word of its own: the field's line,
          # its one fill and three reads, the name the first read
          # sets with its two uses, the dial's word taken and
          # weighed, and two texts that say it, the second of
          # `fences_of` since the lock at 5e529f18. So a line more that
          # says it, by shorthand as `Self { booked, .. }` makes
          # or takes one apart among them, is refused. No other
          # file of src/link says either name in a line no `//`
          # opens, each read by the line and its tests with it,
          # a block comment read as code: the holder and its type
          # are seen in the link's module alone (`pub(in crate::link)`
          # since the lock at 868c1bfc), which the `.rs`
          # files of src/link make up, none of them with a `path`
          # an attribute sets or an `include!`, so no other file
          # of mycelium can name them. The main file has no `/*`,
          # so a line of it no `//` opens is no comment. At 18b1dd1a
          # each of the two reads is in a run that weighs a carry
          # back and reaches no lender: `asks_no_carry_back`,
          # which asks no carry back of a worker where the word is
          # false, and `carried_back`, which lets a worker's start
          # as a carry's arrival only where it is true. Each is
          # read whole, as one run, and so is what `carried_back`
          # leans on: `keep`, with its one call, `answered`,
          # `lets`, `let_under` and `stands` of the holder, and
          # the hour a carry asked stands for. Each line that
          # opens a run of one of those names is read too, and
          # each that says the hour, so a twin of one under its
          # name is a line more. The lock at 1a6767d9 gave
          # `carried_back` an arm more, and with it the ninth
          # line that says `carrying_back`: read last, and only
          # where no ask in hand lists the session, it asks what
          # this machine's node kept on disk of the carries it
          # asked back. That arm is read by the line as the
          # rest is, in files read with their tests. Of
          # src/share/exchange.rs: `asked_back_lets` and
          # `takes_home`, each whole as one run, the six
          # hours a handover marked as taken home opens for,
          # and what the two lean on there, `carry_from`,
          # which says the folder, `asked_back` and
          # `may_be_machine`. Of src/share/ledger.rs: `clock`
          # and `is_quest`, which `takes_home` calls. Of
          # src/share/asked_back.rs: `lets`, `stands`, `apart`,
          # by which `stands` weighs the hour, `named_here`,
          # `run`, `read`, `millis` and `since_epoch`, which
          # set the unit the hour is weighed in, and the
          # second `stands`, of one ask kept, each whole, and
          # the hour an ask kept stands for. Of the same file,
          # what changes the listing: `keep`, which lays an
          # ask last, `in_hand`, `write` and `put_in_place`,
          # by which a change is written aside and renamed,
          # the two shapes a listing is read as, and the two
          # statics a change and a process's run are held by,
          # each whole; and the two names the mark and the
          # listing are filed under. Each run is found
          # by its first line in its file, read with its
          # tests, and each line of its file that opens a run
          # of one of those names is read, and each that says
          # either hour, either of those names or statics,
          # that calls `carry_from` or that says `"siblings"`,
          # so a twin under a name, a caller more or a line
          # more that names the folder fails here. Which run a
          # name means where another file
          # says it rests on that file's `use` lines, read
          # once at 1a6767d9 in exchange.rs alone, and is held
          # by no line; for the link's files each line that
          # brings a name from exchange.rs is read, `Places`
          # in five of the six, each file that says `Places` is
          # held to bring it so, and each line above its tests that says
          # `places: ` is read, the end's field among them.
          # The line that holds the link's hour to
          # the kept ask's is read in one run from the line
          # that sets the link's hour through the
          # `const _: () =` that opens it, so nothing stands
          # between them, and among the lines
          # that say the link's hour; what stands over the
          # hour's line is not read. What keeps an arrival's
          # name with a listing is read whole too,
          # `let_asked_back_under` of exchange.rs, `let_under`
          # of asked_back.rs and `answer_back` of the link,
          # which calls the first: the record over
          # `frame Start` says what they do. Held by no line:
          # `answered`, `dropped` and `ended` of asked_back.rs,
          # which change the file too, what calls them and
          # `keep`, and what makes and takes away the mark.
          # The arm stands behind
          # `carried_back`'s own read of the word and the name
          # the start gives, as the rest of that run does, so
          # what is kept on disk lets no start at an end the
          # word is false for. The lock at 346ed52c brought the
          # tenth and eleventh lines that say `carrying_back`
          # and the third read of the word. The tenth is a
          # second call of the holder's `answered`, which lets
          # go of the carry asked under an ask's number: it
          # stands in `answers_no_view_asked`, where the machine
          # that keeps copies answered an ask this end has out
          # in another shape than a view's. That run is held by
          # no line but that one. The eleventh is the third
          # read, in `held_to_its_name_ahead`, read whole as one
          # run: whether something held the far end to its name
          # before it said one. Over a link no key proved the
          # word makes that so, or this node's own dial at a
          # place that is the name or of a line its file names.
          # The run lets no start and reaches no lender. Its
          # three calls were read at that lock where they stand:
          # `said_by_its_node`, which takes a worker's
          # line signed with its own node's name as that
          # node's, ahead of its presences, and the two that
          # hand its answer to what passes ways on
          # (`named_ahead` of src/link/ways_passed.rs, which
          # keeps it, read in its own lines; the two lines of
          # that file that weigh it were not read with their
          # runs). Each line of code of src/link/mod.rs above
          # its tests that says the run's name is held since,
          # and that no other file of src/link says it, the
          # run being that module's own: so a lock that gives
          # the run a caller more fails here, naming the first
          # line this check has not read, or the count where a
          # line it reads is said once more. What each caller
          # does with its answer is held by no line.
          # `its_maker_passed_its_way_on`, which it leans on
          # over a proved link alone, was read in its own lines
          # and is held by none. So a lock that
          # changes a line of any fails here and says the line. A
          # line that took the lender's word from the holder would
          # be a line more that says one of these names, or a call
          # of the lender more, and both are read. Not caught: a
          # make in the holder's own `impl` that names no field,
          # as `Self { ..other }` would; a macro that makes a
          # module of src/link from a file elsewhere; an attribute
          # broken so that `path` and its `=` stand on two lines;
          # and a folder of src/link that is a link to one
          # elsewhere, which the walk takes for a file. A line could hand
          # the word as true and never say that name, so what
          # carries it is read too, above that file's tests and
          # comments apart: the three functions it passes through,
          # each as one run (`lends_to`, which also keeps a link
          # that carries no starts from every lend, core's prefix
          # lends among them; `handing_through`; and `lend_here`
          # down to the arm that refuses), the run that starts a
          # handing, the four lines that say `By(`, which make and
          # take apart what holds the word, and the four that
          # reach the lender by its path: two imports of its type,
          # which name no taker, and the two calls, with the six
          # lines that bring a name from src/lend, the module the
          # calls go by among them. Each line that names
          # `lends_to`, `handing_through` or `lend_beside` is read
          # as well, its first line and its one call, and for the
          # first two the line that brings them to the main file, with the
          # three that say `Lending::By` and the two that say
          # `hands::`, so a call more of one, with a word of its
          # own, is a line more. src/link/hands.rs is read the
          # same way: its import, which names no taker either, the
          # four lines that say `booked`, from the pair its start
          # is given to its one call of the look, and the three
          # that say `start`: its two starts, each `pub(super)`,
          # and the one's call of the other, so a start called
          # there with a word of its own is a line more. So a lock
          # that changes any of these lines fails here and says
          # the line. One that tells the lender another way and
          # changes none of them is not caught: a path to the
          # lender that says neither `lender::` nor `crate::lend::`,
          # a call from another file of src/link by a name the
          # stray scan of those files does not hold, or `By` made
          # with no bracket under a
          # name of its own. What `booked` and `pinned_ahead` hold
          # in that first line, what `worker` and `releases` hold
          # where `lends_to` is called (`lent` and `releases`
          # from e677cd1b on), what `hand` is where
          # `lend_beside` asks the lender, and so that a make's
          # booking alone fills the word, is held by no
          # line: it was read at a305ba31 and is to be read again
          # at a lock that changes src/link/dial.rs or what fills a
          # way's pin. The lock core took next, 05ee3dd0, changes
          # neither, so it was not read again there:
          # src/link/dial.rs is unchanged, and `pinned` of
          # src/link/mod.rs, the one run outside that file and the
          # tests that fills a way's pin, is the same line for
          # line. The lock after it, 18b1dd1a, changes neither
          # again, and it was read there for more than that rule
          # asks, since it changes src/link/mod.rs, where the word
          # is set. Held beside 05ee3dd0's: src/link/dial.rs,
          # src/link/hands.rs and every file of src/lend are
          # unchanged; `pinned` is the same line for line;
          # `run_paced`, which takes `booked`, `worker`,
          # `releases` and the way's pin from the dial's connection
          # and sets the word, is the same from its first line to
          # its call of `lends_to` but for one line more, `filed:
          # 0,`, a count beside that call; `lend_beside` is the same
          # line for line; and `dialled` of src/node/mod.rs, the
          # one run outside src/link/dial.rs and the tests that
          # fills `booked` with a name, is the same line for line.
          # That it is the one was shown by a search of src at
          # 18b1dd1a for each line that says `booked: `, as one
          # that fills a way's does, or `.booked = `: outside
          # src/link/dial.rs, src/link/mod.rs and the tests,
          # `dialled`'s line alone fills a way's with a name, each
          # other giving `None` or filling what is no way. That
          # search misses a way filled by shorthand, `booked,`
          # alone on its line: a search for that at 18b1dd1a,
          # outside the same files and the tests, finds two fills
          # of a `Lost` in src/node/ended/lost.rs and a match arm
          # in src/node/demand/mod.rs, none of them a way. A way
          # made by a call that never says `booked` would not be
          # found so. What calls `dialled` was not read again
          # there. The lock after that, 2e5b12ae, changes neither
          # again, and was held beside 18b1dd1a's the same way:
          # src/link/dial.rs, src/link/hands.rs and every file of
          # src/lend are unchanged; `pinned`, `lend_beside` and
          # `dialled` are the same line for line; `run_paced` is
          # the same from its first line to its call of
          # `lends_to`, and past that call it gains two lines,
          # `last_words` and `ahead`, each a holder the link's
          # end starts empty; and the two searches, made again at
          # 2e5b12ae, find the lines they found at 18b1dd1a and
          # no other. The three lines of src/node/mod.rs that call
          # `dialled` are the same three, each the same; the runs
          # they stand in were not read again there either. The
          # lock after that, 1a6767d9, changes neither again, and
          # was held beside 2e5b12ae's the same way:
          # src/link/dial.rs, src/link/hands.rs and every file of
          # src/lend are unchanged; `pinned`, `lend_beside` and
          # `dialled` are the same line for line; `run_paced`,
          # from its first line to its call of `lends_to`,
          # differs in six places, and no line of them sets
          # `booked`, `worker`, `releases`, the way's pin or
          # `starting`, which the call reads first: what
          # the other end asked of is read with its machine's
          # name and the membership's word that it keeps copies
          # (`keeps_copies`), which the record over `frame Ways`
          # says of; where that word is true a line of the log
          # says so; the link's end starts four holders more,
          # `tells_shown`, made for a worker alone, `shown_gone`,
          # `shown_refused` and `beside_left`; `linked` starts
          # with the other end's word `lists`; `chosen` starts
          # empty; and, in the line before the call, the count
          # `filed` is now a holder the link's end starts empty.
          # Past the call it gains one line near its end,
          # `end.tell_filed(true).await;`. None of what those
          # lines name was read past its name. The two searches,
          # made again at 1a6767d9, find the lines they found at
          # 2e5b12ae and no other; and the lines of
          # src/node/mod.rs above its tests that say `dialled(`
          # are the same, each the same, the runs they stand in
          # not read again. The lock after that, 0a260dcc,
          # changes src/link/dial.rs, so it was read again
          # there, as that rule asks, in each line the file
          # changes. The file gains `Held`,
          # which holds the dial of the machine that keeps
          # copies to one file of keys: such a dial reads no
          # configuration file and says ten options before
          # any other, in the dial and in a join over it. It
          # gains `dialled` of `Ssh`, which gives the words
          # SSH is run with as one list, in the order they
          # were said before; and a program's `joins`, served
          # so that the join is made again. No line of that
          # change above the file's tests says `booked`,
          # `worker`, `releases` or a pin, and the connection
          # an SSH dial gives is made as it was: `named` and
          # `reached` over what `carried` gives. What `Held`
          # proves of the far end was not read here; its own
          # comment names the ruling it follows. Held beside
          # 1a6767d9's the same way: src/link/hands.rs and
          # every file of src/lend are unchanged; `pinned`,
          # `lends_to` and `lend_beside` of src/link/mod.rs,
          # and `dialled` of src/node/mod.rs, are the same
          # line for line;
          # `run_paced`, from its first line to its call of
          # `lends_to`, differs in three places, and no line
          # of them sets `booked`, `worker`, `releases`, the
          # way's pin or `starting`: the greeting takes
          # `releases` beside a word `lists`, which
          # `keeps_shown` gives of `starting` and `worker`;
          # admission is `let_in`, given `worker` and
          # `name_pinned`, where it was `admitted`, given
          # `worker`; and `tells_shown` is made where
          # `keeps_shown` says so, where it was made for a
          # worker. `name_pinned` is no new word: the line
          # that sets it, true where the membership proves
          # its far end or the dial pinned a name, is the
          # same at both locks. `let_in` and `keeps_shown`
          # were read whole. `let_in` lets a link in by
          # `admitted`, the same line for line, and lets in
          # none that it did not; beside that, where
          # `name_pinned` is false it keeps a mark that the
          # machine was let in on its hello's word alone, by
          # which that machine is named to no other as one
          # whose link stands, and a link whose mark can't
          # be written is not let in. `keeps_shown` is true
          # only for a worker whose node handed the end where
          # to keep such words, so it is `worker` or less.
          # Past the call `run_paced` gains one line,
          # `joined`, a holder the link's end starts empty,
          # not read past its name. The two searches were
          # made again at 0a260dcc as they are said above,
          # over src outside src/link/dial.rs and
          # src/link/mod.rs. Outside the tests they find the
          # lines they found at 1a6767d9 and two more, each a
          # line of a record in src/node/mod.rs that says
          # the word `booked,` in prose. In the tests of
          # src/node/mod.rs they find five more, none a fill
          # of a way: a comment's line, the type of a
          # parameter, a line of words a case says and two
          # `for` lines that take a pair apart. The lines of
          # src/node/mod.rs above its tests that say
          # `dialled(` are the same, each the same, the runs
          # they stand in not read again. The lock after that,
          # e677cd1b, changes src/link/dial.rs again, so it was
          # read again there in each line the file changes,
          # and it changes what the call of `lends_to` says.
          # A connection gains `keeps_copies` (its own word, no
          # kin of the membership's word of that name above),
          # which holds the
          # `Held` its dial was held by: none as `carried`
          # makes it, and filled in one line above the file's
          # tests, where an SSH dial makes its connection.
          # The line beside that one sets `worker` there: true
          # where the dial is held, false where it is not, as
          # `carried` left it. So a held dial, which reaches
          # the machine that keeps copies, now reaches a
          # worker, where it reached a machine as that
          # declared itself; it releases nothing, as no SSH
          # dial does. The rest of what the file gains says
          # in the log what a held dial's file of keys holds
          # (`said` of `Held`, and `fingerprint`); no line of
          # it says `booked`, `releases` or a pin. A dial is
          # held only where its node was started with
          # `--ssh-keeps-copies`, by `held` and `dials` of
          # src/main.rs, each the same line for line at both
          # locks; no file of core hands a node that word
          # (this record alone says it, and no check holds
          # that), so by
          # those lines no dial of a node core starts is
          # held, and `keeps_copies` is none on its links.
          # `run_paced` takes `keeps_copies` from the
          # connection with the rest and, before any other
          # line, sets two words by it: `worker`, true where
          # the connection says so or `keeps_copies` is
          # filled, and `lent`, true where the connection
          # says a worker and `keeps_copies` is none. So
          # `lent` is the connection's `worker` or less, and
          # is that word wherever no dial is held. The two
          # lines that set `keeper` and `lent` are this
          # check's from here on, with every `let lent` the
          # file says above its tests, so a lock that sets
          # the word another way fails here; and what the
          # words hold is to be read again too at a lock
          # that changes `held` or `dials` of src/main.rs.
          # The widened `worker` goes on in five lines of
          # the run: an `if worker`, `exchange_with`, the
          # end's own `worker` by shorthand, its `shows`
          # and `Reached::by`. So on a held dial the runs
          # this check pins that read `self.worker`,
          # `carried_back` and `asks_no_carry_back`, weigh
          # the link as a worker's where at 0a260dcc they
          # did not: the same text, read for the text
          # alone, and what they then let was not read.
          # From
          # there to its call of `lends_to`, `lent` stands
          # where `worker` stood in the greeting's
          # `keeps_shown`, in `let_in`, in the taking up of
          # what waited for the link, in the gating of the
          # exchange and in the filter of `tells_shown`; a
          # link whose `keeps_copies` is filled says one line
          # in the log (`keeps_copies_said`) and has its
          # exchange made `for_keeper`; `Reached::by` is
          # given `keeper` beside `worker`; and a holder more
          # is read, `at_rest`, from what the node keeps of
          # the links it lets rest. The call itself reads
          # `lent || releases` where it read `worker ||
          # releases`, and this check's lines say it as the
          # lock has it: `lends_to`, the same line for line,
          # is told to lend where it was or less, and to a
          # machine a held dial reaches not at all (one that
          # keeps copies by its key's line was not read
          # here). No line of
          # them sets `booked`, `releases`, the way's pin or
          # `starting`. Past the call `Sensing::new` and
          # `Keeps::of` take `lent || releases` the same way,
          # and the end is given `at_rest`. `for_keeper` was
          # read in the lines src/share/exchange.rs changes
          # for it, which the record of what a lock taken
          # back leaves says of; what
          # `Reached::KeepingCopies` does was not read past
          # its name. Of `at_rest`, read: a rest is asked in
          # one line outside the tests, in `rest_look` of
          # src/node/rested.rs, which `rest_links` alone
          # calls, a run the node starts only where it was
          # started with `--rests-links` (`given` of
          # `RestsAsked` in src/main.rs answers none
          # without it). No file of core hands a node that
          # word, so no link of a node core starts rests,
          # and `dial` of src/link/at_rest.rs answers false
          # there. What it keeps of rests is in memory
          # alone: neither file names one on disk. What a
          # rest is to the far end was not read. Held
          # beside 0a260dcc's the same way:
          # src/link/hands.rs and every file of src/lend are
          # unchanged; `pinned`, `lends_to`, `lend_beside`,
          # `lend_here`, `handing_through`, `let_in`,
          # `admitted` and `keeps_shown` of src/link/mod.rs,
          # and `dialled` of src/node/mod.rs, are the same
          # line for line. The two searches, made again at
          # e677cd1b, find the lines they found at 0a260dcc
          # and no other. Above the tests of src/node/mod.rs
          # one line more says `dialled(`: it calls not that
          # run but one of its name in src/node/rested.rs,
          # given a machine and a reason, read: it makes no
          # way and fills no `booked`. It has `at_rest`
          # forget the machine's rest, returns at once
          # where there was none, and else waits for the
          # link, which `keep_linked` of src/node/mod.rs
          # brings up by running `keep_up` once more over
          # the dial it was given. The
          # other three are the same, each the same, the
          # runs they stand in not read again. At fd9bbbe6,
          # the lock core took after e677cd1b,
          # src/link/dial.rs, src/link/hands.rs,
          # src/link/at_rest.rs, src/node/rested.rs and every
          # file of src/lend are unchanged, and `pinned`,
          # which fills a way's pin, is the same line for
          # line, so the rule above asks no read there. Held
          # beside e677cd1b's as that lock's were: `lends_to`,
          # `lend_beside`, `lend_here`, `handing_through`,
          # `let_in`, `admitted` and `keeps_shown` of
          # src/link/mod.rs, `dialled` of src/node/mod.rs,
          # and `held`, `dials` and `given` of src/main.rs
          # are the same line for line, as is each line of
          # src/main.rs that says `rests_links` or
          # `keeps_copies`. The two searches, made again
          # there, find the lines they found at e677cd1b and
          # no other, and the four lines of src/node/mod.rs
          # above its tests that say `dialled(` are the
          # same, each the same. `run_paced` gains one line,
          # read: it gives the end a count of its own
          # (`other_words`), which the record over
          # `frame Message` says of, and sets no word this
          # check pins. src/link/mod.rs gains `lent` of the
          # end, read: its `worker`, but false where the
          # link reached the machine that keeps copies
          # (`keeps_copies` of `Homed`, true where the end
          # was `Reached::KeepingCopies` and nowhere else,
          # which `Reached::by` answers for a `keeper`
          # alone). It stands where `self.worker` stood in
          # two lines, one that keeps a presence's `worker`
          # and one that reads a gift; neither is a line of
          # the call of `lends_to`. No dial of a node core
          # starts is held, so there it is `self.worker` as
          # before; that rests, as above, on no file of core
          # handing a node `--ssh-keeps-copies`, which this
          # record alone says. No line of this check holds
          # the end's `lent` or `keeps_copies` of `Homed`:
          # they are to be read again at a lock that changes
          # either, or `Reached::by`. What else that lock
          # changes in the node was not read. At 30b97ba2,
          # the lock core took after fd9bbbe6,
          # src/link/dial.rs, src/link/hands.rs, src/main.rs
          # and every file of src/lend are unchanged, and
          # src/link/mod.rs changes above its tests in two
          # comments of `run_paced` and no other line, so
          # `pinned`, `lends_to`, `lend_beside`, `lend_here`,
          # `handing_through`, `let_in`, `admitted` and
          # `keeps_shown` are the same line for line, as is
          # `dialled` of src/node/mod.rs. The two searches,
          # made again there, find the lines they found at
          # fd9bbbe6 and no other, and the four lines of
          # src/node/mod.rs above its tests that say
          # `dialled(` are the same, each the same.
          # src/link/at_rest.rs and src/node/rested.rs
          # change, read in each line they change above
          # their tests: `dial` drops a machine's rest and
          # one asked of it under one guard, and keeps for
          # sixty seconds, in memory alone and by the
          # process's own clock, that it took a machine out
          # of its rest; `waits_on`, which comes in there,
          # calls `dial`, so the rest is dropped as before,
          # and answers true where `dial` does or within
          # those seconds; `dialled` and `start_awaits` of
          # src/node/rested.rs ask it where they asked
          # `dial`, each in one line, the rest of each as it
          # was. Where nothing rested `dial` answers false as
          # before and keeps nothing, so `waits_on` answers
          # false there too. The search of src outside the
          # tests for a line that asks a rest of `at_rest`
          # finds one still, in `rest_look`, which
          # `rest_links` alone calls; both are the same line
          # for line, and the one line of src/node/mod.rs
          # that starts `rest_links` is the same. So, as
          # before, no link of a node core starts rests,
          # which rests on no file of core handing a node
          # `--rests-links`, held by no check.
          # `keep_linked` of src/node/mod.rs changes, read:
          # it hears a rest taken before its link's end;
          # where two of the node's dials reach one machine,
          # each has the store mark it out of reach as it
          # drops its link for a rest, where the first
          # alone did; and a rest whose mark the store did
          # not keep is taken back by `dial`. No line of it
          # asks a rest. The end's `lent`, `keeps_copies` of
          # `Homed` and `Reached::by`, which the record of
          # fd9bbbe6 says to read again where they change,
          # are in src/link/mod.rs and so do not. What
          # else that lock changes in the node is said, as
          # far as it was read, in the record over
          # `frame Start`. At 0e700f48, the lock core took
          # after 30b97ba2, src/link/dial.rs,
          # src/link/hands.rs, src/link/at_rest.rs,
          # src/node/rested.rs and every file of src/lend
          # are unchanged. src/main.rs changes in the
          # comments of two flags, `--eases-onto` and
          # `--eases-onto-file`, and no other line, so
          # `held`, `dials` and `given` and each line that
          # says `rests_links` or `keeps_copies` are the
          # same; what easing onto a machine means there is
          # said in the record over `frame Start`.
          # src/link/mod.rs changes above its tests in one
          # line, which names a new file,
          # src/link/too_old.rs, and in the comments of
          # `link_stands` and `left_now`, so `pinned`,
          # `lends_to`, `lend_beside`, `lend_here`,
          # `handing_through`, `let_in`, `admitted`,
          # `keeps_shown`, the end's `lent`, `keeps_copies`
          # of `Homed` and `Reached::by` are the same line
          # for line, as are `dialled` and `keep_linked` of
          # src/node/mod.rs. The two searches, made again
          # there, find the lines they found at 30b97ba2
          # and no other, and the four lines of
          # src/node/mod.rs above its tests that say
          # `dialled(` are the same, each the same. Every
          # line of src outside its test files that says
          # `at_rest` is the same by file and text, 111 at
          # each lock, so the search for a line that asks a
          # rest of `at_rest` finds what it found;
          # `rest_look` and `rest_links` are the same line
          # for line; and the one line of src/node/mod.rs
          # that starts `rest_links` is the same. So what
          # is said above of rests and of who a link lends
          # to stands there as at 30b97ba2, on the same
          # premise, that no file of core hands a node
          # `--rests-links` or `--ssh-keeps-copies`, held
          # by no check. What else that lock changes is
          # said, as far as it was read, in the records
          # over `frame Start` and over `frame Stood`. At
          # 2679d37e, the lock core took after 0e700f48,
          # src/link/dial.rs, src/link/hands.rs,
          # src/node/rested.rs and every file of src/lend
          # are unchanged. src/main.rs changes, read in each
          # line it changes: it gains one flag,
          # `--recalls-with`, which the record over
          # `frame Start` says of, one line that `holds`
          # says, one word of the start it asks and words
          # in the comment of `--cordon`. `held`, `dials`
          # and `given` are the same line for line, and no
          # line that says `rests_links` or `keeps_copies`
          # changes. src/link/mod.rs changes above its
          # tests, read in each line it changes. It names a
          # new file, src/link/copies.rs, read whole: over
          # a link with the machine that keeps copies a
          # hello, what an end says of its machine and what
          # it says of a quest cross, and no frame of
          # another kind is sent or taken. `run_paced`
          # gains two lines: where `keeper` is true it
          # tells the writer so (`reaches_copies` of
          # src/link/tally.rs, read), and it gives the end
          # a count of the frames let go; the two lines
          # that set `keeper` and `lent` are the same.
          # Every other line the file changes acts only on
          # a link with that machine: `hear` lets go a
          # frame of another kind before it is weighed, an
          # ask for that machine is answered at this end
          # and never framed, no message and no presence
          # is sent it, and `send` writes no frame the
          # writer holds back. `pinned`, `lends_to`,
          # `lend_beside`, `lend_here`, `handing_through`,
          # `let_in`, `admitted`, `keeps_shown`, the end's
          # `lent`, `keeps_copies` of `Homed` and
          # `Reached::by` are the same line for line, as is
          # `dialled` of src/node/mod.rs. The two searches,
          # made again there, find the lines they found at
          # 0e700f48 and no other, and the four lines of
          # src/node/mod.rs above its tests that say
          # `dialled(` are the same, each the same.
          # src/link/at_rest.rs changes, read in each line
          # it changes above its tests: `ask` answers false
          # for an hour of a machine whose rest could not
          # be marked (`unmarkable`, which takes the rest
          # back as `dial` does); each way kept is counted
          # (`kept`); and `forget` forgets too that the
          # machine was dialled out of a rest, and that
          # hour, where no way kept reaches it, and where
          # one does notes a dial of a machine that rested
          # and of no other. What it keeps is in memory
          # alone, as before. `keep_linked` of
          # src/node/mod.rs changes, read: it counts its
          # way as kept, calls `unmarkable` where it called
          # `dial`, and lets the count go before it forgets
          # a rest. `rest_marked` beside it changes, read:
          # it reads every record under the machine's name,
          # and where the claim could not be asked for it
          # answers marked only where each reads unready
          # already. No line of either asks a rest. Outside
          # its test files src says `at_rest` in 131 lines
          # where it said it in 111: 105 are the same by
          # file and text, the six that go are of
          # src/node/mod.rs, and the 26 that come are of
          # that file and of src/link/at_rest.rs, each
          # read. The search for a line that
          # asks a rest of `at_rest` finds the one it
          # found, in `rest_look`; `rest_look` and
          # `rest_links` are the same line for line; and
          # the one line of src/node/mod.rs that starts
          # `rest_links` is the same. So what is said above
          # of rests and of who a link lends to stands
          # there as at 0e700f48, on the same premise, that
          # no file of core hands a node `--rests-links` or
          # `--ssh-keeps-copies`, held by no check. What
          # else that lock changes is said, as far as it
          # was read, in the record over `frame Start`. At
          # a6933860, the lock core took after 2679d37e,
          # src/link/hands.rs, src/node/rested.rs and every
          # file of src/lend are unchanged. src/link/dial.rs
          # changes, so it was read again there, as the
          # rule above asks, in each line it changes:
          # `Held` gains a word, `name`, the name its node
          # was told the machine that keeps copies says in
          # its hello, and no other line above the file's
          # tests changes. src/main.rs changes, read in
          # each line it changes above its tests.
          # `--ssh-keeps-copies` is said as
          # `NAME=DEST=KNOWN_HOSTS` where it was
          # `DEST=KNOWN_HOSTS`, and a word that names no
          # machine, or one with a space in its name, is
          # refused. `held` changes with it, so by the rule
          # above what `keeper` and `lent` hold was read
          # again: a dial is held where it was, for the one
          # destination that word names, and what holds it
          # gains the name; the two lines that set `keeper`
          # and `lent` are the same, as this check holds.
          # The file gains one flag, `--here-mark`, which
          # the record over `frame Start` says of; what it
          # says of `attach` and what it hands
          # src/rejoin.rs change, for a join that fails on
          # a session its node still lists, that file not
          # read; and words of one comment. `dials` and
          # `given` are the same line for line, and no line
          # that says `rests_links` changes.
          # src/link/mod.rs changes above its tests, read
          # in each line it changes. `run_paced` differs in
          # two places, both ahead of its call of
          # `lends_to`, and neither sets `booked`,
          # `worker`, `releases`, the way's pin or
          # `starting`. It gains a call,
          # `told_keeps_copies`, read whole: where the dial
          # is held and its far end says hello under
          # another name than the node was told, the link
          # is refused and why is kept under the name told;
          # where no dial is held it asks nothing. And
          # where `keeper` is true it puts back no record
          # an earlier link left of that machine's name;
          # where it is false the line is as it was.
          # `keep_machine` changes,
          # read: of the machine that keeps copies it
          # writes no record; and of what a machine says of
          # whether the person is at it (`here_mark`) it
          # keeps only what the machine that made this one
          # says over a link a key proved, with when this
          # end heard it, and of any other machine none.
          # `pinned`, `lends_to`, `lend_beside`,
          # `lend_here`, `handing_through`, `let_in`,
          # `admitted`, `keeps_shown`, the end's `lent`,
          # `keeps_copies` of `Homed` and `Reached::by` are
          # the same line for line, as is `dialled` of
          # src/node/mod.rs. The two searches, made again
          # there, find the lines they found at 2679d37e
          # and no other, and the four lines of
          # src/node/mod.rs above its tests that say
          # `dialled(` are the same, each the same.
          # src/link/at_rest.rs changes, read in each line
          # it changes above its tests: a way kept forgets
          # a machine's rest through its own count
          # (`forgets` of `Counted`), asked of every way
          # kept but itself, where the count was let go
          # first; each way is asked which machine it
          # reaches with the record let go; and the line
          # that says a dial of a machine whose rest a way
          # gone forgot is said once, by the way that dials
          # (`brings`), and not as the rest is forgotten.
          # `ask`, `dial`, `waits_on` and `unmarkable` are
          # the same line for line, and what the file keeps
          # is in memory alone, as before. `keep_linked` of
          # src/node/mod.rs changes, read: it holds its
          # way's count for as long as it runs and forgets
          # through it, looks first at whether its way is
          # named still, and calls `brings` as its machine
          # is dialled again. `keep_up` beside it changes,
          # read: it looks first at whether its way is
          # named still. `rest_marked` changes, read: the
          # line it says of records that stand beside a
          # machine's own is said only where the store did
          # not answer that its write failed
          # (`out_of_reach_unwritten`, not read), and what
          # it answers is as it was. No line of the three
          # asks a rest. Outside its test files src says
          # `at_rest` in 194 lines where it said it in 131:
          # 124 are the same by file and text; of the seven
          # that go, one is of src/link/at_rest.rs and six
          # are of src/node/mod.rs; and of the 70 that
          # come, 64 are of src/link/at_rest.rs, 62 of them
          # in the tests at its foot and two read, and six
          # are of src/node/mod.rs, each read. The search
          # for a line that asks a rest of `at_rest` finds
          # the one it found, in `rest_look`;
          # src/node/rested.rs, which holds `rest_look` and
          # `rest_links`, is unchanged; and the one line of
          # src/node/mod.rs that starts `rest_links` is the
          # same. So what is said above of rests and of who
          # a link lends to stands there as at 2679d37e, on
          # the same premise, that no file of core hands a
          # node `--rests-links` or `--ssh-keeps-copies`,
          # held by no check. What else that lock changes
          # is said, as far as it was read, in the record
          # over `frame Start`. At
          # 4ca59574, the lock core took after a6933860,
          # src/link/hands.rs, src/link/at_rest.rs,
          # src/node/rested.rs and every file of src/lend
          # are unchanged, so the rule above asks no read
          # there. src/link/dial.rs changes in nineteen
          # lines taken out and none added, read: no way
          # says any longer whether it is dialled in a turn
          # (`takes_a_turn`), since every way now is, as
          # the record over `frame Start` says. src/main.rs
          # changes above its tests, read in each line it
          # changes: `held`, `dials` and `given` are the
          # same line for line. A node told which machine
          # keeps copies refuses to start where the name it
          # is told is not one a machine's record can be
          # kept under (`keeper_held`; what judges the name
          # is `copies_name` of src/store/folders.rs, not
          # read). Started, it keeps the name in its store,
          # where a link that comes in reads it; one
          # started without the word takes away a name kept
          # there and says so; and where the store can
          # neither keep the name nor take it away, the
          # node does not start (`copies_name_kept`, read
          # whole; what the store does was not read). The
          # rest is words of one comment and how long a
          # join waits for a session to say its presence
          # again: `LEFT_AFTER` of src/rejoin.rs, 600
          # seconds, that line alone read, where it was
          # thirty first waits, 30 seconds by the comment
          # it replaces; a first wait given, as only a test
          # gives one by the comment, keeps the thirty.
          # src/link/mod.rs changes
          # above its tests, read in each line it changes.
          # The far end of a dial held to a file of keys is
          # asked its name in `greet`, ahead of the
          # membership's admission, where `run_paced` asked
          # it after: so nothing is kept under a name only
          # that far end said. `told_keeps_copies`, which
          # asks it, changes with that, read: it is handed
          # what holds the dial, where it was handed that
          # or none, and asks what it asked. The far end of
          # any other way
          # that says the name a node is told that machine
          # goes by is refused there, with nothing kept
          # (`its_own_dial_alone` of src/link/copies.rs,
          # which changes in lines added alone, read); a
          # node started without `--ssh-keeps-copies` is
          # told none and refuses none so, and a link that
          # comes in and can't read the name is let in,
          # said in the log. And ahead of its call of
          # `let_in`, where a link is let in, `run_paced`
          # takes away the record an earlier
          # link left under the name the node was told for
          # that machine (`earlier_record_taken_away`, read
          # whole); one that can't be taken away is said
          # and left. `run_paced` differs so in four
          # places, each ahead of its call of `lends_to`
          # and one a comment's, and none sets `booked`,
          # `worker`, `releases`, the way's pin or
          # `starting`. `keep_machine` changes in a comment
          # alone. `pinned`, `lends_to`, `lend_beside`,
          # `lend_here`, `handing_through`, `let_in`,
          # `admitted`, `keeps_shown`, the end's `lent`,
          # `keeps_copies` of `Homed` and `Reached::by` are
          # the same line for line, as are `dialled`,
          # `keep_linked`, `keep_up` and `rest_marked` of
          # src/node/mod.rs; `linking`, which `keep_up`
          # calls and where a way is dialled, changes, as
          # the record over `frame Start` says. The two
          # searches, made again
          # there, find the lines they found at a6933860
          # and no other, and the four lines of
          # src/node/mod.rs above its tests that say
          # `dialled(` are the same, each the same. Every
          # line of src outside its test files that says
          # `at_rest` is the same by file and text, 194 at
          # each lock, so the search for a line that asks a
          # rest of `at_rest` finds what it found, and the
          # one line of src/node/mod.rs that starts
          # `rest_links` is the same. So what is said above
          # of rests and of who a link lends to stands
          # there as at a6933860, on the same premise, that
          # no file of core hands a node `--rests-links` or
          # `--ssh-keeps-copies`, held by no check. What
          # else that lock changes is said, as far as it
          # was read, in the record over `frame Start`. At
          # 7b286a57, the lock core took after 4ca59574,
          # src/link/hands.rs, src/link/at_rest.rs,
          # src/link/copies.rs and every file of src/lend
          # are unchanged.
          # src/link/dial.rs changes in twenty lines added
          # and none taken out, so it was read again
          # there, as the rule above asks, in each line:
          # a way says one thing more, whether it keeps
          # the name its machine says (`names`), in three
          # places, and nothing a dial is held by, books
          # or pins is among them.
          # `pinned` and `run_paced` are the same line for
          # line, so what the rule names is filled as it
          # was. src/node/rested.rs changes above its
          # tests in `rest_due` alone, read whole: four
          # lines more leave out of the count toward a
          # rest a machine that is awaited (`awaited` of
          # src/link/at_rest.rs, whose lines were not
          # read for this record), and no other line of
          # it changes: whatever `awaited` answers, the
          # four can only leave a machine out, so it asks
          # no rest it did not ask. By its comment a machine
          # dialled out of its rest could else be rested
          # again under what dialled it, by a pace that
          # rests a row at one look, as a test's does and
          # the node's own can't. src/main.rs changes
          # above its tests, read in each line it
          # changes: `held`, `dials`, `given` and
          # `keeper_held` are the same line for line.
          # `copies_name_kept` changes, read whole. A node
          # told a name the store answers it can't keep
          # does not start, as before; which names the
          # store keeps is src/store/folders.rs, which
          # changes at this lock, not read. One started without the
          # word, as core starts every node, takes away a
          # name kept there and says which; where it
          # can't be taken away the node says so and
          # starts all the same, where at 4ca59574 it did
          # not start, and by its words a link that comes
          # in still reads what lies there. What such a
          # link refuses by a name it reads is
          # `its_own_dial_alone` of src/link/copies.rs,
          # as said at 4ca59574: so a machine whose store
          # keeps a name that can't be taken away may go
          # on refusing, on a link that comes in, a far
          # end that says that name, though its node was
          # told none; what else such a link does by the
          # name was not read again. A name lies there
          # only where a node was once told one, which by
          # the premise below no node core starts was. One told
          # another name than the store keeps writes it
          # over and says which is kept no longer. The
          # name is kept only once the node's socket is
          # bound (`bound_told`, read whole, in place of
          # `node_opened`), so a node whose bind fails
          # keeps none. By its comment alone, a node
          # started beside one that serves ends at that
          # bind, and the keeping is still ahead of any
          # link, since the node dials none until it runs
          # and a link that comes in opens its store only
          # once that socket answers it: neither was
          # read, and a link that came in between the
          # bind and the keeping would read what the last
          # start left. What the store does was not read.
          # The rest: `copies`, which hands on
          # the name told; a join takes the words its
          # node says join it only where the folder its
          # socket is in is there, this account's and
          # open to no other (`in_a_folder_of_its_own`,
          # read whole; what a join does with those words
          # is src/rejoin.rs, not read), and where it is
          # not the join takes none and, by the comment,
          # reads whether its session still runs as ever;
          # whether the folder a node at an older lock
          # made passes was not read; and the help of
          # `--unattended` names no machine. The lines of
          # src outside its test files that say
          # `rests_links` or `keeps_copies` are 83 at each
          # lock, the same by file and text but for one
          # that goes, the call of `node_opened`, and one
          # that comes, of `copies`, both of src/main.rs.
          # src/link/mod.rs changes above its tests in
          # three places, read: `started`, said in the
          # record over `frame Start`, and two comments.
          # `lends_to`, `lend_beside`, `lend_here`,
          # `handing_through`, `let_in`, `admitted`,
          # `keeps_shown`, the end's `lent`,
          # `keeps_copies` of `Homed`, `Reached::by`,
          # `greet`, `told_keeps_copies`,
          # `earlier_record_taken_away` and
          # `keep_machine` are the same line for line, as
          # are `dialled`, `keep_linked`, `keep_up`,
          # `rest_marked` and `linking` of
          # src/node/mod.rs. The two searches, made again
          # there, find the lines they found at 4ca59574
          # and no other, and the four lines of
          # src/node/mod.rs above its tests that say
          # `dialled(` are the same, each the same. The
          # lines of src outside its test files that say
          # `at_rest` are 196 where they were 194, the
          # same by file and text but for two that come,
          # both of src/node/rested.rs: a comment's, and
          # the line of `rest_due` that asks whether a
          # machine is awaited, which asks no rest. The
          # one line of src/node/mod.rs that starts
          # `rest_links` is the same. So what is said
          # above of rests and of who a link lends to
          # stands there as at 4ca59574, but for the
          # awaited machine and the node that starts over
          # a name it can't take away, both said here, on
          # the same premise, that no file of core hands a node
          # `--rests-links` or `--ssh-keeps-copies`, held
          # by no check. What else that lock changes is
          # said, as far as it was read, in the record
          # over `frame Start`. At d5644838, the lock
          # core took after 7b286a57, src/link/hands.rs,
          # src/link/at_rest.rs, src/node/rested.rs,
          # src/link/mod.rs and every file of src/lend
          # are unchanged, so `rest_due`, `pinned`,
          # `run_paced` and each run of src/link/mod.rs
          # named above stand as they were, and
          # `dialled`, `keep_linked`, `keep_up`,
          # `rest_marked` and `linking` of
          # src/node/mod.rs are the same line for line.
          # src/link/dial.rs changes, read in each line
          # above its tests: a provider's program that
          # has named no machine has fifteen minutes to
          # say hello, where the link's own wait for it
          # had no end, and one that has named one five,
          # as it had (`program_hello_within`, which sets
          # the `hello_within` of a link; it is not the
          # bound the node counts a dial as out and
          # unheard by, said at 7b286a57, which is
          # src/link/refused.rs's and changes in a
          # comment alone). What a link does as that
          # wait runs out is src/link/mod.rs's, unchanged
          # and not read again; by the comment over the
          # fifteen minutes its program is ended and the
          # machine stands. Nothing a dial is held by,
          # books or pins is among the lines.
          # What changes of the name of the machine that
          # keeps copies was read whole, in
          # src/link/copies.rs, in src/main.rs and in the
          # three files of src/store above their tests.
          # No file of the store keeps the name now. A
          # node's store holds, for its process alone,
          # the name its start line gave (`open_node`,
          # `told_copies`); the store's
          # `keep_copies_named`, the file `.copies-named`
          # and `copies_name_kept` and `bound_told` of
          # src/main.rs are gone. So what is said above,
          # at 4ca59574 and at 7b286a57, of a name kept
          # in the store, taken away, written over or
          # left where it can't be taken away holds at
          # the locks before this one alone. A link that comes
          # in learns the name from its node, in the
          # answer that says where the node keeps its
          # folders (`copies` of `Keeps` in src/wire.rs,
          # laid by `folders_said` of src/node/mod.rs;
          # `run_link` of src/main.rs, read in the lines
          # it changes), and its store holds it the same
          # way. A node
          # of a build before this one says no name
          # there, which the link reads as none, by the
          # comment over that field: so while a machine
          # moves to this lock, a link that comes in to
          # a node still running the lock before it is
          # told of no such machine, and refuses no far
          # end by the name until that node starts
          # again. No line of src at this lock says
          # `copies-named`, searched as text, so a file
          # of that name a node at 7b286a57 left is read
          # and taken away by nothing at this one. Where
          # the lock is taken back to 7b286a57, a link
          # of that lock reads such a file as it did,
          # and a node of that lock started without the
          # word takes it away as it starts, as said
          # there. `its_own_dial_alone` changes, read
          # whole: it asks the store, which has no read
          # to fail, so no far end is let in for a read
          # that failed; a store told no name refuses
          # none, as ever. The name a far end said as it
          # was refused is kept for the process and, as
          # the link ends refused, written with why as a
          # line of the machine's `refused-keys.jsonl`,
          # the one write this lock adds that holds such
          # a name (`refused_as`; `keep_refused` of
          # src/main.rs, the same line for line).
          # `copies_name`, `copies`,
          # `in_a_folder_of_its_own`, `kept_by_node`,
          # `held`, `dials`, `given` and `keeper_held`
          # are the same line for line. A join now tells
          # this machine's node which window it runs in
          # (`joined_on` of src/main.rs, read in the
          # lines it changes), said in the record over
          # `frame Start`. The lines of src outside its
          # test files that say `rests_links` or
          # `keeps_copies` are 83 again and those that
          # say `at_rest` 196, each the same by file and
          # text as at 7b286a57, and the two searches
          # and the four lines that say `dialled(` find
          # what they found. So what is said above of
          # rests and of who a link lends to stands at
          # this lock too, and of the name what is said
          # here, on the one premise, held by no check:
          # no file of core hands a node `--rests-links`
          # or `--ssh-keeps-copies`. At cef8b39f, the
          # lock core took after d5644838,
          # src/link/hands.rs, src/link/at_rest.rs,
          # src/node/rested.rs, src/link/dial.rs and
          # every file of src/lend and of src/store are
          # unchanged, and `dialled`, `keep_linked`,
          # `keep_up`, `rest_marked` and `linking` of
          # src/node/mod.rs are the same line for line.
          # src/link/mod.rs changes, read in each line
          # above its tests. Of its runs named above,
          # `run_paced` changes in two lines, which
          # take one answer more of `asked_of` and hand
          # it to what holds a start while the node is
          # away, said in the record over
          # `frame Start`; and `pinned` in one
          # condition: a far end refused for a hello
          # its way in doesn't reach is kept as a
          # refused link under the name its key is
          # pinned to, as it was, but not where that
          # name is the one this node is told the
          # machine that keeps copies says, under which
          # it keeps nothing. What asks that is
          # `says_its_name`, a run src/link/copies.rs
          # gains, read: a node told no such name
          # answers no to it of every name, so on a
          # machine core builds, told none on the
          # premise below, nothing here changes. By the
          # same run, what lifts a machine's stop as
          # its way in says anything else lifts none
          # under that name (`said_otherwise`), and
          # what reads a machine as stopped reads none
          # under it (`stood_aside`; both of
          # src/node/mod.rs, read in the lines they
          # change): by their comments its sessions
          # stay, and the log says that nothing is kept
          # or moved under the name.
          # `its_own_dial_alone` changes, read
          # whole: it refuses whom it refused, and as
          # it refuses hands the name said and why to
          # what its process set to keep refusals
          # (`keep_refusals_by`), where it kept the
          # name for the process's end; `refused_as` is
          # gone. A link's process sets that as it
          # starts (`refused_names_kept` of
          # src/main.rs, read with `refused_lately`):
          # the line of `refused-keys.jsonl` is written
          # as the far end is refused and not as the
          # process ends, says as `from` the machine
          # the key that let the link in proved, none
          # where no key did, and as `said` the name
          # said, and is kept once an hour at most for
          # a name and a key, as far as the last 64
          # kibibytes of the file show. That limit and
          # those two names are of this line alone:
          # `keep_refused`, which keeps a key refused
          # what it asked, writes the line it wrote,
          # now through a run of its own, and
          # `run_link` changes for the new line alone.
          # No file of core but this one says
          # `refused-keys`, searched as text. `held`,
          # `dials`, `given`, `keeper_held`, `copies`,
          # `in_a_folder_of_its_own` and `kept_by_node`
          # of src/main.rs and `lends_to`, `lend_here`,
          # `lend_beside` and `lent` of src/link/mod.rs
          # are the same line for line, and
          # `copies_name` with them, its file
          # unchanged. The lines of src outside its test
          # files that say `rests_links` or
          # `keeps_copies` are 88: the 83 of d5644838,
          # the same by file and text, and five more,
          # each inside the tests of src/main.rs or of
          # src/node/mod.rs. Those that say `at_rest`
          # are 196 again, the same by file and text,
          # and the two searches and the four lines
          # that say `dialled(` find what they found.
          # No line of src says `copies-named`. That
          # search finds the two start words and not
          # what turns on the name once a node is told
          # one: the lines outside the test files that
          # say `copies_named`, by which the store is
          # asked it, are thirteen, twelve in the
          # files and counts of d5644838 and the one
          # of `says_its_name`. So what is said above
          # of rests and of who a link lends to stands
          # at this lock too, and of the name what is
          # said at d5644838 as this record changes
          # it, on the same premise, held by no check: no
          # file of core hands a node `--rests-links`
          # or `--ssh-keeps-copies`, which the text
          # search of core finds in this file alone.
          # At 20a538cd, the lock core took after
          # cef8b39f, src/link/hands.rs,
          # src/link/at_rest.rs, src/node/rested.rs,
          # src/link/dial.rs and every file of src/lend
          # are unchanged, and `dialled`, `keep_linked`,
          # `keep_up`, `rest_marked` and `linking` of
          # src/node/mod.rs, `pinned`, `lends_to`,
          # `lend_here`, `lend_beside` and `lent` of
          # src/link/mod.rs and `held`, `dials` and
          # `given` of src/main.rs are the same line
          # for line. `dialled` of src/node/mod.rs has
          # one caller more, outside that file:
          # `ask_its_room` of src/node/asks_carry.rs,
          # new, read: the room a program's carry
          # names is dialled again where its link was
          # let rest, as any carry that names it does.
          # Three files of src/store change, read in
          # the lines they change: a store holds one
          # name more,
          # the one its node is told the machine that
          # keeps copies says where that machine dials
          # this node (`copies_dials_in`), held for its
          # process and written nowhere. A node says it
          # to its link's process among its folders
          # (`copies_in` of src/wire.rs). A node is told
          # it by a new word of its start line,
          # `--copies-link-in`. Read in the lines they
          # change, `keeper_held`, `copies`,
          # `open_node`, `run_link` and `kept_by_node`
          # of src/main.rs: a name no machine's record
          # is kept under is refused at the start, and
          # a node given `--ssh-keeps-copies` too goes
          # by that word alone and says so.
          # `copies_dialling_in`, which they call, was
          # not read. `in_a_folder_of_its_own` is gone.
          # In its place a join asks what answers at
          # its node's socket only where the system
          # says that end runs as this account
          # (`runs_as` and `judged`, read; its three
          # calls were not followed). So what is said
          # at 7b286a57 of the folder a join's socket
          # is in stands no more at this lock, and
          # whether that folder is judged anywhere was
          # not read.
          # `its_own_dial_alone` of src/link/copies.rs
          # is gone too, and `its_own_way_alone` stands
          # in its place, read whole with all that file
          # changes. It refuses whom the other refused,
          # in the words it did. Where the node is told
          # the machine dials it, a far end that says
          # that name letter for letter is let in only
          # by a link whose key's line says its machine
          # keeps copies, that key pinned to the name
          # (`keyed_to` of src/link/membership.rs,
          # new); the name is refused over every other
          # way, and any other name by such a key. Of a
          # machine let in so no record is kept
          # (`dials_in_as`): one an earlier link left
          # is taken away, what the far end says of its
          # machine is put nowhere (`keep_machine`,
          # read in the lines it changes), and the log
          # says so once a link. `greet` and
          # `run_paced` change for that; what else
          # `run_paced` changes is what an end newly
          # holds, said in the records of this lock
          # over the frames below. Each line
          # `run_paced` changes was read, and none
          # sets `lent` or `name_pinned`, which
          # `let_in` is handed as it was; `let_in`,
          # `told_keeps_copies` and
          # `earlier_record_taken_away` are the same
          # line for line.
          # `keep_refused` cuts what it writes of a
          # refusal to bounds and writes the lengths
          # it cut from. The lines of src outside its
          # test files that say `rests_links` or
          # `keeps_copies` are 94. Of the 88 of
          # cef8b39f, 86 are the same by file and text
          # and two change: one of src/link/carried.rs
          # keeps a name it let go (`reaching`), and
          # one of src/main.rs is given a name
          # (`named`). Those two as they read now,
          # four in lines read at this lock (one of
          # src/link/copies.rs, two of
          # src/link/mod.rs, one of src/main.rs) and
          # the names of two tests, one in
          # src/main.rs and one in src/wire.rs, are
          # the eight that come. Those that say
          # `at_rest` are 196 again, the same by file
          # and text; the two searches of `booked`
          # find what they found; and the four lines
          # of src/node/mod.rs above its tests that
          # say `dialled(` are the same. No line of src
          # says `copies-named`, and those outside the
          # test files that say `copies_named` are
          # fourteen: the thirteen of cef8b39f by file
          # and count, and one in the comment over
          # `copies_dials_in`. So what is said above
          # of rests and of who a link lends to stands
          # at this lock too. Of the name it stands
          # for a node given `--ssh-keeps-copies`, so
          # far as `greet` shows, which asks
          # `told_keeps_copies` there as it did; one
          # given `--copies-link-in` lets the name in
          # as this paragraph says, and what a machine
          # let in so may then ask was not read. Both
          # rest on a
          # premise no check holds: no file of core
          # hands a node `--rests-links`,
          # `--ssh-keeps-copies` or `--copies-link-in`,
          # which the text search of core finds in
          # this file alone.
          # At 346ed52c, the lock core took after
          # 20a538cd, src/link/hands.rs,
          # src/link/at_rest.rs, src/node/rested.rs and
          # every file of src/store are unchanged, and
          # `dialled`, `keep_linked`, `keep_up`,
          # `rest_marked` and `linking` of
          # src/node/mod.rs, `pinned`, `lends_to`,
          # `lend_here`, `lend_beside`, `lent`,
          # `let_in`, `told_keeps_copies`,
          # `earlier_record_taken_away` and `greet` of
          # src/link/mod.rs and `held`, `given`,
          # `copies`, `open_node`, `kept_by_node` and
          # `keep_refused` of src/main.rs are the same
          # line for line. Two files of src/lend
          # change above their tests,
          # src/lend/lender/mod.rs and
          # src/lend/lender/spend.rs, read in the lines
          # they change: what a model's request may
          # cost is bounded and charged in more ways,
          # and no line is of who is lent to.
          # src/link/dial.rs changes, read in the lines
          # it changes: a way carries the name its file
          # of SSH links gives the machine a line of it
          # reaches (`lined`), and `dials` of
          # src/main.rs hands none. `run_paced`
          # changes, each line read. A far end its
          # line's file names as it said is held to
          # that name before its hello
          # (`named_by_its_line`, read; `Awaited` of
          # src/link/reached.rs, by which such a name
          # waits for a way kept to bear it out, was
          # not read). The text search of core finds
          # `--ssh-file` in this file alone, and a
          # node given none reads no such file:
          # `discovery` of src/main.rs hands one to be
          # read only where the word is given, and
          # src/link/discovery.rs reads a line as an
          # SSH link only of a file handed so
          # (`Reading::Ssh`), a line of a `--vias-file`
          # being a program's (`Reading::Programs`);
          # read in those lines. The three places that
          # make `Dialled::Named` (`named_by_its_line`,
          # `run_paced` where a name that waited holds,
          # and `bear_out`) each make it of a dial
          # that was `Dialled::Line` alone, which by
          # its comment is a line of that file, read;
          # the lines that take
          # `Dialled` apart without saying `Named`
          # were not searched. The other lines `run_paced`
          # changes are of the machine that keeps
          # copies where it dials this node: its
          # hello's word that its way in releases this
          # machine is taken as unsaid (`made_nobody`),
          # the sessions an earlier link kept here as
          # its are let go (`sessions_left_let_go`), and
          # its end carries no quest. None sets `lent`
          # or `name_pinned`.
          # src/link/copies.rs was read whole.
          # `its_own_way_alone` refuses the name to a
          # key pinned to no name too. At 20a538cd it
          # let such a key in, read again in that
          # lock's own lines (`another` was nothing for
          # it and the run answered yes), so what is
          # said above of that lock, that the key was
          # pinned to the name, said more than its
          # code held; at this lock the code holds it.
          # `crosses` is asked by the end and by the
          # way a frame goes. At the end that machine
          # dialled, what is said of a quest as the
          # other end has it (`Share`) crosses neither
          # way; this end's ask of a quest's open view
          # (`Hypha`) and that machine's answer to it
          # (`Started`) cross; its hello and what it
          # says of its machine cross as before; and
          # every other frame it says is let go
          # unanswered and counted (`Untaken`). So of
          # what a machine let in so says, unread at
          # the lock before, `crosses` takes no ask.
          # That rests on `crosses` being asked of
          # each frame heard, which the comment over
          # `copies` of src/link/mod.rs says; the doors
          # that hear a frame there were not each
          # followed. `keep_machine` asks
          # that one run for either end and puts
          # nothing of such a machine, as before.
          # Read in the lines they change, of
          # src/main.rs: `keeper_held` says more in one
          # line of its words, `judged` keeps the cause
          # beside what was said, and `run_link` serves
          # one kind of key more, one whose line names
          # the machine that passed its way on
          # (`PassedOnBy` of src/link/membership.rs,
          # read), as a key pinned from a way.
          # The lines of src outside its test files
          # that say `rests_links` or `keeps_copies`
          # are 90. Of the 94 of 20a538cd, 88 are the
          # same by file and text and six go, each of
          # src/link/mod.rs and each an ask of
          # `keeps_copies` of `Homed`; two come there,
          # in the comment over `copies` and its one
          # line. Those that say `at_rest` are 199: the
          # 196 of 20a538cd, the same by file and text,
          # and three read at this lock. Two are of
          # src/link/starts.rs, where an ask of a
          # room's stops or starts says it is asked,
          # so no way takes a rest of it until it is
          # answered; one is of
          # src/node/ended/confirmed.rs, by which a
          # machine whose link rests counts as one an
          # ask reaches. The four lines of
          # src/node/mod.rs above its tests that say
          # `dialled(` are the same by text. No line of
          # src says `copies-named`, and those outside
          # the test files that say `copies_named` are
          # the fourteen of 20a538cd by text. The
          # searches of `booked` were not made again.
          # So what is said above of rests and of who a
          # link lends to stands at this lock too, and
          # of the name as this paragraph says it, on
          # the same premise, held by no check: the
          # text search
          # of core finds `--rests-links`,
          # `--ssh-keeps-copies` and `--copies-link-in`
          # in this file alone.
          # What
          # else is held is which calls hand the
          # word as true unasked: the test's answer below and the
          # two read after it, each from the last line of the
          # comment over it.
          linked = lockedLines "link/mod.rs";
          # The files the lock at 868c1bfc moved the link's code to out
          # of src/link/mod.rs, in the order they are read in, none of
          # which holds a test or a line of conditional compiling,
          # which is counted below: what one node asks another, what a
          # link sends and how a way crosses. Where this check says
          # of a line that it reads src/link/mod.rs, it now reads that
          # file and these as one, in this order: a run that moves
          # between them is read as it was, the lines of a list are
          # held in the order of these files, and which file a line
          # stands in is held for `Places` alone. A file more under
          # src/link is read for the words the stray scans name and
          # for no other.
          movedOut = [
            "asks.rs"
            "asks/asked_back.rs"
            "asks/asking.rs"
            "asks/builds.rs"
            "asks/carries.rs"
            "asks/ends.rs"
            "asks/lends.rs"
            "asks/quests.rs"
            "asks/running.rs"
            "asks/senses.rs"
            "asks/starting.rs"
            "asks/talks.rs"
            "sending.rs"
            "sending/handover.rs"
            "sending/share.rs"
            "ways/crossing.rs"
          ]
          # And those the lock at 9239eae0 moved 3,977 more of its
          # lines to: what a link's end sends and takes of the other
          # machine, and what it keeps and tells of the sessions on
          # the two.
          ++ [
            "messages.rs"
            "messages/sent.rs"
            "messages/sent/catching_up.rs"
            "messages/sent/have.rs"
            "messages/sent/held_back.rs"
            "messages/sent/owed.rs"
            "messages/sent/paths.rs"
            "messages/sent/read_back.rs"
            "messages/sent/theirs.rs"
            "messages/sent/whole.rs"
            "presence.rs"
            "presence/heard.rs"
            "presence/heard/elsewhere.rs"
            "presence/heard/ended.rs"
            "presence/heard/few.rs"
            "presence/heard/kept.rs"
            "presence/heard/left.rs"
            "presence/heard/moving.rs"
            "presence/heard/names.rs"
            "presence/heard/refusals.rs"
            "presence/heard/unkept.rs"
          ];
          movedLines = lib.concatMap (file: lockedLines "link/${file}") movedOut;
          # src/link/mod.rs whole, tests and all, with those files.
          linkAll = linked ++ movedLines;
          # src/link/mod.rs above its tests, with those files.
          linkCode = reading (linkShipped "mod.rs" linked) ++ movedLines;
          # Each `.rs` file under src/link but mod.rs and those files.
          linkOthers = lib.filter (
            held: !lib.elem held.file (map (file: "src/link/${file}") ([ "mod.rs" ] ++ movedOut))
          ) linkFiles;
          handsCode = reading (linkShipped "hands.rs" (lockedLines "link/hands.rs"));
          # A scan of the link's files, whose failure says none is the
          # lender's.
          ofLink =
            scan: if scan ? failed then { failed = lib.removePrefix "lender's " scan.failed; } else scan;
          linkRuns =
            wanted:
            reading (
              ofLink (runScan "src/link/mod.rs above its tests with what moved out of it" linkCode wanted)
            );
          # As linkRuns, of FILE of src/share, read with its tests:
          # a run is found by its first line, wherever that stands.
          shareRuns =
            file: wanted: reading (ofLink (runScan "src/share/${file}" (lockedLines "share/${file}") wanted));
          # Each `.rs` file under src/link, by its name from the
          # repository's top, with its lines.
          linkFiles =
            let
              folder = "${self.lib.mycelium}/src/link";
            in
            map (file: {
              file = "src/link${lib.removePrefix folder file}";
              lines = lib.splitString "\n" (builtins.readFile file);
            }) (lib.filter (lib.hasSuffix ".rs") (map toString (lib.filesystem.listFilesRecursive folder)));
          toldBooked = [
            "    let name_booked = booked.is_some() && pinned_ahead == booked;"
            "        name_booked,"
            "        lender: lends_to(starting.as_ref(), lent || releases, name_booked),"
            "            booked: name_booked,"
            "    let _handing = handing_through(&end.lender, &end.said).map(|(lender, name_booked)| {"
            "            (end.other.clone(), name_booked),"
            "        Lending::By(lender, name_booked) if said.hands => Some((lender, *name_booked)),"
            "    name_booked: bool,"
            "        Some(lender) => Lending::By(lender, name_booked),"
            "            Lending::By(lender, name_booked) => Ok((lender.clone(), *name_booked)),"
            "        let (lender, name_booked) = match lender {"
            "        let answers = lender::answer_named(&lender, (&self.other, name_booked), lend);"
            "/// whether a make of this node's booked that name (`name_booked`),"
            "/// by it. `name_booked` itself, which a lend follows, is left as it"
            "    name_booked: bool,"
            "    if name_booked || dialled == Dialled::Placed {"
          ];
          lends = [
            "pub(super) fn allowed("
            "    lender: &Lender,"
            "    (machine, booked): (&str, bool),"
            "    lend: &Lend,"
            "    used: &mut Used,"
            ") -> Result<(Asking, Budget, Limits), Refusal> {"
            "    let mut written = lender.written()?;"
            "    if let Some(why) = lender.cut_off_why(machine) {"
            "        return Err(refused(403, why));"
            "    }"
            "    let vm = match written.names(machine) {"
            "        Named::By(vm) => vm,"
            "        Named::ByNone => return Err(refused(403, format!(\"{LENDS_NOTHING_TO}{machine}\"))),"
            "        Named::BySeveral(doubled) => return Err(refused(403, doubled.why(machine))),"
            "    };"
            "    if !booked && matches!(vm.whom, Whom::Name(_)) {"
            "        return Err(refused(403, name_only_said(machine)));"
            "    }"
          ];
          looksPlain = [
            "    #[cfg(test)]"
            "    #[must_use]"
            "    pub fn looks_at(&self, machine: &str) -> Looked {"
            "        self.looks_at_named(machine, true)"
            "    }"
          ];
          # The answer that takes its asker to be the machine its name
          # says, a test's alone since the 519th: read from the last
          # line of the comment over it, which no other line is.
          answersPlain = [
            "/// [`answer_named`], saying whether a make booked the name."
            "#[cfg(test)]"
            "#[must_use]"
            "pub fn answer(lender: &Arc<Lender>, machine: &str, lend: Lend) -> mpsc::Receiver<Lent> {"
            "    answering(lender, machine, lend, (false, None, true))"
            "}"
          ];
          # The answer to a room beside and the one to this machine's
          # own sessions, which hand the word as true and say it
          # nowhere: each read whole from the last line of the
          # comment over it, as the one above, so a third that does
          # is a call more than the lines counted below.
          answersBeside = [
            "/// one part in [`super::BESIDE_PART`] of what it may make or spend."
            "#[must_use]"
            "pub fn answer_beside("
            "    lender: &Arc<Lender>,"
            "    machine: &str,"
            "    sibling: &str,"
            "    lend: Lend,"
            ") -> mpsc::Receiver<Lent> {"
            "    answering("
            "        lender,"
            "        machine,"
            "        lend,"
            "        (false, Some(sibling.to_owned()), true),"
            "    )"
            "}"
          ];
          answersHanded = [
            "/// among them, is said and stands."
            "#[must_use]"
            "pub fn answer_handed(lender: &Arc<Lender>, machine: &str, lend: Lend) -> mpsc::Receiver<Lent> {"
            "    answering(lender, machine, lend, (true, None, true))"
            "}"
          ];
          hands = [
            "    /// it holds it until the key itself is changed."
            "    #[must_use]"
            "    pub fn looks_at_named(&self, machine: &str, booked: bool) -> Looked {"
            "        let Source::File(file, declarers) = &self.source else {"
            "            return Looked::unfed(Ok(ToHand::Nothing(None)));"
            "        };"
            "        if let Some(why) = self.cut_off_why(machine) {"
            "            return Looked::unfed(Ok(ToHand::Nothing(Some(why))));"
            "        }"
            "        let (raw, written) = match lend_of(file, declarers) {"
            "            Ok(read) => read,"
            "            Err(why) => return Looked::unfed(Err(Unhanded::Unread(why))),"
            "        };"
            "        // A lend that reads and names no lend for the machine hands it"
            "        // nothing; one where more than one names it whole, or says the"
            "        // longest prefix that starts its name, can't say which is its"
            "        // own, so it says why."
            "        match written.names(machine) {"
            "            Named::ByNone => Looked::unfed(Ok(ToHand::Nothing(Some(format!("
            "                \"{LENDS_NOTHING_TO}{machine}\""
            "            ))))),"
            "            Named::BySeveral(doubled) => Looked::unfed(Err(Unhanded::Unread(doubled.why(machine)))),"
            "            Named::By(vm) if !booked && matches!(vm.whom, Whom::Name(_)) => {"
            "                Looked::unfed(Ok(ToHand::Nothing(Some(name_only_said(machine)))))"
            "            }"
            "            Named::By(vm) => Looked {"
            "                found: self.hands_of(machine, vm, &written, &raw),"
            "                fed: self.feeds.is_some(),"
            "            },"
            "        }"
          ];
          # The lender reads each lend as VmSaid, the struct the scan
          # reads, its prefix and name as Stated, and its Written, which
          # serde doesn't read, holds the Vm made of each, the one this
          # file says and no other. Its main file and its look at a hand
          # each name the function that chooses in one line, and read
          # Written's lends in none; the look reads the file's JSON in its
          # one line, for a budget, and neither says the JSON's key for
          # the lends but the look, once, where it writes a hand. The
          # function's own file names it once, where it stands, reads the
          # lends in five lines, each in a run read here, and holds one
          # impl of each and one other thing serde reads, which holds
          # nothing and is read whole, each line that names it in a run
          # read here or in unfolds; the file says Visitor in two lines,
          # where it takes the trait and where SaidOnce's impl of it
          # begins, each read, so it holds no visitor but that one. The
          # lender's other files are counted, not read: none names the
          # function and health.rs reads the lends in one line. The rule
          # lend.nix's words and home.nix's assertion say is the one
          # these lines hold. Each clause says what it missed.
          says =
            runsIn mainFile lines [ "use named::Whom;" ]
            && runsIn "written.rs" writing [ "use super::named::Vm;" ]
            && reading (countScan "written.rs" writing "Vm" 2)
            && runsIn mainFile lines [ "use super::named::{Named, Whom};" ]
            && runsIn "written.rs" writing [
              "/// prefix or a name ([`Written::of`])."
              "#[derive(Debug)]"
              "pub(super) struct Written {"
              "    /// The machines lent to."
              "    pub(super) vms: Vec<Vm>,"
            ]
            && runsIn "named.rs" saying stated
            && runsIn "named.rs" saying asked
            && runsIn "named.rs" saying handedOf
            && runsIn "named.rs" saying doubles
            && runsIn "named.rs" saying twices
            && runsIn "named.rs" saying onces
            && runsIn "named.rs" saying [ "use serde::de::{MapAccess, SeqAccess, Visitor};" ]
            && runsIn "named.rs" saying converts
            && runsIn "named.rs" saying chooses
            && runsIn mainFile lines lends
            && runsIn mainFile lines answersPlain
            && runsIn mainFile lines answersBeside
            && runsIn mainFile lines answersHanded
            && runsIn "looked.rs" looking [ "use super::named::{Named, Vm, Whom};" ]
            && runsIn "looked.rs" looking looksPlain
            && runsIn "looked.rs" looking hands
            && runsIn "looked.rs" looking budgeted
            && runsIn "looked.rs" looking handing
            && reading (countScan mainFile lines "names(" 1)
            && reading (countScan mainFile lines ".vms" 0)
            && reading (countScan "looked.rs" looking "names(" 1)
            && reading (countScan "looked.rs" looking ".vms" 0)
            && reading (countScan mainFile lines "raw[" 0)
            && reading (countScan mainFile lines "vms" 1)
            && reading (countScan "looked.rs" looking "raw[" 1)
            && reading (countScan "looked.rs" looking "vms" 1)
            && reading (countScan mainFile lines "Written::of(" 1)
            && reading (countScan "named.rs" saying "names(" 1)
            && reading (countScan "named.rs" saying ".vms" 5)
            && reading (countScan "named.rs" saying "raw[" 0)
            && reading (countScan "named.rs" saying "vms" 9)
            && reading (countScan "named.rs" saying "Deserialize" 7)
            && reading (countScan "named.rs" saying "SaidOnce" 4)
            && reading (countScan "named.rs" saying "said_twice" 2)
            && reading (countScan mainFile lines "said_twice" 0)
            && reading (countScan "looked.rs" looking "said_twice" 0)
            && reading (countScan "named.rs" saying "Visitor" 2)
            && reading (countScan "named.rs" saying "fn held(" 2)
            && reading (countScan "named.rs" saying "impl Written {" 1)
            && reading (countScan "named.rs" saying "impl Vm {" 1)
            # A lend's prefix or name is read by each in one line, in a
            # run read here, which asks only whether the lend names the
            # machine whole; each names the type there and in the line
            # that takes it, a run read here too. The main file's line
            # that takes it stayed where the read left it for a file of
            # its own at 376b1744, which takes it by a line more, read
            # above.
            && reading (countScan mainFile lines "whom" 1)
            && reading (countScan mainFile lines "Whom" 3)
            && reading (countScan "looked.rs" looking "whom" 1)
            && reading (countScan "looked.rs" looking "Whom" 2)
            # Whether a make booked the name is asked by each in one line,
            # the refusal's, in a run read here. Every line that says
            # the word, in letters small or capital, is read. A line
            # of code is, whole, one of the lines here, each as many
            # times as it is given: the one that asks it, those that
            # take it, with the machine or with what a room beside
            # said, those that hand on what was taken, and the
            # refusal's own words. So a line that asks it, sets it or
            # takes it by this name any other way fails here, though
            # it hold one of these lines within it. A comment says it
            # once, naming it or in one of the three that say it
            # plainly. A line that took the value under another name
            # would say the word nowhere and be read by none of
            # this; each line that takes it by this name is counted.
            # Neither file opens a block comment: the two lines of
            # the first that hold one's opening are read whole, a
            # path's ending in each, so a comment is a line `//`
            # opens. The file that names a machine's lend says the
            # word not at all. The word was `proved` before the 519th,
            # and is read still: the main file says it in one comment,
            # of a room beside, and no line of code of the three does.
            && reading (
              oneWayScan mainFile lines "booked"
                {
                  "`booked`" = 5;
                  "where no make booked its name" = 1;
                  "saying whether a make booked the name" = 1;
                  "make booked: a prefix beside it" = 1;
                }
                {
                  "    if !booked && matches!(vm.whom, Whom::Name(_)) {" = 1;
                  "    (machine, booked): (&str, bool)," = 3;
                  "    (unsaid_elsewhere, beside, booked): (bool, Option<String>, bool)," = 2;
                  "        Some(_) => lent(lender, (machine, booked), lend, sending, &mut used).await," = 1;
                  "    let (asking, budget, limits) = match allowed(lender, (machine, booked), &lend, used) {" = 1;
                  "            (unsaid_elsewhere, beside, booked)," = 1;
                  "    answering(lender, machine, lend, (false, None, booked))" = 1;
                  "         that name: no make of this machine's booked it for the way its link came by\"" = 1;
                }
            )
            && reading (
              oneWayScan mainFile lines "proved" { "asked over a link that proved that room" = 1; } { }
            )
            # Each function that takes the word, and each that hands
            # it on as true unasked, is named before a `(` in as many
            # lines as counted, its own first and each call of it, in
            # each of the lender's twenty files: so a call more, from
            # any of them, handing a word of its own where these
            # hand `booked`, fails here though it says the word
            # nowhere. Three calls hand it as true and say it
            # nowhere, those of the functions whose asker is taken
            # to be the machine its name says: a test's answer, the
            # answer to a room beside and the one to this machine's
            # own sessions. The look's one such call is a test's
            # too. The five whose name is no plain word are counted
            # by the name alone as well, so one taken as a value and
            # called under another name is a line more; such a use
            # of `carry`, `lent`, `allowed` or `looks_at`, plain
            # words other code says, is not read here, nor is a
            # second call in a line that holds one. Each count is
            # of lines of code, comments apart: so a comment's
            # words, come or gone, neither fail this nor pay for a
            # call more. Who calls the four made `pub` from outside
            # the lender's folder is not counted here; the three
            # that take the word within it, `answering`, `carry`
            # and `lent`, are read by their first lines whole, as
            # `allowed` is. `answering` is open to its own file
            # alone; `carry`, `lent` and `allowed`, since 376b1744
            # each in a file its tests or its caller stand apart
            # from, are open to the lender's module and no further
            # (`pub(super)`). So no file outside the folder calls
            # one: the main file itself says `pub(super)` nowhere,
            # where the word would open a function to all of
            # src/lend, so each of the three stands in a file
            # under it.
            && reading (countScan "mod.rs alone" mainAlone "pub(super)" 0)
            && lib.all (
              at:
              reading (codeScan mainFile lines at.name (at.main or 0))
              && reading (codeScan "looked.rs" looking at.name (at.look or 0))
              && reading (codeScan "named.rs" saying at.name 0)
            ) takers
            && runsIn mainFile lines [ "fn answering(" ]
            && runsIn mainFile lines [ "pub(super) async fn carry(" ]
            && runsIn mainFile lines [ "pub(super) async fn lent(" ]
            # The word a link tells the lender, in the two files of
            # src/link that tell it: said in these lines and no
            # other, each whole.
            && reading (saysScan "src/link/mod.rs with what moved out of it" linkAll "name_booked" toldBooked)
            # The ask for a session's entries, whose frame the lock at
            # 71f90dc9 brought. src/link says the frame, comments
            # apart, in these eight lines and no other: six of
            # src/link/mod.rs and one each of src/link/copies.rs and
            # src/link/tally.rs, each whole. Seven take a frame heard
            # or pass it by. The last of src/link/mod.rs's makes one,
            # in `ask_followed`, since the lock at 5e529f18: an end
            # of this lock sends the ask, and what the far node then
            # opens is in the record over `frame Entries`. A second
            # line that makes one fails here, to be read before it
            # is added. Not held: a
            # line of src outside src/link that made the frame, and
            # one that made it under another spelling, an arm named
            # by `Self` or brought in by a `use` of the frame's arms,
            # of which 71f90dc9 has none in src.
            && reading (
              codeSays "src/link/mod.rs with what moved out of it" linkAll "Frame::Entries" [
                "        | Frame::Entries { .. }"
                "        | Frame::Entries { .. }"
                "            | Frame::Entries { .. }"
                "            Frame::Entries { ask, asked } => self.entries_here(ask, asked),"
                "            Frame::Entries { ask, .. } => Some(self.entries_refused(*ask)),"
                "                let asks = Frame::Entries {"
              ]
            )
            && reading (
              codeSays "src/link/copies.rs" (lockedLines "link/copies.rs") "Frame::Entries" [
                "        | Frame::Entries { .. }"
              ]
            )
            && reading (
              codeSays "src/link/tally.rs" (lockedLines "link/tally.rs") "Frame::Entries" [
                "        Frame::Entries { .. } => \"Entries\","
              ]
            )
            && reading (
              strayScan "which this check reads in src/link/mod.rs, what moved out of it and two files more alone"
                (lib.filter (
                  held:
                  !lib.elem held.file [
                    "src/link/copies.rs"
                    "src/link/tally.rs"
                  ]
                ) linkOthers)
                [ (lineHolding "Frame::Entries") ]
            )
            # What carries the word, above each file's tests: a line
            # that hands it as true and never says its name is a
            # line of these changed, or one more.
            && linkRuns [
              "pub(in crate::link) fn lends_to("
              "    starting: Option<&Starting>,"
              "    borrows: bool,"
              "    name_booked: bool,"
              ") -> Lending {"
              "    let lender = starting"
              "        .and_then(|starting| starting.lender.clone())"
              "        .filter(|lender| !lender.lends_a_hand());"
              "    match lender {"
              "        _ if !borrows => Lending::NotToIt,"
              "        Some(lender) => Lending::By(lender, name_booked),"
              "        None => Lending::Nothing,"
              "    }"
              "}"
            ]
            && linkRuns [
              "pub(in crate::link) fn handing_through<'a>("
              "    lending: &'a Lending,"
              "    said: &Hello,"
              ") -> Option<(&'a Arc<Lender>, bool)> {"
              "    match lending {"
              "        Lending::By(lender, name_booked) if said.hands => Some((lender, *name_booked)),"
              "        _ => None,"
              "    }"
              "}"
            ]
            && linkRuns [
              "    let _handing = handing_through(&end.lender, &end.said).map(|(lender, name_booked)| {"
              "        hands::Handing::start("
              "            Arc::clone(lender),"
              "            (end.other.clone(), name_booked),"
            ]
            && linkRuns [
              "    pub(in crate::link) fn lend_here(&mut self, ask: u64, lend: Lend) {"
              "        let lender = match &self.lender {"
              "            Lending::By(lender, name_booked) => Ok((lender.clone(), *name_booked)),"
              "            _ if self.hears_a_proven_sibling() => return self.lend_beside(ask, lend),"
              "            Lending::Nothing => Err(format!(\"{} lends nothing\", self.here)),"
              "            Lending::NotToIt => Err(self.unproved_beside(format!("
              "                \"{} lends only to its workers and the machines it made, and {} is neither\","
              "                self.here, self.other"
              "            ))),"
              "        };"
              "        let (lender, name_booked) = match lender {"
              "            Ok(lender) => lender,"
              "            Err(why) => {"
            ]
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "By(" [
                "    By(Arc<Lender>, bool),"
                "        Lending::By(lender, name_booked) if said.hands => Some((lender, *name_booked)),"
                "        Some(lender) => Lending::By(lender, name_booked),"
                "            Lending::By(lender, name_booked) => Ok((lender.clone(), *name_booked)),"
              ]
            )
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "Handing::start" [
                "        hands::Handing::start("
              ]
            )
            # Each name the word passes through, wherever those files
            # say it: its first line, its one call and, for the two
            # the main file calls, the line that brings them to it.
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "lends_to" [
                "use asks::lends::{Lending, hand_of, handing_through, lends_to};"
                "        lender: lends_to(starting.as_ref(), lent || releases, name_booked),"
                "pub(in crate::link) fn lends_to("
              ]
            )
            # What sets the word that call hands, and the word it
            # is set by: each the one line that says it, and every
            # other `let lent` of the file, which holds an answer
            # lent and not the word.
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "(worker, lent)" [
                "    let (worker, lent) = (worker || keeper, worker && !keeper);"
              ]
            )
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "let keeper" [
                "    let keeper = keeps_copies.is_some();"
              ]
            )
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "let lent" [
                "        let lent = tokio::select! {"
                "        let lent = lent.unwrap_or_else(|| Lent::Refused {"
              ]
            )
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "handing_through" [
                "use asks::lends::{Lending, hand_of, handing_through, lends_to};"
                "    let _handing = handing_through(&end.lender, &end.said).map(|(lender, name_booked)| {"
                "pub(in crate::link) fn handing_through<'a>("
              ]
            )
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "lend_beside" [
                "            _ if self.hears_a_proven_sibling() => return self.lend_beside(ask, lend),"
                "    fn lend_beside(&mut self, ask: u64, lend: Lend) {"
              ]
            )
            # What the refusing arm's words go through from the 1462nd
            # on, 94bf59d5. These lines hold that it takes `&self`;
            # that its body is the five lines after its first, which
            # give back `why` or what `unproved` makes of it; that
            # `unproved`, defined once, is the six lines read here,
            # which give back `why` or `why` with the words
            # `waits_on_a_way` answers after it; that
            # `waits_on_a_way`, defined once, is the 21 lines read
            # here, which take `&self`, set nothing, and answer words
            # only of an end nothing proved that this node dialled by
            # a ways line's place alone: this machine's name, the
            # name it holds for the other end, and what would prove
            # it; that each call of `unproved_beside` stands inside
            # an `Err`, by its own line; and that no other file of
            # src/link names it. So the words go back inside a
            # refusal, and these three runs change nothing of the
            # end, by their lines read whole; what the far end makes
            # of the words was not read. A lock that gives it another
            # caller or another body fails here and is read again.
            # Read at that lock besides, and held by the lines this
            # check lists only where they are among them:
            # `lend_beside` and the first 33 lines of `pinned` are
            # the same line for line as at 11769b2e;
            # src/link/dial.rs, src/link/hands.rs and src/lend are
            # unchanged; the body of `hears_a_proven_sibling` is the
            # same; and `proved` is narrower, an end dialled by a
            # line proving only where `by_a_ways_line` is `No`. What
            # else of the 109 files of src that change bears on a
            # lend was not read.
            # At 5e529f18 and at 725f8558, locks core took later,
            # src/link/dial.rs changes, and this check's comment
            # asks that what `booked` and `pinned_ahead` hold be
            # read again at such a lock. No record said so at
            # 5e529f18. Read at 725f8558, each line of both
            # changes: at 5e529f18 a program's hello is bounded by
            # whether its way was heard over in this run (`heard`
            # of `Program`, set as its program's output brings
            # anything) where it was by whether the way held a
            # name; at 725f8558 the two bounds and the reader that
            # sets `heard` are named anew. The lines of that
            # file's dial that fill `booked` from the way's own
            # and pin it before any hello change in neither. At
            # each of the two, against the lock before it,
            # `pinned` and `lend_beside` of src/link/mod.rs,
            # `dials`, `held` and `given` of src/main.rs and
            # `carried` and `names` of src/link/dial.rs are the
            # same line for line, and src/link/hands.rs and
            # src/lend are unchanged. So what was read at
            # a305ba31 stands at both by that reading, held by no
            # line more than it was.
            # At 590427ac, the lock core took after 725f8558,
            # src/link/dial.rs, src/link/hands.rs and src/lend
            # are unchanged, and `pinned` and `lend_beside` of
            # src/link/mod.rs and `dials`, `held` and `given` of
            # src/main.rs are the same line for line. So what was
            # read at a305ba31 stands there too by that reading,
            # held by no line more than it was. Whether another
            # of the 65 files of src the lock changes fills
            # `booked` or pins a way was not read.
            # At c730195c, the lock core took after 590427ac,
            # src/link/dial.rs changes, 17 lines in and 7 out,
            # each read: a refusal's example and a comment name
            # another made-up program, and the rest is tests. No
            # line that fills `booked` or pins it is among them.
            # src/link/hands.rs and src/lend are unchanged, and
            # `pinned` and `lend_beside` of src/link/mod.rs and
            # `dials`, `held` and `given` of src/main.rs are the
            # same line for line. So what was read at a305ba31
            # stands there too by that reading, held by no line
            # more than it was. Whether another of the 45 files
            # of src the lock changes fills `booked` or pins a
            # way was not read.
            # At 868c1bfc, the lock core took after c730195c,
            # no line of src/link/dial.rs, src/link/hands.rs or
            # src/lend differs. `pinned` still stands in
            # src/link/mod.rs and `dials`, `held` and `given`
            # in src/main.rs, each compared whole and found as
            # it was. `lend_beside` left src/link/mod.rs for
            # src/link/asks/lends.rs with the link's other
            # asks; its fourteen lines there are the fourteen
            # it had. On that comparison the reading made at
            # a305ba31 is taken to stand at this lock, and on
            # no held line more. Of the 69 files of src this
            # lock changes, none was read for a line that
            # fills `booked` or pins a way but as said here.
            # At 376b1744, six mains past 868c1bfc, core's next
            # lock: src/link/dial.rs and src/link/hands.rs are
            # the same bytes at both, and `pinned` of
            # src/link/mod.rs, `dials`, the two `held` and the
            # two `given` of src/main.rs and `lend_beside` of
            # src/link/asks/lends.rs the same lines, each
            # function set beside itself. src/lend is not as it
            # was: the lender's main file loses 1,563 lines and
            # gains 23, and seven files new beside it hold
            # 1,652 ("take a lend's answering out", 4e38c2d1),
            # which this check now reads joined to that file;
            # what the move did to a line is held where a hold
            # names the line and not otherwise. src/link/mod.rs
            # gains 29 lines and loses 12, read: which
            # addresses a presence is judged by, and tests of
            # that; none of them says `booked` or `pin`. The
            # others of the 32 files of src this lock changes
            # were not read for what fills `booked` or pins a
            # way.
            # At 9239eae0, 51 mains past 376b1744, core's next
            # lock: src/link/dial.rs, src/link/hands.rs and
            # src/link/asks/lends.rs are the same bytes at both,
            # and `pinned` of src/link/mod.rs and `dials`, the
            # two `held` and the two `given` of src/main.rs the
            # same lines, each function set beside itself by a
            # script. So of what the reading at a305ba31
            # names, those files and functions are as they
            # were, and src/lend, which it names too, is
            # not: that reading is taken to stand here for
            # the first alone. src/lend changes in
            # 19 files, 1,377 lines in and 1,121 out: the
            # lender's methods left its main file for handed.rs,
            # held.rs and past.rs ("move a lender's methods by
            # subject", 17e1b8fdc, the 1640th main), which this
            # check now reads joined to that file; what the move
            # did to a line is held where a hold names the line
            # and not otherwise. src/link/mod.rs loses 3,977
            # lines and gains 70, its code gone to 21 files
            # beside it, which this check now reads joined to
            # it (`movedOut`). Of the 41,313 lines of src the two locks
            # differ in, 126 say `booked` and 57 a word that
            # opens `pin`, lines moved among them, and none of
            # those was read: whether one of the 182 files of
            # src this lock changes fills `booked` or pins a way
            # otherwise is not known here.
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "unproved_beside" [
                "    fn unproved_beside(&self, why: String) -> String {"
                "            (false, _) => Err(self.unproved_beside(format!("
                "            Lending::NotToIt => Err(self.unproved_beside(format!("
                "            return Err(self.unproved_beside(format!("
                "            Err(Unlet::from(self.unproved_beside(format!("
              ]
            )
            && linkRuns [
              "    fn unproved_beside(&self, why: String) -> String {"
              "        if self.worker || !self.homed.keeps_few() {"
              "            return why;"
              "        }"
              "        self.unproved(why)"
              "    }"
            ]
            && linkRuns [
              "    fn unproved(&self, why: String) -> String {"
              "        let Some(waits) = self.waits_on_a_way() else {"
              "            return why;"
              "        };"
              "        format!(\"{why}: {waits}\")"
              "    }"
            ]
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "fn unproved(" [
                "    fn unproved(&self, why: String) -> String {"
              ]
            )
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "fn waits_on_a_way" [
                "    fn waits_on_a_way(&self) -> Option<String> {"
              ]
            )
            && linkRuns [
              "    fn waits_on_a_way(&self) -> Option<String> {"
              "        let unproved = !self.proven"
              "            && self.dialled == Dialled::Line"
              "            && matches!(self.by_a_ways_line, ByAWaysLine::Alone(_));"
              "        let (here, other) = (&self.here, &self.other);"
              "        let waits = if self.awaited.is_some() {"
              "            format!(\"until that file names it {other} and a way {here} keeps bears that name out\")"
              "        } else {"
              "            format!("
              "                \"while it stands, since it opened with no name for that line that a way \\"
              "                 {here} keeps could bear out\""
              "            )"
              "        };"
              "        unproved.then(|| {"
              "            format!("
              "                \"{here} dialled {other} by a line of the file written from the ways it \\"
              "                 holds, whose place alone proves nothing: over this link nothing proves it \\"
              "                 {waits}\""
              "            )"
              "        })"
              "    }"
            ]
            && reading (
              strayScan "which this check reads in src/link/mod.rs and what moved out of it alone" linkOthers [
                (lineHolding "unproved_beside")
              ]
            )
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "Lending::By" [
                "        Lending::By(lender, name_booked) if said.hands => Some((lender, *name_booked)),"
                "        Some(lender) => Lending::By(lender, name_booked),"
                "            Lending::By(lender, name_booked) => Ok((lender.clone(), *name_booked)),"
              ]
            )
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "hands::" [
                "        hands::Handing::start("
                "            let handing = hands::to_node(starting.node.clone(), machine, handed);"
              ]
            )
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "lender::" [
                "use crate::lend::lender::Lender;"
                "use crate::lend::lender::Lender;"
                "        let answers = lender::answer_named(&lender, (&self.other, name_booked), lend);"
                "            (Some(hand), _) => lender::answer_beside(hand, &self.here, &self.other, lend),"
              ]
            )
            # Each line that brings a name from src/lend. Since the
            # lock at 868c1bfc the two calls above stand in
            # asks/lends.rs, which takes the module `lender` by the
            # fifth of these and not by a line that says `lender::`.
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "crate::lend::" [
                "use crate::lend::lender::Lender;"
                "use crate::lend::{Hands, Lend, Lent};"
                "use crate::lend::{Hands, Lent};"
                "use crate::lend::lender::Lender;"
                "use crate::lend::{BACKLOG, Hands, Lend, Lent, lender};"
                "use crate::lend::{BACKLOG, Lent};"
              ]
            )
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "looks_at" [ ]
            )
            && reading (
              codeSays "src/link/hands.rs, above its tests" handsCode "lender::" [
                "use crate::lend::lender::{EndedBy, HANDED_LASTS, Hand, Handed, Lender, Looked, Unhanded};"
              ]
            )
            && reading (
              codeSays "src/link/hands.rs, above its tests" handsCode "booked" [
                "        (machine, booked): (String, bool),"
                "            (machine, booked),"
                "        (machine, booked): (String, bool),"
                "                let looked = lender.looks_at_named(&machine, booked).over_a_link(feeding);"
              ]
            )
            && reading (
              codeSays "src/link/hands.rs, above its tests" handsCode "start" [
                "    pub(super) fn start("
                "        Self::start_paced("
                "    pub(super) fn start_paced("
              ]
            )
            # What a link's end holds of carries back, which keeps
            # the word as its `booked`: made in this run, named in
            # these lines and no other, and its word read in three.
            && linkRuns [
              "        carrying_back: CarryingBack {"
              "            booked: name_booked,"
              "            asked: HashMap::new(),"
              "        },"
            ]
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "carrying_back" [
                "        carrying_back: CarryingBack {"
                "    carrying_back: CarryingBack,"
                "        self.carrying_back.answered(*ask);"
                "        self.carrying_back.booked"
                "        self.carrying_back"
                "        self.carrying_back.answered(ask);"
                "        let booked = self.carrying_back.booked;"
                "            && self.carrying_back.booked"
                "                    !self.carrying_back.asked.values().any(in_hand)"
                "                asked.ordered.is_none() && (self.carrying_back.lets(arrives, once, now) || kept())"
                "            self.carrying_back.let_under((quest, session), once, now);"
              ]
            )
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "CarryingBack" [
                "use asks::asked_back::CarryingBack;"
                "        carrying_back: CarryingBack {"
                "    carrying_back: CarryingBack,"
                "pub(in crate::link) struct CarryingBack {"
                "impl CarryingBack {"
              ]
            )
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode ".booked" [
                "        self.carrying_back.booked"
                "        let booked = self.carrying_back.booked;"
                "            && self.carrying_back.booked"
              ]
            )
            && reading (
              wordSays "src/link/mod.rs above its tests with what moved out of it" linkCode "booked" [
                "        booked,"
                "    let name_booked = booked.is_some() && pinned_ahead == booked;"
                "            booked: name_booked,"
                "        self.carrying_back.booked"
                "    pub(in crate::link) booked: bool,"
                "        let booked = self.carrying_back.booked;"
                "        if self.worker && !booked {"
                "                 booked, and starts nothing such a worker asks but a gate, so each session \\"
                "        if self.worker || !booked {"
                "            && self.carrying_back.booked"
                "    let unbooked = format!(\"no make of this node's booked {said} and no place dialled is it\");"
              ]
            )
            && linkRuns [
              "    pub(in crate::link) fn asks_no_carry_back("
              "        &self,"
              "        quest: &str,"
              "        to: &str,"
              "        back: &starts::Homing,"
              "    ) -> Option<String> {"
              "        let (here, other) = (&self.here, &self.other);"
              "        let booked = self.carrying_back.booked;"
              "        if to != here {"
              "            return None;"
              "        }"
              "        let none = format!(\"{here} asks {other} to carry none of {quest}'s sessions back to it\");"
              "        let runs_on = \"None was told to carry, and each runs on where it is\";"
              "        if self.worker && !booked {"
              "            return Some(format!("
              "                \"{none}: {here} hears {other} as a worker whose name no make of its own \\"
              "                 booked, and starts nothing such a worker asks but a gate, so each session \\"
              "                 would end on {other} and start nowhere. {runs_on}\""
              "            ));"
              "        }"
              "        if let (true, Some(why)) = (self.worker, &back.unfenced) {"
              "            return Some(format!("
              "                \"{none}: {here} would start each that came back in the agent fence or a \\"
              "                 stricter one, and it would refuse a start in the agent fence as it stands \\"
              "                 now: {why}. So each session could end on {other} and start nowhere. {runs_on}\""
              "            ));"
              "        }"
              "        if self.worker || !booked {"
              "            return None;"
              "        }"
              "        match self.homed.here {"
              "            Here::Unjudged | Here::Lasting => None,"
              "            Here::Worker => Some(format!("
              "                \"{none}: {here} made {other} for the person and declares itself a worker, so \\"
              "                 it would weigh what {other} asks as a worker's whenever {other} declares \\"
              "                 itself one too, and start none of them as this carry's arrival: each could \\"
              "                 end on {other} and start nowhere. {runs_on}\""
              "            )),"
              "            Here::Asking | Here::Unsaid => Some(format!("
              "                \"{none}: {here} made {other} for the person and has yet to say what it \\"
              "                 declares itself, and until it has it can't tell that it would start them \\"
              "                 as this carry's arrival, so each could end on {other} and start nowhere. \\"
              "                 Ask again in a moment. {runs_on}\""
              "            )),"
              "        }"
              "    }"
            ]
            && linkRuns [
              "    pub(in crate::link) fn carried_back(&self, start: &Start) -> bool {"
              "        let now = tokio::time::Instant::now();"
              "        let asked = crate::carry::sibling_arrival(start, &self.other, &self.here);"
              "        let once = start.once.as_deref();"
              "        let named = once.filter(|_| names_its_own(once, &self.other));"
              "        self.worker"
              "            && self.carrying_back.booked"
              "            && named.zip(asked.ok()).is_some_and(|(once, asked)| {"
              "                let arrives = (asked.arrives.quest, asked.arrives.session);"
              "                let (quest, session) = arrives;"
              "                let in_hand ="
              "                    |one: &AskedBack| one.stands(quest, now) && one.lets.contains_key(session);"
              "                // Read last, and only where no ask in hand listed it."
              "                let kept = || {"
              "                    !self.carrying_back.asked.values().any(in_hand)"
              "                        && self.places.as_ref().is_some_and(|places| {"
              "                            places.asked_back_lets(&self.other, quest, (session, once))"
              "                        })"
              "                };"
              "                asked.ordered.is_none() && (self.carrying_back.lets(arrives, once, now) || kept())"
              "            })"
              "    }"
            ]
            # The third run that reads the word, whole: whether
            # something held the far end to its name before it said
            # one, which weighs what it says as that machine's own
            # word. Its three calls were read at 346ed52c where
            # they stand: one takes a worker's line signed as its
            # own node's, two hand its answer to what passes ways
            # on. The lines after the run hold the four lines of
            # code above this file's tests that say its name, and
            # that no other file of src/link says it, as the
            # header says.
            && linkRuns [
              "    fn held_to_its_name_ahead(&self) -> bool {"
              "        if self.proven {"
              "            return self.pinned == membership::Pinned::ByAHand"
              "                || self.its_maker_passed_its_way_on();"
              "        }"
              "        self.carrying_back.booked"
              "            || (self.housed == Housed::InItsNode"
              "                && matches!(self.dialled, Dialled::Placed | Dialled::Named))"
              "    }"
            ]
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode
                "held_to_its_name_ahead"
                [
                  "        if !(from == its_nodes && self.held_to_its_name_ahead()) {"
                  "    fn held_to_its_name_ahead(&self) -> bool {"
                  "            passing.named_ahead(self.held_to_its_name_ahead());"
                  "        passing.named_ahead(self.held_to_its_name_ahead());"
                ]
            )
            && reading (
              strayScan "which this check reads in src/link/mod.rs and what moved out of it alone" linkOthers [
                (lineHolding "held_to_its_name_ahead")
              ]
            )
            # What `carried_back` asks last, of what this machine's
            # node kept on disk: each run whole, in the three files
            # of src/share that hold them, with the two hours they
            # weigh by and each line that opens a run of one of
            # their names. These files are read with their tests,
            # and no scan of what src/share mounts from elsewhere
            # is made, as one is for the link's files: a `/*` is
            # counted as in none of the three.
            && shareRuns "exchange.rs" [
              "    pub fn asked_back_lets(&self, from: &str, id: &str, (session, once): (&str, &str)) -> bool {"
              "        let now = std::time::SystemTime::now();"
              "        if !self.takes_home(from, id) {"
              "            return false;"
              "        }"
              "        let Ok(file) = self.asked_back(from, id) else {"
              "            return false;"
              "        };"
              "        asked_back::lets(&file, (session, once), now).unwrap_or_else(|error| {"
              "            said!("
              "                \"carry: what a carry asked back of {from} listed of {id} lets no arrival: \\"
              "                 {error}\""
              "            );"
              "            false"
              "        })"
              "    }"
            ]
            && shareRuns "exchange.rs" [
              "    pub fn takes_home(&self, from: &str, id: &str) -> bool {"
              "        if !is_quest(id) || !may_be_machine(from) {"
              "            return false;"
              "        }"
              "        let mark = self.carry_from(from, id).join(CARRY_HOME);"
              "        let made = fs::read_to_string(mark)"
              "            .ok()"
              "            .and_then(|made| made.trim().parse::<u128>().ok());"
              "        made.is_some_and(|made| clock().saturating_sub(made) <= TAKEN_HOME_FOR.as_nanos())"
              "    }"
            ]
            && shareRuns "exchange.rs" [
              "const TAKEN_HOME_FOR: Duration = Duration::from_secs(6 * 60 * 60);"
            ]
            && shareRuns "exchange.rs" [
              "    fn carry_from(&self, machine: &str, id: &str) -> PathBuf {"
              "        self.state.join(\"siblings\").join(machine).join(id)"
              "    }"
            ]
            && shareRuns "exchange.rs" [
              "fn may_be_machine(name: &str) -> bool {"
              "    name.bytes()"
              "        .next()"
              "        .is_some_and(|first| first.is_ascii_alphanumeric())"
              "        && name"
              "            .bytes()"
              "            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-')"
              "}"
            ]
            && shareRuns "exchange.rs" [
              "    pub fn let_asked_back_under("
              "        &self,"
              "        from: &str,"
              "        id: &str,"
              "        (session, once): (&str, &str),"
              "    ) -> io::Result<()> {"
              "        let Ok(file) = self.asked_back(from, id) else {"
              "            return Ok(());"
              "        };"
              "        asked_back::let_under(&file, (session, once), std::time::SystemTime::now())"
              "    }"
            ]
            && shareRuns "exchange.rs" [
              "    fn asked_back(&self, from: &str, id: &str) -> io::Result<PathBuf> {"
              "        if !is_quest(id) || !may_be_machine(from) {"
              "            return Err(io::Error::new("
              "                io::ErrorKind::InvalidInput,"
              "                format!("
              "                    \"what a carry of {id:?} asked back of {from:?} listed is kept nowhere: \\"
              "                     name a quest and a machine\""
              "                ),"
              "            ));"
              "        }"
              "        Ok(self.carry_from(from, id).join(asked_back::FILE))"
              "    }"
            ]
            && shareRuns "ledger.rs" [
              "pub fn clock() -> u128 {"
              "    SystemTime::now()"
              "        .duration_since(UNIX_EPOCH)"
              "        .map_or(0, |since| since.as_nanos())"
              "}"
            ]
            && shareRuns "ledger.rs" [
              "pub fn is_quest(id: &str) -> bool {"
              "    let parts: Vec<&str> = id.split('-').collect();"
              "    matches!("
              "        parts.as_slice(),"
              "        [\"QEST\", date, short]"
              "            if date.len() == 8"
              "                && date.bytes().all(|byte| byte.is_ascii_digit())"
              "                && short.len() == 6"
              "                && short.bytes().all(|byte| byte.is_ascii_digit() || byte.is_ascii_uppercase())"
              "    )"
              "}"
            ]
            && shareRuns "asked_back.rs" [
              "pub fn lets(file: &Path, (session, once): (&str, &str), now: SystemTime) -> io::Result<bool> {"
              "    let now = since_epoch(now);"
              "    let kept = read(file)?;"
              "    let mut standing = kept.asks.iter().rev().filter(|ask| ask.stands(now));"
              "    let held = standing.find_map(|ask| Some((ask.lets.get(session)?, ask.named_here(session))));"
              "    Ok("
              "        held.is_some_and(|(under, ours)| {"
              "            under.as_deref().is_none_or(|under| ours && under == once)"
              "        }),"
              "    )"
              "}"
            ]
            && shareRuns "asked_back.rs" [
              "    fn stands(&self, now: u64) -> bool {"
              "        self.at <= now && !self.apart(now)"
              "    }"
            ]
            && shareRuns "asked_back.rs" [
              "    fn apart(&self, now: u64) -> bool {"
              "        now.abs_diff(self.at) > millis(STANDS_FOR)"
              "    }"
            ]
            && shareRuns "asked_back.rs" [
              "    fn named_here(&self, session: &str) -> bool {"
              "        self.named.get(session).copied().unwrap_or(self.by) == run()"
              "    }"
            ]
            && shareRuns "asked_back.rs" [
              "pub const STANDS_FOR: Duration = Duration::from_secs(60 * 60);"
            ]
            && shareRuns "asked_back.rs" [
              "fn run() -> u64 {"
              "    *RUN.get_or_init(|| {"
              "        let born = since_epoch(SystemTime::now()) << 22;"
              "        born | u64::from(std::process::id() & 0x003f_ffff) | 1"
              "    })"
              "}"
            ]
            && shareRuns "asked_back.rs" [
              "fn millis(span: Duration) -> u64 {"
              "    u64::try_from(span.as_millis()).unwrap_or(u64::MAX)"
              "}"
            ]
            && shareRuns "asked_back.rs" [
              "fn since_epoch(at: SystemTime) -> u64 {"
              "    at.duration_since(UNIX_EPOCH).map_or(0, millis)"
              "}"
            ]
            && shareRuns "asked_back.rs" [
              "fn read(file: &Path) -> io::Result<Kept> {"
              "    match fs::read(file) {"
              "        Ok(kept) => serde_json::from_slice(&kept).map_err(|error| {"
              "            // Where it stops reading as one and in which way, and"
              "            // no word of the reader's own, which can quote what the"
              "            // file holds."
              "            let how = match error.classify() {"
              "                serde_json::error::Category::Eof => \"it ends early\","
              "                serde_json::error::Category::Syntax => \"it is no JSON\","
              "                _ => \"it holds another thing\","
              "            };"
              "            let (line, column) = (error.line(), error.column());"
              "            let stops = format!(\"{how}, read to line {line} column {column}\");"
              "            let error = io::Error::new(io::ErrorKind::InvalidData, stops);"
              "            of(file, \"read as what a carry asked back listed\", &error)"
              "        }),"
              "        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Kept::default()),"
              "        Err(error) => Err(of(file, \"read\", &error)),"
              "    }"
              "}"
            ]
            && shareRuns "asked_back.rs" [
              "pub fn let_under(file: &Path, (session, once): (&str, &str), now: SystemTime) -> io::Result<()> {"
              "    let _changing = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);"
              "    let now = since_epoch(now);"
              "    let mut kept = read(file)?;"
              "    let mut standing = kept.asks.iter().rev().filter(|ask| ask.stands(now));"
              "    let held = standing.find_map(|ask| ask.lets.get(session));"
              "    if let Some(Some(under)) = held.filter(|under| under.as_deref() != Some(once)) {"
              "        return Err(io::Error::new("
              "            io::ErrorKind::AlreadyExists,"
              "            format!(\"its arrival was let under the name {under} already\"),"
              "        ));"
              "    }"
              "    let mut changed = false;"
              "    for ask in kept.asks.iter_mut().filter(|ask| !ask.apart(now)) {"
              "        let Some(under) = ask.lets.get_mut(session) else {"
              "            continue;"
              "        };"
              "        if under.as_deref() != Some(once) {"
              "            *under = Some(once.to_owned());"
              "            if ask.by != run() {"
              "                ask.named.insert(session.to_owned(), run());"
              "            }"
              "            changed = true;"
              "        }"
              "    }"
              "    if changed {"
              "        write(file, &kept)?;"
              "    }"
              "    Ok(())"
              "}"
            ]
            && shareRuns "asked_back.rs" [
              "pub fn stands(file: &Path, ask: u64, now: SystemTime) -> bool {"
              "    let now = since_epoch(now);"
              "    read(file).is_ok_and(|kept| kept.asks.iter().any(|one| one.id == ask && one.stands(now)))"
              "}"
            ]
            && shareRuns "exchange.rs" [
              "const CARRY_HOME: &str = \"carry-home\";"
            ]
            && shareRuns "asked_back.rs" [
              "pub const FILE: &str = \"asked-back.json\";"
            ]
            && shareRuns "asked_back.rs" [
              "static CHANGING: Mutex<()> = Mutex::new(());"
            ]
            && shareRuns "asked_back.rs" [
              "static RUN: OnceLock<u64> = OnceLock::new();"
            ]
            && shareRuns "asked_back.rs" [
              "    fn in_hand(&self) -> bool {"
              "        !self.dropped && self.by == run()"
              "    }"
            ]
            && shareRuns "asked_back.rs" [
              "pub fn put_in_place(file: &Path, content: &[u8]) -> io::Result<()> {"
              "    let put = PUT.fetch_add(1, Ordering::Relaxed);"
              "    let name = file.file_name().unwrap_or_default().to_string_lossy();"
              "    let aside = file.with_file_name(format!(\".{name}.{}.{put}.tmp\", std::process::id()));"
              "    let written = fs::File::create(&aside)"
              "        .and_then(|mut to| {"
              "            to.write_all(content)?;"
              "            to.sync_all()"
              "        })"
              "        .and_then(|()| fs::rename(&aside, file));"
              "    if written.is_err() {"
              "        let _ = fs::remove_file(&aside);"
              "    }"
              "    written"
              "}"
            ]
            && shareRuns "asked_back.rs" [
              "#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]"
              "struct Kept {"
              "    /// Each ask that stood when the file was last changed."
              "    asks: Vec<Ask>,"
              "}"
            ]
            && shareRuns "asked_back.rs" [
              "#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]"
              "struct Ask {"
              "    /// What its answer names it by ([`answered`])."
              "    id: u64,"
              "    /// When it was asked, in milliseconds since the epoch."
              "    at: u64,"
              "    /// Each session it listed, and the name its arrival was let under."
              "    lets: BTreeMap<String, Option<String>>,"
              "    /// Whether its link dropped it unanswered ([`dropped`])."
              "    #[serde(default)]"
              "    dropped: bool,"
              "    /// Which run of the node kept it ([`run`])."
              "    #[serde(default)]"
              "    by: u64,"
              "    /// Which run kept the name of a session's arrival, where another"
              "    /// than the one that kept the ask ([`let_under`])."
              "    #[serde(default, skip_serializing_if = \"BTreeMap::is_empty\")]"
              "    named: BTreeMap<String, u64>,"
              "}"
            ]
            && shareRuns "asked_back.rs" [
              "fn write(file: &Path, kept: &Kept) -> io::Result<()> {"
              "    if kept.asks.is_empty() {"
              "        return match fs::remove_file(file) {"
              "            Err(error) if error.kind() != io::ErrorKind::NotFound => {"
              "                Err(of(file, \"removed\", &error))"
              "            }"
              "            _ => Ok(()),"
              "        };"
              "    }"
              "    put_in_place(file, &serde_json::to_vec(kept)?).map_err(|error| of(file, \"written\", &error))"
              "}"
            ]
            && shareRuns "asked_back.rs" [
              "pub fn keep(file: &Path, listed: &BTreeSet<String>, now: SystemTime) -> io::Result<u64> {"
              "    let _changing = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);"
              "    let now = since_epoch(now);"
              "    let mut kept = match read(file) {"
              "        Err(error) if error.kind() == io::ErrorKind::InvalidData => Kept::default(),"
              "        read => read?,"
              "    };"
              "    kept.asks.retain(|ask| !ask.apart(now));"
              "    // Past every ask kept, and by the clock no ask dropped had it."
              "    let last = kept.asks.iter().map(|ask| ask.id).max();"
              "    let id = last.map_or(now, |last| now.max(last.saturating_add(1)));"
              "    let under = |one: &String| {"
              "        let mut in_hand = kept.asks.iter().rev().filter(|ask| ask.in_hand());"
              "        in_hand.find_map(|ask| ask.lets.get(one)).cloned().flatten()"
              "    };"
              "    let lets = listed.iter().map(|one| (one.clone(), under(one))).collect();"
              "    kept.asks.push(Ask {"
              "        id,"
              "        at: now,"
              "        lets,"
              "        dropped: false,"
              "        by: run(),"
              "        named: BTreeMap::new(),"
              "    });"
              "    if let Some(folder) = file.parent() {"
              "        fs::create_dir_all(folder).map_err(|error| of(folder, \"made\", &error))?;"
              "    }"
              "    write(file, &kept)?;"
              "    Ok(id)"
              "}"
            ]
            && reading (ofLink (countScan "src/share/exchange.rs" (lockedLines "share/exchange.rs") "/*" 0))
            && reading (ofLink (countScan "src/share/asked_back.rs" (lockedLines "share/asked_back.rs") "/*" 0))
            && reading (ofLink (countScan "src/share/ledger.rs" (lockedLines "share/ledger.rs") "/*" 0))
            &&
              lib.all
                (
                  {
                    file,
                    says,
                    lines,
                  }:
                  reading (codeSays "src/share/${file}" (lockedLines "share/${file}") says lines)
                )
                [
                  {
                    file = "exchange.rs";
                    says = "fn asked_back_lets(";
                    lines = [
                      "    pub fn asked_back_lets(&self, from: &str, id: &str, (session, once): (&str, &str)) -> bool {"
                    ];
                  }
                  {
                    file = "exchange.rs";
                    says = "fn takes_home(";
                    lines = [ "    pub fn takes_home(&self, from: &str, id: &str) -> bool {" ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "fn lets(";
                    lines = [
                      "pub fn lets(file: &Path, (session, once): (&str, &str), now: SystemTime) -> io::Result<bool> {"
                    ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "fn stands(";
                    lines = [
                      "    fn stands(&self, now: u64) -> bool {"
                      "pub fn stands(file: &Path, ask: u64, now: SystemTime) -> bool {"
                    ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "fn apart(";
                    lines = [ "    fn apart(&self, now: u64) -> bool {" ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "fn named_here(";
                    lines = [ "    fn named_here(&self, session: &str) -> bool {" ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "fn run(";
                    lines = [ "fn run() -> u64 {" ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "fn millis(";
                    lines = [ "fn millis(span: Duration) -> u64 {" ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "fn since_epoch(";
                    lines = [ "fn since_epoch(at: SystemTime) -> u64 {" ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "fn read(";
                    lines = [ "fn read(file: &Path) -> io::Result<Kept> {" ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "fn let_under(";
                    lines = [
                      "pub fn let_under(file: &Path, (session, once): (&str, &str), now: SystemTime) -> io::Result<()> {"
                    ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "STANDS_FOR";
                    lines = [
                      "pub const STANDS_FOR: Duration = Duration::from_secs(60 * 60);"
                      "        now.abs_diff(self.at) > millis(STANDS_FOR)"
                    ];
                  }
                  {
                    file = "exchange.rs";
                    says = "TAKEN_HOME_FOR";
                    lines = [
                      "        made.is_some_and(|made| clock().saturating_sub(made) <= TAKEN_HOME_FOR.as_nanos())"
                      "const TAKEN_HOME_FOR: Duration = Duration::from_secs(6 * 60 * 60);"
                    ];
                  }
                  {
                    file = "exchange.rs";
                    says = "carry_from(";
                    lines = [
                      "            let at = self.carry_from(worker, id).join(TAKEN_BACK);"
                      "        let pair = self.carry_from(from, id);"
                      "        let carry = self.carry_from(worker, id);"
                      "    fn carry_from(&self, machine: &str, id: &str) -> PathBuf {"
                      "        let carry = self.carry_from(from, id);"
                      "        let carry = self.carry_from(from, id);"
                      "        let mark = self.carry_from(from, id).join(CARRY_HOME);"
                      "        let carry = self.carry_from(from, id);"
                      "        Ok(self.carry_from(from, id).join(asked_back::FILE))"
                      "        let since = self.carry_from(to, id).join(GIVEN_SINCE);"
                      "            let kept = fs::read_to_string(self.carry_from(to, id).join(GIVEN_SINCE)).ok()?;"
                      "        self.carry_from(from, id).join(CARRY).try_exists()"
                      "        let kept = match fs::read_to_string(self.carry_from(from, id).join(TAKEN_BACK)) {"
                      "            let since = self.carry_from(&name, id).join(GIVEN_SINCE);"
                      "        let pair = self.carry_from(worker, id);"
                      "        let kept = fs::read_to_string(self.carry_from(worker, id).join(ABOVE));"
                      "        let pair = self.carry_from(worker, id);"
                      "        let noted = || fs::read(self.carry_from(worker, id).join(CARRYS_GIFT));"
                      "        let pair = self.carry_from(worker, id);"
                      "        let mark = skiff.places.carry_from(\"tern\", QUEST).join(CARRY_HOME);"
                      "        let file = home.places.carry_from(\"tern\", QUEST).join(asked_back::FILE);"
                      "            .carry_from(\"tern\", QUEST)"
                      "            .carry_from(\"tern\", QUEST)"
                      "            .carry_from(\"tern\", QUEST)"
                      "            .carry_from(\"tern\", QUEST)"
                      "            .carry_from(\"tern\", QUEST)"
                      "            .carry_from(\"tern\", QUEST)"
                      "            .carry_from(\"tern\", QUEST)"
                      "        let folder = skiff.places.carry_from(\"tern\", QUEST);"
                      "            .carry_from(\"tern\", QUEST)"
                      "        let folder = skiff.places.carry_from(\"tern\", QUEST);"
                      "                .carry_from(\"wren\", QUEST)"
                    ];
                  }
                  {
                    file = "exchange.rs";
                    says = "CARRY_HOME";
                    lines = [
                      "        let home = fs::remove_file(carry.join(CARRY_HOME));"
                      "        asked_back::put_in_place(&carry.join(CARRY_HOME), made.as_bytes())"
                      "        let mark = self.carry_from(from, id).join(CARRY_HOME);"
                      "        let marked = fs::remove_file(carry.join(CARRY_HOME));"
                      "const CARRY_HOME: &str = \"carry-home\";"
                      "        let mark = skiff.places.carry_from(\"tern\", QUEST).join(CARRY_HOME);"
                    ];
                  }
                  {
                    file = "exchange.rs";
                    says = "asked_back::FILE";
                    lines = [
                      "        let listed = asked_back::ended(&carry.join(asked_back::FILE));"
                      "        let _ = asked_back::ended(&carry.join(asked_back::FILE));"
                      "        Ok(self.carry_from(from, id).join(asked_back::FILE))"
                      "        let file = home.places.carry_from(\"tern\", QUEST).join(asked_back::FILE);"
                      "            .join(asked_back::FILE);"
                      "            .join(asked_back::FILE);"
                    ];
                  }
                  {
                    file = "exchange.rs";
                    says = "\"siblings\"";
                    lines = [
                      "        self.state.join(\"siblings\").join(machine).join(id)"
                      "        let workers = match fs::read_dir(self.state.join(\"siblings\")) {"
                      "        let pairs = match fs::read_dir(self.state.join(\"siblings\").join(worker)) {"
                      "        let siblings = self.state.join(\"siblings\");"
                      "        let quests = match fs::read_dir(self.state.join(\"siblings\").join(machine)) {"
                      "        let siblings = self.state.join(\"siblings\");"
                      "        let (of_all, of_machine) = (\"siblings\".to_owned(), format!(\"siblings/{machine}\"));"
                      "            let pair = state.join(\"siblings\").join(machine).join(quest);"
                    ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "FILE";
                    lines = [ "pub const FILE: &str = \"asked-back.json\";" ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "CHANGING";
                    lines = [
                      "static CHANGING: Mutex<()> = Mutex::new(());"
                      "    let _changing = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);"
                      "    let _changing = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);"
                      "    let _changing = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);"
                      "    let _changing = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);"
                      "    let _changing = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);"
                    ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "RUN";
                    lines = [
                      "static RUN: OnceLock<u64> = OnceLock::new();"
                      "    *RUN.get_or_init(|| {"
                    ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "struct ";
                    lines = [
                      "struct Kept {"
                      "struct Ask {"
                    ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "fn in_hand(";
                    lines = [ "    fn in_hand(&self) -> bool {" ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "fn put_in_place(";
                    lines = [ "pub fn put_in_place(file: &Path, content: &[u8]) -> io::Result<()> {" ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "fn write(";
                    lines = [ "fn write(file: &Path, kept: &Kept) -> io::Result<()> {" ];
                  }
                  {
                    file = "asked_back.rs";
                    says = "fn keep(";
                    lines = [
                      "pub fn keep(file: &Path, listed: &BTreeSet<String>, now: SystemTime) -> io::Result<u64> {"
                    ];
                  }
                  {
                    file = "exchange.rs";
                    says = "fn may_be_machine(";
                    lines = [ "fn may_be_machine(name: &str) -> bool {" ];
                  }
                  {
                    file = "exchange.rs";
                    says = "fn let_asked_back_under(";
                    lines = [ "    pub fn let_asked_back_under(" ];
                  }
                  {
                    file = "exchange.rs";
                    says = "fn asked_back(";
                    lines = [
                      "    fn asked_back(&self, from: &str, id: &str) -> io::Result<PathBuf> {"
                      "    fn asked_back(home: &Machine, room: &str) {"
                    ];
                  }
                  {
                    file = "ledger.rs";
                    says = "fn clock(";
                    lines = [ "pub fn clock() -> u128 {" ];
                  }
                  {
                    file = "ledger.rs";
                    says = "fn is_quest(";
                    lines = [ "pub fn is_quest(id: &str) -> bool {" ];
                  }
                ]
            # Each line that brings a name from exchange.rs, since the
            # lock at 868c1bfc gave each file that took the link's
            # code its own: `Places` comes by five of the six.
            && reading (
              codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode "share::exchange::" [
                "use crate::share::exchange::{Exchange, Places, Say};"
                "use crate::share::exchange::Places;"
                "use crate::share::exchange::{Exchange, Places};"
                "use crate::share::exchange::{Exchange, GIFTS_WAIT, Marking, Places};"
                "use crate::share::exchange::Exchange;"
                "use crate::share::exchange::{Exchange, Made, Places, Say};"
              ]
            )
            && linkRuns [
              "    fn answer_start(&mut self, ask: u64, mut start: Start) {"
              "        if self.carried_back(&start) {"
              "            self.answer_back(ask, start);"
            ]
            && linkRuns [
              "pub(in crate::link) const CARRIES_BACK_WITHIN: Duration = Duration::from_secs(60 * 60);"
              ""
              "// What this machine's node keeps on disk of such a carry lets an"
              "// arrival for as long ([`End::carried_back`])."
              "const _: () ="
              "    assert!(CARRIES_BACK_WITHIN.as_secs() == crate::share::asked_back::STANDS_FOR.as_secs());"
            ]
            && linkRuns [
              "    pub(in crate::link) fn answer_back(&mut self, ask: u64, mut start: Start) {"
              "        let room = &self.other;"
              "        let arrival = crate::carry::unordered_arrival(&start.command);"
              "        let (session, quest) = arrival.map_or((\"\", \"\"), |one| (one.session, one.quest));"
              "        let own = session == quest;"
              "        let what = if own {"
              "            format!(\"{quest}'s own trees\")"
              "        } else {"
              "            format!(\"{session} in {quest}\")"
              "        };"
              "        let kept = (self.places.as_ref())"
              "            .zip(start.once.as_deref())"
              "            .map_or(Ok(()), |(places, once)| {"
              "                places.let_asked_back_under(room, quest, (session, once))"
              "            });"
              "        if let Err(error) = kept {"
              "            let opens = if self.said.seats {"
              "                crate::wire::NOTHING_STARTED"
              "            } else {"
              "                \"\""
              "            };"
              "            let here = &self.here;"
              "            let why = format!("
              "                \"the name it was asked under can't be kept with the carry back {here} \\"
              "                 asked: {error}\""
              "            );"
              "            said!(\"carry: refused the arrival of {what} that {room} asked for a carry back: {why}\");"
              "            let refused = Err(format!(\"{opens}{here} starts no arrival for {room}: {why}\"));"
              "            // A link that dropped meanwhile has nobody to answer."
              "            let _ = self.answering.send((ask, refused));"
              "            return;"
              "        }"
              "        if let Some(once) = start.once.as_deref() {"
              "            let now = tokio::time::Instant::now();"
              "            self.carrying_back.let_under((quest, session), once, now);"
              "        }"
              "        said!("
              "            \"carry: let {room}, a room this machine asked to carry {quest} back for the \\"
              "             person, ask the arrival of {what}\""
              "        );"
              "        start.carries &= !own;"
              "        start"
              "            .work"
              "            .fence"
              "            .get_or_insert(crate::placement::DeclaredFence {"
              "                kind: crate::placement::FenceKind::Fence,"
              "                from: crate::placement::FenceFrom::Default,"
              "            });"
              "        self.hand_on(ask, start);"
              "    }"
            ]
            && linkRuns [
              "    pub(in crate::link) fn stands(&self, quest: &str, now: tokio::time::Instant) -> bool {"
              "        self.quest == quest && now.saturating_duration_since(self.at) <= CARRIES_BACK_WITHIN"
              "    }"
            ]
            && linkRuns [
              "    pub(in crate::link) fn keep("
              "        &mut self,"
              "        ask: u64,"
              "        asked: &Asked,"
              "        here: &str,"
              "        now: tokio::time::Instant,"
              "    ) {"
              "        match asked {"
              "            Asked::Carry {"
              "                quest,"
              "                to,"
              "                checked: true,"
              "                back,"
              "                .."
              "            } if to == here => {"
              "                let lets = back"
              "                    .sessions"
              "                    .iter()"
              "                    .cloned()"
              "                    .map(|one| (one, None))"
              "                    .collect();"
              "                let kept = AskedBack {"
              "                    quest: quest.clone(),"
              "                    at: now,"
              "                    lets,"
              "                };"
              "                self.asked.insert(ask, kept);"
              "            }"
              "            _ => {}"
              "        }"
              "    }"
            ]
            && linkRuns [
              "    pub(in crate::link) fn lets("
              "        &self,"
              "        (quest, session): (&str, &str),"
              "        once: &str,"
              "        now: tokio::time::Instant,"
              "    ) -> bool {"
              "        let mut listed = self"
              "            .asked"
              "            .values()"
              "            .filter(|asked| asked.stands(quest, now))"
              "            .filter_map(|asked| asked.lets.get(session))"
              "            .peekable();"
              "        listed.peek().is_some()"
              "            && listed.all(|under| under.as_deref().is_none_or(|under| under == once))"
              "    }"
            ]
            && linkRuns [
              "    pub(in crate::link) fn answered(&mut self, ask: u64) {"
              "        self.asked.remove(&ask);"
              "    }"
            ]
            && linkRuns [
              "    pub(in crate::link) fn let_under("
              "        &mut self,"
              "        (quest, session): (&str, &str),"
              "        once: &str,"
              "        now: tokio::time::Instant,"
              "    ) {"
              "        let standing = self"
              "            .asked"
              "            .values_mut()"
              "            .filter(|asked| asked.stands(quest, now));"
              "        for under in standing.filter_map(|asked| asked.lets.get_mut(session)) {"
              "            *under = Some(once.to_owned());"
              "        }"
              "    }"
            ]
            && linkRuns [
              "        self.carrying_back"
              "            .keep(id, &ask.asked, &self.here, tokio::time::Instant::now());"
            ]
            && reading (
              strayScan "which this check reads in src/link/mod.rs and what moved out of it alone" linkOthers [
                (lineHolding "carrying_back")
                (lineHolding "CarryingBack")
              ]
            )
            # What tells the lender the word, and what it passes
            # through, in no other file of src/link: a file more that
            # called the lender's answer with a word of its own is
            # where the link's code now goes, a file to each ask.
            # The lender's answer for a room beside is held by its
            # path, since src/link/hyphae.rs has a run of its own by
            # that name.
            && reading (
              strayScan "which this check reads in src/link/mod.rs and what moved out of it alone" linkOthers [
                (lineHolding "name_booked")
                (lineHolding "answer_named")
                (lineHolding "answer_handed")
                (lineHolding "lender::answer")
                (lineHolding "Handing::start")
                (lineHolding "Lending::By")
                (lineHolding "lends_to")
                (lineHolding "handing_through")
                (lineHolding "lend_beside")
              ]
            )
            # Two names more, each said by one file beside, which this
            # check reads for it: the look by src/link/hands.rs, and
            # the answer to a room beside by src/link/hyphae.rs, whose
            # own function of that name it is, each with the files
            # of the tests' folder under its name and no other file
            # there. So a file more that
            # brought the lender's answer in a list of names, or took
            # a look itself, is a line astray though it says no path.
            # That a file of a tests' folder is built for tests
            # alone is not held here.
            && reading (
              strayScan "which this check reads in src/link/hands.rs alone of the files beside, its tests apart" (
                lib.filter
                  (held: held.file != "src/link/hands.rs" && !lib.hasPrefix "src/link/hands/tests/" held.file)
                  linkOthers
              ) [ (lineHolding "looks_at") ]
            )
            && reading (
              strayScan "which this check reads in src/link/hyphae.rs alone of the files beside, its tests apart"
                (lib.filter (
                  held: held.file != "src/link/hyphae.rs" && !lib.hasPrefix "src/link/hyphae/tests/" held.file
                ) linkOthers)
                [ (lineHolding "answer_beside") ]
            )
            # The lines that make each of those files part of the
            # link's module, so one left behind unmounted, its lines
            # still read here, is a line gone. The three of the main
            # file are each read with the line over them, another
            # file's mount, so none is mounted for a test or a target
            # alone; the one of src/link/ways.rs, which the third
            # mounts, with the two over it.
            && linkRuns [
              "pub mod aside;"
              "mod asks;"
            ]
            && linkRuns [
              "pub(crate) mod secret;"
              "mod sending;"
            ]
            && linkRuns [
              "mod waiting;"
              "pub mod ways;"
            ]
            && linkRuns [
              "pub(super) mod asked_back;"
              "pub(super) mod asking;"
              "mod builds;"
              "pub(super) mod carries;"
              "mod ends;"
              "pub(super) mod lends;"
              "pub(super) mod quests;"
              "pub(super) mod running;"
              "pub(super) mod senses;"
              "pub(super) mod starting;"
              "pub(super) mod talks;"
            ]
            && linkRuns [
              "pub(super) mod handover;"
              "pub(super) mod share;"
            ]
            # The twenty-one the lock at 9239eae0 moved lines to: the
            # two the main file mounts, each with the line over it,
            # and the four files that mount the rest, each from its
            # first line to its last mount, so nothing stands
            # between a file's opening words and what it mounts.
            && linkRuns [
              "pub mod membership;"
              "mod messages;"
            ]
            && linkRuns [
              "mod patch;"
              "mod presence;"
            ]
            && linkRuns [
              "//! The messages a link's end sends the other machine and takes of it,"
              "//! as the folder's note lists them."
              ""
              "pub(super) mod sent;"
            ]
            && linkRuns [
              "//! The messages an end sends and those it holds back, a file for each"
              "//! part of it, as the folder's note lists them."
              ""
              "mod catching_up;"
              "pub(in crate::link) mod have;"
              "pub(in crate::link) mod held_back;"
              "mod owed;"
              "pub(in crate::link) mod paths;"
              "pub(in crate::link) mod read_back;"
              "pub(in crate::link) mod theirs;"
              "pub(in crate::link) mod whole;"
            ]
            && linkRuns [
              "//! What a link's end keeps and tells of the sessions on the two"
              "//! machines, as the folder's note lists it."
              ""
              "pub(super) mod heard;"
            ]
            && linkRuns [
              "//! What is kept of the other end's sessions, a file for each part of"
              "//! it, as the folder's note lists them."
              ""
              "pub(in crate::link) mod elsewhere;"
              "pub(in crate::link) mod ended;"
              "pub(in crate::link) mod few;"
              "mod kept;"
              "pub(in crate::link) mod left;"
              "pub(in crate::link) mod moving;"
              "pub(in crate::link) mod names;"
              "pub(in crate::link) mod refusals;"
              "pub(in crate::link) mod unkept;"
            ]
            && reading (
              ofLink (
                runScan "src/link/ways.rs" (lockedLines "link/ways.rs") [
                  "//! [`Passing`] tells, which keeps what it hears here."
                  ""
                  "pub(super) mod crossing;"
                ]
              )
            )
            # Each of those files that says `Places` brings it from
            # exchange.rs by a line of its own, so the name means that
            # file's in every line of theirs that says it.
            && reading (
              let
                unbrought = lib.filter (
                  file:
                  let
                    lines = lockedLines "link/${file}";
                  in
                  lib.any (lib.hasInfix "Places") lines
                  && !lib.any (
                    line: lib.hasPrefix "use crate::share::exchange::" line && lib.hasInfix "Places" line
                  ) lines
                ) ([ "mod.rs" ] ++ movedOut);
              in
              if unbrought == [ ] then
                { read = true; }
              else
                {
                  failed = "src/link/${lib.head unbrought} says 'Places' and brings it from exchange.rs by no line of its own, where this check read each file of the link's code that says it bringing it so";
                }
            )
            && reading (
              strayScan "and this check reads src/link as the `.rs` files of its folder and no other" linkFiles
                mountsElsewhere
            )
            && reading (
              if
                lib.all (file: lib.any (held: held.file == file) linkFiles) [
                  "src/link/mod.rs"
                  "src/link/hands.rs"
                  "src/link/starts.rs"
                ]
              then
                { read = true; }
              else
                { failed = "the walk of src/link's `.rs` files found not even the three this check reads by name"; }
            )
            # How many files that walk finds, so a lock that adds
            # one, or takes one away, stops here until its reader
            # says whether its lines are the link's code (`movedOut`)
            # or stand beside it: the lock at 9239eae0 moved 3,977
            # lines to 21 files no hold read, and every hold passed.
            && reading (
              if lib.length linkFiles == 147 then
                { read = true; }
              else
                {
                  failed = "src/link holds ${toString (lib.length linkFiles)} `.rs` files where this check counted 147, so a file came or went: say of each new one whether this check reads it with src/link/mod.rs (`movedOut`, with the line that mounts it) or beside it, then count again";
                }
            )
            &&
              lib.all
                (
                  { says, lines }:
                  reading (codeSays "src/link/mod.rs above its tests with what moved out of it" linkCode says lines)
                )
                [
                  {
                    says = "fn carried_back(";
                    lines = [
                      "    pub(in crate::link) fn carried_back(&self, start: &Start) -> bool {"
                    ];
                  }
                  {
                    says = "fn asks_no_carry_back(";
                    lines = [
                      "    pub(in crate::link) fn asks_no_carry_back("
                    ];
                  }
                  {
                    says = "fn lets(";
                    lines = [
                      "    pub(in crate::link) fn lets("
                    ];
                  }
                  {
                    says = "fn let_under(";
                    lines = [
                      "    pub(in crate::link) fn let_under("
                    ];
                  }
                  {
                    says = "fn keep(";
                    lines = [
                      "    async fn keep(&mut self, writing: &mut Counted<impl AsyncWrite + Unpin>) -> io::Result<()> {"
                      "    pub(in crate::link) fn keep("
                      "    pub(in crate::link) fn keep(&mut self, address: &str, id: &str) {"
                    ];
                  }
                  {
                    says = "fn stands(";
                    lines = [
                      "pub(crate) fn stands(presence: &store::Presence) -> bool {"
                      "    pub(in crate::link) fn stands(&self, quest: &str, now: tokio::time::Instant) -> bool {"
                    ];
                  }
                  {
                    says = "fn answered(";
                    lines = [
                      "    pub(in crate::link) fn answered(&mut self, ask: u64) {"
                      "    pub(in crate::link) async fn answered("
                    ];
                  }
                  {
                    says = "CARRIES_BACK_WITHIN";
                    lines = [
                      "pub(in crate::link) const CARRIES_BACK_WITHIN: Duration = Duration::from_secs(60 * 60);"
                      "    assert!(CARRIES_BACK_WITHIN.as_secs() == crate::share::asked_back::STANDS_FOR.as_secs());"
                      "        self.quest == quest && now.saturating_duration_since(self.at) <= CARRIES_BACK_WITHIN"
                    ];
                  }
                  {
                    says = "answer_back(";
                    lines = [
                      "    pub(in crate::link) fn answer_back(&mut self, ask: u64, mut start: Start) {"
                      "            self.answer_back(ask, start);"
                    ];
                  }
                  {
                    says = "places: ";
                    lines = [
                      "    places: Option<Places>,"
                      "        places: &Places,"
                      "    fn given_or_made_alike(&self, places: &Places, quest: &str) -> LetBy {"
                      "    fn made_alike(&self, places: &Places) -> Result<LetBy, String> {"
                      "        places: &Places,"
                      "    places: Places,"
                    ];
                  }
                ]
            && reading (ofLink (countScan "src/link/mod.rs with what moved out of it" linkAll "/*" 0))
            # The files that took the link's code are read whole as
            # code that ships: none says `cfg` in any spelling, an
            # attribute's or a macro's, nor marks a function as a
            # test, so no line of theirs is built for a test or a
            # target alone, and none opens a tests' module. A comment
            # that said one would stop a lock here, and none does.
            && reading (ofLink (countScan "what moved out of src/link/mod.rs" movedLines "cfg" 0))
            && reading (ofLink (countScan "what moved out of src/link/mod.rs" movedLines "#[test]" 0))
            && reading (ofLink (countScan "what moved out of src/link/mod.rs" movedLines "::test]" 0))
            && reading (ofLink (countScan "what moved out of src/link/mod.rs" movedLines "::test(" 0))
            && reading (ofLink (countScan "what moved out of src/link/mod.rs" movedLines "mod tests" 0))
            && reading (
              saysScan "src/link/mod.rs with what moved out of it" linkAll "answer_named(" [
                "        let answers = lender::answer_named(&lender, (&self.other, name_booked), lend);"
              ]
            )
            && reading (
              saysScan "src/link/hands.rs" (lockedLines "link/hands.rs") "looks_at_named(" [
                "                let looked = lender.looks_at_named(&machine, booked).over_a_link(feeding);"
              ]
            )
            && reading (countScan mainFile lines "/*" 2)
            && runsIn mainFile lines [
              "/// Whether `path` is `allowed`, or below it where `allowed` ends `/*`,"
            ]
            && runsIn mainFile lines [ "    let lent = match allowed.strip_suffix(\"/*\") {" ]
            && reading (
              oneWayScan "looked.rs" looking "booked"
                {
                  "`booked`" = 1;
                  "says whether a make booked the name" = 1;
                }
                {
                  "    pub fn looks_at_named(&self, machine: &str, booked: bool) -> Looked {" = 1;
                  "            Named::By(vm) if !booked && matches!(vm.whom, Whom::Name(_)) => {" = 1;
                }
            )
            && reading (oneWayScan "looked.rs" looking "proved" { } { })
            && reading (countScan "looked.rs" looking "/*" 0)
            && reading (oneWayScan "named.rs" saying "booked" { } { })
            && reading (oneWayScan "named.rs" saying "proved" { } { })
            && unmounted mainFile lines
            && unmounted "looked.rs" looking
            && unmounted "named.rs" saying
            && besides;
          # No file of the lender's takes another by a path or includes
          # one, so the folder's entries are the files its modules are:
          # no line says `path` before an `=`, as an attribute of its own
          # or within another's, nor `include`. The scan says how many
          # lines do and the first of them.
          mountScan =
            file: held:
            let
              found = lib.filter (
                line: lib.hasInfix "include" line || builtins.match ".*path[[:space:]]*=.*" line != null
              ) held;
            in
            if found == [ ] then
              { read = true; }
            else
              {
                failed = "lender's ${file} has ${toString (lib.length found)} lines that say 'path' before '=' or 'include', the first '${lib.head found}', where this check reads none";
              };
          unmounted = file: held: reading (mountScan file held);
          # Lines read in order within their reach, and refused past it,
          # out of order or with no first; a run read whole where it
          # first stands, and refused, saying which line and what stands
          # there, with a line added in it, two changing places, its end
          # cut off, no first, or its first standing earlier too; a
          # count read, and refused saying how many were found; and a
          # word read where each comment saying it says it once, in
          # one way, and each other line saying it is one read whole,
          # and refused, saying the first such line and how it was
          # read, where code says it bare, in capitals, within a
          # longer word, as a comment does, with more before or after
          # a line read whole, or in a comment after other code, or a
          # comment says it as code does, twice, in no way or in two
          # ways at once, and saying the line that stands a time more
          # or the way that stands in a line fewer or a line more;
          # and a file's tests read to their module's end, a raw text
          # among them whose lines stand at the margin, and refused
          # where the text ends in any line but its closing one
          # alone, ends in none, opens beside other code, or code
          # stands between its end and the module's.
          trio = [
            "one"
            "between"
            "other"
          ];
          pair = [
            "one"
            "other"
          ];
          shipping = [
            "one"
            "#[cfg(test)]"
            "mod tests {"
            "    fn tested() {}"
            "}"
            ""
          ];
          said = [
            "/// a `word` named"
            "take(word)"
            "its = word;"
            "other"
          ];
          saidNoted = {
            "`word`" = 1;
          };
          saidCoded = {
            "take(word)" = 1;
            "its = word;" = 1;
          };
          reaches =
            readsIn trio 2 pair
            && !readsIn trio 1 pair
            && !readsIn (lib.reverseList pair) 2 pair
            && !readsIn (lib.tail trio) 2 pair
            && runScan "file" trio trio == { read = true; }
            && runScan "file" ([ "before" ] ++ trio ++ [ "after" ]) trio == { read = true; }
            && lib.all (refusedFor (lines: runScan "file" lines trio)) [
              {
                lines = [
                  "one"
                  "between"
                  "added"
                  "other"
                ];
                why = "file has, at line 2 after 'one', 'added' where this check reads 'other'";
              }
              {
                lines = [
                  "one"
                  "other"
                  "between"
                ];
                why = "file has, at line 1 after 'one', 'other' where this check reads 'between'";
              }
              {
                lines = lib.take 2 trio;
                why = "file has, at line 2 after 'one', its end where this check reads 'other'";
              }
              {
                lines = lib.tail trio;
                why = "file has no line 'one'";
              }
              {
                lines = [
                  "one"
                  "earlier"
                ]
                ++ trio;
                why = "file has, at line 1 after 'one', 'earlier' where this check reads 'between'";
              }
            ]
            && countScan "file" trio "o" 2 == { read = true; }
            && refusedFor (lines: countScan "file" lines "o" 2) {
              lines = trio ++ [ "more" ];
              why = "file has 'o' in 3 lines where this check reads 2";
            }
            && codeScan "file" (trio ++ [ "  // more" ]) "o" 2 == { read = true; }
            && refusedFor (lines: codeScan "file" lines "o" 2) {
              lines = trio ++ [ "more // so" ];
              why = "file, comments apart, has 'o' in 3 lines where this check reads 2";
            }
            && saysScan "file" trio "o" pair == { read = true; }
            && lib.all (refusedFor (lines: saysScan "file" lines "o" pair)) [
              {
                lines = trio ++ [ "more" ];
                why = "file says 'o' in 3 lines where this check reads 2, the first unread 'more'";
              }
              {
                lines = lib.reverseList trio;
                why = "file says 'o' in 2 lines where this check reads 2, the same lines in another order";
              }
              {
                lines = lib.take 2 trio;
                why = "file says 'o' in 1 lines where this check reads 2, none of them new and 'other' gone";
              }
            ]
            && codeSays "file" (trio ++ [ "  // more" ]) "o" pair == { read = true; }
            &&
              wordSays "file"
                [
                  "one"
                  "an_one"
                  "one_more"
                  "1one"
                  "one2"
                  "gone"
                  "  // one"
                  "(one)"
                  "one."
                ]
                "one"
                [
                  "one"
                  "(one)"
                  "one."
                ] == {
                read = true;
              }
            && lib.all (refusedFor (lines: wordSays "file" lines "one" [ "one" ])) [
              {
                lines = [
                  "one"
                  "Way { one, .. }"
                ];
                why = "file, comments apart, says 'one' as a word of its own in 2 lines where this check reads 1, the first unread 'Way { one, .. }'";
              }
            ]
            &&
              lib.all
                (
                  lines:
                  strayScan "read here alone" [
                    {
                      file = "a";
                      inherit lines;
                    }
                    {
                      file = "b";
                      lines = trio;
                    }
                  ] ([ (lineHolding "more") ] ++ mountsElsewhere) == {
                    read = true;
                  }
                )
                [
                  trio
                  [ "  // more" ]
                  [
                    "let path = here;"
                    "    let there = path;"
                    "include_str!(\"x.md\")"
                    "// #[path = \"x.rs\"]"
                  ]
                ]
            &&
              (strayScan "read here alone"
                [
                  {
                    file = "a";
                    lines = trio;
                  }
                  {
                    file = "b";
                    lines = [ "between us" ];
                  }
                ]
                [
                  (lineHolding "between us")
                  (lineHolding "absent")
                ]
              ) == {
                failed = "b, comments apart, says 'between us' in 'between us', read here alone";
              }
            &&
              lib.all
                (refusedFor (
                  lines:
                  strayScan "read here alone" [
                    {
                      file = "a";
                      inherit lines;
                    }
                    {
                      file = "b";
                      lines = trio;
                    }
                  ] ([ (lineHolding "more") ] ++ mountsElsewhere)
                ))
                [
                  {
                    lines = [
                      "one"
                      "  more of it"
                    ];
                    why = "a, comments apart, says 'more' in '  more of it', read here alone";
                  }
                  {
                    lines = [ "one(); // more" ];
                    why = "a, comments apart, says 'more' in 'one(); // more', read here alone";
                  }
                  {
                    lines = [ "#[path = \"../x.rs\"]" ];
                    why = "a, comments apart, says a `path` an attribute sets in '#[path";
                  }
                  {
                    lines = [ "#![cfg_attr(test, path = \"x.rs\")]" ];
                    why = "a, comments apart, says a `path` an attribute sets in '#![cfg_attr";
                  }
                  {
                    lines = [
                      "#["
                      "    path = \"x.rs\""
                      "]"
                    ];
                    why = "a, comments apart, says a `path` an attribute sets in '    path = ";
                  }
                  {
                    lines = [ "include! { \"x.rs\" }" ];
                    why = "a, comments apart, says 'include!' in 'include! {";
                  }
                  {
                    lines = [ "include!(\"x.rs\");" ];
                    why = "a, comments apart, says 'include!' in 'include!(";
                  }
                ]
            && linkShipped "file" shipping == { read = [ "one" ]; }
            && lib.all (refusedFor (linkShipped "file")) [
              {
                lines = [ "one" ] ++ lib.drop 2 shipping;
                why = "src/link/file has no '#[cfg(test)]' line with 'mod tests {' under it";
              }
              {
                lines = lib.take 4 shipping ++ [ "fn shipped() {}" ] ++ lib.drop 4 shipping;
                why = "a line neither empty nor indented before the '}' that ends the file";
              }
              {
                lines = shipping ++ [ "fn shipped() {}" ];
                why = "a line neither empty nor indented before the '}' that ends the file";
              }
            ]
            && oneWayScan "file" said "word" saidNoted saidCoded == { read = true; }
            && lib.all (refusedFor (lines: oneWayScan "file" lines "Word" saidNoted saidCoded)) [
              {
                lines = said ++ [
                  "if word {"
                  "while word {"
                ];
                why = "file says 'Word' in a line this check reads no one way: 'if word {', read as code, and none of the lines this check reads whole";
              }
              {
                lines = said ++ [ "  // take(word)" ];
                why = "no one way: '  // take(word)', read as a comment, the word in it 1 and its ways 0";
              }
              {
                lines = said ++ [ "/// a `word`, or `word`" ];
                why = "no one way: '/// a `word`, or `word`', read as a comment, the word in it 2 and its ways 1";
              }
              {
                lines = said ++ [ "let said = \"`word`\";" ];
                why = "no one way: 'let said = \"`word`\";', read as code, and none of the lines this check reads whole";
              }
              {
                lines = said ++ [ "if take(word) {" ];
                why = "no one way: 'if take(word) {', read as code, and none of the lines this check reads whole";
              }
              {
                lines = said ++ [ "take(word).then(|| ask())" ];
                why = "no one way: 'take(word).then(|| ask())', read as code, and none of the lines this check reads whole";
              }
              {
                lines = said ++ [ "ask(); // take(word)" ];
                why = "no one way: 'ask(); // take(word)', read as code, and none of the lines this check reads whole";
              }
              {
                lines = said ++ [ "const WORD: bool = true;" ];
                why = "no one way: 'const WORD: bool = true;', read as code, and none of the lines this check reads whole";
              }
              {
                lines = said ++ [ "take(word)" ];
                why = "file has 'take(word)' in 2 lines where this check reads 1";
              }
              {
                lines = lib.tail said;
                why = "file has '`word`' in 0 lines where this check reads 1";
              }
              # The word within a longer one is the word said.
              {
                lines = said ++ [ "let swords = 1;" ];
                why = "no one way: 'let swords = 1;', read as code, and none of the lines this check reads whole";
              }
              # A comment more that says it in a way read is a line
              # more than that way's count.
              {
                lines = said ++ [ "/// the `word` again" ];
                why = "file has '`word`' in 2 lines where this check reads 1";
              }
            ]
            # A comment that holds two of the ways is read as none.
            && refusedFor (lines: oneWayScan "file" lines "Word" (saidNoted // { "named" = 1; }) saidCoded) {
              lines = said;
              why = "no one way: '/// a `word` named', read as a comment, the word in it 1 and its ways 2";
            }
            && mountScan "file" trio == { read = true; }
            && lib.all (refusedFor (mountScan "file")) [
              {
                lines = [
                  "#[path = \"../elsewhere.rs\"]"
                  "mod elsewhere;"
                ];
                why = "file has 1 lines that say 'path' before '=' or 'include', the first '#[path = ";
              }
              {
                lines = [
                  "#[cfg_attr(target_os = \"linux\", path = \"../elsewhere.rs\")]"
                  "mod elsewhere;"
                ];
                why = "file has 1 lines that say 'path' before '=' or 'include', the first '#[cfg_attr(";
              }
              {
                lines = [
                  "one"
                  "#[cfg_attr(unix, path=\"../elsewhere.rs\")]"
                  "    path\t= \"../other.rs\""
                ];
                why = "file has 2 lines that say 'path' before '=' or 'include', the first '#[cfg_attr(unix, path=";
              }
              {
                lines = [ "include!(\"../elsewhere.rs\");" ];
                why = "file has 1 lines that say 'path' before '=' or 'include', the first 'include!(";
              }
            ]
            && folderScan folderWanted == { read = true; }
            && lib.all (refusedFor folderScan) [
              {
                lines = folderWanted // {
                  "sneak.rs" = "regular";
                };
                why = "folder holds sneak.rs (regular where this check reads nothing)";
              }
              {
                lines = folderWanted // {
                  "named.rs" = "symlink";
                };
                why = "folder holds named.rs (symlink where this check reads regular)";
              }
              {
                lines = folderWanted // {
                  more = "directory";
                };
                why = "folder holds more (directory where this check reads nothing)";
              }
              {
                lines = builtins.removeAttrs folderWanted [ "kept.rs" ];
                why = "folder holds kept.rs (nothing where this check reads regular)";
              }
            ]
            && shippedScan "file" tested == { read = [ "fn shipped() {}" ]; }
            && lib.all (refusedFor (lines: countScan "file" (shippedScan "file" lines).read "vms" 0)) [
              {
                lines = [ "let lends = lend.pointer(\"/vms\");" ] ++ tested;
                why = "file has 'vms' in 1 lines where this check reads 0";
              }
              {
                lines = [ "let lends = lend[\"\\\"vms\\\"\"];" ] ++ tested;
                why = "file has 'vms' in 1 lines where this check reads 0";
              }
            ]
            && lib.all (refusedFor (shippedScan "file")) [
              {
                lines = lib.init tested ++ [
                  "fn after() {}"
                  ""
                ];
                why = "file has, from line 5, more than the '}' that ends its tests' module";
              }
              {
                lines = lib.take 1 tested ++ lib.drop 2 tested;
                why = "file has no '#[cfg(test)]' line with 'mod tests {' under it";
              }
              {
                lines = [
                  "fn shipped() {}"
                  "#[cfg(test)]"
                  "mod others {"
                  "}"
                  ""
                ];
                why = "file has no '#[cfg(test)]' line with 'mod tests {' under it";
              }
              # A raw text that ends as Rust ends it and not in the
              # line read, with shipped code under it and a second
              # such text to close the reading.
              {
                lines = lib.take 4 testedRaw ++ [
                  " }\"#;"
                  "}"
                  "fn hidden() {}"
                  "}\"#,"
                  "}"
                  ""
                ];
                why = "file has, in its tests, a raw text opened at line 4 that ends at line 5 in ' }\"#;', where";
              }
              {
                lines = lib.take 5 testedRaw ++ lib.drop 6 testedRaw;
                why = "file has, in its tests, a raw text opened at line 4 that no line holding '\"#' ends";
              }
              # A line out at the margin and in no raw text, a raw
              # text ended behind it.
              {
                lines = lib.take 6 testedRaw ++ [ "fn between() {}" ] ++ lib.drop 6 testedRaw;
                why = "file has, from line 7, more than the '}' that ends its tests' module";
              }
              # A raw text opened beside other code is no raw text
              # read, so its lines out at the margin end the tests.
              {
                lines = lib.take 3 testedRaw ++ [ "    let text = r#\"{" ] ++ lib.drop 4 testedRaw;
                why = "file has, from line 5, more than the '}' that ends its tests' module";
              }
              # One opened out at the margin is none either.
              {
                lines = lib.take 3 testedRaw ++ [ "r#\"{" ] ++ lib.drop 4 testedRaw;
                why = "file has, from line 4, more than the '}' that ends its tests' module";
              }
            ]
            && shippedScan "file" testedRaw == { read = [ "fn shipped() {}" ]; };
          # A file whose tests say the lends' word and whose shipped line
          # doesn't.
          tested = [
            "fn shipped() {}"
            "#[cfg(test)]"
            "mod tests {"
            "    let lends = lend[\"vms\"];"
            "}"
            ""
          ];
          # The lender's functions that take the booked word, and those
          # that hand it on as true unasked, each by its name before a
          # `(` to the lines that hold it so in the main file and in
          # the look's, none holding it in the file that names a
          # machine's lend; and in spend.rs alone of the seven beside.
          takers = [
            {
              name = "answering(";
              main = 5;
            }
            {
              name = "carry(";
              main = 2;
            }
            {
              name = "lent(";
              main = 2;
              beside = {
                "spend.rs" = 5;
              };
            }
            {
              name = "allowed(";
              main = 2;
            }
            {
              name = "answer_named(";
              main = 1;
            }
            {
              name = "answer_beside(";
              main = 1;
            }
            {
              name = "answer_handed(";
              main = 1;
            }
            {
              name = "looks_at_named(";
              look = 2;
            }
            {
              name = "looks_at(";
              look = 1;
            }
            # The five of those whose name is no plain word, by
            # the name alone: so one taken as a value, to be
            # called under another name, is a line more. The other
            # four names are plain words other code says, and a use
            # of one as a value is not read. `answering` is said
            # once more in a refusal's words and, since 376b1744 gave
            # the answers a file of that name, in the two lines of
            # the main file that mount it and hand the three answers
            # out of the folder, read whole in `besides`, and in the
            # three by which handed.rs, held.rs and past.rs each bring
            # `spelt` from it, as the main file did in one line before
            # their code left it, each read whole in its own file
            # under `besides`; and once in each of two beside, as a
            # state's word. That line which hands the three out says
            # each of them once more.
            {
              name = "answering";
              main = 11;
              beside = {
                "feeds.rs" = 1;
                "health.rs" = 1;
              };
            }
            {
              name = "answer_named";
              main = 2;
            }
            {
              name = "answer_beside";
              main = 2;
            }
            {
              name = "answer_handed";
              main = 2;
            }
            {
              name = "looks_at_named";
              look = 2;
            }
          ];
          # One whose tests hold a raw text, its lines out at the margin.
          testedRaw = [
            "fn shipped() {}"
            "#[cfg(test)]"
            "mod tests {"
            "    r#\"{"
            "\"vms\": []"
            "}\"#,"
            "}"
            ""
          ];
          # The fields of struct NAME in LINES, each by its name to its
          # type. serde reads them so only while the struct derives
          # Deserialize with nothing but deny_unknown_fields over it, and no
          # field says more than default. So the scan reads every attribute
          # and doc line above the struct, back to a blank line or the end
          # of another item, and fails on any other line there or in the
          # body, on anything but that end past the blank lines, and on a
          # struct no longer found, rather than passing what it didn't read.
          # Past any blank lines over an item's attributes stands the end of
          # the item before, a line ending ';' or the file's start: never a
          # comment or an attribute left unread.
          ended =
            past:
            let
              gap = lib.lists.findFirstIndex (line: line != "") (lib.length past) past;
              line = lib.elemAt past gap;
            in
            gap == lib.length past
            || line == "}"
            || lib.hasSuffix ";" line && builtins.match "[[:space:]]*[/#].*" line == null;
          # Each scan answers what it read as read, or why it can't read it
          # as failed, so a case it refuses shows which refusal it met.
          reading =
            scanned: scanned.read or (throw "mycelium's ${scanned.failed}, which this check can't read");
          scan = lines: struct: reading (structScan lines struct);
          refusedFor =
            scanner:
            { lines, why }:
            lib.hasInfix why ((scanner lines).failed or "");
          structScan =
            lines: struct:
            let
              # A struct the lender's other files may see is read alike.
              from = lib.lists.findFirstIndex (
                line: line == "struct ${struct} {" || line == "pub(super) struct ${struct} {"
              ) null lines;
              rest = lib.drop (from + 1) lines;
              to = lib.lists.findFirstIndex (line: line == "}") null rest;
              body = lib.take to rest;
              marked = line: lib.hasPrefix "#[" line || lib.hasPrefix "///" line;
              before = lib.reverseList (lib.take from lines);
              reach = lib.lists.findFirstIndex (line: !marked line) (lib.length before) before;
              above = lib.take reach before;
              # A derive naming Deserialize itself, not one named like it.
              derive = "#\\[derive\\(([A-Za-z]+, )*Deserialize(, [A-Za-z]+)*\\)]";
              deriving = line: builtins.match derive line != null;
              told = line: lib.hasPrefix "///" line || deriving line || line == denying;
              # Each body line a doc line, one of the two field attributes
              # serde may carry, or a field of one line. A skipped field is
              # never read from the file, as a key handed over the link is
              # held beside what the file says.
              field = builtins.match "    ([a-z_][a-z0-9_]*): (.*),";
              attribute = "    #[serde(default)]";
              skipping = "    #[serde(skip)]";
              plain =
                line: lib.hasPrefix "    ///" line || line == attribute || line == skipping || field line != null;
              # The attribute nearest above the field at AT, past its doc
              # lines, or null where the line above it is another field.
              marking =
                at:
                let
                  over = lib.filter (above: !lib.hasPrefix "    ///" above) (lib.take at body);
                in
                if over == [ ] then null else lib.last over;
              # Each field serde reads from the file, by its name and type,
              # with where it stands in the body.
              fieldsRead = lib.concatLists (
                lib.imap0 (
                  at: line:
                  let
                    matched = field line;
                  in
                  lib.optional (matched != null && marking at != skipping) {
                    inherit at;
                    name = lib.head matched;
                    value = lib.last matched;
                  }
                ) body
              );
              fail = why: { failed = "struct ${struct} ${why}"; };
            in
            if from == null || to == null then
              fail "has no lines 'struct ${struct} {' to '}'"
            else if !ended (lib.drop reach before) then
              fail "has over its attributes, past blank lines, other than an item's end"
            else if
              !lib.all told above
              || !lib.any deriving above
              || lib.length (lib.filter (line: line == denying) above) != 1
            then
              fail "has over it other than doc lines, a Deserialize derive and deny_unknown_fields"
            else if !lib.all plain body then
              fail "has a line in its body other than a doc line, a field, #[serde(default)] or #[serde(skip)]"
            else
              {
                # Each field serde reads as its type's default where the
                # file leaves it out: one whose nearest line above it, past
                # its doc lines, is the default attribute.
                defaulted = map (one: one.name) (lib.filter (one: marking one.at == attribute) fieldsRead);
                read = lib.listToAttrs (map (one: { inherit (one) name value; }) fieldsRead);
              };
          # Each struct's lines: a lend's own where the lender says whom it
          # is for, every other in the lender's own file.
          linesOf =
            struct:
            if
              lib.elem struct [
                "Said"
                "VmSaid"
              ]
            then
              saying
            else
              lines;
          fields = struct: scan (linesOf struct) struct;
          named = struct: lib.attrNames (fields struct);
          defaults = struct: (structScan (linesOf struct) struct).defaulted or [ ];
          # A struct laid out as the lender's are, which the scan reads,
          # and with each change that has serde read it otherwise, or that
          # the scan can't read, in place of its line AT.
          plainVm = [
            "/// A machine lent to."
            "#[derive(Debug, Deserialize)]"
            denying
            "struct Vm {"
            "    /// Its name's start."
            "    prefix: String,"
            "    #[serde(default)]"
            "    requests_a_day: u64,"
            "}"
          ];
          plainFields = {
            prefix = "String";
            requests_a_day = "u64";
          };
          denying = "#[serde(deny_unknown_fields)]";
          changedVm = at: lines: lib.take at plainVm ++ lines ++ lib.drop (at + 1) plainVm;
          # The refusals, each by words of its own reason.
          pastItem = "past blank lines, other than an item's end";
          overStruct = "other than doc lines, a Deserialize derive and deny_unknown_fields";
          inBody = "has a line in its body other than a doc line";
          noLines = "has no lines";
          # Ends of the item before that the scan reads past: one ending
          # ';' and one ending '}', with more than one blank line after.
          endedVms = [
            (
              [
                "const MOST: u64 = 1;"
                ""
              ]
              ++ plainVm
            )
            (
              [
                "}"
                ""
                ""
              ]
              ++ plainVm
            )
          ];
          unread = [
            {
              lines = changedVm 0 [
                "#[serde(rename_all = \"kebab-case\")]"
                ""
              ];
              why = pastItem;
            }
            {
              lines = changedVm 0 [
                "#[serde(rename_all = \"kebab-case\")]"
                "// A machine lent to."
                ""
              ];
              why = pastItem;
            }
            {
              lines = changedVm 0 [
                "#[serde(rename_all = \"kebab-case\")]"
                "  // Its name; its cap;"
                ""
              ];
              why = pastItem;
            }
            {
              lines = changedVm 0 [
                "#[serde(rename_all = \"kebab-case\")]"
                ""
                ""
              ];
              why = pastItem;
            }
            # An item's end opening with an attribute, read as one left
            # unread, so the scan refuses rather than guess.
            {
              lines = [
                "#[cfg(test)] mod tests;"
                ""
              ]
              ++ plainVm;
              why = pastItem;
            }
            {
              lines = changedVm 1 [ "#[derive(Debug, DeserializeFromStr)]" ];
              why = overStruct;
            }
            # Each line over these the scan tells, so only the missing
            # derive, or the count of deny_unknown_fields, refuses it.
            {
              lines = changedVm 1 [ ];
              why = overStruct;
            }
            {
              lines = changedVm 2 [ ];
              why = overStruct;
            }
            {
              lines = changedVm 2 [
                denying
                denying
              ];
              why = overStruct;
            }
            {
              lines = changedVm 2 [ "#[serde(deny_unknown_fields, rename_all = \"kebab-case\")]" ];
              why = overStruct;
            }
            {
              lines = changedVm 2 [
                denying
                "#[cfg_attr(test, serde(rename_all = \"camelCase\"))]"
              ];
              why = overStruct;
            }
            {
              lines = changedVm 3 [ "pub struct Vm {" ];
              why = noLines;
            }
            {
              lines = changedVm 5 [ "    pub prefix: String," ];
              why = inBody;
            }
            {
              lines = changedVm 5 [
                "    prefix:"
                "        String,"
              ];
              why = inBody;
            }
            {
              lines = changedVm 6 [ "    #[serde(rename = \"name\")]" ];
              why = inBody;
            }
          ];
          # Each field's JSON shape as the module writes it: a keyless
          # budget with no key, read as none only while the key is
          # optional, a key and paths as lists of words, a daily cap any
          # positive Nix integer fits, and prices and spend any Nix number
          # fits, each optional field read as none where it is left out.
          shapes = {
            Said = {
              vms = "Vec<VmSaid>";
              budgets = "BTreeMap<String, Budget>";
            };
            # A lend says a prefix or one machine's whole name, so each
            # may be left out, and is read as a string where said; core
            # writes the prefix alone, a string.
            VmSaid = {
              prefix = "Stated";
              name = "Stated";
              budget = "String";
              also = "Vec<String>";
              requests_a_day = "u64";
              usd_a_day = "Option<f64>";
              hands = "Option<String>";
            };
            Budget = {
              upstream = "PathBuf";
              host = "String";
              paths = "Vec<String>";
              auth_header = "String";
              key = "Option<Vec<String>>";
              kind = "Kind";
              prices = "BTreeMap<String, Price>";
              spend_watch = "Option<String>";
            };
            # Prices any Nix number fits, and a most any positive integer.
            Price = {
              input = "f64";
              output = "f64";
              cache_write = "Option<f64>";
              cache_read = "Option<f64>";
              most_output = "u64";
            };
          };
          # Refused by the assertion whose message starts so, and by it.
          assertsAgainst =
            settings: start:
            lib.any (check: !check.assertion && lib.hasPrefix start check.message) (linux settings).assertions;
          refuses = lend: start: assertsAgainst (both // { inherit lend; }) start;
          # Refused by the option's type, which fails the lend the node is
          # given.
          typeRefuses =
            lend:
            let
              words = given (linux (both // { inherit lend; })) "mycelium";
            in
            !(builtins.tryEval (builtins.deepSeq words words)).success;
          withModels =
            change:
            lending
            // {
              budgets = lending.budgets // {
                models = lending.budgets.models // change;
              };
            };
          # Taken by the option's type and every assertion.
          takes =
            lend:
            !typeRefuses lend
            && lib.all (check: check.assertion) (linux (both // { inherit lend; })).assertions;
          vm = lib.head lending.vms;
          # The words serde takes for enum Kind in LINES and the one it
          # takes where none is written: each variant lowercased and the
          # variant marked default. serde reads them so only while the enum
          # derives Deserialize with nothing but one lowercase rename over
          # it, and its body holds only plain variants. So, as the struct
          # scan does, it reads every attribute and doc line above the enum,
          # back to a blank line or another item's end, and fails on any
          # other line there or in the body, rather than passing what it
          # didn't read.
          kindScan =
            lines:
            let
              from = lib.lists.findFirstIndex (line: line == "enum Kind {") null lines;
              rest = lib.drop (from + 1) lines;
              to = lib.lists.findFirstIndex (line: line == "}") null rest;
              body = lib.filter (line: !lib.hasPrefix "    ///" line) (lib.take to rest);
              marked = line: lib.hasPrefix "#[" line || lib.hasPrefix "///" line;
              before = lib.reverseList (lib.take from lines);
              reach = lib.lists.findFirstIndex (line: !marked line) (lib.length before) before;
              above = lib.take reach before;
              derive = "#\\[derive\\(([A-Za-z]+, )*Deserialize(, [A-Za-z]+)*\\)]";
              deriving = line: builtins.match derive line != null;
              renaming = "#[serde(rename_all = \"lowercase\")]";
              told = line: lib.hasPrefix "///" line || deriving line || line == renaming;
              count = wanted: lib.length (lib.filter wanted above);
              variant = builtins.match "    ([A-Z][A-Za-z]*),";
              defaulted = "    #[default]";
              at = lib.lists.findFirstIndex (line: line == defaulted) null body;
              fail = why: { failed = "enum Kind ${why}"; };
            in
            if from == null || to == null then
              fail "has no lines 'enum Kind {' to '}'"
            else if !ended (lib.drop reach before) then
              fail "has over its attributes, past blank lines, other than an item's end"
            else if !lib.all told above || count deriving != 1 || count (l: l == renaming) != 1 then
              fail "has over it other than doc lines, a Deserialize derive and a lowercase rename"
            else if !lib.all (line: line == defaulted || variant line != null) body then
              fail "has a line in its body other than a doc line, a plain variant or #[default]"
            else if at == null || at + 1 == lib.length body || variant (lib.elemAt body (at + 1)) == null then
              fail "has no variant marked default"
            else
              {
                read = {
                  words = map (line: lib.toLower (lib.head (variant line))) (
                    lib.filter (line: variant line != null) body
                  );
                  unwritten = lib.toLower (lib.head (variant (lib.elemAt body (at + 1))));
                };
              };
          kinds = reading (kindScan lines);
          # An enum laid out as the lender's Kind is, which the scan reads,
          # and with each change that has serde read it otherwise, or that
          # the scan can't read, in place of its line AT.
          plainKind = [
            "/// What a budget's upstream is."
            "#[derive(Debug, Default, Deserialize)]"
            "#[serde(rename_all = \"lowercase\")]"
            "enum Kind {"
            "    /// A model relay."
            "    #[default]"
            "    Models,"
            "    Forge,"
            "}"
          ];
          plainKinds = {
            words = [
              "models"
              "forge"
            ];
            unwritten = "models";
          };
          changedKind = at: lines: lib.take at plainKind ++ lines ++ lib.drop (at + 1) plainKind;
          overKind = "other than doc lines, a Deserialize derive and a lowercase rename";
          noDefault = "has no variant marked default";
          unreadKinds = [
            {
              lines = changedKind 0 [
                "#[cfg_attr(test, serde(rename_all = \"UPPERCASE\"))]"
                ""
                "/// What a budget's upstream is."
              ];
              why = pastItem;
            }
            {
              lines = changedKind 0 [
                "#[serde("
                "    deny_unknown_fields,"
                ")]"
              ];
              why = pastItem;
            }
            {
              lines = changedKind 1 [ "#[derive(Debug, Default, DeserializeFromStr)]" ];
              why = overKind;
            }
            # Two derives, each read alone as serde's, which only the count
            # of them refuses.
            {
              lines = changedKind 1 [
                "#[derive(Debug, Default, Deserialize)]"
                "#[derive(Deserialize)]"
              ];
              why = overKind;
            }
            {
              lines = changedKind 2 [ "#[serde(rename_all = \"UPPERCASE\")]" ];
              why = overKind;
            }
            {
              lines = changedKind 2 [ ];
              why = overKind;
            }
            {
              lines = changedKind 2 [
                "#[serde(rename_all = \"lowercase\")]"
                "#[cfg_attr(test, serde(rename_all = \"UPPERCASE\"))]"
              ];
              why = overKind;
            }
            {
              lines = changedKind 3 [ "pub enum Kind {" ];
              why = noLines;
            }
            {
              lines = changedKind 5 [ ];
              why = noDefault;
            }
            # The mark on the body's last line, with no variant after it.
            {
              lines = lib.take 5 plainKind ++ [
                "    Models,"
                "    Forge,"
                "    #[default]"
                "}"
              ];
              why = noDefault;
            }
            {
              lines = changedKind 7 [ "    Forge(String)," ];
              why = inBody;
            }
            {
              lines = changedKind 7 [
                "    #[serde(rename = \"git\")]"
                "    Forge,"
              ];
              why = inBody;
            }
          ];
          # lend.nix's budget kind option, as the module takes it.
          kindOption =
            let
              inherit ((import ./lend.nix { inherit lib; }).getSubOptions [ ]) budgets;
            in
            (budgets.type.nestedTypes.elemType.getSubOptions [ ]).kind;
          # A lend leaving also and kind to their defaults, with a forge
          # budget one machine names beside its models, and the lend the
          # module must write of it, those defaults filled in as the
          # lender would take them.
          forge = {
            upstream = "forge-relay/agents.sock";
            host = "forge.example";
            paths = [ "/git/*" ];
            auth_header = "authorization";
          };
          forging = vm // {
            prefix = "forgers-";
            also = [ "forge" ];
          };
          unsaid = lending // {
            vms = [
              (removeAttrs vm [ "also" ])
              forging
            ];
            budgets = lib.mapAttrs (_: budget: removeAttrs budget [ "kind" ]) lending.budgets // {
              forge = forge // {
                kind = "forge";
              };
            };
          };
          filled = lending // {
            vms = [
              vm
              forging
            ];
            budgets = lending.budgets // {
              forge = forge // {
                kind = "forge";
              };
            };
          };
          writes =
            lend: written:
            given (linux (both // { inherit lend; })) "mycelium"
            == "${machine.pkgs.writeText "mycelium-lend.json" (builtins.toJSON written)}";
          sorted = lib.sort lib.lessThan;
          # A lend capping no machine's spend and pricing no model: written
          # without them, which mycelium reads as lending no model, and
          # warned of rather than refused, so the machine still evaluates.
          uncapped = lending // {
            vms = [
              (removeAttrs vm [
                "usd_a_day"
                "hands"
              ])
            ];
            budgets = lending.budgets // {
              models = removeAttrs lending.budgets.models [ "prices" ];
            };
          };
          warnings = lend: (linux (both // { inherit lend; })).warnings;
          warnsOf = lend: start: lib.any (lib.hasPrefix start) (warnings lend);
          warns = warnsOf uncapped;
          # A models budget pricing models but naming no spend-watch budget,
          # and one pricing none, each refused by mycelium as one pricing
          # nothing is.
          unwatched = lending // {
            budgets = lending.budgets // {
              models = removeAttrs lending.budgets.models [ "spend_watch" ];
            };
          };
          unpriced = lending // {
            budgets = lending.budgets // {
              models = lending.budgets.models // {
                prices = { };
              };
            };
          };
          # A lend whose every models budget is priced and watched, and whose
          # machine is capped.
          priced = lending // {
            budgets = removeAttrs lending.budgets [ "keyless" ];
          };
          # A machine lending models only beside a forge, uncapped.
          alsoModels = lending // {
            vms = [
              (
                removeAttrs vm [
                  "usd_a_day"
                  "hands"
                ]
                // {
                  budget = "forge";
                  also = [ "models" ];
                }
              )
            ];
            budgets = lending.budgets // {
              forge = forge // {
                kind = "forge";
              };
            };
          };
          # A model priced without its cache's prices, which are left out.
          cacheUnpriced = withModels {
            prices.a-model = removeAttrs lending.budgets.models.prices.a-model [
              "cache_write"
              "cache_read"
            ];
          };
          # A machine lending only a forge, whose spend no dollar caps.
          forgeOnly = lending // {
            vms = [
              (
                removeAttrs vm [
                  "usd_a_day"
                  "hands"
                ]
                // {
                  budget = "forge";
                }
              )
            ];
            budgets = lending.budgets // {
              forge = forge // {
                kind = "forge";
              };
            };
          };
          # The same machine handed the models budget, refused with no
          # usd_a_day, since its calls skip the lender's caps.
          handsModels = forgeOnly // {
            vms = [
              (
                removeAttrs vm [ "usd_a_day" ]
                // {
                  budget = "forge";
                  hands = "models";
                }
              )
            ];
          };
          # A model with a price of nothing, refused as the machine builds,
          # since it would spend past any daily cap: each price alike.
          freeOf = price: {
            budgets = lending.budgets // {
              models = lending.budgets.models // {
                prices.a-model = lending.budgets.models.prices.a-model // {
                  ${price} = 0;
                };
              };
            };
          };
          budgetWarned = "jitsusama.mycelium.lend.budgets.models names no prices";
          vmWarned = "jitsusama.mycelium.lend.vms'";
          lendWarned = lend: lib.filter (lib.hasPrefix "jitsusama.mycelium.lend") (warnings lend);
        in
        evaluates home
        && given home "mycelium" == holding
        && given home "mycelium-other" == null
        && given (linux both) "mycelium" == null
        # A switch keeps every Linux node running, since sd-switch waits
        # 120 s on each job and the drain is longer, and a restart cuts the
        # calls in flight; the stop outlasts the drain by a minute for the
        # links' ends.
        && kept home.systemd.user.services "mycelium"
        && kept home.systemd.user.services "mycelium-other"
        && kept bothLinux "mycelium"
        && kept bothLinux "mycelium-other"
        # Each kept node roots what it starts with, which no generation
        # keeps once five newer ones and a collection have passed.
        && roots home.systemd.user.services "mycelium"
        && roots home.systemd.user.services "mycelium-other"
        && roots bothLinux "mycelium"
        && roots bothLinux "mycelium-other"
        && unrooted (service: removeAttrs service [ "ExecStopPost" ])
        && unrootedFrom (lib.removePrefix "-")
        && unrootedFrom (lib.replaceStrings [ "-k 5 " ] [ "" ])
        && unrooted (service: service // { ExecStartPre = lib.init service.ExecStartPre; })
        && unrootedKitFrom (lib.removePrefix "-")
        && unrootedKitFrom (lib.replaceStrings [ ".kit " ] [ ".running " ])
        && unrootedKitFrom (step: "${step}-of-yesterday")
        && unrooted (service: service // { ExecStart = "${toString service.ExecStart} --more"; })
        && unkept (unit: removeAttrs unit [ "X-SwitchMethod" ])
        && unkept (unit: unit // { X-SwitchMethod = "restart"; })
        && unkept (unit: unit // { X-RestartIfChanged = true; })
        && unkept (unit: unit // { X-Restart-Triggers = [ "/nix/store/lend" ]; })
        && unkept (unit: unit // { Requires = [ "mover.service" ]; })
        && unkept (unit: unit // { RequiresMountsFor = [ "/mnt" ]; })
        && unkept (unit: unit // { PartOf = [ "mover.service" ]; })
        && unkept (unit: unit // { BindsTo = [ "mover.service" ]; })
        && unkept (unit: unit // { Requisite = [ "mover.service" ]; })
        && unkept (unit: unit // { Conflicts = [ "mover.service" ]; })
        && unkept (unit: unit // { StopPropagatedFrom = [ "mover.service" ]; })
        && unkept (unit: unit // { StopWhenUnneeded = true; })
        && unordered home.systemd.user.services
        && bothLinux ? mycelium-balance
        && unordered bothLinux
        && drainFits drainingNode
        && inSeconds
        && lib.any refusesOnMac onMac.assertions
        && after onMac.launchd.agents.mycelium.config.ProgramArguments == null
        && (!readAtTheLock || joins && parses && says && reaches)
        && scan plainVm "Vm" == plainFields
        && lib.all (lines: scan lines "Vm" == plainFields) endedVms
        && lib.all (refusedFor (lines: structScan lines "Vm")) unread
        &&
          scan (map (line: if line == "struct Vm {" then "pub(super) struct Vm {" else line) plainVm) "Vm"
          == plainFields
        && named "Said" == lib.attrNames lending
        # Core writes every field of a lend but `name`: it lends by prefix.
        && named "VmSaid" == lib.sort lib.lessThan (lib.attrNames vm ++ [ "name" ])
        && named "Budget" == lib.attrNames lending.budgets.models
        && named "Price" == lib.attrNames lending.budgets.models.prices.a-model
        # The module leaves out a budget's prices where it has none, and
        # a lend's name always, so each is read as defaulted; a prefix
        # is too, which a lend by name leaves out. Serde reads every
        # other field core leaves out, each an Option, as none without
        # being told.
        && lib.elem "prices" (defaults "Budget")
        && lib.all (field: lib.elem field (defaults "VmSaid")) [
          "prefix"
          "name"
        ]
        # Only the field whose own line above is the attribute, past its
        # doc lines, is read as defaulted.
        && (structScan plainVm "Vm").defaulted == [ "requests_a_day" ]
        &&
          (structScan (changedVm 6 [
            "    #[serde(default)]"
            "    /// Counted a day."
          ]) "Vm").defaulted == [ "requests_a_day" ]
        &&
          (structScan (changedVm 7 [
            "    requests_a_day: u64,"
            "    most: u64,"
          ]) "Vm").defaulted == [ "requests_a_day" ]
        && (structScan (changedVm 6 [ ]) "Vm").defaulted == [ ]
        # A skipped field is never read from the file, so the scan leaves
        # it out, and the default above it stays its own field's.
        &&
          structScan (changedVm 7 [
            "    requests_a_day: u64,"
            "    /// Held beside the file."
            "    #[serde(skip)]"
            "    held: u64,"
          ]) "Vm" == {
            read = plainFields;
            defaulted = [ "requests_a_day" ];
          }
        && lib.all (struct: fields struct == shapes.${struct}) (lib.attrNames shapes)
        && sorted kindOption.type.functor.payload.values == sorted kinds.words
        && kindOption.default == kinds.unwritten
        && takes unsaid
        && writes unsaid filled
        && writes uncapped uncapped
        && warns "jitsusama.mycelium.lend.vms' agents- names no usd_a_day"
        && warns "${budgetWarned},"
        && warnsOf unwatched "jitsusama.mycelium.lend.budgets.models names no spend_watch,"
        && warnsOf unpriced "${budgetWarned},"
        && warnsOf alsoModels "jitsusama.mycelium.lend.vms' agents- names no usd_a_day"
        && !warnsOf forgeOnly vmWarned
        && refuses handsModels "jitsusama.mycelium.lend.vms hands a budget to a machine naming no usd_a_day"
        && takes (handsModels // { vms = map (machine: machine // { usd_a_day = 5; }) handsModels.vms; })
        && !warnsOf forgeOnly "jitsusama.mycelium.lend.budgets.forge"
        # Each lend warned of still meets every assertion, so its machine
        # builds and lends what it can.
        && lib.all (lend: evaluates (linux (both // { inherit lend; }))) [
          uncapped
          unwatched
          unpriced
          alsoModels
          forgeOnly
        ]
        &&
          lendWarned lending == [
            (
              "jitsusama.mycelium.lend.budgets.keyless names no prices and no spend_watch, "
              + "so mycelium refuses every model lent through it."
            )
          ]
        && lendWarned priced == [ ]
        && writes cacheUnpriced cacheUnpriced
        && lib.all (price: typeRefuses (lending // freeOf price)) [
          "input"
          "output"
          "cache_write"
          "cache_read"
        ]
        && reading (kindScan plainKind) == plainKinds
        && lib.all (refusedFor kindScan) unreadKinds
        # A kind the type takes, beside one it refuses, so the refusal is
        # the word's alone.
        && takes (withModels {
          kind = "models";
        })
        && typeRefuses (withModels {
          kind = "Forge";
        })
        && takes (
          lending
          // {
            vms = [
              vm
              (vm // { prefix = "builders-"; })
            ];
          }
        )
        && takes (withModels {
          paths = [
            "/v1"
            "/v1/files/*"
            "/v1/files/a.json"
          ];
        })
        && assertsAgainst { lend = lending; } "jitsusama.mycelium.lend needs jitsusama.mycelium.realm"
        && refuses (
          lending // { vms = [ (vm // { budget = "none"; }) ]; }
        ) "jitsusama.mycelium.lend.vms names a budget"
        && refuses (
          lending // { vms = [ (vm // { also = [ "none" ]; }) ]; }
        ) "jitsusama.mycelium.lend.vms names a budget"
        && takes (lending // { vms = [ (vm // { also = [ "keyless" ]; }) ]; })
        && refuses (
          lending // { vms = [ (vm // { hands = "none"; }) ]; }
        ) "jitsusama.mycelium.lend.vms names a budget"
        && takes (lending // { vms = [ (removeAttrs vm [ "hands" ]) ]; })
        # A forge's key tells its machines apart, so none is handed it.
        && refuses (
          lending
          // {
            vms = [ (vm // { hands = "forge"; }) ];
            budgets = lending.budgets // {
              forge = forge // {
                kind = "forge";
              };
            };
          }
        ) "jitsusama.mycelium.lend.vms hands a forge budget"
        && refuses (
          lending
          // {
            vms = [
              vm
              (vm // { prefix = "agents-big-"; })
            ];
          }
        ) "jitsusama.mycelium.lend.vms has two prefixes"
        && refuses (
          lending
          // {
            vms = [
              (vm // { prefix = "agents-big-"; })
              vm
            ];
          }
        ) "jitsusama.mycelium.lend.vms has two prefixes"
        && refuses (
          lending
          // {
            vms = [
              vm
              vm
            ];
          }
        ) "jitsusama.mycelium.lend.vms has two prefixes"
        # A prefix that would match every machine.
        && typeRefuses (lending // { vms = [ (vm // { prefix = ""; }) ]; })
        && typeRefuses (withModels {
          upstream = "/run/relay/agents.sock";
        })
        && typeRefuses (withModels {
          upstream = "./agents.sock";
        })
        && typeRefuses (withModels {
          host = "https://models.example";
        })
        && typeRefuses (withModels {
          auth_header = "Authorization: Bearer";
        })
        && typeRefuses (withModels {
          key = [ ];
        })
        && typeRefuses (withModels {
          key = [ "/tmp/models-key" ];
        })
        && typeRefuses (withModels {
          key = [ "${modelsKey}/../../tmp/models-key" ];
        })
        # A store path named as text, which no package keeps alive.
        && typeRefuses (withModels {
          key = [ "${builtins.storeDir}/00000000000000000000000000000000-models-key-1.0" ];
        })
        && typeRefuses (withModels {
          paths = [ "/*" ];
        })
        && typeRefuses (withModels {
          paths = [ "/v1/../admin" ];
        })
        && typeRefuses (withModels {
          upstream = "model-relay/../../agents.sock";
        })
        && typeRefuses (withModels {
          paths = [ "/" ];
        })
      );

  # The sources a table may name are the locked mycelium's own, read from its
  # source, since a name the node no longer knows makes it refuse the whole
  # table and every source falls silent with nothing failing.
  mycelium-table-names-mycelium-s-own-sources =
    holds "mycelium-table-names-mycelium-s-own-sources"
      "The sources a machine's stimuli table may name aren't the ones the locked mycelium's receptors read, as its Source::name names them."
      (
        let
          lines = lib.splitString "\n" (builtins.readFile "${self.lib.mycelium}/src/receptor.rs");
          named = lib.concatMap (
            line:
            let
              matched = builtins.match " *Self::[A-Za-z]+ => \"([a-z]+)\"," line;
            in
            if matched == null then [ ] else matched
          ) lines;
          sorted = lib.sort lib.lessThan;
        in
        named != [ ] && sorted (import ./sources.nix) == sorted named
      );

  # Agents of an account apart from the node's reach the home realm's node
  # through a socket of their own, in a folder made at boot for the node's
  # account alone to write, since the node refuses one another account
  # could change; a further realm's node answers no such agents, a machine
  # naming no account serves none, and a Mac, whose system makes no such
  # folder, an account naming no realm, and a system that makes the folder
  # for another account, are each refused for that alone.
  mycelium-serves-agents-of-another-account =
    holds "mycelium-serves-agents-of-another-account"
      "A workstation naming its agents' account doesn't give the home realm's node their socket in /run/mycelium with that account, gives one to a further realm's node or a machine naming none, a Mac or an account naming no realm takes one or is refused for something else, NixOS doesn't make /run/mycelium for the node's account alone, or takes a node whose account it doesn't make it for."
      (
        let
          socket = lib.escapeShellArgs [
            "--worker-socket"
            "/run/mycelium/home-worker.sock"
            "--worker-uid"
            "1001"
          ];
          folderOn =
            settings:
            (bareNixos [
              self.nixosModules.workstation
              { jitsusama.mycelium = settings; }
            ]).config.systemd.tmpfiles.rules;
          # Whether `home` is refused, and only for naming agents apart.
          refusedForAgentsAlone =
            home:
            !evaluates home
            && lib.all (
              check: check.assertion || lib.hasPrefix "jitsusama.mycelium.agentsUid needs" check.message
            ) home.assertions;
          # What a NixOS system whose account `someone` names agents apart,
          # with `settings` of its own, refuses of that.
          systemRefuses =
            settings:
            lib.any
              (check: !check.assertion && lib.hasInfix "someone sets jitsusama.mycelium.agentsUid" check.message)
              (bareNixos [
                self.nixosModules.workstation
                { home-manager.users.someone.jitsusama.mycelium = apartAgents; }
                { jitsusama.mycelium = settings; }
              ]).config.assertions;
        in
        lib.hasInfix " ${socket} " " ${apartAgentsNode} "
        && !lib.hasInfix "--worker" (toString apartAgentsLinux.mycelium-other.Service.ExecStart)
        && !lib.hasInfix "--worker" linuxNode
        && evaluates (linux apartAgents)
        && refusedForAgentsAlone (mac apartAgents)
        && refusedForAgentsAlone (linux {
          agentsUid = 1001;
        })
        && systemRefuses { }
        && systemRefuses { account = "another"; }
        && !systemRefuses { account = "someone"; }
        && lib.elem "d /run/mycelium 0755 someone root -" (folderOn {
          account = "someone";
        })
        && !lib.any (lib.hasInfix "/run/mycelium") (folderOn { })
      );

  # A machine's system pins each key that links to it, on either system, to
  # its own realm and machine, with a terminal for an attach; one naming
  # none authorizes nothing of mycelium's.
  mycelium-lets-a-link-key-only-link =
    holds "mycelium-lets-a-link-key-only-link"
      "A link key a machine names isn't pinned to `mycelium ssh` as the realm and machine it names, on NixOS or nix-darwin, can't have a terminal for an attach, a machine naming none authorizes a key, a realm or machine name opening with a hyphen is taken, a key of two lines is, or a key's last newline isn't dropped."
      (
        let
          key = "ecdsa-sha2-nistp256 AAAAone";
          pinning = {
            account = "someone";
            linkedFrom.personal.one = key;
          };
          keys =
            bare: role: settings:
            (bare [
              role
              { jitsusama.mycelium = settings; }
            ]).config.users.users.someone.openssh.authorizedKeys.keys;
          pinnedOn =
            bare: role:
            let
              given = keys bare role pinning;
            in
            builtins.length given == 1
            && lib.hasPrefix ''restrict,pty,command="/nix/store/'' (lib.head given)
            && lib.hasSuffix ''/bin/mycelium --realm personal ssh --from one" ${key}'' (lib.head given);
          # The machines' keys as the option gives them.
          linked =
            given:
            (bareNixos [
              self.nixosModules.workstation
              {
                jitsusama.mycelium = pinning // {
                  linkedFrom.personal.one = given;
                };
              }
            ]).config.jitsusama.mycelium.linkedFrom;
          # Whether the name's own assertion refuses a realm and machine so
          # named, read by its message so another assertion failing can't
          # stand in. Only a failed one's message is read, since some are
          # made only then.
          misnamed =
            realm: machine:
            lib.any
              (
                check:
                !check.assertion
                && lib.hasPrefix "Each realm and machine in jitsusama.mycelium.linkedFrom" check.message
              )
              (bareNixos [
                self.nixosModules.workstation
                {
                  jitsusama.mycelium = {
                    account = "someone";
                    linkedFrom.${realm}.${machine} = key;
                  };
                }
              ]).config.assertions;
        in
        pinnedOn bareNixos self.nixosModules.workstation
        && pinnedOn bareDarwin self.darwinModules.workstation
        && keys bareNixos self.nixosModules.workstation { } == [ ]
        # A name opening with a hyphen would reach mycelium as a flag.
        && misnamed "personal" "-h"
        && misnamed "-h" "one"
        && !misnamed "personal" "other-machine"
        # A key's second line would be one of authorized_keys' own, unpinned.
        # The option's own value is read, since NixOS's keys refuse it too
        # and nix-darwin's may not; a key read from its file keeps its last
        # newline, which is taken and dropped.
        && !(builtins.tryEval (builtins.deepSeq (linked "${key}\nssh-ed25519 AAAAtwo") true)).success
        && linked "${key}\n" == { personal.one = key; }
      );

  # An end of a link ends once the account's search path names another
  # build than the one its key started, for its dialler to start that one
  # (mycelium's src/install.rs), so a key that runs one build under a
  # path that names another ends and begins its link each minute. A
  # machine names the mycelium its link keys run in one option, core's
  # where it names none, and a system that holds the account's home
  # refuses a path that names another mycelium first, with both builds.
  # The named build is the one core gives a machine for its nodes, read
  # and never built, since a key's line and a refusal are only text.
  mycelium-link-keys-run-the-build-the-path-names =
    let
      source = self.lib.myceliumNamed;
      key = "ecdsa-sha2-nistp256 AAAAone";
      linked = {
        account = "someone";
        linkedFrom.personal.one = key;
      };
      # A workstation whose account's home is `home` besides its links
      # and whose system says `system` of mycelium.
      laid =
        bare: role: home: system:
        bare [
          role
          {
            home-manager.users.someone = home // {
              jitsusama.mycelium = links;
            };
          }
          { jitsusama.mycelium = system; }
        ];
      # The same on NixOS, linked from one machine.
      machine = home: system: laid bareNixos self.nixosModules.workstation home (linked // system);
      # Core's build and the named one, each of a machine's own system.
      core = machine: lockedFor machine.pkgs.stdenv.hostPlatform.system;
      named = machine: source.packages.${machine.pkgs.stdenv.hostPlatform.system}.default;
      path = build: builtins.unsafeDiscardStringContext (toString build);
      # Whether the one key line of `who` on `machine` runs `build` with
      # the words every link key is pinned to, the line read whole.
      runs =
        who: build: machine:
        map builtins.unsafeDiscardStringContext
          machine.config.users.users.${who}.openssh.authorizedKeys.keys == [
          ''restrict,pty,command="${path build}/bin/mycelium --realm personal ssh --from one" ${key}''
        ];
      # What `machine` refuses of its path and its keys, each message whole.
      refused =
        machine:
        map (check: builtins.unsafeDiscardStringContext check.message) (
          lib.filter (
            check:
            !check.assertion && lib.hasPrefix "jitsusama.mycelium.linkedFrom: the search path of" check.message
          ) machine.config.assertions
        );
      # Whether `machine` refuses a path naming `first` over keys that
      # run `keyed`, and nothing else of the two.
      refuses =
        first: keyed: machine:
        let
          said = refused machine;
        in
        lib.length said == 1
        && lib.hasInfix "the search path of someone names the mycelium ${path (first machine)} first" (
          lib.head said
        )
        && lib.hasInfix "link keys run ${path (keyed machine)}:" (lib.head said);
      # A home that puts the named build on its path ahead of core's, and
      # one that puts it behind.
      ahead = {
        home.packages = [ (lib.hiPrio (named plain)) ];
      };
      behind = {
        home.packages = [ (lib.lowPrio (named plain)) ];
      };
      naming = {
        linkEndFrom = source;
      };
      plain = machine { } { };
      one = machine ahead naming;
      # A machine whose keys go to an account it holds no home for.
      apart = bareNixos [
        self.nixosModules.workstation
        { users.users.another.isNormalUser = true; }
        {
          jitsusama.mycelium = {
            account = "another";
            linkedFrom.personal.one = key;
          }
          // naming;
        }
      ];
      onMac = laid bareDarwin self.darwinModules.workstation {
        home.packages = [ (lib.hiPrio (named (bareDarwin [ ]))) ];
      } linked;
    in
    holds "mycelium-link-keys-run-the-build-the-path-names"
      "A machine can't name the mycelium its link keys run, or a system that holds the account's home lets the keys run another build than the account's search path names first, or refuses where it holds no such home or lays no link key."
      (
        path (named plain) != path (core plain)
        && runs "someone" (core plain) plain
        && refused plain == [ ]
        && runs "someone" (named one) one
        && refused one == [ ]
        # The path names the node's build first and the keys stay core's,
        # on either kind of machine.
        && refuses named core (machine ahead { })
        && refuses named core onMac
        # The keys run the named build and the path stays core's.
        && refuses core named (machine { } naming)
        # The path's first is the one that wins the name, not the one
        # named last: a build put behind core's leaves core's first.
        && refused (machine behind { }) == [ ]
        && refuses core named (machine behind naming)
        # A machine that lays no link key has no end to loop.
        && refused (laid bareNixos self.nixosModules.workstation ahead { account = "someone"; }) == [ ]
        # A system that holds no home for the account reads no path,
        # whatever its keys run.
        && runs "another" (named apart) apart
        && refused apart == [ ]
      );

  # The words each link key is pinned to, read from every line a machine's
  # system writes rather than typed again, are ones the locked mycelium
  # takes, so a renamed action or flag, or one newly required, fails here
  # rather than at the first link or attach. Each line's are run as sshd
  # runs them for a login, with no command asked, which the action refuses
  # and keeps, naming the machine that line names: so the words parsed
  # whole, past clap's checks that a --help skips, and reached the action,
  # which links nothing, as the machine its line is for. The words alone,
  # as the node's flags are, so a Mac's check never builds the Linux
  # package the line names.
  mycelium-takes-its-link-key-s-words =
    let
      # So the words run here are the ones sshd would run.
      linePins = builtins.unsafeDiscardStringContext "${keyedFor}";
      mycelium = lib.getExe (lockedFor pkgs.stdenv.hostPlatform.system);
      # A key line's pinned words and the machine they name it from.
      read =
        line:
        let
          pinned = builtins.match ''.*command="([^ "]*)/bin/mycelium ([^"]*)".*'' line;
          from = builtins.match ".*--from ([^ ]+).*" (lib.elemAt pinned 1);
        in
        assert lib.assertMsg (pinned != null) "no link key line pins mycelium: ${line}";
        assert lib.assertMsg (
          lib.head pinned == linePins
        ) "the link key line pins ${lib.head pinned}, not the locked mycelium ${linePins}";
        assert lib.assertMsg (from != null) "the link key line names no machine: ${line}";
        {
          words = lib.filter (word: word != "") (lib.splitString " " (lib.elemAt pinned 1));
          from = lib.head from;
        };
      logins =
        assert lib.assertMsg (keyLines != [ ]) "a machine linked from one is given no key line";
        map read keyLines;
      login =
        { words, from }:
        ''
          log_in ${lib.escapeShellArg from} ${lib.escapeShellArgs words}
        '';
    in
    # Kept in Nix because the locked mycelium and the words its key lines
    # pin come from this evaluation, and a script of its own would only be
    # handed them back as words.
    pkgs.runCommandLocal "mycelium-takes-its-link-key-s-words" { } ''
      # A login on one key line's words, its refusal held to the machine the
      # line names, each in a home and state of its own.
      log_in() {
        from=$1
        shift
        rm -rf home state
        mkdir -p home state/mycelium
        ended=0
        env -u SSH_ORIGINAL_COMMAND HOME="$PWD/home" XDG_STATE_HOME="$PWD/state" \
          timeout -k 10 60 ${mycelium} "$@" < /dev/null > said 2> told \
          || ended=$?
        # mycelium's errors end 1, its refusal among them, and words it
        # can't read end 64 (its `asked_wrongly`), not clap's own 2; the
        # record kept below says which error it was.
        case $ended in
          1) ;;
          0) echo "mycelium took a login on $from's link key words"; cat said told; exit 1 ;;
          # timeout ends 124 on its TERM, and 137 once it kills a run that
          # ignored that, as a kill from outside, the builder's memory say,
          # also ends.
          124 | 137) echo "mycelium hung, or was killed, on a login on $from's link key words"; cat told; exit 1 ;;
          *) echo "mycelium ended $ended on a login on $from's link key words"; cat told; exit 1 ;;
        esac
        # Each refusal is a JSON object of its own line, read by its fields,
        # so neither its layout nor another field's text decides. mycelium
        # writes `asked` on every refusal, null where no command was asked.
        # jq's own words on a file it can't read stay in the log.
        kept=state/mycelium/refused-keys.jsonl
        ${lib.getExe pkgs.jq} -e --arg from "$from" \
          'select(.from == $from and has("asked") and .asked == null)' "$kept" > /dev/null || {
          echo "mycelium didn't take $from's link key words:" "$@"
          cat told
          exit 1
        }
      }
      ${lib.concatMapStrings login logins}
      touch $out
    '';

  # The changes reader asks each realm's node what its cells want read and
  # hands it what was found, in mycelium's words and not its own: its unit
  # gives the source and the realms, and sense-reader's round.rs the words
  # between them. So the locked mycelium is run on both for every realm,
  # with no node to answer: words it takes end 1 on a first line that
  # opens `mycelium: no node answers at `, which is how round.rs knows a
  # node that gave no answer from any other failure of mycelium's, and
  # words it doesn't end as a usage error. Every error of mycelium's
  # ends 1, so what it said is held too: a source or a realm it won't
  # take would end 1 as well. A reader ahead of the mycelium that hears
  # it fails here then, not as rounds that each say nothing was read. It
  # proves the words parse, not what a node does with them. The words
  # between the realm and the source are written here as round.rs writes
  # them, and sense-reader's own rounds hold round.rs to the same ones
  # (its tests/round.rs), so one that changes there is changed here.
  # What the reader says of itself (`receptors say`, its stand.rs) is
  # held in its form and in its own source. The form, with no count
  # where every daemon says three, is run for a source every mycelium
  # locked here knows, each way a reader may stand: mycelium writes a
  # receptor's file itself, asking no node, so a saying it takes ends 0
  # with the file holding that state and no count, and one it doesn't
  # ends as a usage error. The reader's own words, of `changes`, are run
  # too, each way it may stand, and held to one of the two ends a round
  # is built for: the locked mycelium takes them as it takes the form,
  # or, being from before a receptor could be of `changes`, ends at once
  # as a usage error (64) that writes no receptor's file, which leaves a
  # round no shorter and is said once a day. Either passes, so a lock
  # that comes to take them needs nothing changed here; a mycelium that
  # hung on them, ended otherwise, or took them and kept no file fails.
  # What it says of a node it reached that gave no answer is held as
  # well, since round.rs takes that as a node that may be starting too:
  # the reader's ask of what cells sense is run against a stand-in at
  # the node's own socket that takes the ask and never answers, and one
  # that takes it and hangs up. Each ends 1 on a first line round.rs
  # reads as no answer: `the node at ` its socket ` didn't answer
  # within `, and `the node hung up `, or that with ` at ` and the
  # socket as mycelium says it of a worker socket, should it come to
  # say it so of this one. Only the ask whose silence a round gives
  # time is run so; a node that doesn't take what was found ends a
  # round short whatever mycelium says of it.
  mycelium-takes-the-changes-reader-s-words = readersWordsTaken "changes" sensingReader;

  # The refs reader asks in the same words of its own source, which a
  # node knows only by the table a machine says. That the locked
  # mycelium takes `refs` as a word is what this holds; what a node on
  # an older table answers is mycelium's `receptors wants` to say, and
  # it says no line for a word no unit opens with, so such a node's
  # reader reads nothing until the node takes the table naming it.
  mycelium-takes-the-refs-reader-s-words = readersWordsTaken "refs" (
    toString refsReading.systemd.user.services.sense-reader-refs.Service.ExecStart
  );

  # The typed reader asks in the same words of its own source, for the
  # home realm's node alone.
  mycelium-takes-the-typed-reader-s-words = readersWordsTaken "typed" (
    toString typedReading.systemd.user.services.sense-reader-typed.Service.ExecStart
  );

  # The runs reader asks in the same words of its own source, which a
  # node knows only by the table a machine says, as it does `refs`.
  mycelium-takes-the-runs-reader-s-words = readersWordsTaken "runs" (
    toString runsReading.systemd.user.services.sense-reader-runs.Service.ExecStart
  );

  # What a link key reaches here is what core names below: each ask a
  # linked machine may make, each kind of frame its link may carry and each
  # kind of word of a quest shared over it, as the locked mycelium's
  # `ssh --acts` lists them. So one mycelium gains fails here until it's
  # read and named, rather than reaching every linked machine unseen, and
  # one named that mycelium no longer lists fails too, so the list stays
  # true. Order is not reach, so it isn't held. The list must pass at each
  # lock main's could come to hold: its own, each lock lock-follows could
  # open, and each lock a revert could take it back to while a round of
  # the merge net is open over a later one. That revert is a hand's, of
  # whoever merged the lock the round laid a red to: since 7 December
  # 2026 the net reverts nothing. It is worth landing only where it fails
  # nothing new, this check among the rest (tools/merge-net/lock-after.txt
  # says the like of omni's routes). So an act read and named ahead of
  # the lock that first brings it is coming, let be at each of those locks
  # that doesn't reach it: its letBeAt. There alone its absence isn't
  # straying, so its name lands on main before the lock-follows lock that
  # brings it, and no hand touches the lock. At any other lock it's held
  # as named, so a lock that doesn't reach it fails, and one that reaches
  # it and a later one that drops it fail as for any named act. Naming an
  # act in coming, or a lock in a letBeAt, makes no lock newly fail where
  # its letBeAt names each such lock that doesn't reach it. The build says
  # each coming act the lock reaches, owed its move up into named, its
  # comment read again at main's lock then, since it may have changed on
  # its way. That move, or a lock taken from a letBeAt, waits until each
  # lock main's could come to hold reaches the act. One road needs no
  # coming: an act named in the one change that cuts the lock by hand to a
  # main that brings it, so name and lock land as one merge. It holds
  # where lock-follows only moves the lock forward from there, as it does
  # following a ref of passed mains and doesn't following the newest with
  # none, and it is taken only once any round of the net still open over
  # the lock before it has passed, so no revert of that lock is still to
  # come. A revert of the hand-cut merge, a hand's as any revert is,
  # takes name and lock back together while nothing since has rewritten
  # the lock's lines; once a later lock has, the hand that edits the lock
  # back takes the name out in the same change. One that doesn't fails
  # here, named and no longer reached, so the road never lets an act be
  # reached unnamed. A lock-follows lock can't take it, as it changes the
  # lock alone. Which locks a revert could take main's back to is held by
  # reading alone, as the build can't see the net. Each way of straying is
  # shown to fail first, beside the list against itself, which must pass,
  # the coming acts' selection over a stand-in, as the real list may be
  # empty. That the real call reads the coming acts at the locked rev is
  # held by reading, as a second lock can't be replayed.
  # The acts are listed with the realm and action every key line a
  # machine's system writes runs mycelium with, its --from and the machine
  # named dropped for --acts. Every such line, one for each machine linked,
  # is held whole to sshd's options, the locked mycelium's own path, those
  # words with its machine's --from and that machine's key, so an option, a
  # flag, another program or a line more or less fails here too, each such
  # way shown to fail first. It proves which acts a key reaches, not what
  # each does or carries, which mycelium's own tests prove.
  mycelium-link-key-reaches-what-core-names =
    let
      program = builtins.unsafeDiscardStringContext (lib.getExe keyedFor);
      # The lines core owes the machines linked, in no order, since order
      # is not reach.
      # The realm and action every key line runs mycelium with, which
      # --acts is listed with too, so the two can't drift apart.
      linkWords = [
        "--realm"
        "personal"
        "ssh"
      ];
      owed = lib.mapAttrsToList (
        machine: key:
        ''restrict,pty,command="${program} ${lib.concatStringsSep " " linkWords} --from ${machine}" ${key}''
      ) linkKeys;
      strays = lines: lib.sort lib.lessThan lines != lib.sort lib.lessThan owed;
      widened = from: to: map (lib.replaceStrings [ from ] [ to ]);
      acts = linkWords ++ [ "--acts" ];
      named = [
        "ask link"
        "ask attach"
        "ask attach-hosted"
        # Another machine asking to join, through this one, the session
        # held by an id on a third, by the words this machine's node says
        # join it. The third's name and the hold's id are the asker's only
        # words, each refused unless shaped as what it names, and they
        # only pick: the words that run are the node's own, built from the
        # way its own link reaches the third, so a third no link of this
        # node's reaches now, or a hold its node doesn't read there, is
        # joined by no one. It is served only to the machine that made this
        # one. The asker is the machine its key's line names with --from,
        # and it is served where that name is the one this machine's node
        # keeps as its maker, a record laid as the machine was made; one
        # kept on the first word of an end that said it made this machine
        # names no maker until a hand has checked it. A machine nothing
        # made refuses every such ask before its node is asked of any
        # session, and a refusal is kept beside the node's record. Read at
        # mycelium 2ecf2e1c, where it came in, and again at 067520f6, the
        # lock it is named with.
        "ask attach-on"
        # Another machine carrying a stream to a terminal of this account
        # that waits to be joined back by a token. The ask's one word is
        # the token, sixteen digits of lowercase hex, refused unless so
        # shaped, and it only picks. The stream goes to the socket named
        # for it in this realm's held folder. A terminal binds that socket
        # for one connection inside a bound, and it goes at the first
        # connection, at the bound or at the terminal's end, so a token
        # works once. The process sshd started copies bytes both ways and
        # reads neither, and the node carries none. A token no terminal
        # waits by is refused in one sentence. Which key asks is not
        # weighed: any key pinned here may ask, and the token alone, 64
        # bits this machine drew, picks who joins. So whoever holds a
        # pinned key and learns a token by another road would join in the
        # asker's place, be drawn in that terminal and read what is typed
        # there. At the head it came in with, no terminal binds such a
        # socket outside the tests, so the ask reaches nothing there. Read:
        # `asked` and `acts` of mycelium/src/ssh.rs,
        # mycelium/src/hold/back.rs and `attach_back` of
        # mycelium/src/main/piped.rs. Not read: the tests.
        "ask attach-back"
        # Another machine sending parts of a carried session's scratch,
        # raw bytes over a stream of its own that carries nothing else.
        # The ask holds no word but the realm, and a part's line names a
        # quest, a session and a file's bare name, never a path: this
        # machine alone chooses where a part lies, under that quest's
        # scratch in a folder by the asker's name, opened through no
        # link. It takes a part only as a done file names it, with those
        # bytes and that sum, which this machine already holds in the
        # handover of the machine its key's line names with --from; so a
        # key drops here no file a share of that quest didn't say first,
        # and no more of one than its done file says. It reads its disk
        # before it takes a byte and refuses what would fill it, lands
        # two such streams at once and one from any machine, and what it
        # lays is its group's to read. Read at mycelium/src/bulk, where it
        # came in; mycelium/protocol/the-bulk-road.md says the whole.
        "ask bulk"
        # The lines a pinned key may say on the stream its `bulk` ask
        # opened, each one line of JSON under 1024 bytes, read by the
        # process sshd started for it and never by its node. A `part`
        # and a `chunk` are a sender's, and reach what `ask bulk` above
        # says and no more. A `fetch` is a stream's first line and no
        # line after it: it names a hypha and a session, never a path
        # or a machine, and has this machine send the key's machine that
        # session's parts in place of landing any. It is sent only the
        # parts a done file in this machine's own handover of that hypha
        # names, the session's own, each a plain file of one name read
        # through no link from the folder this machine keeps its own
        # parts in; and only where the carry that wrote that done file
        # is marked beside it as going to the machine the key's line
        # names with --from, by a mark no older than the done file and
        # naming its hash, which a node lays once its judge of what
        # leaves a machine let the carry be made. Whatever is unlike is
        # refused in one sentence, which says nothing of what is held.
        # Once a fetch is served the key's lines are a landing end's
        # answers, which move only where in those parts the sending goes
        # on from. A stream that fetches is counted among those this machine
        # lands: two at once, one a machine. So by a `fetch` a key reads
        # from here what a send of that carry would have sent its
        # machine, and no other file. The mark and the done file lie in
        # folders the hypha's sessions write, so a session that writes
        # both has parts it laid itself read by the machine it marked,
        # unjudged: it waits on a record of its carries that the node
        # alone writes. Read: `Sent` and `Fetch` of
        # mycelium/src/bulk/lines.rs, `land` of
        # mycelium/src/bulk/landing.rs, mycelium/src/bulk/serving.rs,
        # `goes_to` of mycelium/src/bulk/going.rs and `opened` of
        # mycelium/src/bulk/sending.rs; mycelium/protocol/the-bulk-road.md
        # says the whole. Not read: the tests.
        "bulk part"
        "bulk chunk"
        "bulk fetch"
        "frame Hello"
        "frame Have"
        # Another machine saying a message. What this machine's
        # end takes of one is not read here but for one thing the
        # lock at 2e5b12ae brought, read once for this record in
        # `message_refused`, `speaks_as`, `holds_name`,
        # `long_gone`, `hear_ended` and `let_go_unnamed` of
        # src/link/mod.rs and in src/link/last_words.rs, and
        # held by no check: a lock that changes it fails nothing
        # here. From a worker, a line whose sender holds no
        # presence through the link waits for one and is taken
        # only once it stands, at that lock as before it. From
        # that lock one signed by a name that a session gone from
        # that worker answered to, among those this machine's
        # store still keeps as gone, is taken as it comes, as
        # that session's last words, and the log says the first
        # such line of each name. It is weighed last: a line this
        # machine already holds, one that steers its sessions,
        # one that goes beyond a worker and one that withdraws
        # another's are each refused before it, in the order
        # they were. So is one signed by a name a session
        # elsewhere answers to, but only while this machine
        # holds a presence of that session that holds the name:
        # `speaks_as`, which says so, and `holds_name` and
        # `long_gone`, which it asks, are the same line for
        # line. By those two a presence holds a name only while
        # it stands: its session's own id for as long, and any
        # other name of it until its machine has been seen out
        # of reach ten minutes. What says a presence stands was
        # not read. So a name both a session gone from the
        # worker and a session elsewhere answered to is taken as
        # the worker's once no presence of the other holds it,
        # which for a name that is not its id is ten minutes
        # after its machine went out of reach, that session
        # living on. The names are read from the store at a
        # link's first need of them and stand a minute, or until
        # the link lets them go, which `let_go_unnamed` does as
        # it lets a presence go and `hear_ended` did at
        # 2e5b12ae at each word
        # that a session ended that the end does not hold back,
        # whether the link kept that session or not: the
        # store's `remove_presence`, asked first, is no fault
        # where none was kept (src/store/folders.rs). So a
        # worker could have them read at every line there, and by the
        # comment of last_words.rs that read is every machine's
        # week of sessions on disk, on the thread every link
        # shares. Which links share that thread where the end
        # runs in a process SSH started was not read, nor what
        # such a read shows as: the one log line named here is
        # the first such line of each name. At 1a6767d9, the
        # lock core took after 2e5b12ae, `hear_ended` changes
        # for that (#1808 there), read in its lines: it lets
        # the names go
        # only where the store's count of what moved in
        # presence differs across its `remove_presence`, and by
        # the comment over that count in src/store/mod.rs a
        # call that finds no presence to let go leaves it where
        # it was. What moves the count in the folders was not
        # read, nor what else moves it between the two reads.
        # So, where that comment holds, a word that a session
        # ended that the link never kept has the names read
        # anew no more, and one that lets a presence go still
        # does. Before that, in
        # four lines more, what the end told for a list alone
        # forgets the session (`tells_shown`, of
        # src/link/shown.rs, which that lock brings and which
        # was not read). The other five
        # runs named above are the same line for line at
        # 1a6767d9, src/link/last_words.rs changes in comment
        # lines alone, which add one sentence and leave the
        # words leaned on above as they were, and the comment
        # of `Housed` is the same. At 0a260dcc, the lock after
        # that, `message_refused`, `speaks_as`, `holds_name`,
        # `long_gone` and `let_go_unnamed` are the same line
        # for line and src/link/last_words.rs is unchanged.
        # `hear_ended` gains one line, which takes the session
        # out of `shown_refused`, and a clause in the comment
        # over it; it lets the names go as it did at 1a6767d9.
        # The comment of `Housed`, and `Housed` itself, are
        # the same line for line there. At e677cd1b, the lock
        # after that, those five runs and `hear_ended` are the
        # same line for line, src/link/last_words.rs is
        # unchanged, and the comment of `Housed` and `Housed`
        # itself are the same line for line. At fd9bbbe6, the
        # lock after that, `speaks_as`, `holds_name`,
        # `long_gone`, `let_go_unnamed` and `hear_ended` are
        # the same line for line, src/link/last_words.rs is
        # unchanged, and the comment of `Housed` and `Housed`
        # itself are the same line for line.
        # `message_refused` changes in one arm, read: a line
        # said again in other words under an id this machine
        # keeps as another's is refused as it was, as a line
        # this machine already holds, before the rest is
        # weighed, and what is taken changes in nothing. What the log says of it changes: where
        # the line is the kept word with nothing but its
        # label gone (`bare_of_its_label`), the first
        # sixteen such lines of a link in ten minutes are
        # said whole and those past them counted, the count
        # said with the next line said whole, by the clock
        # or as the link ends (src/link/other_words.rs,
        # which that lock brings, read above its tests).
        # Any other words under such an id are said each,
        # as before, and so is such a line that waited for
        # its sender's presence, as its wait ends. The count
        # is kept in the end's memory alone, nothing of it
        # on disk: an end killed before it says its count
        # loses it, and a lock taken back leaves none. At
        # 30b97ba2, the lock after that, src/link/mod.rs
        # changes above its tests in two comments of
        # `run_paced` and no other line, so `speaks_as`,
        # `holds_name`, `long_gone`, `let_go_unnamed`,
        # `hear_ended`, `message_refused`, the comment of
        # `Housed` and `Housed` itself are the same line
        # for line, and src/link/last_words.rs and
        # src/link/other_words.rs are unchanged. At
        # 0e700f48, the lock after that, src/link/mod.rs
        # changes above its tests in one line, which names
        # a new file, and in the comments of `link_stands`
        # and `left_now`, so the same runs, the comment of
        # `Housed` and `Housed` itself are the same line
        # for line again, and both files are unchanged. At
        # 2679d37e, the lock after that, the same runs,
        # the comment of `Housed` and `Housed` itself are
        # the same line for line once more, and both
        # files are unchanged. `hear`, which each frame
        # heard goes through, changes, read: on a link
        # with the machine that keeps copies, a frame
        # that machine says other than its hello, what it
        # says of its machine and what it says of a quest
        # is let go there, unanswered, ahead of all said
        # here; on any other link it is as it was. At
        # a6933860, the lock after that, `speaks_as`,
        # `holds_name`, `long_gone`, `let_go_unnamed`,
        # `hear_ended`, `message_refused`, `hear` and
        # `Housed` itself are the same line for line, no
        # line src/link/mod.rs changes above its tests is
        # of the comment of `Housed`, and
        # src/link/last_words.rs and
        # src/link/other_words.rs are unchanged. At
        # 4ca59574, the lock after that, the same again:
        # those eight are the same line for line, no
        # line src/link/mod.rs changes above its tests is
        # of the comment of `Housed`, and both files are
        # unchanged. At 7b286a57, the lock after that,
        # the same once more: those eight are the same
        # line for line, no line src/link/mod.rs changes
        # above its tests is of the comment of `Housed`,
        # and both files are unchanged. At d5644838,
        # the lock after that, src/link/mod.rs and both
        # of those files are unchanged whole. At
        # cef8b39f, the lock after that, `speaks_as`,
        # `holds_name`, `long_gone`, `let_go_unnamed`,
        # `hear_ended`, `message_refused`, `hear` and
        # `Housed` itself are the same line for line,
        # no line src/link/mod.rs changes above its
        # tests is of the comment of `Housed`, and
        # both files are unchanged. At 20a538cd, the
        # lock after that, `speaks_as`, `holds_name`,
        # `long_gone`, `let_go_unnamed`, `hear_ended`,
        # `hear` and `Housed` itself are the same line
        # for line, the comment of `Housed` is the
        # same, and both files are unchanged.
        # `message_refused` changes in three lines,
        # read with `said_by_its_node` and
        # `named_past_its_hello`, both new. A
        # worker's message signed `mycelium@` and
        # the worker's machine, each `-` an `_`,
        # letter for letter, is taken as it comes,
        # with no presence asked of it, where more
        # than its
        # hello names the worker: its link is proved,
        # or a provider's program this node runs
        # reached it. By the comment read that is the
        # name a worker's own node says its lines
        # under, and a session signs nothing so by
        # its node, which refuses a client any name
        # with an `@`; what refuses it there was not
        # read. Such a line is judged behind all a
        # worker's line is held to, and the log says
        # the first of a link.
        # At 346ed52c, the lock after that,
        # `speaks_as`, `holds_name`, `long_gone`,
        # `let_go_unnamed`, `hear_ended`, `hear`,
        # `message_refused` and `Housed` itself are
        # the same line for line, the comment of
        # `Housed` is the same, and both files are
        # unchanged. `named_past_its_hello` is gone,
        # and `said_by_its_node` asks
        # `held_to_its_name_ahead` in its place, the
        # name first: read whole at that lock, as
        # the record of who starts says above.
        # `named_past_its_hello`, read again in
        # 20a538cd's own lines, said yes over every
        # link a key proved, every line of the node's
        # file of SSH links (which `proved` counted
        # with those, though the sentence above names
        # them not), and every provider's program
        # this node runs. So such a line is taken as
        # it comes over fewer of those at this lock.
        # Over a link
        # a key proved, only where a hand pinned
        # that key or the machine that made this
        # one passed on the way it was pinned from
        # (`its_maker_passed_its_way_on`, read in
        # its own lines). Over any other, only
        # where a make of this node's booked the
        # worker under its name, or this end runs in
        # its node, as a link the node keeps, and
        # this node's own
        # dial went to a place that is the name or
        # by a line its file of SSH links names so.
        # A key pinned from another machine's way, a
        # line its file names nothing for and a
        # provider's program no make booked name a
        # worker so no more. By the comment of the
        # run a booked machine is one this node's
        # own dial by a provider's program reaches,
        # which `named_past_its_hello` took; what
        # sets `booked` was not read again, so that
        # no link is gained rests on that comment.
        # Not read: how
        # long the store keeps a session as gone, a
        # week by that comment, and how many; what writes a
        # session's names into the store, and so whether a
        # worker's own word can make a name one that a session
        # gone from it answered to; where a taken line is
        # handed on, and so what a node older than the end that
        # took it does with one, or what stays of a line taken
        # once the lock is taken back; and
        # src/link/ahead.rs, which the same lock brings, by
        # whose comment a link says once more, behind a
        # presence, a line of its own sessions that went ahead
        # of its sayer, the far end judging it afresh, and
        # which changes again at 1a6767d9, with the runs of
        # src/link/mod.rs that say such lines again, and is
        # unchanged at 0a260dcc, at e677cd1b, at fd9bbbe6,
        # at 30b97ba2, at 0e700f48, at 2679d37e, at
        # a6933860, at 4ca59574, at 7b286a57, at
        # d5644838, at cef8b39f, at 20a538cd and at
        # 346ed52c.
        # When an
        # end takes this turns on where it runs. By the comment
        # of `Housed` in src/link/mod.rs, the same at
        # 2e5b12ae, the lock before it and 1a6767d9, an end
        # of a link another machine dialled runs
        # in a process SSH started, apart from its node: the
        # key's line names the lock's build (`system.nix`), so
        # a link dialled after the switch that brings the lock
        # has such an end with this, and one dialled after the
        # switch that takes the lock back has it without. That
        # line says only what the next dial runs: an end that
        # stands at a switch stays the build it was started as
        # until its link drops, either way, and nothing read
        # here ends one at a switch. An end its node keeps takes
        # it when the node next starts as a build that holds it.
        # A Mac's node
        # does at the switch, which changes its agent's file
        # (`units.nix`). A node on Linux does at its next start,
        # which no switch brings, and it starts as the build its
        # own link names where a take pointed it at one, as the
        # lock's otherwise. So a lock taken back leaves this
        # with each dialled end that stood at the switch until
        # its link drops, and with a node on Linux until it
        # starts as a build without it, and a take that stands
        # decides which build that is: `home.nix` says how to go
        # back from one. So the way back from that lock has
        # three parts: the switch; on Linux a start of the node
        # as a build without it, which the switch does not
        # bring; and, for each dialled end that stood at the
        # switch, a drop of its link. The machine that dialled
        # keeps that link standing, and by the key's line a dial
        # made after the switch runs the build then named. What
        # drops such a link from this side, and whether a link
        # made again is dialled afresh, was not read.
        "frame Message"
        # From 5e529f18, the lock core took after 71f90dc9, a
        # presence and a patch each say two words more beside the
        # body, `held_before` and `returning`: the holds a
        # session stood in before the one it is held by now, and
        # how bringing it back after a boot stands, as its own
        # machine's node says them. Read in src/link/before.rs
        # above its tests and where src/link/mod.rs lays them
        # (`stamped`): the hearing end keeps them in the body
        # under the link's own names, in place of anything the
        # presence says of itself there, each hold only where it
        # is shaped as a hold's id, eight at most, and a return
        # without its node's own sentence. That file's header
        # says they grant nothing in mycelium: no judge, look or
        # placement there reads a return heard, and a join of a
        # hold so named meets its machine's judge as any join
        # does. That is the header's word, held by no check of
        # core, and core's own portal does read a row's
        # `returning`, of whichever machine the row is, to end a
        # wait (`let_go` of modules/portal/src/coming.rs);
        # whether a return heard over a link is the word such a
        # row shows was not read. An end older than this lock
        # says neither, and what one says in another shape is
        # read as none. An end of this lock leaves each out where
        # it has none to say, and the frames of 71f90dc9, read as
        # that lock was cut, refuse no word they don't know. Not
        # read: what a body kept under those names does once the
        # lock is taken back, who draws them, and the tests.
        # From 725f8558, the lock core took after 5e529f18, an
        # end says those two words. The record above says a
        # presence and a patch say them from 5e529f18, and that
        # is more than its code held: the frames had the words
        # there, and the three places of src/link/mod.rs that
        # lay a presence or a patch of this machine's own
        # sessions set each empty, which a frame leaves out. So
        # an end of 5e529f18 says neither, as an older one does.
        # An end of this lock lays what its own node last
        # answered an ask of `Returns` (src/link/returns.rs,
        # new, read whole): asked beside who started each hold,
        # of a held session alone, of one this link leaves
        # untold not at all, no oftener than every thirty
        # seconds unless its hold changed, and the return
        # without the node's own sentence. An ask the node
        # didn't answer moves nothing: what it last said stands,
        # and an end whose node never answered says neither
        # word. A node too old to know the ask is one such, by
        # the comment over `Unasked` of src/link/started.rs,
        # whose `answered` was not read; the end says each
        # cause once until the node answers. So a machine
        # linked to an end of this lock whose node answers hears
        # them, and whether the row core's portal reads shows a
        # return heard over a link is still not read.
        # The same lock keeps a lent machine's word of who
        # started a hold, which the lock before it dropped
        # whole (`starter_kept` of src/link/mod.rs, which
        # `stamped` there calls; the run of that name in
        # src/node/mod.rs is another): kept unless this
        # machine's rows show that address on a machine other
        # than the one speaking (`shown_off` of
        # src/link/usable.rs, read: this machine's living
        # sessions, another machine's presences, and those of a
        # machine out of reach too long to count). An address
        # shown nowhere is kept. One not kept is said once while
        # a link stands. The hearing end judges it as the
        # presence is heard. No line of core holds that
        # condition, and no check of core would fail were it
        # another. These of core read a row's `started_by` and
        # weigh nothing of where the node read it:
        # `started_under` of modules/cadence/src/fan_out/led.rs,
        # `startedOf` and `ownerOf` of the mycelium map as it
        # stood then (its lineage.ts and reach.ts, which the map
        # by talk has since cut to what it draws: neither is
        # there now), and `opened_on` of
        # modules/pain-points/src/hear/route.rs. `madeOf` of
        # modules/mycelium/site/lineage.ts and `bookedOf` of the
        # page of what each cell is for, as it stood then (its
        # joins.ts, gone with the page), read
        # `started_by_from` beside it. Twenty files of core
        # outside its tests and this one say `started_by`; those
        # five were read, in those runs alone. What
        # `started_by_from` says of a word so kept was not read,
        # nor were the tests.
        # At 590427ac, the lock core took after 725f8558,
        # src/link/usable.rs and src/link/started.rs are
        # unchanged, and `starter_kept` and `stamped` of
        # src/link/mod.rs are the same line for line.
        # src/link/returns.rs, 48 lines in and 7 out, was read:
        # a word of a session's return that the node says in a
        # shape this end can't read is told on as none said,
        # beside what the end could read; a session left with
        # neither word is kept as one the node said nothing of;
        # and the end says the first such word once while its
        # link stands, by its key and its session and never by
        # what it said (`kept` and `unread` there, and the one
        # run of src/link/mod.rs above its tests that changes).
        # A return gains two words on its own machine: who
        # begins the session again, and why no look of its node
        # does (`begins` and `cause` of `Returning` in
        # src/record.rs). What a node of this lock answers an
        # ask of `Returns` sets both to none, as it does its
        # own sentence (src/node/returning.rs, those lines read
        # and no others of that file), so an end whose node is
        # this build lays neither by that answer; core lets an
        # end sit beside a node of another build, and what such
        # a node answers was not read. An end that hears either
        # word beside a presence keeps it at this lock, by the
        # words of a later commit of mycelium (542fbd74, which
        # drops them on both hearing sides) and by no read made
        # here. What a machine linked to such an end hears is
        # otherwise what the record above says, less any word
        # its end could not read.
        # At c730195c, the lock core took after 590427ac,
        # src/link/usable.rs, src/link/started.rs and
        # src/link/returns.rs are unchanged, and `starter_kept`
        # and `stamped` of src/link/mod.rs are the same line
        # for line. A return gains a third word on its own
        # machine, the fence its session ran in (`ran` of
        # `Returning` in src/record.rs), said wherever who
        # begins it is (src/node/returning.rs, its changed
        # lines read). The node's answer to an ask of `Returns`
        # sets it to none with the other two (`returns_told`
        # there). Two functions that hear a return now set all
        # three to none, by their changed lines, read: `kept`
        # of src/link/before.rs, an end's, of a return heard
        # beside a presence, and `returning_as` of src/mesh.rs,
        # a node's, of the row it makes from a presence another
        # machine wrote. So what the entry above says an end of
        # 590427ac keeps, `kept` of this lock drops. Whether
        # another line of this lock lays any of the three in a
        # far session's row was not read, nor was a node of an
        # older main beside an end of this lock. src/mesh.rs
        # gains a case of its row saying none of the three,
        # read; a case of `kept` was not looked for.
        # At 868c1bfc, the lock core took after c730195c, no
        # line of src/link/usable.rs, src/link/started.rs or
        # src/link/returns.rs differs, and `starter_kept` and
        # `stamped` stayed in src/link/mod.rs, where 4,776
        # lines left it, each compared whole and found as it
        # was. Nothing else of this lock's 69 changed files of
        # src was read for a return's three words.
        # At 376b1744, six mains past 868c1bfc:
        # src/link/started.rs and src/link/returns.rs are the
        # same bytes at both, and the two `starter_kept` and
        # `stamped` of src/link/mod.rs the same lines.
        # src/link/usable.rs gains 9 lines and loses 8, read:
        # `Reached::said` takes the addresses a presence is
        # judged by from `forage::judged_by`, 64 at most, the
        # first listed, the session's own and of the others
        # those listed last, where it took the first 64 of
        # `forage::addresses`; its other changed lines are
        # comments. Which session a return is said to reach,
        # where a presence lists more than 64, no check of
        # core holds. No other file this lock changes was read
        # for a return's three words.
        # At 9239eae0, 51 mains past 376b1744:
        # src/link/started.rs, src/link/returns.rs,
        # src/link/usable.rs, src/link/before.rs and src/mesh.rs
        # are the same bytes at both, and `stamped` of
        # src/link/mod.rs the same lines. The link's
        # `starter_kept` left src/link/mod.rs for
        # src/link/presence/heard/kept.rs, its 22 lines the same
        # but for `pub(in crate::link)` before the first; the
        # test's function of that name stayed, the same 8 lines.
        # src/record.rs gains four lines, read: `KeptTwice` of
        # `Cause`, for a session two of its node's lines each
        # name as theirs, which no look begins while both stand.
        # src/node/returning.rs gains 89 lines and loses 32,
        # read: a session two of its node's lines each name is
        # told apart (`kept_twice`) and begun by no node
        # (`KeptTwice`), a session's fence is the strictest any
        # of its lines ran in, and `returns_told`, which sets a
        # return's words to none for another machine, is line
        # for line as the lock before had it. No other of the 182 files of src this
        # lock changes was read for them.
        "frame Presence"
        "frame Patch"
        "frame Ended"
        "frame Share"
        "frame Machine"
        # Another machine asking this one to start a session. What
        # this machine's end lets of it is not read here but for
        # one thing the lock at 18b1dd1a brought. A worker by its
        # way in, of whose starts this end lets none but a gate
        # by the comments there, has one more let: the arrival
        # of a session this machine
        # asked it to carry back. `carried_back` of
        # src/link/mod.rs lets it only where each of these holds.
        # A make of this node's booked the worker's name and the
        # way's pin held it before its hello: the word
        # mycelium-lends-from-the-store reads, kept as the
        # `booked` of what the end holds of carries back. The
        # start is a carry's arrival nobody ordered, from that
        # machine, asked under a name of that machine's own. And
        # a carry of its quest to this machine, kept by this end
        # as it asked it over this very link, lets that arrival
        # under that name. Read at 18b1dd1a in the runs, which
        # mycelium-lends-from-the-store holds line for line
        # (`keep`, `answered`, `lets`, `let_under` and `stands`
        # of that holder, and the hour): such a carry is kept only where this machine's
        # node said it checked the ask and the carry is to this
        # machine, with the sessions it listed; it stands for an
        # hour and until it is answered; and it lets a session
        # it listed, under one name. By the comments there, not
        # read in the runs they name: the node says it checked
        # an ask only where the person's own login made it; the
        # quest's own trees are let beside the sessions listed; the
        # arrival is handed to this machine's node said
        # unproven; and one that declares no fence is handed on
        # declaring the agent fence. Which listed
        # session arrives, and what its handover holds, is the
        # room's word, which an agent on the room can write. A
        # hello's `homes`, which came in with it, lets nothing
        # here: it is the other end's own word, and a room
        # weighs it of the machine that made it, which a key a
        # hand pinned proved, to lift its own refusal to carry
        # back to a maker that would start none. So a room on
        # 18b1dd1a or a later lock whose maker's end is older
        # carries none back, and says each session runs on where
        # it is. A maker's end is older until its node starts
        # again as a build of such a lock, which no switch does
        # for a node that runs on Linux, and which a take that
        # stands decides in the lock's place (`units.nix`), as
        # the record over `frame Message` says, and nothing here
        # tells the
        # person so. Read
        # at 18b1dd1a in `carried_back`, `asks_no_carry_back`
        # and `starts_nowhere_back` of src/link/mod.rs and in the
        # comment over `answer_back`. At 2e5b12ae, the lock core
        # took after 18b1dd1a, those three runs and `answer_back`
        # are the same line for line, and so are the comment
        # lines over the four and over the holder of carries
        # back, its `keep` and its `checked` word, which the
        # words said above by the comments came from: the lock
        # changes no line of src/link/mod.rs there. `carried_back`
        # asks `names_its_own` whether the name is that
        # machine's own, the same line for line, and
        # `sibling_arrival` of src/carry/mod.rs whether a start
        # is such an arrival, and `answer_back` asks
        # `unordered_arrival` there: each is the same line for
        # line, and no more of src/carry was read.
        # src/link/membership.rs, which holds `homes`, is
        # unchanged. That lock was taken for mends of the carry
        # back, in the node and the carry: what they change
        # outside these runs was not read here, so what the
        # comments say the node does stands at 2e5b12ae on the
        # comments alone, as it did. At 1a6767d9, the lock core
        # took after 2e5b12ae, `carried_back` has one let more,
        # which mycelium-lends-from-the-store holds line for
        # line with the runs of src/share that check names.
        # Where no carry this end holds in hand lists the
        # session, it lets the arrival that a carry this
        # machine's node asked back listed on disk. Read in
        # those runs: the quest's handover is marked as taken
        # from that machine by a mark whose stamp is no more
        # than six hours behind this machine's clock, so one
        # stamped ahead of the clock opens until the clock is
        # six hours past it; and of the asks kept beside the
        # mark that stand, asked within the hour and no later
        # than now, the last listed that lists the session
        # holds no name for its arrival, or holds the name
        # asked as this process kept it, which the comments
        # there call this run of the node. The last listed
        # is the last `keep` laid, held whole, so the newest
        # but where the clock stepped back between two asks.
        # A listing that can't
        # be read lets nothing, and the log says why. The rest
        # of `carried_back` stands over it as it was: the
        # worker booked, the name that machine's own, the
        # arrival one nobody ordered. So an end of a link made
        # again between the ask and the arrival lets it where
        # the mark stands, the listing still stands and the
        # last ask listed that lists the session allows the
        # name, as said above.
        # That is not what the first end would have let, read
        # in the lines held: an ask in hand is weighed with
        # every ask in hand that stands and lists the session,
        # and with no mark; and where a dropped ask comes back
        # as an answer, as is said below of a link the other
        # machine dialled, the listing is gone before an end
        # made again reads it. The mark and the listing are
        # files under this node's state (`siblings`, by
        # `carry_from` of src/share/exchange.rs, under the
        # names two lines held set down, `carry-home` and
        # `asked-back.json`), so a hand that can write there
        # can list a session: what it gains by this arm is
        # that a booked worker's start of that session, as an
        # arrival nobody ordered under a name of that
        # worker's own, is let, and no start of any other
        # end; what else reads the two files and decides by
        # them was not read. Sixteen lines of exchange.rs
        # above its tests call `carry_from`, and each line of
        # the file that calls it is counted, so a caller more
        # fails that check. Read at 1a6767d9 in those
        # sixteen: what they write there goes under a name
        # the file sets down (`carry`, `carry-home`,
        # `taken-back`, `given-since`, `carrys-gift`, the
        # listing's, and `taken-back.new` beside one), and
        # is a time, nothing, a number, what a caller names
        # a carry by, whose source was not read, or the
        # listing itself, kept as is said below; none
        # takes a file's name from what it is given beyond
        # the machine and the quest. Whether each weighs
        # those two first was not read in all. Four more
        # lines of exchange.rs above its tests say
        # `"siblings"`, in `keep_siblings_given` and what
        # stands by it, counted too and not read: so whether
        # anything a worker sends is written under that
        # folder by them was not read.
        # At 80696ff3, the lock core took after 346ed52c,
        # the callers above its tests are eighteen and the
        # lines more above its tests that say `"siblings"`
        # six. The two callers more, read: `keep_above`
        # writes or takes away `above` under the folder of
        # the machine and the quest, a name the file sets
        # down, holding sixteen quests' ids at the most,
        # and `above_given` reads it; each weighs the
        # machine and the quest (`may_be_machine`,
        # `is_quest`) before it calls. By the comment of
        # `keep_above` those ids are this machine's own
        # word and never the worker's; `kept_for` and
        # `above_ours`, two more new runs, which make
        # them, were not read, nor what a worker is served
        # by what is kept. The two lines more stand in
        # `kept_above` and `above_kept_for`, new and each
        # read whole: each lists a folder, `siblings` or a
        # worker's under it, the second only for a name
        # that may be a machine's, and writes nothing.
        # At 11769b2e, the lock core took after 80696ff3,
        # the callers above its tests and the lines more
        # above its tests that say `"siblings"` count as
        # they did, and no line the file gains or loses
        # between the two names `carry_from` or
        # `siblings`: so no caller more came, and no more
        # than that is shown. What the callers read at the
        # locks before do was not read again. The file
        # gains 160 lines above its tests and loses none,
        # 129 of them in one place, a run that weighs a
        # file held here under another hash than the other
        # end's, and 31 in four more; none of the 160 was
        # read past that run's comment, so whether one
        # writes under that folder by a name a caller
        # holds, without saying `carry_from`, was not
        # read.
        # At 94bf59d5, the lock core took after 11769b2e,
        # 104 mains on, neither the callers nor the lines
        # that say `"siblings"` were read or counted
        # again: what this record says of `carry_from`
        # stands as read at the locks before, and at this
        # one only what the checks list of it is held.
        # At 71f90dc9, the lock core took after 94bf59d5,
        # 38 mains on, neither was read or counted again:
        # what this record says of `carry_from` stands as
        # read at the locks before that one.
        # Read once in
        # `carry_back` of src/node/mod.rs and in
        # src/share/asked_back.rs above its tests, and held by
        # no check: the node keeps the listing after its call
        # that weighs who asks (`asker::persons_own`, not read)
        # and just before
        # the ask goes to its link; takes it away as that
        # link's answer comes; and leaves it, marked dropped,
        # for the rest of its hour where the link dropped the
        # ask unanswered. Which asks come back so is the
        # link's own answer, not read: mycelium's lead holds
        # as known that over a link the other machine dialled
        # a dropped ask comes back as an answer and ends the
        # listing. A listing that isn't one in shape is
        # written over at the next ask, and until then, or
        # until a hand removes it, lets no arrival of that
        # quest from that machine by this arm. `answer_back`
        # changes too, and mycelium-lends-from-the-store now
        # holds it line for line with the two runs it keeps a
        # name by. One line above the link's tests calls it,
        # counted, behind `carried_back` alone, read as a
        # run with the line that asks that, so it runs
        # whichever arm let the arrival: before it lets a
        # start it keeps the name the arrival was asked
        # under with each ask kept on disk that lists the
        # session and is no more than an hour from now,
        # before or after, so with one stamped a little
        # ahead too, which does not yet stand. Where the
        # listing can't be read or written, or the last ask
        # listed that stands and lists the session holds
        # another name, it refuses the arrival, says so in
        # the log and answers the asking machine so; where
        # there is no listing, or the end holds no `places`,
        # or the start gives no name, it keeps nothing and
        # refuses nothing, and says nothing of that. What
        # fills `places` was read in one line, the node's
        # shares where it has any, and no line holds it. So
        # a listing that can't be read refuses an arrival an
        # ask in hand lets too. A change is written aside,
        # synced and renamed (`write`, `put_in_place`, held
        # whole), so a reader finds the listing as it was or
        # as it is, and a stop mid-keep leaves no half of
        # one. The keep is a read and a later write under
        # `CHANGING`, a lock of one process, which five runs
        # there take, each such line counted. By the comment
        # that opens asked_back.rs, this machine's node and
        # the ends of the links it dials change the file in
        # the node's process, and a worker is booked, by the
        # lender's record, only on a link this machine
        # dialled: so the process a name is kept by is, on
        # those words, the node's. No line holds which
        # process an end runs in. By the same comment the
        # command that takes a quest back removes the file
        # from a process of its own, which that lock doesn't
        # hold, so a change the node makes in the same
        # instant can put back what it read: that lets
        # nothing while the handover isn't marked, and
        # stands its hour at most. The comments
        # the words above came from are the same at 1a6767d9
        # but for lines that say of the disk: fifteen more
        # over `carried_back`, four where three were over
        # `asks_no_carry_back` and eight where one was over
        # `answer_back`. `asks_no_carry_back`, its
        # comment apart, `starts_nowhere_back`,
        # `names_its_own`, `sibling_arrival` and
        # `unordered_arrival` are the same line for line, as
        # are `keep`, `answered`, `lets`, `let_under` and
        # `stands` of the holder. src/link/membership.rs
        # changes in no line that says `homes`: what it gains
        # is said in the record over `frame Ways`. Not read:
        # what makes and takes away the
        # mark; what the node's `keeps_asked_back`,
        # `asked_back_over` and `homing` do past their
        # comments; whether the build of 2e5b12ae, where
        # this lock is taken back, reads or removes the mark
        # and the listing; the tests; and the rest of what
        # that lock changes in the node and the carry. By
        # the lines held, what a lock taken back leaves on
        # disk lets nothing once its asks are an hour old or
        # its mark six hours behind the clock, and a name
        # kept there counts only for the process that kept
        # it. A node on Linux runs the lock's build until it
        # next starts, as the record over `frame Message`
        # says, and may keep a listing until then; what
        # calls for the mark was not read. At 0a260dcc, the
        # lock core took after 1a6767d9, `carried_back`,
        # `asks_no_carry_back`, `starts_nowhere_back`,
        # `answer_back` and `names_its_own` are the same line
        # for line, as are `sibling_arrival` and
        # `unordered_arrival`, though src/carry/mod.rs changes
        # around them; src/share/exchange.rs,
        # src/share/asked_back.rs and src/share/ledger.rs are
        # unchanged, and mycelium-lends-from-the-store passes
        # there with its lines as they were. The comments
        # over those runs were not read again, nor what else
        # that lock changes in the node and the carry. At
        # e677cd1b, the lock core took after 0a260dcc,
        # `carried_back`, `asks_no_carry_back`,
        # `starts_nowhere_back`, `answer_back` and
        # `names_its_own` are the same line for line, and
        # src/carry/mod.rs, src/share/asked_back.rs and
        # src/share/ledger.rs are unchanged. The
        # `self.worker` the first two read is true on a
        # held dial from that lock on, as the record over
        # the lender's lines says, and no dial of a node
        # core starts is held.
        # src/share/exchange.rs changes, for the machine that
        # keeps copies of the quests a machine shares, read
        # in each line it changes: an exchange made
        # `for_keeper` serves that machine every quest as
        # one that is no worker is served, of each only what
        # an open view of the quest reads (`least_sent`),
        # takes nothing it says and gives it nothing a mark
        # gives a worker, `lent` standing where `worker`
        # stood in ten lines. Only a link whose dial
        # was held to a file of keys is made so, as the
        # record of who a link lends to says, and no file of
        # core holds a dial so. No run this check reads
        # changes there, and mycelium-lends-from-the-store
        # passes with one line of its own changed, the call
        # of `lends_to`. Whether `least_sent` is all such a
        # machine can be sent was not read past those lines,
        # nor what else that lock changes in the node and
        # the carry. At fd9bbbe6, the lock core took after
        # e677cd1b, `carried_back`, `asks_no_carry_back`,
        # `starts_nowhere_back`, `answer_back` and
        # `names_its_own` are the same line for line, and
        # src/carry/mod.rs, src/share/asked_back.rs and
        # src/share/ledger.rs are unchanged.
        # src/share/exchange.rs changes, read in each line
        # it changes above its tests, all but one of them
        # for the machine that keeps copies, which is sent
        # less: nothing of a quest that keeps its documents
        # home, and no file an open view would not say
        # whole (`a_view_says`: one past the longest a view
        # says, one that is no text, one holding something
        # shaped like a token, one that can't be read);
        # `least_sent` takes a file named as a document is
        # where it took each `.md`; the quest and the file
        # that machine names are said in the log by their
        # opening alone; and its ask for a gate's file is
        # said only as its other asks are. The one line
        # apart is in the run that
        # names, to a worker this end made, the other
        # machines given each quest: `lent` stands there
        # where `worker` stood, so the machine that keeps
        # copies is named none. No file of core has a dial
        # held to a file of keys, so no link of a node core
        # starts is that machine's, and
        # mycelium-lends-from-the-store passes there with
        # its lines as they were. That it is sent less was
        # read in the three runs of src/node/document/mod.rs
        # those lines call: `kept_home` answers true where
        # a quest's README marks its documents home or
        # can't be read, or its id is no quest's;
        # `names_a_document` takes, of the files that end
        # `.md`, one whose name before that is plain, shaped
        # like no token and names no secret; `says_whole`
        # takes text no
        # longer than one asked for by name is answered,
        # with no byte of nothing in it and nothing shaped
        # like a token. What those three call was not read.
        # src/carry/ease.rs, all that lock changes in
        # src/carry, was read in each line it changes above
        # its tests: the look that carries a session away to
        # ease its machine leaves out a room that says its
        # queue lent it whole to one run, until the
        # lending's end by the look's own clock, and a room
        # whose lending's end can't be read as a time. It
        # adds no machine to those a session may be carried
        # to. Not read: the tests, and what else that lock
        # changes in the node. At 30b97ba2, the lock core
        # took after fd9bbbe6, `carried_back`,
        # `asks_no_carry_back`, `starts_nowhere_back`,
        # `answer_back` and `names_its_own` are the same
        # line for line, src/share/asked_back.rs and
        # src/share/ledger.rs are unchanged, and
        # mycelium-lends-from-the-store passes there with
        # its lines as they were.
        # src/carry/mod.rs changes, read in each line it
        # changes above its tests and no further: a carry
        # that failed at its start step, every start it
        # asked answered nowhere by this node's own
        # placement and none gone to a link, is kept
        # failed at a step of its own (`START_UNSENT`),
        # for which `asked_no_start` answers true, as it
        # does for the two steps before a start; a cell is
        # said that step as the start step; and what is
        # said of a failed step ends in a full stop.
        # `sibling_arrival` and `unordered_arrival` are
        # the same line for line. src/carry/ease.rs
        # changes above its tests in a comment alone.
        # src/node/mod.rs was read in each line it changes
        # above its tests, and what those lines call was
        # not. For that step: the node counts, in memory
        # alone, what became of each start a carry it
        # carries on asked (`CarryStarts`), and by the
        # lines read starts the session here again only
        # where the carry's line keeps the step among
        # `carryFailedSteps`, the session's own word, by
        # its presence, of what its harness believes
        # (`opens_on`). Beside it: a carry the node makes
        # to ease itself is refused, before it is kept, to
        # a machine already holding as many sessions as
        # it holds at most (`full_now`); a start is
        # matched to a carry's arrival within two hours of
        # the carry's keeping (`ARRIVES_PLACED_WITHIN`)
        # where it was within one; a holder is told where
        # its session never had a terminal joined
        # (`never_joined`); an idle lane on another
        # machine, ended by its hold where this book
        # started it there, is so only where nothing held
        # here bears that hold's id; a machine out of
        # reach whose link this node let rest is said
        # stopped, with why; and a session that arrived is
        # heard as its cell where the fold tells it so
        # (`heard_as`). `carry_back` of src/node/mod.rs is
        # the same line for line.
        # src/share/exchange.rs changes, read in each line
        # it changes above its tests. Four of them make
        # public four limits of a shared folder, their
        # values as they were. The others are for the
        # machine that keeps copies, by the lines read: a
        # quest is not read as ended on that machine's
        # word or silence; it is said a quest anew as the
        # quest's README changes; a file it asks for is
        # answered whole or not at all, however it asked,
        # and the body read last is judged again before
        # it is sent (`body_stays`); `a_view_says` goes by
        # the file on disk, and one gone is said deleted
        # only once the ledger holds it so; and the log
        # says once a link the first file a view names
        # that stays home from it. `least_sent` and
        # `for_keeper` are the same line for line, and
        # src/node/document/mod.rs, where `kept_home`,
        # `names_a_document` and `says_whole` are, is
        # unchanged. No file of core has a dial held to a
        # file of keys, so no link of a node core starts
        # is that machine's, which no check holds. Not
        # read: the tests; the other files that lock
        # changes in src; what the runs named here call;
        # whether a harness core builds says
        # `carryFailedSteps`; what a node at an older lock
        # makes of a carry kept failed at that step, or a
        # node started again while it carries one on; and
        # whether the longer match or `heard_as` changes
        # what another machine's start is let. At
        # 0e700f48, the lock core took after 30b97ba2,
        # `carried_back`, `asks_no_carry_back`,
        # `starts_nowhere_back`, `answer_back` and
        # `names_its_own` are the same line for line,
        # src/share/asked_back.rs and src/share/ledger.rs
        # are unchanged, and mycelium-lends-from-the-store
        # passes there with its lines as they were.
        # src/carry/mod.rs changes above its tests in
        # `said_whole` alone, read: the full stop that
        # what is said of a failed step ends in is looked
        # for before a quote or bracket the words close
        # with. `sibling_arrival`, `unordered_arrival` and
        # `asked_no_start` are the same line for line.
        # src/carry/ease.rs changes, read in each line it
        # changes above its tests: the look that carries a
        # session away to ease its machine leaves out each
        # of the person's own machines outside the cloud,
        # each machine that has not said its room lately
        # and each cordoned one. Before, one of the
        # person's own that took the session went first
        # where the best cloud ground was unheard,
        # saturated, over a limit or cordoned, or where
        # there was none; and cloud ground unheard or
        # cordoned still took one where none of theirs
        # went first. What a worker unheard or cordoned
        # was let before was not read. Cloud ground that
        # takes one still goes before any worker, and
        # where neither takes one nothing is carried. It
        # adds no machine to those a session may be
        # carried to. Core's words for `easesOnto`, in
        # modules/mycelium/eases.nix, said the node may
        # always carry to the realm's own machines; they
        # change with this record to the realm's own
        # ground in the cloud. src/node/mod.rs was read in
        # each line it changes above its tests, and what
        # those lines call was not. By the lines read: of
        # `carryFailedSteps` a carry's line keeps only
        # those of the three steps this node writes that
        # the presence says, and no other word of the
        # session's (`steps_believed`); the mark that
        # placement answered nowhere is cleared as each
        # start is asked (`CarryStarts`); an agent's start
        # shaped as the arrival of a session this node
        # kept a carry of, and the arrival of no carry it
        # kept, named nobody its starter before and names
        # nobody now, and the log and the start's line
        # now say so; no line read refuses such a start
        # (`arrives_matching_no_carry`, with
        # src/node/starts.rs, read the same way); a
        # holder is not told its session never had a
        # terminal joined where its presence says a host
        # runs the session, nor where another hold kept
        # as ended names the session, ended no earlier
        # and does not say none joined (`never_joined`);
        # and a hold whose last command takes up
        # whichever session was latest there no longer
        # counts as one that began its session
        # (`says_none_joined`).
        # `carry_back`, `keep_linked`, `opens_on` and
        # `full_now` are the same line for line.
        # src/share/exchange.rs changes, read in each line
        # it changes above its tests, by the lines read
        # for the machine that keeps copies: a file whose
        # state in the ledger is not of the text the disk
        # holds, deleted or written again since, stays
        # home from it until a look has entered what the
        # disk holds, which the next look does, hashing
        # the file whatever its size and time say
        # (`said_as_it_stands`, `late_entered`); which
        # files wait so is kept with what the node keeps
        # of that link (`Keeper`).
        # `a_view_says` no longer reads the ledger: of a
        # file not on disk it answers that a view says
        # it, where it did so only once the ledger held
        # it deleted or held nothing of it, and what the
        # ledger holds is weighed apart, in
        # `said_as_it_stands`. `least_sent`, `for_keeper`
        # and `body_stays` are the same line for line,
        # and src/node/document/mod.rs is unchanged. As
        # at 30b97ba2, no file of core names
        # `--ssh-keeps-copies`, searched again, so no
        # link of a node core starts is that machine's,
        # which no check holds. src/node/link_end.rs
        # changes, read: the refusal of a link's end that
        # is not judged the person's ends with the step
        # that judged it so; it refuses where it refused,
        # reading the listing of processes once more for
        # the step, and who hears the refusal was not
        # read. Not read: the
        # tests; the files that lock changes in src that
        # no record here names, those of src/hold,
        # src/node/nowhere and src/node/worker and
        # src/rejoin.rs among them; what the runs named
        # here call; how long a file stays home from the
        # machine that keeps copies, or what a node
        # started again makes of one that waited; what a
        # node at another lock makes of a carry's line or
        # a start's line as this one writes them; and, as
        # before, whether a harness core builds says
        # `carryFailedSteps`. At
        # 2679d37e, the lock core took after 0e700f48,
        # `carried_back`, `asks_no_carry_back`,
        # `starts_nowhere_back`, `answer_back` and
        # `names_its_own` are the same line for line, and
        # src/share/asked_back.rs and src/share/ledger.rs
        # are unchanged, and mycelium-lends-from-the-store
        # passes there with its lines as they were.
        # src/wire.rs changes, read: a
        # start gains one word, `none_joined`, that no
        # terminal ever joined the session a carry brings
        # in, left off the wire where it is not said. A
        # start refuses no word it does not know at
        # 0e700f48 or at 30b97ba2, read, so an end at
        # either reads one that says it as before; an
        # end or a node at a lock older than those was
        # not read for it.
        # src/carry/mod.rs changes above its tests in one
        # line, which says the word false in the arrival
        # a carry asks; `said_whole`, `sibling_arrival`,
        # `unordered_arrival` and `asked_no_start` are
        # the same line for line. src/node/mod.rs was
        # read in each line it changes above its tests,
        # and what those lines call was not. By the lines
        # read: the node sets the word itself in each
        # start it takes, whatever the ask said, by the
        # hold it sees the session in here, or, of a
        # start relayed, as the relaying node said it
        # only over a link whose key proved that machine
        # (`none_joined_carried`, `none_joined_kept`);
        # and a start that says it is held as one whose
        # session never had a terminal. A node started
        # again brings back the session of a failed carry
        # that another asked, where it brought back its
        # own carry's alone: the failure's line keeps who
        # asked, as the node judged them while the carry
        # ran (`Vouched::kept`, and `failure` of
        # src/carry/kept.rs, read), and a look that
        # believes it says so in the log, then starts the
        # session as that asker. A line that keeps none,
        # or one that does not read whole, brings none
        # back, and one that would start looser than the
        # strict fence is believed only where the record
        # of carries is a file no other account could
        # write (`record_own`). That guard holds where
        # sessions run as another account than the
        # node's, as a room's do; where they run as the
        # node's own, as on the person's own machines, it
        # asks nothing, by its comment. The line of the
        # node's own carry is read as it was, by the
        # fence it keeps. A line an older node kept keeps
        # no asker, so it brings back none, as before;
        # `untold` of src/carry/kept.rs at 0e700f48 reads
        # the words it names of a failure's line and no
        # other, read, and what else there reads such a
        # line was not. The node answers one ask more at
        # its socket, `recall`, a search of what sessions
        # wrote, for an asker judged the person's own
        # login alone, read in `recall` itself. The rest
        # is by its comment and that of `Given`, with
        # src/node/recall.rs not read: it runs the words
        # `--recalls-with` gives; given none, as on a Mac
        # and in a further realm, it runs nothing and
        # answers each session asked of this machine as
        # unread, where pi's module now hands a Linux
        # machine's home realm's node the store's own
        # reader (modules/pi/recall-reader); and a
        # session the record shows on another machine is
        # unread whatever it is given, no link carrying
        # a recall. Core's portal asks it of cells on
        # other machines (modules/portal), so by those
        # comments each is answered unread. `carry_back`,
        # `opens_on` and `full_now` are the same line for
        # line. src/carry/ease.rs and src/carry/easing.rs
        # change, read in each line they change above
        # their tests: where no carry line has been
        # handed back acted, a session a look chose to
        # carry within the day is handed to the looks
        # after, which put it to sleep as any waiting
        # session and choose it to carry no more; once
        # one has, a look is handed none it chose, as
        # before. That is `carries` of `Easing`, false as
        # it is made and set by such a line alone; when a
        # node makes an `Easing` anew was not read.
        # Whether a sleep is acted is `--eases-sleep`'s,
        # as it was. A cordoned machine that refuses work
        # outright is no longer left out ahead of
        # placing: it is left to placement, which
        # refuses it in the machine's own words, a carry
        # tolerating nothing. So a session is carried
        # onto no cordoned machine, as at 0e700f48, and
        # core's words for `easesOnto` stand. Core's
        # words for `easesSleep`, in
        # modules/mycelium/eases.nix, change with this
        # record to say which sessions it reaches; no
        # check holds what they say of it.
        # src/share/exchange.rs changes, read in each
        # line it changes above its tests, each for the
        # machine that keeps copies: a file this machine
        # may not read now stays home from it and is owed
        # to a later look (`home_from_keeper`,
        # `late_entered`, `reads_late`). `least_sent`,
        # `for_keeper`, `body_stays` and
        # `said_as_it_stands` are the same line for line,
        # and src/node/document/mod.rs is unchanged.
        # No file of core but this one says
        # `--ssh-keeps-copies` or `--rests-links`,
        # searched as text, so by that search no node
        # core starts is handed one; a word built from
        # parts would pass it, and no check holds it.
        # `--recalls-with` is said by node-readers/recalls.nix too,
        # which hands it only where `recallsWith` is
        # set. One file of core sets it, by the same
        # search: modules/pi/recall-reader/home.nix, as
        # a default, on a Linux machine in a realm whose
        # node is built at this lock's revision, which
        # pi-hands-mycelium-its-reader holds; a machine
        # that says none is held to hand none by
        # mycelium-recalls-only-where-told.
        # src/node/link_end.rs changes, read: a
        # refusal quotes the session it names, and says
        # that no person works here where that is so; it
        # refuses where it refused. Not read: the tests;
        # src/node/recall.rs, src/rejoin.rs,
        # src/node/arrival.rs and the files of
        # src/node/worker and src/node/nowhere that lock
        # changes, with the rest no record here names;
        # what the runs named here call; what a node at
        # an older lock makes of a failure's line that
        # keeps who asked; and whether the reader a
        # recall runs reads only what the person may. At
        # a6933860, the lock core took after 2679d37e,
        # `carried_back`, `asks_no_carry_back`,
        # `starts_nowhere_back`, `answer_back` and
        # `names_its_own` are the same line for line, and
        # src/share/asked_back.rs and src/share/ledger.rs
        # are unchanged. src/wire.rs changes in nine
        # lines added, read: the node answers one ask
        # more at its socket, `HereMark`, and nothing
        # else of that file changes. The word itself
        # crosses a link in what a machine says of itself
        # (`Machine::here_mark` of src/facts.rs, which
        # changes in lines added alone, read): left out
        # where a node says none, and kept as none where
        # what is heard is no such word, by its comment
        # never at the cost of the machine's record
        # (`here_mark_heard`). src/facts.rs at 2679d37e
        # says `deny_unknown_fields` nowhere, searched as
        # text; what an end at that lock makes of a
        # machine that says the word was not run. By the
        # lines of src/node/mod.rs read,
        # it answers what the store keeps that the
        # machine that made this one said of whether the
        # person is at it, and none where the node reads
        # no maker, keeps no record of it, or it said
        # none (`makers_here_mark`); it is answered in
        # one line that asks no other machine, and what
        # is judged of an asker ahead of that line was
        # not read. A node says the word of its own
        # machine only where it was started with
        # `--here-mark`, which names the file its desktop
        # keeps the word in; how the file is read is
        # `HereMark::read` of src/facts.rs, read: a plain
        # file alone, sixteen bytes of it at the most,
        # and no word but `here` or `away`. No file of
        # core but this one says `--here-mark`, searched
        # as text, so by that search no node core starts
        # says the word; a word built from parts would
        # pass it, and no check holds it. That was so
        # at that lock and at each since, as their
        # records say; core hands it from here.nix on,
        # with the harness's own file by default, held
        # by mycelium-says-here-by-the-harness-s-file.
        # An end keeps it
        # only of the machine that made its own, as the
        # record of who a link lends to says of
        # `keep_machine`. `recall` changes, read: an
        # asker judged the person's own login, as before,
        # is then held to the process that asked. Where
        # the node reads when a process began, a
        # connection whose asker's start it did not read
        # as it took the connection up is refused
        # (`START_UNREAD`), and so is an asker it cannot
        # tell from a process that took its number since
        # (`still_the_asker` of src/node/worker, not
        # read); where it reads no start, as on a Mac by
        # its comment, the number is taken at its word.
        # A start the node's own read failed at is said
        # in its log, once an hour for each socket and
        # error (`start_taken`, read). So, by the lines
        # read, a recall is refused where it was and
        # where either of those two holds, on the
        # machines core hands `--recalls-with`, as said
        # above; what `still_the_asker` judges was not
        # read, and no check of core asks a recall that
        # is refused so.
        # src/node/recall.rs changes in nine lines, read:
        # each makes a bound public and changes no
        # number. `carry_back`, `opens_on`, `full_now`,
        # `none_joined_carried`, `none_joined_kept` and
        # `record_own` are the same line for line, as are
        # `untold` and `failure` of src/carry/kept.rs,
        # which changes in one line, read: what a carry
        # asked is kept by `keep_as_it_stands` of
        # src/carry/ordered.rs where it was by `keep`,
        # neither read. src/carry/mod.rs gains one run
        # above its tests, `lays`, read whole, and
        # changes no other line there: it reads off a
        # start's words the arrival of a quest's own
        # trees, word for word what a carry's arrival is,
        # ordered or not, and naming a quest's id as both
        # its quest and its session. `said_whole`,
        # `sibling_arrival`, `unordered_arrival` and
        # `asked_no_start` are the same line for line.
        # src/node/mod.rs was read in each line it
        # changes above its tests, and what those lines
        # call was not. By the lines read: such an
        # arrival takes no session's room where it is
        # placed (`Counts::Lays`): the refusal a machine
        # holding the most sessions it may gives a start
        # is not asked of it (`takes_no_room`), and it is
        # counted against no machine. It is counted so in
        # two places alone. One is where
        # this node kept the carry it is of, from here to
        # the one machine it names, and, where the node
        # carries that carry on itself, only once a start
        # of it began (`counts_arriving`): an ordered
        # carry's held to the cell its words name,
        # whoever asks, and the person's only where the
        # person asks. The other is where the machine
        # that relayed it is the one its words say it
        # left, over a link whose key proved that machine
        # (`lays_trees_from`), and, by the comment of
        # `begins_laying`, neither that quest's trees nor
        # the most of any quests' run or begin here so
        # already: the run, read, reads those running off
        # this machine's holds and leaves the judgement
        # and its number to src/node/laying.rs, a new
        # file, not read, so the one bound on such
        # arrivals was not read. It is recorded as a
        # start asked, and by its comment weighed
        # otherwise as a start is; no other line read
        # changes how a start is counted. A session
        # whose done file another holds is
        # brought back without the hold where the
        # system's list of locks names the holder and it
        # is neither this node, nor a program whose name
        # holds mycelium's, nor one of the name the
        # node's own process runs under
        # (`left_to_holder`); where the list names none,
        # or the holder's name can't be read, it is left
        # to its holder as a carry's, as every such file
        # was at 2679d37e. The name is the holder's own
        # word, by the run's comment: a process that runs
        # under mycelium's name holds a session still, as
        # any holder did before. A session that asks the
        # end of
        # a hold on another machine, where this node's
        # book names it the starter, is refused where
        # more than one session there claims the hold, by
        # what this node last heard of that machine's
        # sessions, and the log says who asked and names
        # four claimants at most; where one claims it the
        # end is asked as before. A carried session's
        # note is held back from a session a pi host here
        # woke for as long as the store judges the wake
        # one of this boot, where it was for two minutes
        # by its comment (`stands_here_as`).
        # src/carry/ease.rs changes
        # in comments alone and src/carry/easing.rs in
        # its tests alone. src/share/exchange.rs changes,
        # read in each line it changes above its tests.
        # One change is for every link and moves no
        # number: how long a look again waits is summed
        # in a run of its own (`waits_after`). The rest
        # are for the machine that keeps copies: a file
        # owed to it that can't be read now, for whatever
        # fault where it was for want of leave alone,
        # stays owed and is tried again less and less
        # often, on that link alone, the ledger keeping
        # the size and time it held (`home_from_keeper`,
        # `late_entered`, `reads_late`). `least_sent`,
        # `for_keeper`, `body_stays` and
        # `said_as_it_stands` are the same line for line,
        # and src/node/document/mod.rs and
        # src/node/link_end.rs are unchanged.
        # mycelium-lends-from-the-store passes at that
        # lock with its lines as they were. No file of
        # core but this one says `--ssh-keeps-copies` or
        # `--rests-links`, searched again as text, with
        # the limits said above. Not read: the tests;
        # src/rejoin.rs, src/node/laying.rs and the
        # files of src/node/worker that lock changes,
        # with every other file it changes that the
        # records of this list do not say was read at
        # it; what the runs named here call; what a node
        # at an older lock answers an ask it does not
        # know, `HereMark` among them; what a node at an
        # older lock makes of what one at this lock
        # wrote to its store, where the lock is taken
        # back; what pi's reader shows where a recall is
        # refused; and who may reach a node's socket to
        # ask it. At
        # 4ca59574, the lock core took after a6933860,
        # `carried_back`, `asks_no_carry_back`,
        # `starts_nowhere_back`, `answer_back` and
        # `names_its_own` are the same line for line, and
        # src/share/asked_back.rs, src/share/ledger.rs,
        # src/share/exchange.rs, src/carry/kept.rs,
        # src/carry/ease.rs, src/carry/easing.rs,
        # src/node/recall.rs, src/facts.rs and
        # src/node/document/mod.rs are unchanged.
        # src/wire.rs changes in 51 lines added, read:
        # the node answers one ask more, `DialTurn`, for
        # a turn to dial a machine, and nothing else of
        # that file changes. By its comment there, a
        # window's join asks it after its connection
        # dropped and before it dials again; the node
        # answers how long from now the dial may start,
        # or not yet, and it changes nothing but the
        # count of the node's one budget of dials and
        # that the machine is one a window watches, whose
        # link goes ahead of others as the network
        # returns. By the lines of src/node/mod.rs read,
        # `serve` answers it as it reads it off the
        # node's socket, and `answer` refuses it in words
        # that say it is asked at a node's own socket
        # alone; which asks reach `answer` was not
        # traced, so that no link carries one to an
        # answer rests on those words. What answers it is
        # src/node/dial_turn.rs, a new file, not read.
        # Seven files of that main say its name, searched
        # as text whatever the case of its letters: two
        # documents, src/wire.rs, src/node/mod.rs,
        # src/node/dial_turn.rs and two of the node's
        # tests; no file of core says it, searched so. So
        # by that search no program of that lock's own
        # or of core asks it; a word built from parts
        # would pass, and what src/rejoin.rs asks was not
        # read.
        # src/carry/mod.rs changes, read in each line it
        # changes above its tests. Mycelium keeps a carry
        # by one word more, `person`, where the person
        # asked it
        # and a room's node carries it on
        # (`BY_THE_PERSON`); no cell goes by that word,
        # by its comment. A carry the person asks from a
        # command hands to the node each session the node
        # answered that it carries on, as an ordered
        # carry did alone, and shares and starts nothing
        # of those itself; what it says of that names
        # what the node does where nothing starts. And a
        # node that carries the person's carry on starts
        # its session naming nobody as having ordered it
        # (`carry_told`). `said_whole`, `sibling_arrival`,
        # `unordered_arrival`, `asked_no_start` and `lays`
        # are the same line for line. src/node/mod.rs was
        # read in each line it changes above its tests,
        # and what those lines call was not. By the lines
        # read: a node carries on itself the person's own
        # carry of a session standing here, where the
        # steer was checked, it claims the person, and
        # who asks is judged the person's own login;
        # where this machine keeps a record of the
        # machine that made it; and where the carry goes
        # to a machine its maker named a room beside it,
        # neither this machine nor its maker
        # (`carries_beside`). It carries the session in the
        # quest the quests' record holds it in, its
        # quest's own trees with it, or, where no record
        # holds it, in the quest it says it runs, a plain
        # name, with its own work alone; a quest with
        # another session standing here is left to the
        # command. Why one is left is said in the log
        # once in ten minutes for a session and a cause, 64
        # of them remembered (`beside_left_said`, read
        # whole). Where nothing starts on that room the
        # node runs the session again here, by its comment
        # and that of `carry_failed`, not read. Its line
        # is kept by `person`, and how it ended is told
        # to no cell. The machine that asked a room for
        # such a carry tells it, with its own carries,
        # once the room answered that its node carries it
        # on, for an hour by the line its log says
        # (`tell_handed`), in memory alone: by its
        # comment the room it goes to lets the arrival by
        # that telling. A node started again within the
        # hour tells none, read, and by that comment the
        # arrival is then refused; none of it was run. A
        # machine nothing made carries none on
        # so, and a carry home is carried as it was.
        # Core's reader of carries,
        # modules/agents/src/carries.rs, reads a line
        # kept by `person` as the person's own, read, as
        # it did ahead of this lock; no check holds the
        # two words together. A carry's
        # line keeps as its starter the cell this node's
        # book names for the hold the process proved to
        # own the session runs in, where that look was
        # made, whatever hold its presence names; none
        # where that process runs in no hold of its own,
        # and the log says which the line went by
        # (`starter_kept`, `hold_run_in`, `shown_owned`,
        # read; `shown_fence_by` of src/node/asker.rs,
        # not). Every way a node keeps is dialled in a
        # turn taken from one budget of dials, where a
        # provider's programs alone took one
        # (`taking_a_turn`); a move of the machine's
        # addresses wakes its waiting ways only once the
        # addresses have stood still, and each wait
        # before a dial is drawn by the budget
        # (`Hurried`, `waited`). The budget's numbers and
        # judgements are src/link/budget.rs, a new file,
        # and src/link/refused.rs, which changes; neither
        # was read. The line the log says of a process
        # whose start was not read leaves src/node/mod.rs
        # for src/node/start_unread.rs, a new file, not
        # compared. The line the log says where trees are
        # weighed as any start names which hold runs them
        # or how many run (`begins_laying`;
        # src/node/laying.rs changes, not read).
        # `carry_back`, `opens_on`, `full_now`,
        # `none_joined_carried`, `none_joined_kept`,
        # `record_own` and `recall` are the same line for
        # line. src/node/link_end.rs changes in seven
        # lines, read: where whether an asker is barred
        # from gaining privileges can't be read, its
        # refusal says so; it refuses where it refused.
        # vm-the-locked-node-recalls-by-pi-s-reader and
        # vm-desktop-moves-keep-their-window pass whole
        # at that lock, and mycelium-lends-from-the-store
        # with its lines as they were. No file of core
        # but this one says `--here-mark`,
        # `--ssh-keeps-copies` or `--rests-links`,
        # searched again as text, with the limits said
        # above. No Mac built that lock, and this check
        # builds for Linux alone: a Mac that takes it may
        # fail to build mycelium. Not read: the tests;
        # src/rejoin.rs,
        # src/link/budget.rs, src/link/refused.rs,
        # src/node/dial_turn.rs, src/node/laying.rs,
        # src/node/asker.rs, src/node/start_unread.rs,
        # src/sprout.rs, src/feed.rs, the files of
        # src/store and every other file that lock
        # changes that the records of this list do not
        # say was read at it; what the runs named here
        # call; who may ask a turn to dial, and what a
        # node at an older lock answers that ask; whether
        # a session is brought back where the room beside
        # refuses its arrival; and what a node at an
        # older lock makes of a carry's line kept by
        # `person`, or of what a program of this lock
        # wrote to its store, both where a node runs on
        # as it was started while the machine's programs
        # move to this lock, and where the lock is taken
        # back. At
        # 7b286a57, the lock core took after 4ca59574,
        # `carried_back`, `asks_no_carry_back`,
        # `starts_nowhere_back`, `answer_back` and
        # `names_its_own` are the same line for line, and
        # src/wire.rs, src/ssh.rs, every file of
        # src/share, src/carry/kept.rs,
        # src/carry/ease.rs, src/carry/easing.rs,
        # src/facts.rs, src/node/document/mod.rs,
        # src/node/link_end.rs, src/node/asker.rs and
        # src/node/start_unread.rs are unchanged.
        # src/link/starts.rs changes above its tests in
        # `send` alone, read. A start its link dropped
        # before answering, asked once more of the link
        # that took over and refused there, is told to
        # its asker as sent and unanswered, never as
        # that refusal, since the first may have started
        # where it went; any other ask is answered as it
        # was. By its comment a node that reads a
        # refusal as nothing begun could until then have
        # run one session twice. src/link/mod.rs changes
        # above its tests in three places, read.
        # `started`, read whole: a refusal that opens
        # with the words by which an end says an ask
        # started nothing (`NOTHING_STARTED` of
        # src/wire.rs) is handed to its asker as it came
        # only from an end that said `seats` in its
        # hello; from any other it is handed on under
        # words of this end's own ahead of it, which by
        # its comment no asker reads as that promise.
        # What judges such words, `nothing_started` of
        # src/wire.rs and `began_nowhere` of
        # src/node/mod.rs, is the same line for line and
        # was not read. An end says `seats` from a lock
        # before 4ca59574 on, by the two lines of
        # src/link/membership.rs that say the word
        # there, so an end at that lock is believed as
        # one at this is. The other two
        # are comments. src/carry/mod.rs changes, read
        # in each line it changes above its tests. An
        # arrival may say it was ordered by the node of
        # the room that asks, that room's name letter
        # for letter, beside a cell's address and never
        # the person (`seats_own_arrival`, which changes
        # so); by the comment over `let_as_a_seats_own`
        # of src/link/mod.rs, such a one is a session
        # that room's own node carried to ease its
        # machine. That run and `answer_arrival`, which
        # calls it, are the same line for line, so this
        # arrival is let by the judgements a seat's own
        # was, `let_as_a_seats_own` read whole at this
        # lock: this machine's maker said that room was
        # given the quest, this machine shares the quest
        # itself, and no taking back by a person stands
        # against it. `answer_arrival`, read in its
        # first lines alone, asks it where
        # `hears_a_proven_sibling` holds; its other arm
        # was not read. Which node carries so, and when,
        # was not read, and none of it was run. `said_whole`,
        # `sibling_arrival`, `unordered_arrival`, `lays`,
        # `carry_told` and `asked_no_start` are the same
        # line for line; the comment over the last, and
        # that of the step a carry is kept by where its
        # start began nowhere, are worded anew.
        # src/carry/through.rs changes in `holder`
        # alone, read: it reads which device and file a
        # carry's mark is by another call, and the lines
        # after it are the same. src/node/recall.rs
        # changes, read above its tests: an answer to a
        # recall says, for each session it leaves
        # unread, one of seven lines of the node's own
        # (`unread_why`): it is not on this machine, no
        # reader is here, it was not read in time, its
        # reader answered nothing, its reader left it
        # out, its answer was out of shape, or it is
        # past a mebibyte of text. No file of core but
        # this one says that word, searched as text, and
        # the portal, which asks a recall, takes
        # `recalled` from the answer in the one line of
        # modules/portal/src/far.rs that reads it, that
        # line read: by those two the portal shows none
        # of the seven. What else reads a recall's
        # answer was not read. src/node/mod.rs was
        # read in each line it changes above its tests,
        # and what those lines call was not. By the
        # lines read: a dial counts as out and unheard
        # until its hello for one bound where its way
        # keeps a name and another where it keeps none
        # (`taking_a_turn`; `names` of src/link/dial.rs,
        # read, the bounds' numbers not). Each wait
        # before a dial is drawn by the budget, handed
        # one least wait whatever the wait's length,
        # where a wait past the longest was handed half
        # of itself; an address gone again before it
        # stood still dials nothing; and an ask for a
        # turn hurries a dial where what was drawn is
        # past that least wait, and tells the budget so
        # (`waited` of `Hurried`; what `drawn` and
        # `hurried` of src/link/budget.rs make of it
        # was not read).
        # Of a carry this node carries on, a start is
        # counted as begun nowhere not only where this
        # node's placement answered nowhere but where
        # the link it went to answered that nothing
        # started, or the far node refused it before
        # beginning it (`start_went`, in place of
        # `start_sent`; what judges the far node's words
        # is `began_nowhere`, not read); any other
        # answer, none at all, and a start asked again
        # under a name an earlier ask went out by count
        # as one that may have begun. By the comments
        # read, a carry whose every start began nowhere
        # is kept as failed by the step that says so,
        # and its session runs again where it was, where
        # until then a room beside that refused the
        # arrival left it closed and started nowhere:
        # none of it was run here. The line a carry
        # kept of an arrival is read once, ahead of
        # every wait its start makes, and each look
        # ahead of that start weighs it by the address
        # that line lends, as its placing does
        # (`carried_as`, `lent`, `admits_ahead`;
        # `admits_arriving` changes with them and, as
        # read, lets what it let).
        # `none_joined_carried` and `none_joined_kept`
        # change, read with the runs they call: the log
        # says whether the word that none ever joined a
        # session is said, kept or dropped, and by which
        # judgement; those two judge as they did, as
        # read. A third run, `persons_relay_none_joined`,
        # drops the word too where this machine's
        # sessions run as its node's own account, in a
        # line of its own ahead of its ask of
        # `relays_as_end_of`; whether that ask judged
        # the same already was not read. The line the
        # log says where trees are weighed as any start
        # is said once an hour for a quest and a cause
        # (`begins_laying`; `says` of src/node/laying.rs,
        # not read). `carry_back`, `opens_on`,
        # `full_now`, `record_own`, `recall`,
        # `carries_beside`, `beside_left_said`,
        # `tell_handed`, `starter_kept`, `hold_run_in`,
        # `shown_owned`, `serve` and `answer` are the
        # same line for line. What that lock changes of
        # rests, of the name of the machine that keeps
        # copies and of a join is said in the record of
        # rests above.
        # Run whole on that lock's own head ahead of its
        # merge, vm-desktop-moves-keep-their-window and
        # vm-the-locked-node-recalls-by-pi-s-reader
        # pass, and neither says `unread_why`;
        # mycelium-lends-from-the-store passes there
        # with its lines as they were. The text search
        # of core for `--here-mark`,
        # `--ssh-keeps-copies` and `--rests-links`,
        # made again with the limits said above, finds
        # this file alone. This check builds for Linux
        # alone and no Mac built that lock, so a Mac
        # that takes it may fail to build mycelium. Not
        # read: the tests;
        # the three documents that lock changes;
        # src/rejoin.rs, src/sprout.rs, src/places.rs,
        # src/link/budget.rs, src/link/refused.rs,
        # src/node/dial_turn.rs, src/node/laying.rs, the
        # files of src/hold and src/store and every
        # other file that lock changes that the records
        # of this list do not say was read at it; what
        # the runs named here call; what a reader at an
        # older lock makes of an answer that says
        # `unread_why`; what an end that says no
        # `seats`, as one at a lock before that word
        # came in, and a node at this one make of each
        # other's refusals beyond the lines read; what a
        # refusal is read as here that crossed a second
        # link through a machine at 4ca59574, whose end
        # says `seats` and lacks this lock's `started`;
        # whether a seat's own arrival is let from an
        # end whose name no key proved; and what a node
        # at an older lock makes
        # of what a program of this lock wrote to its
        # store, both where a node runs on as it was
        # started while the machine's programs move to
        # this lock, and where the lock is taken back. At
        # d5644838, the lock core took after 7b286a57,
        # src/link/mod.rs, src/link/starts.rs, every
        # file of src/carry and of src/share,
        # src/ssh.rs, src/facts.rs,
        # src/node/link_end.rs, src/node/asker.rs and
        # src/node/start_unread.rs are unchanged.
        # src/wire.rs changes, read whole: it adds two
        # asks said at a node's socket, `Joined` and
        # `Recall`, their answers `Joined` and
        # `Recalled`, and the name `copies` of `Keeps`,
        # and takes none away; no frame of a link comes
        # or goes, src/link/mod.rs, which names them,
        # being unchanged. src/node/mod.rs was read in
        # each line it changes above its tests, with
        # src/node/joins.rs, which is new, read whole,
        # and src/node/recall.rs above its tests.
        # `Joined`: a join says which window on its own
        # machine it runs in, and the node lists the
        # session it joins, one of another machine, in
        # the newest such window for as long as the
        # join's connection stands (`be_joined`,
        # `place`). It is taken only from an asker
        # judged the person's own (`persons_own` of
        # src/node/asker.rs, not read), 256 stand at
        # most, and by its comment no link carries one.
        # The one line of src outside its tests that
        # sends it is of src/rejoin.rs, not read: so
        # while a machine moves to this lock, a join of
        # it asks a node still at the lock before,
        # which knows no such ask, and what the join
        # makes of that node's refusal was not read.
        # `Recall`, written so on the wire among what a
        # client asks the node, is not the `recall` of
        # the daemon's interface that core's portal
        # asks, by the comment over `RecallFor` of
        # src/wire.rs; the run that answers the
        # portal's, `recall` of src/node/mod.rs, is the
        # same line for line. By the new ask the end of
        # a link asks, for the machine at its other
        # end, what this machine's sessions wrote.
        # `recall_for`, read whole, refuses ahead of
        # reading the ask unless `keeps_a_maker` and
        # `is_its_makers` both answer yes, on what
        # `judged_noting` says of the asker: all three
        # are the same line for line and none was
        # read, so what they hold it to is the word of
        # the comment over `recall_for`: that this
        # machine keeps which machine made it and the
        # asker may say that machine asks. It reads four at once and
        # refuses the next, answers by this machine's
        # own reader and asks no machine on. No line
        # of src outside its tests sends that ask,
        # searched as text, and no file of core says
        # `"Recall"` or `Request::Recall`, searched the
        # same way: at this lock a node answers an ask
        # no program of mycelium makes, and who else
        # could make it at the socket was not read for
        # this record. A carry's line now lends its arrival
        # only the bookings made for the address it
        # names, and no room another booked for agents
        # (`Lent` of `Admits`, `lent`,
        # `admits_arriving` and `admits_ahead`, each
        # read whole): `admits_arriving` lets less than
        # it let at 7b286a57, and where the machine is
        # booked for another the log says the line
        # lends nothing. A session told its carry is
        # ordered is told too what the machine it goes
        # to declares its carrying program takes, or
        # `unsaid` (`ordered_as_judged`; `takes` of
        # src/steer.rs and `carry_takes` of
        # src/declared.rs, both read above their tests:
        # one line of 400 bytes at most, over which a
        # file named `takes` beside the machine's
        # configuration stands). The word is the other
        # machine's: the node that orders takes it from
        # the declaration it holds of that machine, and
        # it is held to one plain line of that length
        # wherever a declaration is read, that
        # machine's own file or one that came as JSON
        # (`carry_takes_read`); how the declaration
        # reaches the ordering node was not read.
        # Whether a machine core builds writes that
        # file, and what a harness makes of the word,
        # was not read either. `serve` and
        # `answer` change by the arms for the two asks
        # alone. `carried_as`, `start_went`,
        # `taking_a_turn`, `none_joined_carried`,
        # `none_joined_kept`,
        # `persons_relay_none_joined`, `carry_back`,
        # `recall` and `relayed_marked` are the same
        # line for line. Of src/link/budget.rs the one
        # run that changes, `drawn`, was read: a name
        # changes and no sum. src/link/refused.rs
        # changes in a comment. What that lock changes
        # of the name of the machine that keeps copies
        # is said in the record of rests above. Run
        # whole on that lock's own head ahead of its
        # merge, vm-desktop-moves-keep-their-window and
        # mycelium-lends-from-the-store pass.
        # vm-the-locked-node-recalls-by-pi-s-reader,
        # run at the lock before, was not run at this
        # one ahead of its merge, though this lock
        # changes src/node/recall.rs: it is left to the
        # runs main gets after. The text search of core
        # for the three start words finds this file
        # alone once more. This check builds for Linux
        # alone and no Mac built that lock ahead of its
        # merge, so a Mac that takes it may fail to
        # build mycelium. Not read at it: the tests;
        # PROTOCOL.md and RETRIES.md, which it changes;
        # src/rejoin.rs; src/hold/holder.rs and
        # src/hold/joins.rs; every other file that lock
        # changes that the records of this list do not
        # say was read at it; what the runs named here
        # call; what a program of the lock before
        # makes of a window that says `joined_at`, of a
        # steer that says `takes` or of either new ask;
        # and what a node at an older lock makes of
        # what a program of this one wrote to its store.
        # At cef8b39f, the lock core took after
        # d5644838, every file of src/share,
        # src/facts.rs, src/steer.rs,
        # src/node/link_end.rs, src/node/asker.rs,
        # src/node/start_unread.rs, src/node/joins.rs
        # and src/node/recall.rs are unchanged, and
        # src/ssh.rs changes in one line of its tests.
        # src/wire.rs changes, read whole: it adds two
        # asks said at a node's socket, `CarryAsked`
        # and `Unbegun`, and the word `unbegun` among
        # what a link says it carries; the second ask
        # is answered `Noted`, an answer that stood
        # already, and nothing is taken away.
        # src/link/mod.rs was read in each line it
        # changes above its tests,
        # src/link/node_away.rs, which is new, whole,
        # and src/link/starts.rs, src/link/carried.rs
        # and src/link/copies.rs in each line they
        # change above theirs. One frame comes,
        # `Unbegun`, named in this list by the change
        # that took the lock; `Carry` may say one word
        # more, said in the record over `frame Carry`;
        # none goes. A start changes in `hand` of
        # `Handing` in src/link/mod.rs, read whole. On
        # a link another machine dialled,
        # whose end runs apart from its node, a start
        # that names itself (`once`) and finds no node
        # at the socket, the connect ending as not
        # found or refused (`no_node_there`), is held
        # for the node: 25 seconds at most, eight a
        # link at most, none where the node has been
        # away a minute. It is handed on once, 250
        # milliseconds after the one before it, when a
        # node next answers that link's own asking
        # (`back` of `Away`; `from_node` and `carry`
        # of src/link/carried.rs, which count each
        # answer). Until this lock it was refused at
        # once, as one that names nothing still is,
        # and as one held past its bound is, in the
        # words it was. A start the node was asked is
        # never held, whatever came of it, and an end
        # its node keeps in its own process holds
        # none. The log says each start held and how
        # it fared, and of those refused unheld the
        # first until a node answers again. So a start
        # another machine asks of this one in the
        # seconds its node restarts, whatever restarts
        # it, may reach the node that started and
        # begin there. No line read writes the hold to
        # disk, so an end that stops meanwhile holds
        # it no more.
        # src/node/mod.rs was read in each line it
        # changes above its tests, src/node/unbegun.rs
        # and src/node/asked_carry.rs, both new,
        # whole, and src/carry/kept.rs,
        # src/carry/through.rs,
        # src/node/worker/carry.rs and
        # src/node/worker/own.rs in each line they
        # change. A start asked at this node's own
        # socket, not one another node relayed, that
        # has pi resume a session in a folder it names
        # has its word `strict` set, the word by which
        # a start needs the folder it names and not
        # the strict fence of a hold (`read_as_asked`
        # and `resumes_where_it_names`, in `counted`):
        # by the comments read it is held to that
        # folder, where it began at the machine's home
        # when the folder was gone, and one that names
        # no folder begins as it did. What holds such
        # a start (`start::begins_strictly`), what its
        # asker is answered where the folder is gone,
        # and what reads the command as pi's
        # (`starts::reopens`) were not read. Core's
        # modules/sessions-come-back asks such a start
        # of its own node for each session it brings
        # back after a reboot, naming the session's
        # folder and its program with `--session`
        # (`start_words` there, read): so where
        # mycelium reads that program as pi, a session
        # whose folder is gone begins at home no more
        # at this lock, and by that module's own lines
        # a start refused is tried again at its later
        # runs and then left. A start that names a folder the
        # machine hasn't and begins at home all the
        # same is said in the log
        # (`says_it_fell_home`). A node that carried a
        # session on and kept the carry as failed at
        # its answer step now asks the machine it went
        # to, through its link, whether the arrival
        # began no session (`ask_unbegun`, from
        # `settle_carries`): for a day after the carry
        # was ordered, four carries a look and one a
        # machine, a minute after an answer that is no
        # yes and doubling to fifteen. It keeps the
        # hold that machine answered the start with as
        # a line of its own in its record of carries
        # (`keep_started_there`; `started_there` of
        # src/carry/kept.rs), and asks only an end
        # whose hello says `unbegun` (`cannot_carry`).
        # On that node's `Noted` alone it marks beside
        # the session's done file that the start began
        # nothing (`mark_unbegun` of
        # src/carry/through.rs, after which the done
        # file is read as not started from), keeps a
        # second failure at the step that says nothing
        # started, and starts the session again where
        # it left, by the road a failed carry is
        # brought back by (`stopped_here` and
        # `back_failed`, neither read), telling who
        # answers for it (`tell_stopped`, read in the
        # lines it changes). So a machine at this lock
        # may run again, on another node's word, a
        # session whose carry it had left closed. The
        # ask goes by the link this node keeps as
        # reaching the machine the carry went to
        # (`unbegun` and `send` of `Asks` in
        # src/link/starts.rs, the second the same line
        # for line); what proves that link's far end is
        # that machine was not read here, and the yes
        # is believed of whichever end answers there.
        # An end of a build before this lock says no
        # `unbegun` in its hello and is asked nothing,
        # whatever build its node is; an end of this
        # build may hand the ask to a node of an older
        # one, as where a node runs on while its
        # machine's programs move to this lock, and
        # what that node answers was not read. Any
        # answer but that yes leaves the session
        # closed, as it was. By the comment over
        # `back_unbegun`, a node stopped once it kept
        # that second failure and before it started
        # the session does of it, as it starts again,
        # what it does of any failed carry a stop
        # left untold; that was not read. What a node
        # answers to the ask is said in the record
        # over `frame Unbegun`. `untold` of
        # src/carry/kept.rs reads the node's own lines
        # in the file's order, so a failure kept after
        # a telling is owed a telling of its own. A
        # hold's own session named again by its
        # program, as pi reopening that session with
        # each flag of its model said once at most,
        # marks its hold no more (`resumes_its_own`,
        # `is_its_own` and `named` of
        # src/node/worker/own.rs), so by the comments
        # read its seat is still told who asked it;
        # `names` and `first_of` of
        # src/node/ended/sessions_held.rs, which say whose
        # the session is, were not read. What a cell is
        # told of its quest gains the other living
        # sessions of the quest and the one that holds
        # its purpose (`forage_cells`; `doubles` of
        # src/node/hub.rs, not read). A node says who
        # ordered a carry of its own as its node, and
        # no more that it eased its machine
        # (`ordered_said`). `answer` and `answered`
        # change by the arms for the two asks alone,
        # and `serve`, `recall`, `carried_as`, `lent`,
        # `admits_arriving`, `admits_ahead`,
        # `start_went`, `taking_a_turn`, `carry_back`,
        # `relayed_marked`, `be_joined` and
        # `folders_said` are the same line for line.
        # Of src/main.rs, `joined_on` changes, read: a
        # first wait given, as only a test gives one,
        # shortens one wait more. What that lock
        # changes of the name of the machine that
        # keeps copies is said in the record of rests
        # above. Run whole on that lock's own head
        # ahead of its merge,
        # vm-desktop-moves-keep-their-window,
        # vm-a-fenced-run-stays-fenced,
        # vm-a-switch-paces-a-running-node,
        # vm-the-locked-node-recalls-by-pi-s-reader
        # and mycelium-lends-from-the-store pass. None
        # of the five asks a start of a node that is
        # away, an `unbegun` or a carry for a program:
        # they show that the lock builds and that what
        # they held before holds, and nothing of what
        # this record says the lock brings. The
        # text search of core for `--ssh-keeps-copies`
        # and `--rests-links` finds this file alone
        # once more; `--here-mark` core has handed its
        # nodes since, by modules/mycelium/here.nix.
        # No file of core but this one says
        # `CarryAsked` or `ByAProgram`, the names
        # src/wire.rs gives the carry a program asks
        # and who asks it, searched as text. This
        # check builds for Linux alone, and no Mac had
        # built that lock as it merged; one built its
        # mycelium whole after, 9110 tests passing, by
        # its keeper's word, which no check of core
        # holds. Not read at
        # it: the tests; PROTOCOL.md and RETRIES.md,
        # which it changes; src/declared.rs,
        # src/rejoin.rs, src/forage.rs,
        # src/node/hub.rs, src/node/cut.rs and the
        # files of src/hold, of src/networks and of
        # src/node/ended; every other file that lock
        # changes that the records of this list do not
        # say was read at it; what the runs named here
        # call; what an asker makes of a start held 25
        # seconds and then refused, or of one handed
        # on and begun after it stopped waiting, which
        # by the comment of src/link/node_away.rs the
        # same start asked again joins; whether a
        # start an end still holds for its node, or
        # has just handed it, is among what that node
        # reads before it answers that an arrival
        # began no session, the hold being the end's
        # alone and the wait a carry's answer step
        # makes before it fails not read; and what a node at
        # an older lock makes of the lines this one
        # adds to its record of carries and of the
        # mark beside a done file, where the lock is
        # taken back.
        # At 20a538cd, the lock core took after
        # cef8b39f, src/wire.rs was read whole above
        # its tests, and takes nothing away. It
        # brings one ask, `Secret`, said in the
        # record over `frame Secret`; the bounds an
        # `Unbegun` names within, said over that
        # frame; a word a node says of its folders,
        # `copies_in`, said in the record of rests;
        # and a word a `Start` may say, `within`: how
        # many milliseconds its asker still waits.
        # Read in src/link/mod.rs,
        # src/link/starts.rs and
        # src/link/node_away.rs, in the runs named: an
        # asker's end says it (`asks_start`), and the
        # end that hears it holds the start for a
        # node that is away no longer than that wait
        # less ten seconds, nor than the 25 seconds
        # it held one before (`held_most`). A start
        # that says no wait is held as before, and
        # by the comment an older end drops the word
        # unread. The wait is counted from when the
        # start's line was read off the link
        # (`StartsRead`). Also read there: an end tells
        # its node which sessions the other machine
        # holds twice (`say_twice`), on which by the
        # comments nothing acts yet; it says when
        # its own machine moved (`say_moved`); and it
        # keeps its maker's mark where its node was
        # too slow to answer (`keep_machine`). In
        # src/node/mod.rs, in the runs named: a
        # session brought back begins in the folder
        # its carry's line keeps (`back_folder`,
        # `back_start`), and is asked once more at
        # home where that folder is gone
        # (`back_asked`); a room eases by its own
        # record of what its seats run in
        # (`eases_by`, `seats_fences`); and a recall
        # is refused of a machine the node does not
        # read as its maker (`unread_as_its_maker`),
        # said once. A worker asks its node that its
        # own hold be marked as begun with no tree
        # (`StoodOwn`; `stood` of
        # src/node/worker/own.rs, read), and the
        # daemon's `carry` takes a reason, `why`,
        # said in the record over `frame Carry`.
        # src/ssh.rs changes in one line, inside its
        # tests. Run whole on that lock's own head
        # ahead of its merge,
        # vm-desktop-moves-keep-their-window,
        # vm-a-fenced-run-stays-fenced,
        # vm-a-switch-paces-a-running-node,
        # vm-the-locked-node-recalls-by-pi-s-reader
        # and mycelium-lends-from-the-store pass.
        # None of the five was read to ask anything
        # the records of this lock say it brings:
        # they show that the lock builds and that
        # what they held before holds, and nothing
        # more of it. No file of core but this one
        # says `StoodOwn`, searched as text. This
        # check builds for Linux alone,
        # and no Mac had built that lock as it
        # merged. Not read at it: the tests;
        # PROTOCOL.md and RETRIES.md, which it
        # changes; src/main.rs but the runs these
        # records name; src/declared.rs,
        # src/rejoin.rs, src/state.rs, src/facts.rs,
        # src/client.rs, src/stand_in.rs and
        # src/record.rs; src/node/cut.rs,
        # src/node/hub.rs, src/node/worker/mod.rs,
        # src/node/worker/reads.rs and the files of
        # src/node/ended; src/carry/ease.rs and
        # src/carry/easing.rs; src/link/outbox.rs,
        # src/link/stubs.rs, src/link/twice.rs,
        # src/link/here_watch.rs and
        # src/link/tally.rs; the files of src/daemon,
        # of src/hold and of src/share; every other
        # file that lock changes that the records of
        # this list do not say was read at it; what
        # the runs named here call; the lines of
        # src/link/mod.rs, src/link/starts.rs,
        # src/link/node_away.rs and src/node/mod.rs
        # outside the runs these records name; which
        # askers' starts say `within`; what an end
        # or a node at an older lock makes of the
        # words this one adds; and what a node at an
        # older lock makes of the `folder` this one
        # adds to a carry's kept line, where the
        # lock is taken back.
        # At 346ed52c, the lock core took after
        # 20a538cd, 143 mains on: by `ssh --acts` it
        # brings four frames and no ask or share
        # more, `Stops`, `StartsOf`, `Weigh` and
        # `Stands`, each read and said in its own
        # record below, and the secret's record was
        # read again as it asks. No other record of
        # this list was read again at it, and
        # src/wire.rs was not read whole: that read
        # follows in a change of its own. Run whole
        # at b42658e1, the commit that made the
        # checks true for it, ahead of its merge,
        # the five the lock before ran pass, with
        # mycelium-takes-its-callers-words and
        # a-reopen-reads-its-lock-s-words. This
        # check builds for Linux alone, and no Mac
        # had built that lock as it merged.
        # In the change after that lock's,
        # src/wire.rs was read whole above its tests
        # against 20a538cd. It takes nothing away but
        # words of two comments, which say now that
        # a start naming a folder its machine hasn't
        # is refused where it is `strict` and where
        # it came in a fence to a machine that
        # begins it under another account's home,
        # and begins in that machine's home
        # otherwise; what refuses it was not read.
        # It brings three asks of a node's own
        # socket, `HoldsKept`, `Stops` and
        # `StartsOf`, with what each is answered;
        # `Stands`, said in the record over
        # `frame Stands`, was an ask of 20a538cd's.
        # The last two are the asks the frames of
        # those names carry, said in their records
        # below. `HoldsKept` is answered each
        # session the node keeps a line of so that
        # it comes back after a boot, and how it
        # stands (`KeptHold`); by its comment it
        # begins, keeps and takes away nothing, and
        # `answer` of src/node/mod.rs answers it
        # beside `Sessions` and `Rests`, where no
        # line read judges who asks.
        # src/node/kept_told.rs, new, which makes
        # the answer, was read in its opening
        # comment alone. A node's `Carry`, by which
        # a link's process is handed its node's
        # asks, says four words more, `weighs`,
        # `stands`, `stops` and `starts_of`: whether
        # the link carries each of the four frames,
        # a link that says none being handed none.
        # An answer may be `Weighed`. What an end
        # holds an ask that names sessions to
        # before its node is handed it is said in
        # `named_within`: 256 ids, each of 128 bytes
        # at most. The records of this list that
        # said 20a538cd were each read again in that
        # change, as each says.
        # At 80696ff3, the lock core took after
        # 346ed52c, 73 mains on: `Frame` of
        # src/link/mod.rs and `Request` of src/wire.rs
        # are the same line for line and this check
        # passes with its list as it was, so it brings
        # no frame, ask or share more. src/wire.rs
        # gains seventeen lines and loses none: two
        # fields of the person's own answer on their
        # starts, said in the record over
        # `frame StartsOf` with who sends that frame
        # now. The secret's record was read again as
        # it asks, and the four lines more of
        # src/share/exchange.rs that
        # mycelium-lends-from-the-store holds, as the
        # record of `carry_from` above says. No other
        # record of this list was read again at it,
        # and 69 files of src change. Run whole at
        # 0ee5fb7d, the commit that made the checks
        # true for it, ahead of its merge:
        # mycelium-lends-from-the-store,
        # mycelium-takes-its-callers-words,
        # a-reopen-reads-its-lock-s-words,
        # every-call-to-mycelium-is-where-its-row-says
        # and this check pass, with
        # vm-a-fenced-run-stays-fenced,
        # vm-a-switch-paces-a-running-node and
        # vm-the-locked-node-recalls-by-pi-s-reader
        # whole, the three merge-net named for it;
        # vm-desktop-moves-keep-their-window passed
        # whole five times of five, as its quarantine
        # entry asked of the lock that took it off.
        # None of these was read to ask anything the
        # records of this lock say it brings. This
        # check builds for
        # Linux alone, and no Mac had built that lock
        # as it merged.
        # At 11769b2e, the lock core took after
        # 80696ff3, 48 mains on: `Frame` of
        # src/link/mod.rs is the same line for line,
        # though what its `Senses` carries gains a
        # field, `fences`, said in the record over
        # `frame Senses`. `Request` of src/wire.rs
        # gains nine lines and loses none, all of
        # them that field of `RoomSenses` and its
        # comment, and this check passes with its
        # list as it was, so it brings no frame, ask
        # or share more. src/wire.rs gains 62 lines
        # and loses none: that field, `address` of
        # `Started`, which a start is answered, and
        # tests. By their comments, and the
        # `skip_serializing_if` on each, a field is
        # left out where it is unsaid, and a test of
        # that file holds that a `RoomSenses` with
        # no fence said writes none. By its comment
        # `address` is the address a session was
        # present as, where the node that answers
        # proved one present. Who fills it, who is
        # answered it, and what an end a lock behind
        # makes of either field where it is said,
        # were not read. The records over `frame
        # StartsOf`, `frame Secret` and `frame
        # Senses` each say what was looked at of
        # theirs at this lock, and the record of
        # `carry_from` above its own; no other
        # record of this list was looked at, and 78
        # files of src change. Run whole at
        # eba44033, the lock's head, ahead of its
        # merge: mycelium-lends-from-the-store,
        # mycelium-declares-what-work-needs,
        # mycelium-takes-its-callers-words,
        # every-check-says-what-it-proves,
        # no-change-raises-a-held-count and this
        # check pass, with
        # vm-a-fenced-run-stays-fenced,
        # vm-a-switch-paces-a-running-node,
        # vm-the-locked-node-recalls-by-pi-s-reader
        # and vm-desktop-moves-keep-their-window
        # whole, once each; and, asked for by name
        # at that head only after its merge,
        # a-reopen-reads-its-lock-s-words and
        # every-call-to-mycelium-is-where-its-row-says
        # pass there. None of these was read
        # to ask anything the records of this lock
        # say it brings. This check builds for Linux
        # alone, and no Mac had built that lock as
        # it merged.
        # At 94bf59d5, the lock core took after
        # 11769b2e, 104 mains on: `Frame` of
        # src/link/mod.rs, 413 lines, is the same
        # line for line, and that file names
        # `Entries` nowhere, so this check passes
        # with its list as it was and the lock
        # brings no frame or share more. `Request`
        # of src/wire.rs, what a node is asked at
        # its own socket, gains two asks, `Entries`
        # and `EntriesFor`, and `Response` an
        # answer, `Entering`, with three types more
        # and no line lost. A node told no reader of
        # entries refuses them in its own words, and
        # the header of src/node/entries.rs says the
        # person's own login is answered and that no
        # frame of a link carries the ask yet; of
        # that file, new at this lock, only the
        # header and two refusals were read, so who
        # else is answered, and what a node given a
        # reader opens to them, was not read.
        # mycelium-says-entries-only-where-told
        # holds that core hands a node one only
        # where a machine is told it. The records over
        # `frame StartsOf`, `frame Secret` and
        # `frame Senses` each say what was looked at
        # of theirs at this lock, and the record of
        # `carry_from` above that it was not read
        # again; no other record of this list was
        # looked at, and 109 files of src change.
        # Run at 8e7a71a6, the lock's head, ahead of
        # its merge: the gate, which builds each
        # check the change reaches, passed, with
        # vm-a-fenced-run-stays-fenced,
        # vm-a-switch-paces-a-running-node,
        # vm-the-locked-node-recalls-by-pi-s-reader
        # and vm-desktop-moves-keep-their-window
        # whole, once each. The change moved no
        # machine's node to that lock: the nodes
        # started on it were those tests' alone, and
        # no Mac had built it as it merged.
        # At 71f90dc9, the lock core took after
        # 94bf59d5, 38 mains on: `Frame` of
        # src/link/mod.rs, 439 lines, gains 26 and
        # loses none, the three frames of a
        # session's entries, `Entries`, `Entered`
        # and `Unentries`. The change that cut the
        # lock named them as it brought them, by the
        # road this check's header gives a lock cut
        # by hand: lock-follows moves the lock
        # forward only, following mycelium's
        # `green`, and the net's round at c3c79542
        # of core's main, which holds the lock
        # before, had passed, by the net room's own
        # line. src/wire.rs is unchanged, so a node
        # is asked nothing more at its own socket.
        # The records over `frame StartsOf`,
        # `frame Secret`, `frame Senses` and
        # `frame Entries` each say what was looked
        # at of theirs at this lock, and the record
        # of `carry_from` above that it was not read
        # again; no other record of this list was
        # looked at, and 74 files of src change,
        # 8,156 lines in and 413 out.
        # Run ahead of its merge: the gate passed at
        # b362afb6, the lock's head; and
        # vm-a-fenced-run-stays-fenced,
        # vm-a-switch-paces-a-running-node,
        # vm-the-locked-node-recalls-by-pi-s-reader
        # and vm-desktop-moves-keep-their-window
        # ran whole, once each, at 126ce2fc, the
        # commit that moves the lock, their passes
        # standing at the head, which moved none of
        # them. The change moved no machine's node
        # to that lock, and no Mac had built it as
        # it merged.
        # At 5e529f18, the lock core took after
        # 71f90dc9, 53 mains on: `Frame` of
        # src/link/mod.rs, now 474 lines, gains no
        # frame and loses none, a search of its
        # names finding the same 41 at each lock.
        # `Presence` and `Patch` each gain two
        # words, `held_before` and `returning`, said
        # in the record over `frame Presence`.
        # src/wire.rs gains 74 lines and loses 14,
        # each read: `Request` gains `Returns`, a
        # read the node answers in its plain answer
        # beside `StartedBy` (`returns_told` of
        # src/node/returning.rs, read): of each
        # session named that this machine runs, the
        # holds its row says it stood in before and
        # how its return after a boot stands,
        # without the node's own sentence, 1,024 ids
        # an ask at most. It changes nothing. That
        # arm is in `answer` of src/node/mod.rs,
        # which answers `Sessions` too, and weighs
        # no asker there; whether a worker's socket
        # is refused it before that was not read.
        # `Carry`, by which an end is handed
        # what its node asks over the link, gains
        # the word `entries`, whether the link
        # carries an ask for a session's entries; an
        # ask for a session's entries may say
        # `follow`; and what answers it gains
        # `Quiet`, and a `Cut` that may name no
        # entry. By the comments of src/wire.rs
        # each is said only to an ask that follows.
        # The change that cut the lock held the
        # lines mycelium-lends-from-the-store reads
        # as it brought them, and the records over
        # `frame Senses`, `frame Entries`,
        # `frame Presence` and `frame Secret` say
        # what was read of theirs; no other record
        # of this list was looked at, and 107 files
        # of src change, 11,303 lines in and 926
        # out. The net's round at 80c93974 of core's
        # main, which holds the lock before, had
        # passed, by the net room's own line.
        # Run ahead of its merge: the gate passed at
        # 566e9cf1, the lock's head; and
        # vm-a-fenced-run-stays-fenced,
        # vm-a-switch-paces-a-running-node,
        # vm-the-locked-node-recalls-by-pi-s-reader
        # and vm-desktop-moves-keep-their-window
        # ran whole, once each, at 954eb8de, the
        # commit that moves the lock, their passes
        # kept again at the head, which moved none
        # of them. vm-desktop-comes-back-after-a-boot
        # and
        # vm-desktop-comes-back-after-a-boot-the-node-begins
        # ran whole at 954eb8de too, once each, 3
        # passed in each. Those runs say core's own
        # cases pass at the lock; none was read for
        # a case of what this record says the lock
        # brings. The change moved no machine's
        # node to that lock, and no Mac had built it
        # as it merged.
        # At 725f8558, the lock core took after
        # 5e529f18, 24 mains on: `Frame` of
        # src/link/mod.rs is the same line for line,
        # 474 lines and 41 names. What `Presence`
        # and `Patch` now carry in two words they
        # had, and whose word of a starter is kept,
        # is said in the record over
        # `frame Presence`. src/wire.rs gains 78
        # lines and loses 4, each read: no word is
        # added; what a node answers of a session's
        # return is read word by word
        # (`holds_before_read`, `return_read`), so
        # one in a shape this build can't read costs
        # that word and no other; the rest is a
        # note over a start's folder and a test. The
        # command reads a leading `~` of a sprout's
        # folder as this account's home
        # (`tilde_as_home` of src/main.rs, read),
        # which is what the lock was cut for. A
        # lane sprouted below its asker's hold is
        # answered the address its session is
        # present as, once one is, within a hundred
        # seconds of its ask
        # (src/node/worker/sprout/below.rs, read).
        # src/carry and src/share/crossing.rs were
        # read and move nothing a frame carries.
        # src/link/dial.rs, 97 lines in and 55 out,
        # was read in each: the two bounds of a
        # program's hello and the reader that marks
        # a way heard over are named anew, and the
        # rest is comments and tests; what
        # mycelium-lends-from-the-store asks of a
        # lock that changes that file is said in its
        # own comment. Not read: src/rejoin.rs, 427
        # lines in and 56 out; the rest of
        # src/main.rs, 189 and 38 in all;
        # src/node/first_look.rs; the tests; and
        # whatever else of the 43 files of src that
        # change, 4,006 lines in and 467 out, this
        # record and the two it names do not say
        # was read. The records over `frame Presence`
        # and `frame Secret` say what was read of
        # theirs; no other record of this list was
        # looked at. The net's round at 64b34cf4 of
        # core's main, which holds the lock before,
        # had passed, by the line of the room that
        # keeps the rooms. Run at 8e7acb16, the
        # commit that moves the lock and its head:
        # the gate passed, no pin of core's red;
        # vm-desktop-moves-keep-their-window, 4
        # passed; vm-a-fenced-run-stays-fenced, 24;
        # vm-a-switch-paces-a-running-node, 2;
        # vm-the-locked-node-recalls-by-pi-s-reader,
        # 1; each whole, once, ahead of the merge.
        # vm-desktop-comes-back-after-a-boot, 4
        # passed, ended twenty seconds after it,
        # and
        # vm-desktop-comes-back-after-a-boot-the-node-begins,
        # 4 passed, five minutes after it.
        # Those runs say core's own cases pass at
        # the lock; none was read for a case of what
        # this record says the lock brings. The
        # change moved no machine's node to that
        # lock, and no Mac had built it as it
        # merged.
        # At 590427ac, the lock core took after
        # 725f8558, 18 mains on: `Frame` of
        # src/link/mod.rs is the same line for line,
        # 474 lines and 41 names. src/wire.rs gains
        # 182 lines and loses 30, each read: none of
        # them adds an ask or an answer. What a node
        # answers of a
        # session's return is read by hand (`read`
        # of `Returned`), so an entry that is no map
        # of words costs its session's words and no
        # other's, a word left out or said as null
        # is none said, and what went unread is kept
        # by its key for the asker to say (`Unread`),
        # in a field marked to be left out of what
        # is written. A line a node keeps of a held
        # session (`KeptHold`) gains `begins` and
        # `cause`, each read as none where a later
        # build says a word this one doesn't know
        # (`word_or_none` of src/record.rs); what a
        # build from before the lock makes of a line
        # that has them was not read. The rest is
        # tests. The
        # command asks for the zone's own folder in
        # place of the zone's name where that zone
        # isn't checked out here, the sprout names
        # another machine or a need, and a rule here
        # moved it with that zone (`zones_own_folder`
        # of src/main.rs, read, and `Out` of
        # src/sprout.rs, read in its changed lines),
        # which is what the lock was cut for. The
        # folder is this account's home joined with
        # the start's folder and the zone. By the
        # read of the command's keeper at mycelium's
        # 6df5b001, sixteen mains past this lock,
        # not run and not made here, it goes to this
        # machine's own node, which judges it as it
        # does a folder its person names, and the
        # machine that takes the sprout hears a
        # rule's folder and a zone of plain steps.
        # By the comment over `zones_own_folder` a
        # node from before the cure moves such a
        # folder with its zone; no run here put this
        # command to a node of an older main. Core's
        # portal runs this command with a need for
        # its sprouts (modules/portal/src/sprout.rs),
        # so it is cured with it. A
        # sprout naming no machine and no need is
        # not so asked, and core's launcher builds
        # its own sprout for the node (`request_of`
        # of modules/agents/src/sprout.rs) and runs
        # no command, so neither is cured by this
        # lock.
        # The rest of what src/main.rs changes, 49
        # lines in and 22 out in all and each read,
        # names its examples anew. src/carry, 44 in
        # and 21
        # out, was read in its changed lines: a kept
        # carry's word of where its failure arose
        # gains `unplaced`, which by its comment a
        # build from before it reads as no word. Not
        # read: src/share/exchange.rs, 1,111 lines
        # in and 24 out; src/node/worker/hyphae.rs
        # and the machines.rs beside it;
        # src/store/folders.rs; src/served;
        # src/node/sensing.rs; src/rejoin.rs, 223 in
        # and 2 out; the tests; and whatever else of
        # the 65 files of src that change, 5,750
        # lines in and 904 out, this record and the
        # two it names do not say was read. The
        # records over `frame Presence` and
        # `frame Secret` say what was read of
        # theirs; no other record of this list was
        # looked at. Run at 755e9761, the commit
        # that moves the lock and its head: the gate
        # passed; vm-desktop-moves-keep-their-window,
        # 4 passed, whole, once, ahead of the merge;
        # no other VM test ran ahead of it, and the
        # rest were left to the net's round after
        # the merge. Those two runs say the cases
        # they hold pass at the lock; none was read
        # for a case of what this record says the
        # lock brings. The lock was named for
        # commands, yet a machine whose `nodeFrom`
        # names no build starts its nodes as this
        # one (modules/mycelium/home.nix), and a
        # link's key is pinned to run it (`pinned`
        # of modules/mycelium/system.nix). No check of
        # core runs this command or that end against
        # a node of an older main. The change moved
        # no machine's node to that lock, and no Mac
        # had built it as it merged.
        # At c730195c, the lock core took after
        # 590427ac, 11 mains on: `Frame` of
        # src/link/mod.rs is the same line for line,
        # 474 lines and 41 names, and that file
        # changes one line, of a test. src/wire.rs
        # gains 8 lines, read: `KeptHold` gains
        # `ran`, the fence a kept session ran in,
        # read as none where a build says a word
        # this one doesn't know; what a build from
        # before the lock makes of a line that has
        # it was not read. src/main.rs gains
        # 19 lines, read: a zone's path that names
        # no place is asked of the node as the one
        # place the judging took it for, by that
        # place's own name, and the command says
        # which it took (`taken_as`). The judging
        # is src/sprout.rs, 140 lines in and 4 out,
        # known here only by its commit's words
        # (b83ed56e): the one place that ends in
        # the most of the path's last steps, where
        # those are two or more, and a refusal that
        # names the places where one step alone is
        # shared or several end so. src/main.rs
        # changes in no other line, so no command
        # or flag it declares changes shape there.
        # `cells` and `attach`
        # find a session by any address its
        # presence says it goes by, by the words of
        # e37e450e and no read here; a lane's move
        # wakes no parked cell, by those of
        # fda48e4e. Core's portal runs this command
        # for its sprouts and reads what it prints
        # as JSON (modules/portal/src/sprout.rs), so
        # a path the command takes for a place is
        # so taken for the portal's sprout; the
        # line that says which was taken goes by
        # `tell` of src/lines.rs, and whether the
        # portal shows it was not read. Core's
        # launcher builds its own sprout still and
        # runs no command, so no path it sends is
        # so taken. Not read: src/networks,
        # 364 lines in and 6 out; src/node/sensed
        # and src/node/sensing.rs; src/served;
        # src/places.rs; the tests; and whatever
        # else of the 45 files of src that change,
        # 1,735 lines in and 420 out, this record
        # and the three it names do not say was
        # read. The record at the lend's check says
        # what was read of src/link/dial.rs, and
        # those over `frame Presence` and
        # `frame Secret` what was read of theirs;
        # no other record of this list was looked
        # at. Run at 8d629f0f, the lock's own
        # commit and its head, before the merge:
        # the gate, and the one VM test a lock's
        # rule names, its 4 cases whole and once.
        # Both passed and no other VM test ran
        # first. Neither run was read for a case
        # of what this entry says the lock brings,
        # as none was at the lock before. Nothing
        # of core reads a
        # return's `ran`, by a search at core's
        # e53180f6, three merges past the lock's,
        # for that word in each of the 26 files
        # under modules, but this one, that say
        # `returning`, the portal's and the shell's
        # among them: each of the 52 lines found is
        # prose or a name of the file's own. As at
        # the lock before, no check of core runs
        # the command or a link's end against an
        # older main's node, no machine's node was
        # moved by the change, and no Mac had built
        # the lock when it merged.
        # At 868c1bfc, the lock core took after
        # c730195c, 19 mains on: `Frame` of
        # src/link/mod.rs keeps its 41 names and has
        # 478 lines, four more, each a doc line of
        # its last arm, `Carries`, linking
        # `kept::told` and `kept::MOST_TOLD`. That
        # file gains 66 lines and loses 4,776: what
        # one node asks another, what a link sends
        # and how a way crosses stand in sixteen new
        # files under src/link, which the lends check
        # reads with it. src/wire.rs gains 302 lines
        # and loses 38, read: `Asked` gains `asker`,
        # written among its other words where the
        # counting node read it: how many terminals
        # were joined to the asking hold, since when
        # none was, and what the asking session says
        # was typed (`Typed`: the hash of a line,
        # when, and one to eight changes of at most
        # 512 bytes each, one said otherwise read as
        # none said), that last the asker's word
        # alone. What a build from before this lock
        # makes of an `Asked` that holds them was not
        # read. src/main.rs gains 245 lines and loses
        # 14, read: `sprout` takes `--typed`, that
        # JSON as a worker's session says it; at the
        # node's own socket the command leaves it out
        # and says so, and where a node refuses the
        # ask for the field it asks once more without
        # (`before_typed`). A sprout naming no place,
        # asked from no repository, is asked of the
        # node by the word for none, and the command
        # says that too (`with_none`). It declares no
        # other flag or command anew. No line of core
        # says `--typed`, by a search at core's
        # 40c34083, the merge after the lock's. Known
        # here by their commits' subjects alone:
        # "keep how a sprout's asking hold stood"
        # (48d64a27), "no place said begins with
        # none" (6a23ccfd), "own word wakes for a
        # lane's move" (75c785e7) and "refuse a
        # README no look would read" (10e8cb25). Not
        # read: src/sprout.rs, 112 lines in and 64
        # out; src/node/asker.rs; the tests; and the
        # rest of the 69 files of src that change,
        # which gain 8,165 lines and lose 5,317 in
        # all, beyond what this entry and the three
        # it stands beside say. Run at 2126ffce, the
        # head the lock merged from: the gate, and
        # four VM tests whole, the one a lock's rule
        # names and three the gate's needs named as
        # owning a file that head touched. All
        # passed. None was read for a case of what
        # this entry says the lock brings. No check
        # of core runs the command or a link's end
        # beside a node of an older main, the merge
        # moved no machine's node, and no Mac had
        # built the lock by then.
        # At 376b1744, six mains past 868c1bfc:
        # `Frame` is the same 478 lines, 41 names,
        # and src/wire.rs the same bytes, so no word
        # a link or a command carries changed its
        # shape. src changes in 32 files, 2,422 lines
        # in and 1,687 out, 1,736 and 1,563 of them
        # under src/lend, the move the lends check's
        # record says. Read of the others:
        # `forage::judged_by`, new in src/forage.rs,
        # gives the addresses a presence is judged
        # by, 64 at most: the first it lists, its
        # session's own wherever listed, and of the
        # others those listed last. src/link/mod.rs,
        # src/link/usable.rs, src/networks/made.rs,
        # src/store/folders/laid.rs,
        # src/node/worker/holding.rs and
        # src/node/worker/rouse/seat.rs take it where
        # they took `forage::addresses`, the first
        # 64, or a count of their own. What a node of
        # each lock makes of one presence listing
        # more was not read, and no check of core has
        # such a presence. src/node/starts.rs, 110
        # lines in and 2 out: the node's own bringing
        # back of a session (`returns_by_the_node`)
        # no longer counts as new work from its
        # second in an hour, and is held to
        # `RESUMED_AN_HOUR`; src/node/mod.rs books it
        # as a resume (`resumed`). src/main.rs, 14 in
        # and 5 out: `with_none` says which
        # repository a sprout's link leads to where
        # no checkout here is of it
        # (`sprout::unhoused`), where it said the
        # sprout named no place. Not read:
        # src/sprout.rs but that function, 154 lines
        # in and 22 out; the tests; PROTOCOL.md, 41
        # lines in and 9 out. The six mains merged
        # thirteen commits, known here beyond that by
        # their subjects. No check of core runs a
        # link's end of this lock beside a node of an
        # older main, and by its lead's word no Mac
        # had built it when this was written.
        # At 9239eae0, 51 mains past 376b1744: `Frame`
        # is the same 478 lines, 41 names, so no frame
        # came, went or was named anew; what one
        # carries moved where src/wire.rs did, which
        # gains 221 lines and loses none, read above
        # its tests, as the next sentences say. A
        # program may
        # ask a node which networks it guards
        # (`Guarded`, answered by their names). It may
        # ask for an act (`Act`, a name and the
        # machine that runs it, any other field
        # refused), which goes as a run that says
        # `act` and names no command: by the source's
        # own words a node or an end from before the
        # word reads past it and refuses the run, so
        # an act asked of an older machine runs
        # nothing. What a machine at this lock lets
        # of one is said over src/acts.rs, whose code
        # was not read: an act is a name and nothing
        # else, the words it runs the machine's own,
        # read from the declaration only root writes,
        # and one of a name runs at a time. What a
        # machine declares is core's
        # (modules/mycelium/acts): its two checks read a
        # machine's evaluation and run nothing, and
        # vm-a-node-does-only-its-machine-s-named-acts
        # runs the declared words as the node's account
        # with no node, so it holds what root lets that
        # account do and no check of core's runs a node
        # of this lock doing an act.
        # An ask for a session's entries may
        # say `last`, `before` and `lean`, each left
        # out where unsaid, so an older node reads an
        # ask for the whole; and a sprout may say
        # `typed`, what its asker says the person
        # typed, read as none where it can't be so.
        # src changes in 182 files, 26,618 lines in
        # and 14,695 out, by 195 commits known here by
        # nothing more; PROTOCOL.md gains 602 lines
        # and loses 74. Not read: src/main.rs, 454
        # lines in and 39 out, but that the functions
        # the lends check's record names are the same;
        # src/sprout.rs, 137 in and 33 out;
        # src/forage.rs, 25 in and 14 out; every other
        # file; the tests. No check of core runs a
        # link's end of this lock beside a node of an
        # older main. By its lead's word no machine
        # that is not a worker had run a main past the
        # 1535th when this was written, and the way
        # back from a store this lock's node wrote is
        # unread.
        "frame Start"
        "frame Steer"
        "frame Update"
        # Another machine asking how the take of the build this machine
        # runs went, answered as this machine's node says it. Whoever
        # judges a build good for every room reads each room's own word,
        # from a room beside it as readily as from its maker: so this
        # machine's end of a link asks its node on any of three grounds,
        # whatever the other machine is to this one, and refuses the ask
        # where none holds. One is the key the link came in by, which
        # proves the other machine's name. Another is this node's own
        # dial, where that dial pins the name of the machine it reaches,
        # goes over no way a provider's program keeps and reaches no
        # machine the node can give back. One dial is so, a line of a
        # file `--ssh-file` names: it pins the name its link first says,
        # and behind that name is no key's proof but the word of the
        # line's writer, with a host key only as far as the options the
        # node dials with hold the far end to one, which it neither sets
        # nor checks. Core's home module passes `--ssh-file` for a realm
        # whose `links` are each written with a host key
        # (links/held.nix):
        # its file names the machine each line reaches, and the words
        # its node dials with have SSH take that line's key from the
        # one file the machine declares it in. The third
        # is its dial of an `--ssh` word, one for each machine `links`
        # names as a destination alone, where the far end says that
        # word as its name: it pins
        # no name, and behind it is the word of whoever wrote the word,
        # with a host key only as far as the options the node dials with
        # hold the far end to one. That through a
        # provider's program does pin a name: of a machine the node made,
        # the one its provider said as it made it, or else, as of a
        # machine a line of the `--vias-file` names, the one its link
        # first says. But it goes over a way the program keeps, to a
        # machine the node can give back, so it is no ground. So on a
        # machine core builds the ask is answered over a link that came
        # in by a key, over the dial of a line `links` holds to a host
        # key, and over the dial of an `--ssh` word that its far
        # end says as its name. Otherwise
        # over a link this node dialled it is refused. Whether a room's
        # end so answers its maker rests on how the provider's program
        # brings the link in there, which this list doesn't read. An
        # asker sends the frame only to a link end whose hello says
        # `stood`, since one older would skip a frame it can't read: that
        # word is the link end's own and no condition on who is answered,
        # and a link end whose node is older than the word hands the
        # asker that node's refusal of an ask it can't read. And it
        # sends it only where something held the other machine to its
        # name before it said one: the key its link came in by, or this
        # node's own dial through a provider's program to a place that
        # is that name, which tells that dial from the same program's
        # to a place that isn't, or of a line of its SSH file that the
        # file names as its far end says (src/link/stood.rs), as a line
        # `links` holds to a host key is named. So none is sent over a
        # line of the SSH file that its file names nothing for, or
        # otherwise, over a program's dial of a place that isn't the name
        # said, over an `--ssh` word, or over a link the other machine
        # dialled that no key proved; nor over a link let in by a key
        # pinned to its name from a way passed on to the asking
        # machine, which holds its far end to the word of whichever
        # machine passed the way on and no more, and whose end says
        # so in its log as the link opens. The asking node passes an answer
        # on whole or not at all: one that says another machine's name,
        # one with a word out of the shape a room says it in, and an
        # answer to anything else are refused there. The answer
        # holds this machine's name and clock; the build its node runs,
        # by store path, commit and the commit's time; when the node
        # began; when the take pointed its link and whether a room beside
        # passed it on; when its health passed; the starts since; the
        # build it last went back from, with when and why, a health
        # check's own words cut to 600 characters with none that controls
        # a terminal; how many sessions it held then and holds now, and
        # whether all were kept; and the machine it borrows model calls
        # from. It holds no session's id and nothing the asker chose, and
        # the ask changes nothing here. Each end of a link has at most
        # two such asks with its node at once and refuses one past them.
        # Read at mycelium e8658844, where it came in, and named with the
        # lock at 9069eb1c; read again at 3397dfbf, the lock after it,
        # at 09580ab9, a cut of the next lock's change that main
        # never held, and at a305ba31, the lock main took after
        # 3397dfbf, which these words are from. Who is answered is
        # as it was at each. Where an asker sends the frame past the
        # hello's word, and what it passes on, came in between the
        # second and the third; that none is sent over a key a way
        # pinned came in between the last two. Read again at
        # 05ee3dd0, the lock core took after a305ba31: who is
        # answered is as it was, `stood` of src/link/stood.rs the
        # same line for line; what the answer holds was not read
        # again there. One asker more came in between, in
        # src/link/moved.rs: each time the address its own machine
        # would send from moves, a node asks each machine a link it
        # keeps reaches, one ask at a time and at most two a move,
        # by the ask and the guards every other asker goes by, and
        # takes from the answer only that one came: a link that
        # says nothing within ten seconds of its ask being written
        # is ended, to be dialled again, and an ask refused counts
        # as said. To count those seconds a link tells the asker in
        # its own node when the ask is written, which says nothing
        # to the other machine. Read again at 18b1dd1a, the lock
        # core took after 05ee3dd0: the run that judges who is
        # answered is as it was, src/link/stood.rs and
        # src/link/brake.rs, which hands it the ask, both
        # unchanged. The grounds it weighs, whether a key proved
        # the link, what pinned the key and how the node dialled,
        # are set in src/link/mod.rs, which that lock changes:
        # of those, `pinned` alone was read again, the same line
        # for line. What the answer holds was not read again
        # there. No asker more came in, by a search of src for
        # the ask's name: outside the tests `stood` and `word` of
        # src/link/starts.rs put it, and src/link/carried.rs
        # carries one of theirs to a link the other machine
        # dialled: `stood`, and the two lines of
        # src/link/carried.rs that name the ask, are as at
        # 05ee3dd0, and `word` is the moved asker's, changed as
        # said next. The asker of
        # src/link/moved.rs changed in two things, read in
        # src/link/moved/minding.rs and src/link/starts.rs. It
        # asks over the link its own node keeps to the machine,
        # the last still standing where it keeps two, though a
        # link that machine dialled has taken the node's other
        # asks of it. And a link asked and not judged says why in
        # its node's log, once for each reason until it is judged
        # again; an ask refused before its link said it was
        # written is one such, and ends no link. It still asks at most
        # twice a move, and still ends a link that says nothing
        # within ten seconds of its ask being written. And it
        # still goes by the guards every asker goes by: its ask
        # is the same one, and a link's end weighs each ask its
        # node hands it in one run, whose line for this ask is
        # the same at both locks and calls the guard of
        # src/link/stood.rs. So over a dial that held the other
        # machine to no name before it said one, an `--ssh` word
        # among them, the ask is refused unwritten or the link is
        # not minded at all, and that link is ended for no
        # silence after a move. Read again at 2e5b12ae, the lock
        # core took after 18b1dd1a: src/link/stood.rs and
        # src/link/brake.rs are unchanged, `pinned` is the same
        # line for line, and what the answer holds was not read
        # again there. No asker more came in, by the same search:
        # it finds the lines it found at 18b1dd1a, `stood` and
        # `word` of src/link/starts.rs the same line for line,
        # and the line of the run that weighs this ask the same.
        # The asker of src/link/moved.rs changed in two things,
        # read in that file and in src/link/moved/minding.rs. A
        # kernel that can't be asked which address the machine
        # would send from, as on a machine out of files, tells
        # of no move, what it said last standing: no link is
        # asked for a word then, and none is ended for its
        # silence. And a link left unjudged says no more than
        # eight reasons in the log until it is judged again.
        # `answers` of minding.rs, which puts the ask at most
        # twice a move and waits ten seconds from its being
        # written, changes in two comment lines alone: so an ask
        # refused before its link said it was written still ends
        # no link, and one refused after still counts as said.
        # Read again at 1a6767d9, the lock core took after
        # 2e5b12ae: src/link/stood.rs, src/link/brake.rs,
        # src/link/moved.rs and src/link/moved/minding.rs are
        # unchanged; `pinned`, and `stood` and `word` of
        # src/link/starts.rs, are the same line for line.
        # src/link/carried.rs changes, for a carry and for the
        # word that a machine keeps copies, read in what it
        # changes above its tests: neither line of it that
        # names the ask changes, and the one line that comes
        # in and says `Stood` names not the ask but the word
        # a carry's ask says of it, in a run that reads which
        # such words an ask says. The same search, which
        # takes each line that calls a `word` too, finds the
        # lines it found at 2e5b12ae and two more, neither an
        # asker: each calls the `word` of what
        # a machine was said to rest as, stopped or gone
        # (`Rests`, of src/link/refused.rs), one as that file
        # writes its record and one in a line of the node's
        # log. So no asker more came in. What the answer
        # holds was not read again there. At 0a260dcc, the
        # lock core took after 1a6767d9: src/link/stood.rs,
        # src/link/brake.rs, src/link/moved.rs and
        # src/link/moved/minding.rs are unchanged; `pinned`,
        # and `stood` and `word` of src/link/starts.rs, are
        # the same line for line. src/link/starts.rs gains
        # one line above its tests, which says an SSH dial
        # made for a join is held to no file of keys, and
        # src/link/carried.rs changes in its tests alone.
        # The search for an asker more was not made again
        # there, nor what the answer holds read. At e677cd1b,
        # the lock core took after 0a260dcc: src/link/stood.rs,
        # src/link/brake.rs, src/link/moved/minding.rs and
        # src/link/carried.rs are unchanged, and
        # src/link/moved.rs gains one line in its tests;
        # `pinned`, and `stood` and `word` of
        # src/link/starts.rs, are the same line for line.
        # src/link/starts.rs gains 53 lines above its tests,
        # read: a machine whose link the node let rest is
        # dialled again before anything is asked of it, the
        # ask waiting 25 seconds at most for the link
        # (`dialled_first`), and waiting for nothing where
        # the machine was not at rest. What lets a link rest
        # the record over the lender's lines says: nothing
        # on a node core starts. The search for an asker
        # more was not made
        # again there, nor what the answer holds read. At
        # fd9bbbe6, the lock core took after e677cd1b:
        # src/link/stood.rs, src/link/brake.rs,
        # src/link/moved.rs, src/link/moved/minding.rs,
        # src/link/carried.rs and src/link/starts.rs are
        # unchanged, and `pinned` is the same line for line.
        # The search for an asker more was made again
        # there, over src outside the tests' own files, for
        # the ask's name and each call of a `word`: at
        # e677cd1b and at fd9bbbe6 it finds the same lines.
        # Beside those it finds at 1a6767d9 they are one
        # line of src/carry/mod.rs said another way, which
        # names a step of a carry and not the ask, and five
        # more in src/node/arrival.rs, which name a type of
        # that file's own, the cells that stand by session,
        # and not the ask. So no asker more came in since
        # 1a6767d9. What the answer holds was not read. At
        # 30b97ba2, the lock core took after fd9bbbe6:
        # src/link/stood.rs, src/link/brake.rs,
        # src/link/moved.rs, src/link/moved/minding.rs and
        # src/link/carried.rs are unchanged, and `pinned`
        # is the same line for line. src/link/starts.rs
        # changes in one line, read: `dialled_first` asks
        # `waits_on` of src/link/at_rest.rs where it asked
        # `dial`, so an ask that names a machine within
        # sixty seconds of its dial out of a rest waits
        # for the link as the first did, the wait and its
        # 25 seconds as they were; `stood` and `word` are
        # the same line for line. The search for an asker
        # more was made again over both mains, after
        # those reads, the same way: though
        # src/carry/mod.rs and src/node/arrival.rs, where
        # its hits that are no asker live, both change,
        # it finds at 30b97ba2 the lines it found at
        # fd9bbbe6, the same by file and text, and no
        # other. So no asker more came in since 1a6767d9.
        # What the answer holds was not read. At
        # 0e700f48, the lock core took after 30b97ba2:
        # src/link/stood.rs, src/link/brake.rs,
        # src/link/moved.rs, src/link/moved/minding.rs and
        # src/link/starts.rs are unchanged, and `pinned`
        # is the same line for line. src/link/carried.rs
        # changes above its tests in one place, read: the
        # words of its refusal of a build asked by name
        # over a link too old come from
        # src/link/too_old.rs, a new file read whole, and
        # are the words they were; src/link/beside.rs
        # takes the words of two refusals from there the
        # same way, read, each as it was. In both files
        # the lines that decide each refusal are
        # unchanged; one of the three is told whether the
        # end is in its node, which it read for itself
        # before. The search for
        # an asker more, made again over both mains,
        # finds at 0e700f48 the lines it found at
        # 30b97ba2, the same by file and text, and no
        # other. So no asker more came in since 1a6767d9.
        # What the answer holds was not read. At
        # 2679d37e, the lock core took after 0e700f48:
        # src/link/stood.rs, src/link/brake.rs,
        # src/link/moved.rs and src/link/moved/minding.rs
        # are unchanged, and `pinned` is the same line
        # for line. src/link/starts.rs and
        # src/link/carried.rs change in their tests
        # alone. The search for an asker more, made again
        # over both mains, finds at 2679d37e the lines it
        # found at 0e700f48, the same by file and text,
        # and one more, in src/link/copies.rs, a new file
        # read whole: it names the frame among those that
        # do not cross a link with the machine that keeps
        # copies, and asks nothing. So no asker more came
        # in since 1a6767d9. What the answer holds was
        # not read. At a6933860, the lock core took after
        # 2679d37e: src/link/stood.rs, src/link/brake.rs,
        # src/link/moved.rs, src/link/moved/minding.rs,
        # src/link/starts.rs and src/link/carried.rs are
        # unchanged, and `pinned` is the same line for
        # line. The search of src for the ask's name,
        # made again over both mains in each file
        # outside the tests, whole, finds 189 lines at
        # each, the same by file and text, and no other.
        # So no asker more came in since 1a6767d9.
        # What the answer holds was not read. At
        # 4ca59574, the lock core took after a6933860:
        # src/link/stood.rs, src/link/brake.rs,
        # src/link/moved/minding.rs, src/link/starts.rs
        # and src/link/carried.rs are unchanged, and
        # `pinned` is the same line for line.
        # src/link/moved.rs changes, read: it keeps when
        # this machine's addresses were last counted as
        # moved, beside how often, and nothing of the
        # ask. The same search finds 189 lines at each
        # lock, the same by file and text but for two
        # that go and two that come, each of
        # src/carry/mod.rs and each a line that says a
        # carry's step done, a word of the same letters
        # and not the ask. So no asker more came in since
        # 1a6767d9. What the answer holds was not read. At
        # 7b286a57, the lock core took after 4ca59574:
        # src/link/stood.rs, src/link/brake.rs,
        # src/link/moved/minding.rs and
        # src/link/carried.rs are unchanged, and `pinned`
        # is the same line for line. src/link/starts.rs
        # changes above its tests in `send` alone, read:
        # what it changes is for a start alone, by the
        # line that asks whether what was asked is one,
        # so this ask goes and is answered as it was;
        # `stood` and `word` are the same line for line.
        # src/link/moved.rs changes, read: once the
        # machine has no address to send from it says
        # no time of a last move, where it kept the time
        # it had; what it counts as a move is the same,
        # and nothing of the ask changes. The same
        # search finds 189 lines at each lock, the same
        # by file and text, and no other. So no asker
        # more came in since 1a6767d9. What the answer
        # holds was not read. At d5644838, the lock
        # core took after 7b286a57, src/link/stood.rs,
        # src/link/brake.rs, src/link/moved.rs,
        # src/link/moved/minding.rs,
        # src/link/carried.rs, src/link/starts.rs and
        # src/link/mod.rs are unchanged, and the search
        # finds its 189 lines once more, the same by
        # file and text: no asker more. At cef8b39f,
        # the lock core took after d5644838,
        # src/link/stood.rs, src/link/brake.rs,
        # src/link/moved.rs and
        # src/link/moved/minding.rs are unchanged, and
        # `send`, `stood` and `word` of
        # src/link/starts.rs are the same line for
        # line. src/link/starts.rs,
        # src/link/carried.rs and src/link/mod.rs
        # change above their tests, each read there:
        # no line they change is of this ask, and
        # `pinned` changes in what it keeps of a
        # refusal alone, said in the record of rests
        # above. The search finds its 189 lines once
        # more, the same by file and text: no asker
        # more. What the answer holds was not read.
        # At 20a538cd, the lock core took after
        # cef8b39f, src/link/stood.rs,
        # src/link/brake.rs, src/link/moved.rs and
        # src/link/moved/minding.rs are unchanged, and
        # `stood` of src/link/starts.rs is the same
        # line for line. `send` and `word` change in
        # the one line each that hands on how long an
        # asker waits, of which `word` says none.
        # The search finds 203 lines
        # where it found 189. One of the 189 changes,
        # that line of `word`, and fourteen come, in
        # src/main.rs, src/node/worker/mod.rs and
        # src/node/worker/own.rs: each, by its text,
        # is of
        # `StoodOwn`, a worker's new ask that its own
        # hold be marked as begun with no tree, which
        # is another thing than this frame and is
        # said in the record over `frame Start`. No
        # asker more of this one. What the answer
        # holds was not read.
        # At 346ed52c, the lock core took after
        # 20a538cd, src/link/brake.rs and
        # src/link/moved/minding.rs are unchanged,
        # src/link/moved.rs changes in one line of a
        # test, and `stood`, `send` and `word` of
        # src/link/starts.rs are the same line for
        # line. src/link/stood.rs changes in one
        # line of `takes_no_word_because` and in the
        # comment over it, read: this end asks how
        # the take went of one dial more, a line of
        # its node's file of SSH links whose file
        # names the machine it reaches as that
        # machine said itself (`Dialled::Named`),
        # where the lock before asked nothing of
        # any line. So what is said above, that
        # none is sent over a line of the SSH file,
        # stands at this lock only of a line its
        # file names nothing for, by another name
        # than its far end said, or by a name that
        # waits for a way kept to bear it out, by
        # the comment of `Lined` of
        # src/link/dial.rs. And since the moved
        # asker goes by that one guard, by what is
        # said above of it, a link over a line its
        # file names so is one it asks after a
        # move and ends on ten seconds' silence,
        # where the lock before ended it for none.
        # No machine of core's makes such a dial:
        # a node given no `--ssh-file` reads no
        # such file, said in the record of rests,
        # and the text search of core finds that
        # word in this file alone. `stood` of
        # src/link/stood.rs, by which an end
        # answers, is the same line for line; the
        # runs it asks of its link were not
        # followed, so who is answered was not
        # read again. The search was not made
        # again.
        # With the change that brings in the third
        # ground said above: `stood` of
        # src/link/stood.rs, by which an end
        # answers, is the same line for line, and
        # `proved` of src/link/mod.rs, which it
        # asks, takes one dial more, a word of the
        # node's start that its far end says as
        # its name (`Dialled::Word` of
        # src/link/dialled.rs, where what a dial
        # says of its far end now stands). So who
        # is answered is as it was but for that
        # dial. `takes_no_word_because` of
        # src/link/stood.rs changes in one line: this
        # end asks no such end how its take went,
        # since the word holds it to no name
        # before it says one. The search was not
        # made again.
        "frame Stood"
        # Another machine asking that this machine stay on the build it
        # runs, taking none a room beside it passes on, or stop staying:
        # its node lays the mark beside its link that says so, or lifts
        # it, and answers what stands there after. This machine's end of
        # a link hands the ask to its node only where the key the link
        # came in by proved the other machine and this machine's record
        # names that machine as the one that made it. An end weighed as
        # a worker, a room beside this one whether a key proved it or
        # not, an end that only says which machine it is, and an end
        # let in by a key pinned to its name from a way passed on to
        # this machine, whatever name it is under, are each
        # refused before the node is asked, and each refusal is said in
        # the end's log. The node judges again who hands it the word,
        # and acts only where it reads for itself that its record names
        # the asker, that the record was laid as this machine was made
        # and not kept on the first word of an end that said it made it,
        # and that what this machine declares is a worker's. So a
        # machine nothing made lays no mark at any link's word. Of its
        # own the ask holds only whether the mark is laid or lifted: it
        # starts, steers and ends no session and moves no build. Asked
        # to lay it, the node leaves a mark that stands already as it
        # is, whoever laid it, and a mark it lays says in its file which
        # machine asked. Asked to lift it, the node takes down the mark
        # that stands, whoever laid it. An asker sends
        # the frame only to a link end whose hello says `stays`. While
        # the mark stands the node takes no build a room beside it
        # passes on, nor one such a room asked at its own socket and
        # named this machine in, and still takes one the machine that
        # made it asks, or its own socket. It came
        # in at mycelium 8c0b0344; read at 09580ab9, a cut of the
        # change it is named with that main never held, and again
        # at a305ba31, the lock that change landed, where the
        # refusal of a key a way pinned and the hold on a take a
        # room beside asks by name came in. Read again at 05ee3dd0,
        # the lock core took after a305ba31, for two things alone:
        # which end's ask reaches the node, in src/link/brake.rs,
        # and what the node judges before it lays or lifts a mark,
        # in src/node/braked.rs, both files unchanged. What the
        # mark holds off while it stands was not read again there.
        # At 18b1dd1a, the lock core took after 05ee3dd0, both
        # files are unchanged again, and nothing else said here
        # was read again. At 2e5b12ae, the lock core took after
        # 18b1dd1a, the same: both files unchanged, nothing else
        # read again. At 1a6767d9, the lock core took after
        # 2e5b12ae, the same again: both files unchanged,
        # nothing else read again. At 0a260dcc, the lock core
        # took after 1a6767d9, the same once more: both files
        # unchanged, nothing else read again. At e677cd1b,
        # the lock core took after 0a260dcc, the same: both
        # files unchanged, nothing else read again. At
        # fd9bbbe6, the lock core took after e677cd1b, the
        # same again: both files unchanged, nothing else
        # read again. At 30b97ba2, the lock core took
        # after fd9bbbe6, the same: both files unchanged,
        # nothing else read again. At 0e700f48, the lock
        # core took after 30b97ba2, the same again: both
        # files unchanged, nothing else read again. At
        # 2679d37e, the lock core took after 0e700f48,
        # the same: both files unchanged, nothing else
        # read again. At a6933860, the lock core took
        # after 2679d37e, the same again: both files
        # unchanged, nothing else read again. At
        # 4ca59574, the lock core took after a6933860,
        # the same once more: both files unchanged,
        # nothing else read again. At 7b286a57, the lock
        # core took after 4ca59574, the same: both files
        # unchanged, nothing else read again. At
        # d5644838, the lock core took after 7b286a57,
        # neither file changes, and no more was read.
        # At cef8b39f, the lock core took after
        # d5644838, the same: neither file changes,
        # and no more was read. At 20a538cd, the lock
        # core took after cef8b39f, the same again:
        # neither file changes, and no more was read.
        # At 346ed52c, the lock core took after
        # 20a538cd, src/link/brake.rs is unchanged
        # and src/node/braked.rs changes, read in
        # every line it changes: `makers_word` is
        # handed what the machine does at its
        # maker's word alone and what to run there,
        # for the words of its refusals and its
        # log, since a stop's record and a room's
        # starts are judged by it too; `stays`
        # hands it the words it said before. Whom
        # it believes changes in no line.
        "frame Stays"
        # Another machine's node asking whether the arrival of a
        # session its carry asked of this one began no session here,
        # so it may run the session again where it left. The link's
        # end hands the ask to this node only where something proved
        # which machine the other end is: the key its link came in
        # by, or this node's own dial. The node answers only the end
        # of its link with the machine that asks, and yes only by
        # its own reading: no hold here is the arrival's or names
        # the session, it neither stands nor waits its turn here,
        # and none of it was ever present. A refusal names nothing
        # the asker chose but its machine. It came in at mycelium
        # 22998f2d; read at cef8b39f, the lock that brings it and
        # names it in one change, in src/link/unbegun.rs whole and
        # in src/node/unbegun.rs's `unbegun` and `began_none`; the
        # rest of that file, by which a node asks the same of
        # another, was read since, for the record over
        # `frame Start`. What proves an end (`proved`,
        # `relays_as_end_of`) was not read again. At
        # 20a538cd, the lock core took after cef8b39f,
        # both files change, each read in every line
        # it changes. The end refuses too, before the
        # node is asked, an ask that names a session
        # past 128 bytes or a hold past 64, and its
        # log says each reason it refuses for once
        # while its link stands. The node refuses the
        # same. Of a hold the ask names it speaks
        # only where its own book of starts keeps that
        # hold as an arrival's start the asking
        # machine relayed here (`arrival_asked_by`);
        # of any other it answers one fixed line,
        # whatever stands under that id. A no says
        # which of its readings it was, the readings
        # of `began_none` being the ones they were,
        # and its log says an answer once in ten
        # minutes for an arrival and an answer, 64
        # remembered. By the comment its book keeps
        # its newest starts alone, so a hold whose
        # start it let go is answered that one line;
        # how many it keeps, and whether it outlives
        # a restart of its node, were not read.
        # At 346ed52c, the lock core took after
        # 20a538cd, neither file changes. `proved`
        # names one dial more, read:
        # `Dialled::Named`, which a line of the
        # node's file of SSH links is where its
        # file names the machine it reaches as
        # that machine said itself. `proved` named
        # `Dialled::Line`, the dial of every line of
        # that file, at 20a538cd, and each of the
        # three places that make `Dialled::Named`
        # makes it of a `Dialled::Line` alone, said
        # in the record of rests. So it proves the
        # ends it proved. `relays_as_end_of`
        # was not read again.
        "frame Unbegun"
        # The machine that made this one asking that the record of a
        # stop the person said be kept in this machine's stops
        # folder, or dropped from it. This machine's end of a link
        # hands the ask to its node only where the link's key proved
        # the other end, a hand pinned that key and this machine's
        # record names that machine as the one that made it. An end
        # weighed as a worker, a room beside this one among them, an
        # end no key proved and one let in by a key pinned from a way
        # passed on are each refused before the node is asked,
        # answered as not its maker and said in the end's log, the
        # id only where it could name a file. The node judges again
        # who hands it the word (`makers_word`, as for a brake). It
        # refuses unread an id that isn't 1 to 200 letters, digits,
        # `.` and `-` or that opens with `.`, and a record too long;
        # it refuses a link's end that names another machine than
        # its own; and it answers that it has no folder where it
        # holds none. Its log holds the id and how long the record
        # is, never its words. No unit of core's names a node a
        # stops folder: none passes `--stops` or sets
        # `MYCELIUM_STOPS`, searched as text in core's modules at
        # this change. A node told of none keeps a record in
        # `pineapple/stops` in its own account's state home, only
        # where that stands as a folder already, a link there
        # followed, and makes none; where none stands it keeps no
        # record and says so (`stops_kept` of src/main.rs,
        # `standing` of src/stop_kept.rs). So a node of core's
        # keeps a stop where its account has that folder, which is
        # where pineapple keeps its own. Its file came in at
        # mycelium 47d026a4; read at 346ed52c, the lock that brings
        # it and names it in one change, in src/link/stops.rs
        # whole, `stops` of src/link/starts.rs, src/node/stops.rs
        # down to the end of `stop_here`, and the two runs its gate
        # rests on, each whole: `vouches_for_its_maker` of
        # src/link/mod.rs and `makers_word` of src/node/braked.rs.
        # Not read: what those two call (`maker`, `judged`,
        # `is_its_makers`, `unread_as_its_maker`); `proved`; how a
        # record is written, replaced or made room for, past the
        # comments over `keep`, `overtaken` and `room_made`; and
        # what a kept record holds a session to.
        "frame Stops"
        # The machine that made this one asking that this machine's
        # agents' starts be stopped, resumed or listed. The end
        # hands it on by the three that hold a stop's record (the
        # key proved, pinned by a hand, the record naming the asker
        # as its maker) and refuses each other end before the node
        # is asked, answered as not its maker and said in its log.
        # The node judges again who hands it the word
        # (`makers_word`) and refuses a link's end that names
        # another machine than its own. Then it stops its starts,
        # resumes them, or changes nothing for a list, and answers
        # whether they are stopped with its newest starts. By the
        # end's own comment a resume lifts the person's stop and a
        # list names the folders of the sessions begun here, which
        # is why only its maker, proved, has either. Each ask and
        # how it ended is logged with who asked. Its file came in
        # at mycelium 080de8e5; read at 346ed52c, the lock that
        # brings it and names it in one change, in
        # src/link/starts_of.rs and src/node/starts_of.rs whole and
        # `starts_of` of src/link/starts.rs; its gate rests on the
        # two runs read for `frame Stops`, and what they call was
        # not read. How many starts a list gives, and what a stop
        # of starts holds off, were not read.
        # At 80696ff3, the lock core took after 346ed52c:
        # src/link/starts_of.rs is unchanged, and `starts_of`
        # of src/link/starts.rs and of src/node/starts_of.rs,
        # `makers_word` of src/node/braked.rs,
        # `vouches_for_its_maker` of src/link/mod.rs and
        # `Answered` and `Ended` of src/starts_of.rs, what the
        # frame is answered, are the same line for line. So
        # what takes the frame is as it was. What changes, by
        # comments alone, is who sends it. By the opening
        # comment of src/node/rooms_stopped.rs, new and read
        # no further but in `rooms_reached`, `rooms_watched`
        # and `rooms_listed`, the node that takes the person's
        # stop asks each machine a link there reaches to stop
        # with it, and each that links while the stop stands;
        # it keeps which it stopped and at the person's resume
        # asks those and no other to start again; a machine it
        # made that no link reaches is asked nothing. So by
        # that comment a maker sends this frame with no word
        # said of the room by name, and a room takes it as it
        # took one said by name. That stop is the one
        # `starts_asked` of src/node/mod.rs takes, by its
        # comment where the person's own login asks; what
        # judges that asker was not read, and it is all that
        # judges the stop sent on. `starts_there` of
        # src/node/starts_of.rs, the ask by name, changes for
        # it, read: it judges the asker the person as before,
        # then takes the room's turn and hands on to
        # `asked_of`, new in that file, which by its comment
        # puts the ask to the link and judges nobody, the stop
        # said at the node being its other caller; that caller
        # was not read. The person's own answer, `Starts` of
        # `Response` in src/wire.rs, gains `rooms` and
        # `rooms_short` after `stopped` and `newest`, which
        # stand first as before: each machine the stop has to
        # do with, those the node made that no link reaches
        # among them while the stop stands, how it stands
        # with each and one word of how its last ask ended,
        # never what the room said; and why they may be fewer
        # than the machines the node made. The answer waits
        # on no room, and two seconds at the most on the
        # node's book of its makes (`READ_WITHIN` of
        # src/node/rooms_made.rs). The search of src finds
        # that answer made in `starts_asked` alone. A reader
        # from before drops both fields unread, by their
        # comments. Core asks that stop in pineapple's pause
        # and reads its answer there and in
        # modules/agents/src/starts_stopped.rs: the one that
        # reads it by place, src/pause/stop.sh of pineapple,
        # takes `stopped` first in `Starts`, where it stands
        # still. None of them was read again past that, and
        # no test of core's was read to link a room to a node
        # that is stopped. Not read: what a room's node at an
        # older lock makes of a stop sent on; what a node that
        # starts again with a stop standing asks, past the
        # comment of `rooms_watched` that it asks each room as
        # it links; and what stays of the rooms it stopped
        # once the lock is taken back.
        # At 11769b2e, the lock core took after 80696ff3:
        # src/link/starts_of.rs, src/node/starts_of.rs,
        # src/node/braked.rs and src/starts_of.rs are
        # unchanged, `vouches_for_its_maker` of
        # src/link/mod.rs and `starts_asked` of
        # src/node/mod.rs are the same line for line, and
        # src/link/starts.rs gains five lines, each
        # `address: None,` in its tests. So the runs named
        # read as they did, and no more is shown of what
        # takes the frame: what they call in files that
        # change was not read again.
        # src/node/rooms_stopped.rs changes in 79 lines
        # and src/node/rooms_made.rs in 157, neither read
        # again. `READ_WITHIN` of the second is two
        # seconds still, by the line that sets it; how it
        # is used now, who sends the frame and which
        # machines a stop has to do with were not read at
        # this lock.
        # At 94bf59d5, the lock core took after 11769b2e:
        # src/link/starts_of.rs, src/node/starts_of.rs,
        # src/node/braked.rs, src/starts_of.rs,
        # src/node/rooms_stopped.rs and
        # src/node/rooms_made.rs are unchanged. What the
        # runs named call in files that change was not
        # read again.
        # At 71f90dc9, the lock core took after 94bf59d5:
        # the same six files are unchanged, and the two
        # runs named in files this lock changes are each
        # the same line for line: `vouches_for_its_maker`
        # of src/link/mod.rs, eight lines, and
        # `starts_asked` of src/node/mod.rs, 35. What
        # those runs call in files that change was not
        # read again.
        "frame StartsOf"
        # A room beside this one asking whether the arrival of a
        # carried session would be let here, before its carry tells
        # the session anything. The end answers it itself. It weighs
        # one only where the other end is no worker of this
        # machine's, both have said they declare themselves workers
        # and the command opens as an arrival's; every other start
        # is refused unweighed. One weighed is judged by the run an
        # arrival asked is judged by (`arrival_let_by`, whose lines
        # name the steps: a pinned key or this node's dial proved
        # the room, the start is an arrival from it and no more,
        # and the end that made this machine told of the carry, or
        # a seat's own lets it). What that gives `weigh` lets go:
        # it drops the mark unmade, sends its node nothing and
        # starts nothing. By mycelium's own comment a yes doesn't
        # say the mark will be made or the start placed when the
        # arrival comes, which is judged again then. Its log says a
        # refusal four times at most while the
        # link stands, and nothing of one it would let. Its file
        # came in at mycelium 1d5787d3; read at 346ed52c, the lock
        # that brings it and names it in one change, in
        # src/link/weigh.rs whole and in `asks_an_arrival` and
        # `arrival_let_by` of src/link/mod.rs. What `arrival_let_by`
        # calls (`sibling_arrival`, `spent_by_a_take_back`,
        # `told_by_its_maker`, `let_as_a_seats_own`, `marking`
        # among them) was not read. So whether the judging itself
        # spends anything the arrival then needs isn't known here,
        # and that `marking` writes nothing is held by its caller's
        # comment alone.
        "frame Weigh"
        # Another machine's node asking how each session it names by
        # id stands here: running, parked, carried to a machine it
        # names, ended since a time, or unknown. The end hands the
        # ask to its node only where something proved which machine
        # the other end is (the key its link came in by, or this
        # node's own dial) and it names at most 256 ids of at most
        # 128 bytes each. A worker's end and a room beside this one,
        # so proved, are answered as its maker is. A refusal is in
        # the end's own words and is said once a reason in its log
        # while the link stands. The node is asked as any asker at
        # its own socket asks it (`Request::Stands`); by the frame's
        # comment it changes nothing here. The node answers of a
        # session of this machine's own alone, by its id, from its
        # sessions, turns, parks and record of ends; an id of no
        # session here, or of another machine's, reads unknown, and
        # it refuses more than 256 ids. By that file's header
        # whoever asks at the node's own socket or its worker
        # socket is answered the same. So a proved machine learns,
        # of any id it can name, whether such a session runs or is
        # parked here, which machine it was carried to, or since
        # when it ended and by which rules. Its file came in at
        # mycelium 3b9dad76; read at 346ed52c, the lock that brings
        # it and names it in one change, in src/link/stands.rs and
        # src/node/ended/asked.rs whole, `stands` of
        # src/link/starts.rs and `Stands` of src/wire.rs. What the
        # node's `stands` calls (`parked`, `kept_of`, `standing`)
        # was not read.
        "frame Stands"
        # Another machine's node asking what each session it names by
        # id uses here: when it was read, since when its hold stands,
        # and six counts of that hold's scope as the kernel says them
        # (processor time, memory now and at its most, bytes read and
        # written, processes). Each end says `uses` in its hello
        # (`Realm::hello` of src/link/membership.rs), and none is
        # sent to an end that never said it. The end hands the ask to
        # its node on the terms of `frame Stands` above: only where
        # something proved which machine the other end is, and only
        # where it names at most 256 ids of at most 128 bytes each;
        # a worker's end and a machine beside this one, so proved,
        # are answered as its maker is. A refusal is in the end's own
        # words and is said once a reason in its log while the link
        # stands (`uses` of src/link/asks/uses.rs). The node is asked
        # `UsesOn` naming this machine, the end's own name for it and
        # never a word of the asker's, so it answers from its own
        # holds and asks no third machine (`uses_on` of
        # src/node/ended/asked_there/uses.rs, `uses_of` of
        # src/node/held_here.rs). It says figures only of a session
        # of this machine's that a hold of its own keeps in a scope
        # named for that hold, and leaves every other id out, so an
        # id of no session here and one of another machine's read
        # alike. It changes nothing here: a reading is kept five
        # seconds, so however often it is asked a hold's files are
        # read at most once in that long (src/hold/uses.rs). So a
        # proved machine learns, of any id it can name, whether such
        # a session is held here in a scope of its own, since when,
        # and what that scope costs this machine; no title, folder,
        # command or word of the session crosses by it. The frame
        # is sent only when an asker at the other machine's own
        # socket asks, one ask out to a machine at a time.
        # Read: src/link/frames/kinds.rs where it is laid out, and
        # the files named here. Not read: the tests.
        "frame Uses"
        # Another machine's node asking of this machine's own sessions,
        # each as this machine's node says it: its id, address, quest
        # and state, whether a terminal is joined to it, and of its
        # presence the kinds and instants a judge of what may be moved
        # off a machine reads (when the person spoke, what stands to
        # them by kind, its to-dos by quest, id and how each is done,
        # what it says of a carry but its why), each a word within 128
        # bytes, a boolean or an instant the node spells, 512 sessions
        # at most, and none of a session's words. The end hands the ask
        # to its node only where something proved which machine the
        # other end is, as for `frame Stands`; refuses an end it hears
        # as a worker unless its own machine declares itself one, so a
        # machine that is no worker says this to no worker; and keeps
        # one ask with its node at a time a link, for the thirty
        # seconds its asker waits at the most. A refusal is in the
        # end's own words, said once a reason in its log while the
        # link stands. The node is asked as any asker at its own
        # socket asks it of its own machine (`Request::SessionsOn`),
        # and by the frame's comment it changes nothing here. So a
        # proved machine this end hears as no worker, and a proved
        # worker where this machine declares itself one, learns which
        # sessions run here, on which quests, and whether each has
        # something standing to the person, a terminal joined or a
        # carry asked.
        # Read: src/link/stands/sessions_here.rs whole, `own_sessions`
        # and `cut` of src/node/ended/asked_there/own_sessions.rs and
        # src/wire/sessions_on.rs. Not read: the tests.
        "frame Sessions"
        # Another machine's node asking this machine's node to let go
        # now the trees a carry of this machine left here of a
        # session it names by id, or the one tree it names by whole
        # path, rather than a day after this node sees the session
        # arrive. Each end says `settles` in its hello
        # (`Realm::hello` of src/link/membership.rs), and one for an
        # end that never said it is answered by the asking end and
        # never sent (`cannot_carry` of src/link/asks/older.rs). The
        # end hands the ask to its node only where something proved
        # which machine the other end is, it names a session of at
        # most 128 bytes and a tree by a whole path of at most
        # 4096, and it runs beside a node (`settle` of
        # src/link/settle.rs); a refusal is in the end's own words,
        # said once a reason in its log while the link stands. The
        # node judges again (`settle_asked` of
        # src/node/carried/settle_asked.rs): it answers only the
        # end of its own link with the machine named, and only
        # where the newest carry it keeps of that session is one
        # from this machine, it doesn't see the session running
        # here, and it sees it itself running on the machine that
        # asks. It then runs the harness's `pi-carry settle` for
        # that carry, one settling of a carry at a time, never for
        # one kept for good (`settle_asked` of
        # src/carry/settle/asked.rs), and answers what became of
        # each tree and of the scratch, each why cut to 240
        # characters. So by this frame a proved machine can have
        # let go here, sooner than the day's settling would, the
        # trees a carry this machine ordered left of a session this
        # node sees running on that machine: any such session, not
        # only one whose own process asked, since the asking node's
        # word of who asked is not this node's to read. The tree it
        # names is handed to that program as it is said, so what a
        # named tree may be is the harness's to hold, and is not
        # held here. It crosses no link with the machine that keeps
        # copies (`crosses` of src/link/frames/copies.rs).
        # Read: src/link/frames/kinds.rs where it is laid out, and the
        # files named here. Not read: the tests, and `pi-carry`.
        "frame Settle"
        # The machine that made this one handing its node a secret's
        # value, with the one command the person approved for it.
        # No end of this build sends one: a search of src at
        # 20a538cd finds the frame made nowhere outside tests, only
        # defined, matched and taken, and each end says in its
        # hello that it takes one. The link's end hands it to its
        # node only where it is no worker's end, something proved
        # which machine the other end is, what it names is within
        # its bounds and a node stands here; a refusal of its own
        # is in fixed words, and its log says each reason once a
        # link, nothing of what was sent. The node takes it only
        # from the end of its link with the machine its own record
        # says made this one, a client naming no sender refused,
        # and then refuses every one, by its code alone, whatever
        # its unit tells it: it has no place to run a secret's
        # command. Nothing is run and nothing kept; its log says
        # who sent it, for which session and which want, never the
        # value. The line a frame or an ask came in as, where it
        # names a secret's value, is overwritten once read, whether
        # it read or not, as far as src/hidden.rs says an overwrite
        # reaches. What an older end or node does with one was not
        # read, as none is sent. This check holds the name alone:
        # a lock whose node runs the command passes here, so the
        # record is read again at each lock, and that lock's must
        # say where the command runs. It came in at mycelium
        # 70a30f3d; read at 20a538cd, the lock that brings it and
        # names it in one change, in src/link/secret.rs,
        # src/node/secret.rs and src/hidden.rs whole, in `secret`
        # of src/link/starts.rs and in `Secret` of src/wire.rs.
        # What proves an end (`proved`, `relays_as_end_of`) was not
        # read again. At 346ed52c, the lock core took after
        # 20a538cd: src/link/secret.rs and src/hidden.rs are
        # unchanged, `secret` of src/link/starts.rs and `Secret` of
        # src/wire.rs are the same line for line, and the search of
        # src finds the frame made nowhere outside tests still.
        # src/node/secret.rs changes in one run alone, the one that
        # takes what a link's end hands this node, which now takes
        # a stop's record and a room's starts beside an arrival's
        # ask and a secret's value; the node's refusal of every
        # secret is as it was. So the command still runs nowhere.
        # At 80696ff3, the lock core took after 346ed52c:
        # src/link/secret.rs, src/node/secret.rs and
        # src/hidden.rs are unchanged, `secret` of
        # src/link/starts.rs and `Secret` of src/wire.rs are
        # the same line for line, and each line of src that
        # names the frame or the ask a node is handed for it
        # says what it said, so the frame is made nowhere
        # outside tests still and the node's refusal of every
        # secret is as it was. So the command still runs
        # nowhere.
        # At 11769b2e, the lock core took after 80696ff3:
        # src/link/secret.rs, src/node/secret.rs and
        # src/hidden.rs are unchanged; `Frame` of
        # src/link/mod.rs, `secret` of src/link/starts.rs
        # and `Secret` of src/wire.rs are the same line
        # for line; of the lines of src the two differ in
        # none says `secret` or `Secret`; and the search
        # of src for `Frame::Secret`, `Request::Secret`
        # and `Response::Secret` finds fifteen lines at
        # each, the same words in the same files. So each
        # line of src that names the frame or the ask a
        # node is handed for it says what it said, the
        # frame is made nowhere outside tests still and
        # the node's refusal of every secret is as it
        # was, and the command still runs nowhere.
        # At 94bf59d5, the lock core took after 11769b2e:
        # src/node/secret.rs and src/hidden.rs are
        # unchanged; src/link/secret.rs changes in four
        # lines, where its refusal to an unproved end now
        # goes through `self.unproved(`. So that refusal
        # is in fixed words no longer: where this node
        # dialled the end by a ways line's place alone,
        # it ends in this machine's name, the name held
        # for the other end, and what would prove it
        # (mycelium-lends-from-the-store reads the two
        # runs that make those words, whole); what the
        # far end does with them was not read. `Frame`
        # of src/link/mod.rs, `secret` of
        # src/link/starts.rs and `Secret` of src/wire.rs
        # are the same line for line; the search of src
        # for `Frame::Secret`, `Request::Secret` and
        # `Response::Secret` finds fifteen lines at each,
        # the same words in the same files; and of the
        # lines of src the two differ in, one says
        # `secret` or `Secret`, `use
        # super::secret_asks::Group;` of
        # src/node/entries.rs, a file new at this lock:
        # what it takes `Group` for was not read, and no
        # file named secret_asks is among those that
        # change. So the frame is made nowhere outside
        # tests still, the node's refusal of every secret
        # is as it was, and the command still runs
        # nowhere.
        # At 71f90dc9, the lock core took after 94bf59d5:
        # src/link/secret.rs, src/node/secret.rs,
        # src/hidden.rs and src/wire.rs are unchanged;
        # `Frame` of src/link/mod.rs gains the three
        # frames of a session's entries and loses no
        # line; src/link/starts.rs changes in 36 lines,
        # the last of them above `secret`, which is the
        # same line for line; the search of src for
        # `Frame::Secret`, `Request::Secret` and
        # `Response::Secret` finds fifteen lines at each,
        # the same words in the same files; and of the
        # lines of src the two differ in, none says
        # `secret` or `Secret`. So the frame is made
        # nowhere outside tests still, the node's
        # refusal of every secret is as it was, and the
        # command still runs nowhere.
        # At 5e529f18, the lock core took after 71f90dc9:
        # src/link/secret.rs, src/node/secret.rs and
        # src/hidden.rs are unchanged; `Frame` of
        # src/link/mod.rs gains no frame and loses none;
        # src/link/starts.rs gains 33 lines and loses 7,
        # the last of them above `secret`, which is the
        # same line for line; the search of src for
        # `Frame::Secret`, `Request::Secret` and
        # `Response::Secret` finds fifteen lines at each,
        # the same words in the same files; and of the
        # lines of src the two differ in, two say
        # `Secret`, one list of names src/link/starts.rs
        # takes from the wire, as it was and as it is
        # with `Entered` and `Entries` added. So the
        # frame is made nowhere outside tests still, the
        # node's refusal of every secret is as it was,
        # and the command still runs nowhere.
        # At 725f8558, the lock core took after 5e529f18:
        # src/link/secret.rs, src/node/secret.rs,
        # src/hidden.rs and src/link/starts.rs are
        # unchanged; `Frame` of src/link/mod.rs is the
        # same line for line; the search of src for
        # `Frame::Secret`, `Request::Secret` and
        # `Response::Secret` finds fifteen lines at each,
        # the same counts in the same files; and of the
        # lines of src the two differ in, none says
        # `secret` or `Secret`. So the frame is made
        # nowhere outside tests still, the node's refusal
        # of every secret is as it was, and the command
        # still runs nowhere.
        # At 590427ac, the lock core took after 725f8558:
        # src/link/secret.rs, src/node/secret.rs,
        # src/hidden.rs, src/link/starts.rs and src/ssh.rs
        # are unchanged; `Frame` of src/link/mod.rs is the
        # same line for line; the search of src for
        # `Frame::Secret`, `Request::Secret` and
        # `Response::Secret` finds fifteen lines at each,
        # the same counts in the same nine files; and of
        # the lines of src the two differ in, those of
        # src/wire.rs among them, none says `secret` or
        # `Secret`. So the frame is made
        # nowhere outside tests still, the node's refusal
        # of every secret is as it was, and the command
        # still runs nowhere.
        # At c730195c, the lock core took after 590427ac:
        # src/link/secret.rs, src/node/secret.rs,
        # src/hidden.rs, src/link/starts.rs and src/ssh.rs
        # are unchanged; `Frame` of src/link/mod.rs is the
        # same line for line; the search of src for
        # `Frame::Secret`, `Request::Secret` and
        # `Response::Secret` finds fifteen lines at each,
        # the same counts in the same nine files; and of
        # the lines of src the two differ in, one says
        # `secret` or `Secret`: a line of src/README.md,
        # new, that lists src/hidden.rs. The 8 lines
        # src/wire.rs gains are of `KeptHold`, and the
        # six lines of it that say `Secret` are the same
        # at each. So the frame is made
        # nowhere outside tests still, the node's refusal
        # of every secret is as it was, and the command
        # still runs nowhere.
        # At 868c1bfc, the lock core took after c730195c: no
        # line of src/link/secret.rs, src/node/secret.rs,
        # src/hidden.rs, src/link/starts.rs or src/ssh.rs
        # differs; `Frame` of src/link/mod.rs gains four doc
        # lines of `Carries` and no arm; the same search of
        # src for the three `Secret` spellings finds fifteen
        # lines at each lock, in the nine files it found
        # them in before, five of them still in
        # src/link/mod.rs; and one line the two locks differ
        # in says `secret` in either case: a row of
        # src/link/README.md, new, listing what the folder
        # `asks` holds. src/wire.rs says `Secret` in six
        # lines at each. By that search of the lines that
        # differ, no line of src that says one of the three
        # came or went, so the frame is made where it was
        # and nowhere more, and the file that holds the
        # node's refusal is as it was.
        # At 376b1744, six mains past 868c1bfc:
        # src/link/secret.rs, src/node/secret.rs,
        # src/hidden.rs, src/link/starts.rs, src/ssh.rs and
        # src/wire.rs are the same bytes at both, and
        # `Frame` the same lines. The search of src for the
        # three spellings finds the same fifteen lines, word
        # for word, in the same nine files. Of the lines of
        # src the two differ in, two say `secret` in either
        # case, one doc line gone from
        # src/lend/lender/mod.rs and the same words come to
        # src/lend/lender/relay.rs: "printed, which may be a
        # secret." So no line that makes or reads the frame
        # came or went.
        # At 9239eae0, 51 mains past 376b1744:
        # src/link/secret.rs, src/node/secret.rs,
        # src/hidden.rs and src/ssh.rs are the same bytes at
        # both, `secret` of src/link/starts.rs and `Frame` the
        # same lines, and the six lines of src/wire.rs that
        # say `Secret` the same six. src/link/starts.rs gains
        # 11 lines and loses 2, read: an end holds which
        # networks its node guards and hands them to a carry,
        # and a run it makes says no act. The search of src
        # for the three spellings finds the same fifteen
        # lines, word for word, in the same nine files. Of the
        # lines of src the two differ in, twenty say `secret`
        # in either case. Twelve are six that moved: five of
        # src/node/mod.rs, about a program that opens no forge
        # and no secret, to another place in that file, and
        # its call of `secret::request_said` to
        # src/node/typed_said.rs. Two are one sentence of
        # src/node/sensing.rs, lengthened. Six are new: a doc
        # line of src/node/before_read.rs, and in
        # src/node/typed_said.rs three doc lines, the line
        # that brings `secret` for that call, and one that
        # asks `crate::link::secret::named_in` whether a line
        # names a secret's value before the line is read as a
        # sprout's. So no line that makes the frame came or
        # went, and the file the node's refusal of every
        # secret stands in is as it was; what reaches that
        # refusal from the files that changed was read no
        # further than the lines said here.
        "frame Secret"
        # Another machine asking this node to take a build. A node told no
        # key by its unit refuses every take of mycelium before nix runs.
        "frame Take"
        # Another machine asking this one to carry a
        # quest's sessions off it, as the person asked
        # there. This record says only what cef8b39f,
        # the lock core took after d5644838, adds:
        # the frame may say `asked`, the unit of a
        # program on the asking machine and why, in
        # the person's place, and then asks the carry
        # of the quest's one seat here to a room
        # beside this one. Read at that lock in
        # `carry` and `carry_asked` of src/link/mod.rs
        # and `carry_asked` of src/link/starts.rs,
        # each whole, and in src/node/asked_carry.rs
        # whole. The end hands such a carry to its
        # node as one ask, naming the other end as the
        # machine that asks, and runs no step of it.
        # It refuses, before the node is asked and
        # said in its log, a link no key proved, a
        # frame that says `checked` too, and an other
        # end it doesn't read as the machine that made
        # this one: the link proven, its key pinned by
        # a hand, and this machine's own record naming
        # that machine as its maker
        # (`vouches_for_its_maker`, the same line for
        # line as at d5644838, read here). So the end
        # of a machine whose record names no maker
        # hands its node no such carry. The node asks
        # again who hands it the word
        # (`hands_on_its_makers_word`, read): it takes
        # the carry only where `is_its_makers` says
        # yes of the asker and `unread_as_its_maker`
        # gives no reason against the machine named.
        # Both are the same line for line as at
        # d5644838 and neither was read, so what they
        # hold an asker at the node's own socket to,
        # one that is no end of a link among them, is
        # not said here. Before its seat is told it refuses:
        # while the person's stop of agents' starts
        # stands; a quest with no seat here or more
        # than one; a seat held in another quest; a
        # machine whose sessions run as its node's own
        # account; a hold it says runs strict, or
        # says no fence of; a room its maker didn't
        # say was given the quest; a quest a person
        # took back from that room and gave there by
        # hand no more; a room it counts as full; and
        # a unit or reason that is blank, too long or
        # holds a control character.
        # What it carries it orders under its own
        # name, never the person's, keeping the unit
        # and machine that asked in the carry's line;
        # the seat is told the reason whole, which
        # opens with that unit and machine. By a text
        # search of every file of src, its tests
        # among them, each line that lays a `Carry`
        # says `asked: None`, and no file of core but
        # this one says `CarryAsked` or `ByAProgram`,
        # the names src/wire.rs gives the ask and who
        # asks: nothing built from this lock or from
        # core asks such a carry, and an end takes it
        # only of a program that is neither. By the
        # comment over the word, an end of a build
        # before it drops the word and so refuses the
        # carry as one nobody saw the person ask. Not
        # read: what each refusal named here calls,
        # `carry_from_here` and `carry_on`, by which
        # the seat is told and carried on, and the
        # tests.
        # At 20a538cd, the lock core took after
        # cef8b39f, a program built from the lock
        # asks such a carry. The daemon's `carry`
        # said with `why`, by a process whose control
        # group names an agents' unit, is asked of
        # the room the quest's sessions run on
        # (`carry_for_a_program` of
        # src/node/asks_carry.rs, new, read whole;
        # `agents_own` of src/node/asker.rs, read),
        # in one frame that says `asked` and never
        # `checked` (`carry_asked` of
        # src/link/starts.rs, read). It is asked only
        # between two rooms the asking machine's book
        # says were made for agents, neither of them
        # that machine; a pair of rooms carries one
        # seat at a time, an hour at most; nothing
        # is asked where the room it goes to is given
        # the quest neither to write nor as a seat;
        # and the ask is made once. A process in no
        # such unit is answered as a carry with no
        # reason is. `carry` and `carry_asked` of
        # src/link/mod.rs and `vouches_for_its_maker`
        # are the same line for line, so the end that
        # takes the frame refuses whom it refused.
        # src/node/asked_carry.rs changes, read:
        # before its seat is told the node refuses
        # too a carry of a session while one it made
        # of that session is on its way
        # (`none_on_way`), and its refusal for a room
        # not given the quest says the quest is to be
        # given there first. Nothing else in that
        # file changes but that three of its runs
        # may be called from beside it. Core's own
        # asks of the daemon's `carry`, laid in
        # modules/agents and sent by the shell
        # (modules/quickshell/launcher/CarryBack.js,
        # which sends a quest and a machine and no
        # more), say no `why`, and no file of core
        # but this one says `CarryAsked` or
        # `ByAProgram`, searched as text: no program
        # of core's asks such a carry. A session core
        # runs in an agents' unit may run `mycelium
        # carry` with `--why`, or ask the daemon
        # itself; whether either is this ask was not
        # read, so what such a session may move is
        # bounded by what this paragraph says of the
        # lock, and not by core.
        # Not read: `agent_rooms`, `runs_on`,
        # `given_to_write` and `given_a_seat`, which
        # the asking node judges by; `easing_on_way`;
        # what a program is told of an ask its room
        # never answers; and the tests.
        # At 346ed52c, the lock core took after
        # 20a538cd, src/node/asks_carry.rs and
        # src/node/asker.rs are unchanged, and
        # `carry_asked` of src/link/starts.rs and
        # `carry`, `carry_asked` and
        # `vouches_for_its_maker` of src/link/mod.rs
        # are the same line for line, so who asks
        # such a carry and whom the end that takes
        # its frame refuses are as they were.
        # src/node/asked_carry.rs changes, read in
        # the lines it changes: the node that takes
        # the ask judges it as before, and where
        # something is owed the room the seat goes
        # to it asks that first and judges once
        # more (`asks_first` and `Owing`, not
        # read). The text search of core finds
        # `CarryAsked` and `ByAProgram` in this file
        # alone still. The search of the lines that
        # lay a `Carry` was not made again.
        "frame Carry"
        "frame End"
        "frame Follow"
        "frame Replies"
        "frame Run"
        "frame Ran"
        "frame Taken"
        "frame Unrun"
        # A linked end feeding a run it asked here its input, a piece at a
        # time, and an end saying it takes one more. Read in mycelium/ as
        # the change that brings them in holds it, whole: `fed_here`,
        # `feed_taken` and `feeding` of src/link/asks/feeding.rs, `Fed` and
        # `feed` of src/link/runs.rs, and the arm of
        # src/link/asks/running.rs that hands a fed run to this machine's
        # node. A `Feed` is taken only for a run that same link was let ask
        # here with `fed` said in its `Run`, by that link's own ask number,
        # so it reaches no run another link asked; one piece against each
        # `FeedTaken` this end said, a piece out of turn stopping its run;
        # one for a run that isn't fed, or that ended, is dropped. The
        # run's node refuses a count past 16 MiB before anything starts and
        # holds what it takes to the count its ask said (`Counted` of
        # src/run/fed.rs, read). A fed run a room beside this one asks is
        # refused before the node is handed anything. A `FeedTaken` lets
        # this machine say one more piece of the input of a run it asked of
        # that end itself, and nothing else. So a pinned key that could ask
        # a run and read what it said can also give that run its input, and
        # no more than that.
        # Not read: how the node writes a piece to the command
        # (src/node/run_asked.rs past `afar` and `named`), and the tests.
        "frame Feed"
        "frame FeedTaken"
        "frame Lend"
        "frame Lent"
        "frame Unlend"
        # A linked end asking for a quest this machine's node holds, and one
        # document its hypha names, answered only to a worker of this
        # machine or a machine its node made, reaching the quest by this
        # machine's own marks, or, for a session the asking end's node
        # says runs in a hold this machine's own book of starts started
        # and not strict, any quest it holds that doesn't keep its
        # documents home. The frame's words `held` and `below` are the
        # asking node's own reading, and `session` the id a session it
        # lists there said of itself, which no node proves and which
        # reads so too where the book brought that session in or back;
        # each is weighed only against that book and by this machine's
        # node, which is asked once: a machine beside, and a far end
        # whose name nothing proved ahead of its hello, are read
        # nothing by them, and a node that gives no yes reads none.
        # Not read: how the node reads its book for that answer.
        "frame Hypha"
        "frame Hands"
        "frame Started"
        "frame HandedOver"
        "frame Carries"
        # Two rooms passing on the ways they hold, said only where both
        # ends say `ways`, between a machine and its maker or two workers,
        # and never over a link dialled by a key pinned to no machine. Read
        # at mycelium d3570d19, where it came in, and again at 7bfa2c20,
        # main's lock as it moved up. Read once more at a305ba31 for
        # what a way passed on does there, in src/link/membership.rs
        # and the lines of src/link that ask what pinned a key: a
        # key a way pins to a name lets a link in under that name,
        # admitted and proved as a key a hand pinned is, and the
        # link is marked as let in by a way's pin. A way is the
        # word of whichever machine passed it on, and a room beside
        # may be the first to say one under a name no machine
        # holds. Over a link so marked the far end's word that it
        # releases this machine is taken as unsaid, it vouches for
        # no maker, so lays no mark, and is asked nothing of how
        # its take went. A lend asked over such a link (`frame
        # Lend`, above) was read there too, in `lend_here`,
        # `lends_to` and `lend_beside` of src/link/mod.rs: no lend
        # file answers it, since one answers only an end this
        # node's own dial marks its worker or a machine it made,
        # which by that file's own words no link that comes in by
        # a key is, the dial's marks not followed further here;
        # where the two are rooms beside it is lent of what this
        # machine was handed alone, every room's lends beside
        # together within one part in two of that hand's day. So
        # a name a way's passer made up borrows by it of no lend
        # file's prefix, and of a hand as any room beside does,
        # as far as that was read. Which other act
        # named here weighs that mark was not read: an act that
        # rests on a proven name alone rests, over such a link, on
        # the passer's word. At 05ee3dd0, the lock core took after
        # a305ba31, src/link/membership.rs is unchanged. Nothing
        # else said here was read again there; the lender's lines
        # are held at every lock by the check of them in this file.
        # At 18b1dd1a, the lock core took after 05ee3dd0,
        # src/link/membership.rs gains one word a hello says,
        # `homes`, by which an end says it starts what a room its
        # machine made carries back to it, and lines of a test;
        # nothing in it that says what pinned a key changes. The
        # ten lines of src/link outside it and the tests that say
        # `Pinned::` or `.pinned()` are the same ten, each the
        # same, by a search made once for this record, which no
        # check repeats. What `homes` lets is said with the
        # start it bears on, above; nothing else said here was
        # read again there. At 2e5b12ae, the lock core took
        # after 18b1dd1a, src/link/membership.rs is unchanged
        # and the same search finds the same ten lines, each
        # the same; nothing else said here was read again. At
        # 1a6767d9, the lock core took after 2e5b12ae, the
        # same search finds the same ten lines, each the same,
        # and src/link/membership.rs changes, read in what it
        # changes above its tests. A hello gains a word,
        # `lists`, by which an end says it takes a worker's
        # word of a session living on a machine that worker
        # links. mycelium-link-key-reaches-what-core-names
        # passes at 1a6767d9 with this list as it was, so no
        # act came in for it; whether such a word is sent at
        # this lock, what carries it and what this machine
        # does on it were not read. A membership gains a
        # word, `keeps_copies`,
        # that its far end's machine keeps copies of the
        # quests shared with it: false but where a wrapper
        # that comes in with it, `KeepsCopies`, says it, and
        # that says it only where the membership beneath it
        # proves its far end and a hand pinned the key. The
        # wrapper hands on what pinned a key as the membership
        # beneath says it, and no line that was there and
        # says what pinned a key changes. By the comment over
        # `Ssh` in src/main.rs an end is started with that
        # wrapper by the word `--keeps-copies` in its key's
        # line, which no line core writes says. What the word
        # lets where it is true was not read; nothing else
        # said here was read again. At 0a260dcc, the lock
        # core took after 1a6767d9, the same search finds
        # the same ten lines, each the same, and
        # src/link/membership.rs gains one word a hello
        # says, `takes_pi`, by which an end says it carries
        # asks to take pi as it carries other takes; no line
        # of it that says what pinned a key, `homes`,
        # `lists` or `keeps_copies` changes. Admission
        # there keeps a mark more, for a link let in on its
        # hello's word alone, as the record of who a link
        # lends to says above: it is weighed where a
        # machine is named to others as one whose link
        # stands, and nowhere in what pinned a key. Whether
        # an ask to take pi is sent at this lock, and what
        # this machine does on one, were not read, and
        # nothing else said here was read again. At e677cd1b,
        # the lock core took after 0a260dcc, the same search
        # finds the same ten lines, each the same, and
        # src/link/membership.rs is unchanged. A link is now
        # a worker's by one way more, a dial held to a file
        # of keys, which the record of who a link lends to
        # says of; nothing else said here was read again. At
        # fd9bbbe6, the lock core took after e677cd1b, the
        # same search finds the same ten lines, each the
        # same, and src/link/membership.rs is unchanged;
        # nothing else said here was read again. At
        # 30b97ba2, the lock core took after fd9bbbe6, the
        # same search finds the same ten lines, each the
        # same, and src/link/membership.rs is unchanged;
        # nothing else said here was read again. At
        # 0e700f48, the lock core took after 30b97ba2, the
        # same search finds the same ten lines, each the
        # same, and src/link/membership.rs is unchanged;
        # nothing else said here was read again. At
        # 2679d37e, the lock core took after 0e700f48, the
        # same search finds the same ten lines, each the
        # same, and src/link/membership.rs is unchanged;
        # nothing else said here was read again. At
        # a6933860, the lock core took after 2679d37e, the
        # same search finds the same ten lines, each the
        # same, and src/link/membership.rs is unchanged;
        # nothing else said here was read again. At
        # 4ca59574, the lock core took after a6933860, the
        # same search finds the same ten lines, each the
        # same, and src/link/membership.rs is unchanged;
        # nothing else said here was read again. At
        # 7b286a57, the lock core took after 4ca59574, the
        # same search finds the same ten lines, each the
        # same, and src/link/membership.rs is unchanged;
        # nothing else said here was read again. At
        # d5644838, the lock core took after 7b286a57,
        # the ten lines are found again, each the same:
        # the three files that hold them,
        # src/link/brake.rs, src/link/mod.rs and
        # src/link/stood.rs, are unchanged, as
        # src/link/membership.rs is; no more was read.
        # At cef8b39f, the lock core took after
        # d5644838, the ten lines are found again, each
        # the same: src/link/brake.rs and
        # src/link/stood.rs are unchanged, and
        # src/link/mod.rs changes in none of them.
        # src/link/membership.rs changes in nine lines,
        # read: a hello may say `unbegun`, and this
        # build's says it. No more was read.
        # At 20a538cd, the lock core took after
        # cef8b39f, the ten lines are found again,
        # each the same: src/link/brake.rs and
        # src/link/stood.rs are unchanged, and
        # src/link/mod.rs changes in none of them.
        # src/link/membership.rs changes in 31 lines,
        # read: a hello may say `secrets`, and this
        # build's says it; and a membership says the
        # name the key that proves the other end is
        # pinned to (`keyed_to`), whose use the
        # record of rests says. No more was read.
        # At 346ed52c, the lock core took after
        # 20a538cd, the ten lines are found again,
        # each the same: src/link/brake.rs is
        # unchanged, and src/link/stood.rs and
        # src/link/mod.rs change in none of them.
        # The search finds twelve lines more. One
        # is of `held_to_its_name_ahead` of
        # src/link/mod.rs, which asks whether a hand
        # pinned the key, said in the record of who
        # starts. Two refuse an end let in by a key
        # pinned from a way, in src/link/stops.rs
        # and src/link/starts_of.rs, said in the
        # records of those frames. Nine are of
        # src/link/ways_passed.rs and say `Pinned`
        # of a type of that file's own: what the
        # key that let a link in was pinned from,
        # as the passing of ways holds it. That
        # file changes in 1325 lines and was not
        # read. src/link/membership.rs changes in
        # 169 lines, read: a hello may say `weighs`,
        # `stands`, `stops` and `starts_of`, and
        # this build's says each; and a membership
        # may say which machine passed on the way
        # its far end's key was pinned from
        # (`passed_on_by`, `PassedOnBy`), a name its
        # reader holds to the machine it trusts.
        # No more was read.
        "frame Ways"
        # Another machine, a worker of this one or a machine this node
        # made, whose name the key its link came in by or the way it was
        # dialled pinned, asking this node to tell it what moves of the
        # units of an outside source that machine's cells sense, in place
        # of all it asked of that source before: said only where both ends
        # say `senses`, at most 1024 units an ask and 8 sources a link at
        # once. The node answers, at once or once one moves, a line for
        # each unit that moved after the count asked from, and the units
        # it opens to no room. Read at mycelium 32cdd447, where it came
        # in, and again at 7bfa2c20, main's lock as it moved up.
        # At 11769b2e, the lock core took after 80696ff3, what the
        # frame carries may say `fences`: the fence the cell that
        # senses each unit runs in on the room, by the unit. Read in
        # src/link/mod.rs where a link is made and where it asks the
        # node: what a room says of them is handed on to the node only
        # where the link's end releases and a make of this node booked
        # its name (`releases && name_booked`), and every other end's
        # is put down for an empty map. By the comment of the field in
        # src/wire.rs a unit none is said of is judged at the
        # strictest, which was not held against what 80696ff3 did with
        # a unit. mycelium-lends-from-the-store holds that `if` line to
        # be there, among those that tell of a booked name, and
        # nothing of core's holds what it guards. What fills
        # `releases` and `name_booked` was read no further at this lock
        # than that check's record says. The field is one of `Request`
        # too: who may say it at the node's own socket, what the node
        # opens to a fence that is said, and whether a said fence is
        # bounded by anything more, were not read.
        # At 94bf59d5, the lock core took after 11769b2e, a node's
        # own ask of senses over a link says `fences` in the frame it
        # sends, where it sent an empty map: `Asked::Senses` of
        # src/link/mod.rs gains the field. The hearing side is as it
        # was, the `releases && name_booked` line among it. Who fills
        # the field at the asking node, and so what a node of this
        # lock says of a cell's fence to another machine, was not
        # read. So what the record above leaves unread of the
        # hearing side now bears on a node that hears one of this
        # lock.
        # At 71f90dc9, the lock core took after 94bf59d5, the
        # hearing side judges another way. Read in the 47 lines
        # src/node/sensed/rooms.rs changes in: `fenced` is gone and
        # `opens_to_room` stands in its place, so a unit asked for a
        # cell the ask says runs in an agent's fence or in none is
        # told wherever this node's table names it in any list
        # (`Open::names`), where it was judged at that fence; one
        # asked for a cell the ask says runs strictly fenced, or
        # of whose fence the ask says nothing, is told only what
        # the table opens to a strictly fenced cell, as before. A
        # cell the ask says runs in no fence is of the first kind,
        # told what any list names. The file's header
        # says why: a fence on a room reaches what the room lends
        # it, so the room's own table judges before it asks, and its
        # word of the fence is taken as it comes. Which end hands a
        # fence on is as it was, the `releases && name_booked` line
        # among it. So a node of this lock tells a room a make of
        # its booked, for a cell that room says an agent's fence
        # holds, each unit its table names at all. Not read:
        # `Open::names`, the 177 lines src/node/sensing.rs changes
        # in, and the tests.
        # At 5e529f18, the lock core took after 71f90dc9, which
        # end hands a fence on is wider. Read in src/link/mod.rs:
        # `Fences` and `fences_of` whole, the lines that fill what
        # `fences_of` is handed where a link is made
        # (`reached_before`, `dialled`), `dialled_over`, and
        # `places` of src/link/dial.rs. The `releases &&
        # name_booked` line is gone. What a room says of its
        # fences is handed to the node where the link's end
        # releases and one of three holds: a make of this node
        # booked its name, as before; the place this node's
        # program dialled is the name the far end said, letter for
        # letter (`Dialled::Placed`); or the names the way reached
        # before this link, read before its hello, hold that name.
        # Every other end's is put down for an empty map, and
        # where the room said any the link says why, once a link
        # by the comment of `Fences::Dropped`. So a node of this
        # lock hands on the fences of a room no make of its own
        # booked, where its own program reached the room at its
        # name or reached that name over the same way before; what
        # the node then tells such a room is in the record of
        # 71f90dc9 above. By the comment of `Fences` a way keeps
        # the names any machine said over it, so the third is no
        # more than that some machine this program reached at that
        # place said the name. mycelium-lends-from-the-store holds
        # the `if name_booked || dialled == Dialled::Placed {`
        # line to be there, among those that tell of a booked
        # name, and nothing of core's holds the arm that reads the
        # way's names. Not read: `Store::reached_over` and what
        # writes the names a way reached, whether a way's names
        # are ever dropped, the 181 lines src/node/sensing.rs
        # changes in, the 11 of src/node/sensed/rooms.rs, and the
        # tests.
        "frame Senses"
        # Another machine asking this node for the entries of one
        # session's log on this machine, what that session wrote,
        # then what the reader of them says, a piece a frame, and
        # the asker letting such an ask go. The three came in
        # between 94bf59d5 and 71f90dc9, the lock that brings them
        # and names them in one change. Read at 71f90dc9 in
        # src/link/entries.rs whole, the frames' own comments and
        # the lines that take them in src/link/mod.rs, and
        # `entries_for` and `read_by` of src/node/entries.rs with
        # `makers_alone` of src/node/recall.rs. No end of this build
        # sends the ask: a search of src at 71f90dc9 finds
        # `Frame::Entries` made nowhere, its tests among it, which
        # hand the node's reader the wire's `Entries` and make no
        # frame; it is only defined, matched and taken, and named
        # in one comment of src/link/membership.rs. An end that
        # hears `Entered` drops it, having asked none. mycelium-lends-from-the-store
        # holds each line of src/link that says the frame, so an
        # end that starts to send it stops a lock to be read;
        # outside src/link no line of src says it, read once and
        # held by nothing. An end weighed as a worker, a room
        # beside this one among them, is refused in a line. Any
        # other end's ask is handed to this machine's node only over
        # a link its key proved, two at once a link at most, with
        # the machine the link reaches and whether this machine's
        # record names that machine as its maker. That last is said
        # only where a hand pinned the key that proved the link
        # (`vouches_for_its_maker`, read whole): an end let in by a
        # key pinned from a way passed on is handed on as no
        # maker's, and the node refuses it. The node answers only
        # an asker it judges its maker's, as it judges a recall
        # asked over a link (`recall_for` goes through
        # `makers_alone` too, and src/node/recall.rs is unchanged
        # from 94bf59d5); only for a session's id, and the id of
        # the entry to read after, of letters, digits, `-` and `_`
        # and no longer than `recall::ID_LONGEST` (`unasked`), held
        # so before a reader runs; only of a session its record
        # shows on no other machine; four at once over every link;
        # and only
        # where it was told a reader (`--entries-with`, this
        # module's `entriesWith`, which no module of core sets),
        # which it runs as the account and
        # ends at five minutes, or at the first whole entry past
        # 32 MiB said. Its log says once while it runs that its
        # maker was answered, and never a session named or a line
        # said. So the machine that made a room reads what any
        # session of that room wrote, by its id, once an end sends
        # the ask. Not read: what `makers_alone` calls
        # (`judged_noting`, `is_its_makers`, `unread_as_its_maker`,
        # `held_to_its_asker`), so who else could say a link's
        # words at the node's own socket; what the reader itself
        # does with an ask; and the node's tests of any of it. The
        # node's side, `entries_for` among it, stood at 94bf59d5
        # already, and src/node/entries.rs changes in five lines
        # since.
        # At 5e529f18, the lock core took after 71f90dc9, an end
        # sends the ask. Read in src/link/mod.rs: `ask_followed`
        # whole, which makes the frame in the one line
        # mycelium-lends-from-the-store now holds with the rest;
        # `Runs::entered`; and the arm that hands an `Entered`
        # heard to its asker, where it was dropped. Read in
        # src/link/starts.rs: `entries`, which sends the ask to
        # the link reaching a machine named. Read in
        # src/node/entries.rs, its header, `entries` and
        # `entries_for`: the node's answer at its own socket still
        # answers the person's own login alone
        # (`persons_own_alone`) and now, of a session its record
        # shows on another machine, asks that machine over the
        # link reaching it, where it refused; the hearing side
        # judges its asker as before, `makers_alone` among it.
        # src/link/entries.rs is unchanged. An end says in its
        # hello whether it takes the ask (`entries`), and one that
        # doesn't is sent none (`cannot_carry`). An ask may follow
        # (`Entries::follow`, read in src/wire.rs): the reader is
        # handed the word, the node says `Quiet` each 15 seconds
        # it sent nothing, and follows take turns of their own, 8
        # at once here and 8 over links. So the person's login on
        # a machine of this lock reads, by a session's id, what a
        # session wrote on any machine a link reaches whose node
        # judges this one its maker and was told a reader; no
        # module of core sets `entriesWith` still. Not read:
        # `Asks::send` and how it picks the link, `follow` of
        # src/link/mod.rs, the rest of the 330 lines
        # src/node/entries.rs changes in, the reader itself, and
        # the tests.
        "frame Entries"
        "frame Entered"
        "frame Unentries"
        # A linked end naming the sessions of this machine that a viewer
        # on its own machine shows now, by their ids: whole each time,
        # sixty-four at most, the number this end's hello says
        # (`WATCHED_MOST`, once eight). Read in mycelium/ as the change
        # that brings it in holds it, whole:
        # src/link/presence/told/watched.rs
        # (`hear_watched` and its two bounds), `Cuts::of` and
        # `Cuts::watches` of src/link/presence/told/interest.rs,
        # `Pacing::read` and `Pacing::watches` of src/link/paced.rs, the
        # arm of src/link/mod.rs that hands the frame over and the one
        # that lets a worker's end say it, and `watched` of a hello in
        # src/link/membership.rs. The names are held as said for the
        # link's life, in place of those said before, matched against
        # this machine's sessions alone, and never written, sent on or
        # said in the log. A name opens no session: only a session that
        # end is already told whole gains its `footer`, the status line
        # its harness wrote, while it is named; one told as who it is
        # alone, or as a stub, goes as it did, and no other field is
        # added, which a case of src/link/tests/watched.rs holds. Two
        # things a name does change. The footer goes as the harness wrote
        # it, unread, as each field told whole does: keeping a session's
        # fence, which no worker is told, out of it is the harness's, held
        # by nothing of core's. And a move of that line alone sends the
        # session as a move a worker reads does: on its pace of ten
        # seconds, or at once where no send has changed what that end
        # reads of the session since a lease of its moved, or since it
        # first went over the link holding one, however long ago that
        # was. What else moved in it since goes with it: a named
        # session's step, which alone waits up to ten minutes to reach
        # a worker, reaches it as often as its status line moves.
        # Naming a session that says a `footer`, or naming it no more,
        # sends it the same way once; one that says none goes as it
        # did, named or not. A frame has no pace of its own: an end that
        # turns its names over is sent each session it is told whole
        # that says a `footer`, its step with it, as often as it names
        # it or names it no more. A frame of more than sixty-four is dropped
        # whole, what was named before standing, and the log says so
        # once a link, saying no name; a name past 128 bytes is left
        # out, and counts toward the number. So a pinned key that is told
        # a session whole can also be told its status line as written,
        # of sixty-four sessions at one time at most, and the rest of a
        # session that says such a line sooner: of each one it is told
        # whole, in turn. An end says the frame itself now, of what
        # programs on its node's socket say they show
        # (src/link/presence/told/shown.rs, read whole): the ids of the
        # other machine's sessions alone, as that machine said them
        # over the same link, so a frame tells its reader no name it
        # didn't say.
        # Not read: what a harness puts in a `footer`, and the tests but
        # that one case.
        "frame Watched"
        # A worker saying which lines it kept that it heard over another
        # link, by their ids, 512 a frame at most. Only an end this
        # machine reached as a worker is heard (`hear_got` of
        # src/link/messages/sent/got.rs): from any other the frame is
        # let go. This machine then sends that worker no copy of a line
        # so named and holds none back for it, as for a line its `Have`
        # names. So a pinned key that is a worker's can keep from its
        # own machine the lines it names, its own to lose, and changes
        # nothing any other machine is sent; it reads nothing by it, and
        # an id says nothing of a line's words. An id past 255 bytes is
        # passed over and a frame of more than 512 dropped whole, which
        # the log says once a link. What is noted is forgotten as each
        # line a link notes the far end has is, by the week. It crosses
        # no link with the machine that keeps copies (`crosses` of
        # src/link/frames/copies.rs).
        # Read: src/link/frames/kinds.rs where it is laid out, and the
        # files named here. Not read: the tests.
        "frame Got"
        # The machine that made a worker saying it the key it swears its
        # carries by: 64 hex digits, that machine's one secret (the file
        # `sworn-secret` of its node's state, its account's alone to
        # read) hashed with the worker's name. It is said only over this
        # node's own dial of a name a make of its own booked, to an end
        # whose hello says `swears` (`say_its_key` of
        # src/link/asks/sworn.rs), once a link and again where the key
        # changed. A worker keeps one, its account's alone to read, only
        # from the end its record names as having made it, over a link a
        # key a hand pinned proved (`hear_swear_by`, and
        # `vouches_for_its_maker` of src/link/asks/starting.rs); any
        # other end's is let go, which the log says once a link. The key
        # is shown by nothing that prints a frame (`SwornBy` of
        # src/share/exchange/carried_beside/sworn.rs), is written to no
        # log and told to no watch, and crosses no link with the machine
        # that keeps copies (`crosses` of src/link/frames/copies.rs). So
        # a pinned key that is the maker's sets the key a worker swears
        # by, as it may; any other pinned key changes nothing by it.
        # Whoever reads a worker's state as its account, a session with
        # root there among them, holds its key and can swear that
        # worker's lines, and whoever reads the maker's reads every
        # worker's.
        # Read: the files named here. Not read: the tests.
        "frame SwearBy"
        # The lines of carries a worker swore to: each a carry's two
        # machines, its quest's id, its session's id and its time, and
        # their hash under the key of the worker the session left. A
        # worker says the worker beside it, one a pinned key proved
        # (`hears_a_proven_sibling` of src/link/mod.rs), those of the
        # carries its node told that left it for that machine
        # (`say_sworn`, `sworn_to_the_other` of src/link/asks/sworn.rs).
        # That worker keeps them under the teller's name, from an end a
        # pinned key proved alone and where each names the two machines, 32 of one worker and 64 in all, each for six hours
        # or while it holds some of the quest (`keep_sworn`,
        # `stands_sworn` of src/share/exchange/carried_beside/sworn.rs),
        # as nobody's word there: they let no arrival, run or read. It
        # tells the end kept as having made it those it keeps, and that
        # end keeps them under the worker's name only over its own dial
        # of a name a make of its own booked, and only lines that name
        # that worker as where the session went (`hear_sworn`,
        # `keep_sworn_told`); a telling with any other line, or of more
        # than 64, is dropped whole, which the log says once a link, and
        # what one link told is let go as the next under the name opens.
        # That machine's node gives by a line only where its hash holds
        # under the key it said the worker the line names as left
        # (`sworn_holds`), and then what the telling of that worker
        # itself would give and no more (`give_sworn_beside` of
        # src/node/carried/sworn_beside.rs, `give_one_told` of
        # src/node/carried/told_beside.rs): a session on a quest its own
        # marks say that worker was given to write or as a session,
        # never over a person's taking back. So a pinned key that is a
        # worker's gains by this frame a session on a quest only where a
        # worker beside it that holds the quest swore a carry of it to
        # that very worker, or where it holds that worker's key. A line
        # is bounded by those marks and not in time, and its session is
        # held to none the marks name. From any other end the frame is
        # let go. It crosses no link with the machine that keeps copies.
        # Read: the files named here. Not read: the tests.
        "frame Sworn"
        # A linked end saying that its node answers it no more, with the
        # ids of the sessions that node's own process kept present, and
        # that the node answers again. No end says either yet. Each end
        # says `away` in its hello (`Realm::hello` of
        # src/link/membership.rs), so each is owed both. One that hears
        # an `Away` marks each session named that its link keeps as out
        # of reach, since when the frame says and no later than its own
        # clock reads, and carries out no end for it, nor for one whose
        # end it holds for its presence, which hold it takes back; a
        # `Have` lets go of none of them. From a `Back` each of those
        # that has said neither its presence nor its end since has 60 s
        # to say its presence or be named living by a `Have`, and is
        # let go at the look after where neither comes (`hear_away` and
        # `hear_back` of src/link/presence/heard/away.rs, `Why`,
        # `held_for` and `said_living` of
        # src/link/presence/heard/ended.rs). A session named that the
        # link doesn't keep is passed over, so by these words an end
        # moves only what the other end's own link carries: a worker may
        # have its own sessions read out of reach, and ended a minute
        # past its `Back`, where an `Ended` ends one in 20 s. A worker's
        # is taken as any (`take_as_weighed` and `refused_of_worker` of
        # src/link/mod.rs). Neither crosses a link with the machine that
        # keeps copies (`crosses` of src/link/frames/copies.rs): over
        # that link one is let go ahead of all this, as each kind that
        # doesn't cross there is, by that link's own line
        # (`lets_go_of_copies` of src/link/frames/with_copies.rs). A
        # body that can't be read is let go, said once a link, and the
        # link stands (`LET_GO_UNREAD` of src/link/frames/unread.rs).
        # Read: src/link/frames/kinds.rs where the two are laid out, the
        # arms and files named here, the three of
        # src/link/frames/turns.rs, which say nothing waits on either
        # and lay them with what an end says of its sessions, and `kind`
        # of src/link/frames/tally.rs, the name each is counted and said
        # under. Not read: the tests.
        "frame Away"
        "frame Back"
        # A linked end telling a bidding its machine's node keeps, what
        # the person bid of a post in their name on one change, for
        # this machine's node to keep beside its own. An end its node
        # keeps tells each that stands, once as it stands, to an end it
        # tells its carries with or a machine it made (`woken` of
        # src/link/asks/biddings/told.rs, handed them by `kept_beside`
        # of src/node/bidding.rs); an end the other machine dialled
        # tells none. Each end says `biddings` in its hello
        # (`Realm::hello` of src/link/membership.rs). One that hears it
        # reads none of it,
        # and gives it to its node only where a key proved the other
        # end and either the two tell each other their carries or that
        # end made this machine: never a worker's, which is passed to
        # the same judgement (`refused_of_worker` of src/link/mod.rs),
        # nor that of a machine this one made, refused by this end's
        # own way in whatever else the link says (`whose` and
        # `take_bidding` of src/link/asks/biddings.rs). It is given
        # only over a link this machine's node keeps, from the node's
        # own process, none longer than 4096 bytes (`LONGEST`), 64
        # waiting at the most and one told past them dropped, and
        # the log's lines of those the node keeps none of counted
        # (`for_node`, `to_node` and `Unkepts` there, `asked_of` of
        # src/link/asks/asking.rs); a link the other end dialled drops
        # each. The node reads it as a bidding and refuses another
        # person's, one 30 days old or more than 300 s ahead, and one
        # that finds 4096 kept, each bid later (`bidden_asked` of
        # src/node/bidding/heard.rs, `bid` of src/node/bidding/kept.rs).
        # So by this frame a proven machine that shows carries or made
        # this one can lay here, for a change it names, the person's
        # word on whether a review posts in their name, where that
        # word is newer than the one kept. It crosses no link with the
        # machine that keeps copies (`crosses` of
        # src/link/frames/copies.rs), and a body that can't be read is
        # let go, said once a link (`LET_GO_UNREAD` of
        # src/link/frames/unread.rs).
        # Read: src/link/frames/kinds.rs where it is laid out, and the
        # files named here. Not read: the tests.
        "frame Bidding"
        # A linked end telling an arrangement its machine's node keeps,
        # what the person arranged with an author for a repository of
        # a host, under which that author's requests for their review
        # are answered in their name, for this machine's node to keep
        # beside its own. It goes as a bidding does and is taken from
        # the same machines: an end its node keeps tells each made at
        # its node, an ended one as any, once as it stands, to an end
        # whose hello says `arrangements` that it tells its carries
        # with or that it made (`woken` of
        # src/link/asks/biddings/told.rs, handed them by `kept_beside`
        # of src/node/arrangements.rs); one that hears it reads none of
        # it and gives it to its node only where a bidding would be
        # given (`takes_a_say` of src/link/asks/biddings.rs,
        # `take_arrangement` of src/link/asks/arrangements.rs), none
        # longer than 49152 bytes (`LONGEST` there), 64 waiting at the
        # most. The node reads it as an arrangement and refuses another
        # person's, one more than 300 s ahead, and one that finds as
        # many kept as it keeps with none ended (`arranged_asked` of
        # src/node/arrangements/heard.rs, `arranged` of
        # src/node/arrangements/kept.rs), and keeps it with the machine
        # that told it only where it takes the place of the one held.
        # So by this frame a proven machine that shows carries or made
        # this one can lay here, for an author and a repository it
        # names, the person's standing word on whether reviews post in
        # their name, or end the one kept, where that word is newer
        # than the one kept. It crosses no link with the machine that
        # keeps copies (`crosses` of src/link/frames/copies.rs), and a
        # body that can't be read is let go, said once a link
        # (`LET_GO_UNREAD` of src/link/frames/unread.rs).
        # Read: src/link/frames/kinds.rs where it is laid out, and the
        # files named here. Not read: the tests.
        "frame Arrangement"
        # A linked end telling how holds ended on its machine, those
        # of the starts this machine relayed to it: each hold's id
        # there, how many milliseconds it was held and the code or
        # the signal it ended by, 64 holds a frame at the most, for
        # this machine's node, whose book counted those starts. An
        # end asks its own node of them as it says its presences and
        # at each keep, no oftener than each 45 s and one ask at a
        # time: at the node's socket where the other machine dialled
        # the link, which the node answers only to an end it proves
        # the end of that link, and by the book its node handed its
        # links where the node keeps the end, asking nothing while
        # none is handed (`ask_ended`, `Ends` and `ends_read_of` of
        # src/link/asks/relayed_ends.rs, `ask_starters` of
        # src/link/presence/told/started.rs). It tells an answer
        # whole where it holds an end it hasn't told, and once more
        # at its next ask, only to an end whose hello says
        # `ended_here` that is proved the machine it says or is its
        # machine's worker (`tells_ends` there). One that hears it
        # takes it from the same ends alone, a worker's passed to
        # that judgement (`refused_of_worker` of src/link/mod.rs),
        # drops whole one past the wire's bounds (`amiss` of
        # src/wire/relayed_ended.rs), says each cause it dropped one
        # for once a link, and gives its node the last taken, the
        # same two ways (`take_ended` and `giving` there). The node
        # keeps an end only on the newest start its book holds of
        # that hold on that machine, where that start keeps no
        # session and says no end yet (`ended_from` of
        # src/node/starts/lives/relayed.rs). So by this frame a
        # machine proved the one it says, or a worker whatever proved
        # its link, can have this machine's book say that a hold of a
        # start relayed to it ended, how long after and how; it names
        # no hold of another machine, and starts and ends nothing. It
        # crosses no link with the machine that keeps copies
        # (`crosses` of src/link/frames/copies.rs), and a body that
        # can't be read is let go, said once a link (`LET_GO_UNREAD`
        # of src/link/frames/unread.rs).
        # Read: src/link/frames/kinds.rs where it is laid out, and the
        # files named here. Not read: the tests.
        "frame EndedHere"
        # A linked end asking this machine's node which of its quests'
        # records say a need's words, twelve words at the most, for a
        # session of its own, and answered at most five rows: a
        # quest's id, its title, a document's name and a passage of
        # 360 characters, with how many quests the node read. Each end
        # says `chemosense` in its hello (`Realm::hello` of
        # src/link/membership.rs), and one from an end that never
        # said it is dropped unanswered. It is answered only where
        # the other end is this machine's worker or a machine its
        # node made, its ask names the hold the session runs in, this
        # end takes that word of it, and this machine's node says of
        # its own book of starts that the hold reads as here, which
        # one it started strict doesn't (`chemosense_here` of
        # src/link/asks/chemosense.rs, `lets` and `of_node` of
        # src/link/hyphae/chemosense.rs): a machine beside this one,
        # and the machine that made it, are answered none, in words
        # that are the same whatever this machine holds. A worker's
        # is weighed there and nowhere ahead of it
        # (`refused_of_worker` of src/link/mod.rs). The node then
        # answers as its own socket does, of its own records alone
        # and of no quest that keeps its documents home
        # (`chemosensed` of src/node/document/chemosense.rs). One is
        # answered at a time, in one of the turns quests are answered
        # in, 30 a minute a link, and the answer crosses whole inside
        # 32,768 bytes or is refused (`turn`, `A_MINUTE`,
        # `MOST_WRITTEN` and `crossing` of
        # src/link/hyphae/chemosense.rs). So by this frame a worker,
        # or a machine this one made, can read out of every quest
        # this machine's node would send a document of, given it or
        # not, five passages an ask that say the words it chose, for
        # a session this machine started and not strict: which is
        # the frame's purpose, and more than a quest asked for by its
        # id reaches. The log says who asked, how many words, how it
        # went and the ids of the quests an answer named (`naming`
        # there), never a word, a title or a passage. A machine of an
        # answer that says both its rows and why it was silent is
        # refused (`only_said` of src/wire/chemosense.rs). It crosses
        # no link with the machine that keeps copies (`crosses` of
        # src/link/frames/copies.rs).
        # Read: src/link/frames/kinds.rs where it is laid out, and the
        # files named here. Not read: the tests.
        "frame Chemosense"
        # Another machine's node asking this one's to regrow a session
        # this machine keeps a line of: to end the hold it lay in,
        # where the program there isn't presenting, and begin it
        # again in a new hold, on the same conversation. The asker's
        # words are the session, by its id or address within 128
        # bytes, who asked on its machine as that machine's node
        # judged them, and that asker's address where it is one; they
        # pick a line this node keeps and nothing else, so the
        # folder, the fence and the command that run are the kept
        # line's own. The end hands it on only over a link something
        # proved the other end of: a worker machine beside this one,
        # the machine that made it, a line this node's own dial
        # reached. A worker of this machine's own is refused, so no
        # machine this one made regrows a session here
        # (`regrow_refused` and `regrow` of src/link/asks/regrows.rs,
        # the first reached from `refused_of_worker` of
        # src/link/mod.rs). The node then believes only the end of
        # its link with the machine named, which it can tell only
        # where its sessions run as an account apart from its own:
        # a machine whose sessions run as the node's account refuses
        # each, so by this frame nothing is regrown on a person's own
        # machine. It refuses an asker said to run strictly fenced,
        # weighs every other as a cell's ask whatever the frame
        # says, so the person's word carried here ends no hold a
        # cell's wouldn't, and holds it to the judge's bound of a
        # program that isn't presenting, three regrows an hour a
        # session, one at a time, and the stop of agents' starts
        # (`regrow_for` of src/node/regrown/elsewhere.rs, `regrow`
        # and `begins_within` of src/node/regrown.rs). So by this
        # frame a proved machine beside a worker machine, or the
        # machine that made it, can have that machine's node end a
        # hold whose program stands still and start its session
        # again, as any cell on that machine can, and learn by the
        # refusal whether a session is kept there: which is the
        # frame's purpose. The session regrown is told which machine
        # asked and whom that machine says asked it. It is carried
        # on to no third machine, and it crosses no link with the
        # machine that keeps copies (`crosses` of
        # src/link/frames/copies.rs).
        # Read: src/link/frames/kinds.rs where it is laid out, and the
        # files named here. Not read: the tests.
        "frame Regrow"
        "share Shares"
        "share Holds"
        "share Want"
        "share Piece"
        "share File"
        # Another machine asking by name for a file of a quest's scratch
        # withheld for its size, which this node then offers it.
        "share Name"
      ];
      # Read and named ahead of the lock that first brings them, each with
      # its letBeAt, the locks its absence is let be at, by the rule the
      # check's header gives: { act = "frame Name"; letBeAt = [ REV ]; }.
      coming = [ ];
      actsOf = map (coming: coming.act);
      comingActs = actsOf coming;
      wholeRevision = rev: builtins.match "[0-9a-f]{40}" rev != null;
      # The acts of COMING whose absence is let be at the mycelium REV:
      # each at the locks it names, and none at any other.
      aheadIn = coming: rev: actsOf (lib.filter (coming: lib.elem rev coming.letBeAt) coming);
      aheadAt = aheadIn coming;
      # A coming list the self-tests read whatever the real one holds.
      soonAt = "1111111111111111111111111111111111111111";
      noLock = "0000000000000000000000000000000000000000";
      comingStandIn = [
        {
          act = "frame Soon";
          letBeAt = [ soonAt ];
        }
      ];
      lockedRev = self.lib.mycelium.rev or null;
      ahead = aheadAt lockedRev;
      listOf = name: acts: pkgs.writeText name (lib.concatLines acts);
      # Stand-ins the self-tests read, whatever the lists above hold: two
      # names one the start of the other, and one named ahead.
      standIn = [
        "ask link"
        "frame Taken"
        "frame Soon"
      ];
      locked = self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
      mycelium = lib.getExe locked;
    in
    assert lib.assertMsg (
      lib.intersectLists named comingActs == [ ]
    ) "an act is both named and coming, so its loss would be let be as a coming act's absence";
    assert lib.assertMsg (lib.all (
      coming: coming.letBeAt != [ ] && lib.all wholeRevision coming.letBeAt
    ) coming) "a coming act is let be at no lock, or at one not named by its whole revision";
    assert lib.assertMsg (lib.all (
      coming: lib.all (rev: lib.elem coming.act (aheadAt rev)) coming.letBeAt
    ) coming) "a coming act wasn't let be at a lock it names";
    assert lib.assertMsg (
      aheadAt noLock == [ ]
    ) "the coming acts were let be at a lock none of them names";
    assert lib.assertMsg (aheadAt null == [ ]) "the coming acts were let be at an unrevised lock";
    assert lib.assertMsg (
      aheadIn comingStandIn soonAt == [ "frame Soon" ]
    ) "a coming act wasn't let be at the lock it names";
    assert lib.assertMsg (
      aheadIn comingStandIn noLock == [ ] && aheadIn comingStandIn null == [ ]
    ) "a coming act was let be at a lock it doesn't name";
    assert lib.assertMsg (!strays owed) "the lines core owes stray from themselves";
    assert lib.assertMsg (strays (
      [ (lib.head owed) ] ++ widened "restrict,pty," "restrict,pty,port-forwarding," (lib.tail owed)
    )) "an sshd option widening a later key line went unseen";
    assert lib.assertMsg (strays (
      widened " --from one" " --from one --all" owed
    )) "a flag widening a key line went unseen";
    assert lib.assertMsg (strays (
      widened program "/bin/sh" owed
    )) "a key line running another program went unseen";
    assert lib.assertMsg (strays (lib.tail owed)) "a linked machine's key line gone went unseen";
    assert lib.assertMsg (strays (
      owed ++ [ "ecdsa-sha2-nistp256 AAAAthree" ]
    )) "an unpinned key line went unseen";
    assert lib.assertMsg (strays (
      map (lib.replaceStrings [ linkKeys.one linkKeys.two ] [ linkKeys.two linkKeys.one ]) owed
    )) "two machines' keys swapped went unseen";
    assert lib.assertMsg (!strays keyLines) ''
      the link key lines reach past what core pins: sshd's options, the locked mycelium, the words and each machine's key. Written:
      ${lib.concatLines keyLines}
      Owed:
      ${lib.concatLines owed}'';
    # Kept in Nix because the locked mycelium, its key line, the names it's
    # held to and the lists its self-tests read all come from this
    # evaluation, each list one store file Nix writes, and a script of its
    # own would only be handed them back as paths.
    pkgs.runCommandLocal "mycelium-link-key-reaches-what-core-names" { } ''
      # Each act REACHED holds and NAMED doesn't, and each NAMED holds and
      # REACHED doesn't but for those AHEAD holds, a line each saying
      # which. A list it can't read is said, so it never passes for none.
      strays() {
        local list
        for list in "$1" "$2" "$3"; do
          [ -r "$list" ] || { echo "no list of acts at '$list'"; return; }
        done
        comm -23 <(sort -u "$1") <(sort -u "$2") | sed 's/^/reached, never named: /'
        comm -13 <(sort -u "$1") <(sort -u "$2") | { grep -vxFf "$3" || [ $? -eq 1 ]; } \
          | sed 's/^/named, no longer reached: /'
      }
      # What the real call holds REACHED to: every act named or coming,
      # and each coming one let be only at the locks it names.
      named=${listOf "named" (named ++ comingActs)}
      ahead=${listOf "ahead" ahead}
      coming=${listOf "coming" comingActs}
      held() { strays "$1" "$named" "$ahead"; }
      none=${listOf "none" [ ]}
      # Fails with WHY, and what was said beside what was wanted, unless
      # the command after it says exactly SAID.
      says() {
        local why=$1 said=$2 got
        shift 2
        got=$("$@") || got="$got (ended $?)"
        [ "$got" = "$said" ] || {
          printf '%s\n  said: %s\n  wanted: %s\n' "$why" "$got" "$said"
          exit 1
        }
      }
      says "the named acts stray from themselves" "" held "$named"
      # At a lock no coming act names, one not reaching them fails on each.
      says "a lock no coming act names let a coming act's absence be" \
        "named, no longer reached: frame Soon" \
        strays ${listOf "unreached-past" named} ${listOf "named-soon" (named ++ [ "frame Soon" ])} \
        ${listOf "ahead-past" (aheadIn comingStandIn noLock)}
      says "an act gained went unseen" "reached, never named: frame Shell" \
        held ${listOf "gained" (named ++ comingActs ++ [ "frame Shell" ])}
      says "an act taken away went unseen" "named, no longer reached: ${lib.head named}" \
        held ${listOf "lost" (lib.tail named ++ comingActs)}
      standIn=${listOf "stand-in" standIn}
      soon=${listOf "soon" (aheadIn comingStandIn soonAt)}
      says "a coming act not yet reached, at its lock, was taken for one gone" "" \
        strays ${listOf "soon-unreached" (lib.remove "frame Soon" standIn)} "$standIn" "$soon"
      says "a coming act not yet reached past its lock went unseen" \
        "named, no longer reached: frame Soon" \
        strays ${listOf "soon-past" (lib.remove "frame Soon" standIn)} "$standIn" "$none"
      says "a coming act hid a named one taken away" "named, no longer reached: ask link" \
        strays ${listOf "lost-beside" (lib.remove "ask link" standIn)} "$standIn" "$soon"
      says "a coming act hid a named one its name begins" "named, no longer reached: frame Taken" \
        strays ${listOf "taken-lost" (lib.remove "frame Taken" standIn)} "$standIn" \
        ${listOf "take" [ "frame Take" ]}
      says "a coming act read as a pattern hid a named one" \
        "named, no longer reached: frame Taken" \
        strays ${listOf "taken-lost-pattern" (lib.remove "frame Taken" standIn)} "$standIn" \
        ${listOf "pattern" [ "frame T.ken" ]}
      says "a reached list it couldn't read was read as none" \
        "no list of acts at '$PWD/nowhere'" strays "$PWD/nowhere" "$standIn" "$none"
      says "a named list it couldn't read was read as none" \
        "no list of acts at '$PWD/nowhere'" strays "$standIn" "$PWD/nowhere" "$none"
      says "a coming list it couldn't read was read as none" \
        "no list of acts at '$PWD/nowhere'" strays "$standIn" "$standIn" "$PWD/nowhere"
      # Each act AHEAD lets be that LISTED doesn't hold, a line each.
      unreached() {
        comm -13 <(sort -u "$1") <(sort -u "$2") | sed 's/^/coming, not reached at this lock: /'
      }
      says "a coming act reached was said not reached" "" unreached "$standIn" "$soon"
      says "a coming act not reached went unsaid" "coming, not reached at this lock: frame Soon" \
        unreached ${listOf "soon-unreached" (lib.remove "frame Soon" standIn)} "$soon"
      says "a coming act its name begins hid one not reached" \
        "coming, not reached at this lock: frame Take" unreached "$standIn" \
        ${listOf "take" [ "frame Take" ]}
      # Each act COMING names that LISTED holds, a line each: one owed its
      # move into named, which nothing makes but a hand.
      owed="; move it into named once each lock main's could come to hold reaches it"
      reached() {
        comm -12 <(sort -u "$1") <(sort -u "$2") \
          | sed -e 's/^/coming, reached at this lock: /' -e "s/\$/$owed/"
      }
      says "a coming act reached went unsaid" "coming, reached at this lock: frame Soon$owed" \
        reached "$standIn" "$soon"
      says "a coming act not reached was said reached" "" \
        reached ${listOf "soon-unreached" (lib.remove "frame Soon" standIn)} "$soon"
      says "a coming act its name begins was said reached" "" \
        reached ${listOf "taken-only" [ "frame Taken" ]} ${listOf "take" [ "frame Take" ]}
      echo "mycelium locked at ${if lockedRev == null then "no revision" else lockedRev}"
      mkdir home
      HOME="$PWD/home" timeout -k 10 60 ${mycelium} ${lib.escapeShellArgs acts} \
        < /dev/null > listed || {
        echo "the locked mycelium ended $? listing the acts a link key reaches"
        exit 1
      }
      unreached listed "$ahead"
      reached listed "$coming"
      said=$(held listed)
      [ -z "$said" ] || {
        echo "a link key reaches other acts than core names; read each, then:"
        echo "  an act reached, never named: name it in coming on main, let be at each lock"
        echo "  main's could come to hold that doesn't reach it (its own, each lock-follows"
        echo "  could open and each a revert could take it back to while a net round is"
        echo "  open over a later one), and the lock that brings it follows; or in named:"
        echo "  once each of those reaches it, or, where both conditions this check's"
        echo "  header gives hold, in the one change that cuts the lock by hand to a main"
        echo "  that brings it (never pushed onto a lock-follows pull: close that one by"
        echo "  hand once the hand-cut change has merged)"
        echo "  an act named, no longer reached: take it out of named in the same change as the"
        echo "  lock, or out of coming where mycelium no longer brings it; a coming act at a"
        echo "  lock a revert took main's back to: add that lock to its letBeAt"
        echo "  on a revert of a lock (a hand's: the net reverts nothing), an act moved"
        echo "  into named or a lock taken from its letBeAt since the lock reverted: put"
        echo "  coming back as it was at the lock reverted to"
        echo "$said"
        exit 1
      }
      touch $out
    '';
}
# Each system's own build of the locked mycelium, as omni's routes are
# asked, since three of these callers run only on a Mac.
// (
  let
    mycelium = lib.getExe (lockedFor pkgs.stdenv.hostPlatform.system);
    named = file: lib.removePrefix "${toString ../..}/" (toString file);
    sources = import ./sources.nix;
    # How a receptor may stand (receptor-say's `State`).
    states = [
      "reading"
      "quiet"
      "failing"
      "off"
    ];
    # receptor-say's own spelling of each source and state, in its order.
    # Read line by line, since a regex over the whole file overflows Nix's
    # stack.
    spelled = lib.concatMap (
      line: lib.defaultTo [ ] (builtins.match " *Self::[A-Za-z]+ => \"([a-z]+)\"," line)
    ) (lib.splitString "\n" (builtins.readFile ../receptor-say/src/lib.rs));
    realm = [
      "--realm"
      "work"
    ];
    # How receptor-say says one receptor stands, with each count it may give.
    says =
      source: state:
      realm
      ++ [
        "receptors"
        "say"
        source
        "--state"
        state
        "--hour"
        "1"
        "--today"
        "2"
        "--addressed"
        "0"
        "--every"
        "60"
        "--pid"
        "1"
      ];
    # What slack and repos add, naming what each count is of.
    owned = [
      "--owner"
      "someone"
      "--item"
      "someone/thing#1"
    ];
    # What repos adds where a person wrote the change: who, after it.
    authored = [
      "--owner"
      "someone"
      "--item"
      "someone/thing#1@Some-one7"
    ];
    # The longest login GitHub gives, 39 characters, opening with a digit:
    # the edge where repos' shape for a login and mycelium's could part.
    edged = [
      "--owner"
      "someone"
      "--item"
      "someone/thing#1@1bcdefghij-lmnopqrst0vwxyz-BCDEFGHIJKLM"
    ];
    # What a reviews receptor adds where its host says who put the change
    # up: an address after it, in the form mycelium's PROTOCOL.md gives
    # (`--item OWNER/NAME#N@ADDRESS`). No program in this tree says one,
    # and `jitsusama.mycelium.desks` takes an address in `by`, so the
    # locked mycelium is held to keeping, in the reviews receptor's file,
    # all that follows the number's `@`.
    byAddress = address: [
      "--owner"
      "someone"
      "--item"
      "someone/thing#1@${address}"
    ];
    # Each is an address as that PROTOCOL.md shapes one, and as the option
    # does: a plain one; the shortest; one with each of `.`, `-`, `_` and
    # `+` on each side of its `@`, and both cases on each side; and the
    # longest, 254 characters. Only the file's half is held. Nothing here
    # starts the locked node on a table whose desk names an address, so a
    # lock whose node refuses such a table, or feeds no desk by one, still
    # passes.
    addresses = [
      "heron@harbour.example"
      "a@b"
      "Grey.Heron-2_tern+Wader@Harbour.2-quay_3+Mole"
      "${repeated 126 "n"}@${repeated 127 "h"}"
    ];
    # A letter said `count` times over.
    repeated = count: letter: lib.concatStrings (lib.genList (_: letter) count);
    # What call-transcripts adds: the calendar's event, in its test's form.
    evented = [
      "--event"
      "6kq3ehb1c4p0bt2oq1i5u4tq4c_20261118T150000Z"
    ];
    # The calls to mycelium callers.nix lists, not yet every one in core's
    # tree: its file, the text that makes it as written there (`marks`),
    # the command it means, and its words, a stand-in for each value.
    calls = import ./callers.nix {
      inherit
        realm
        says
        owned
        evented
        ;
    };
    # Whether `text` holds `mark`, by splitting at it, since lib.hasInfix's
    # regex over a whole source file overflows Nix's stack.
    marked = mark: text: builtins.length (builtins.split (lib.escapeRegex mark) text) > 1;
    # What each of `rows` lacks: the file it names, or a mark in it. A file
    # that is gone is said, not read, since reading it stops the evaluation
    # of every check here with nix's words in place of these.
    lacking = lib.concatMap (
      call:
      if !builtins.pathExists call.file then
        [ "${named call.file} is gone" ]
      else
        map (mark: "${named call.file} holds no ${mark}") (
          lib.filter (mark: !marked mark (builtins.readFile call.file)) call.marks
        )
    );
    unmarked = lacking calls;
    # What is said where a mark is gone from the file its row names.
    moved =
      "Calls to mycelium are no longer as modules/mycelium/callers.nix holds them: "
      + lib.concatStringsSep "; " unmarked
      + ". Change each call's row to the call as it is now, "
      + "and the call too if the lock refuses it.";
    # A table for each caller's file, a line a call, as the script reads it.
    tables = lib.mapAttrs (
      _file: own:
      pkgs.writeText "mycelium-calls" (
        lib.concatMapStrings (
          call: lib.concatStringsSep "\t" ([ "mycelium ${call.command}" ] ++ call.words) + "\n"
        ) own
      )
    ) (lib.groupBy (call: named call.file) calls);
    asks = lib.concatStrings (
      lib.mapAttrsToList (file: table: ''
        bash ${../omni/runs-what-mycelium-takes.sh} ${mycelium} ${table} ${
          lib.escapeShellArgs [
            file
            "the call"
            "${file} and its row in modules/mycelium/callers.nix"
          ]
        } || failed=1
      '') tables
    );
    # A line of the sayings: the source, the state, then the words.
    saying =
      source: state: more:
      lib.concatStringsSep "\t" (
        [
          source
          state
        ]
        ++ says source state
        ++ more
      );
    # Each source in each state, and the words some add, for real.
    sayings = pkgs.writeText "mycelium-receptors-sayings" (
      lib.concatMapStrings (line: line + "\n") (
        lib.concatMap (source: map (state: saying source state [ ]) states) sources
        ++ [
          (saying "slack" "reading" owned)
          (saying "github" "reading" owned)
          (saying "github" "reading" authored)
          (saying "github" "reading" edged)
          (saying "calls" "quiet" evented)
        ]
        ++ map (address: saying "reviews" "reading" (byAddress address)) addresses
      )
    );
  in
  {
    # The words core's own programs hand mycelium, beyond the node's
    # flags, the link key's, the changes reader's and omni's routes, which
    # the checks above and omni's hold, so far as callers.nix lists them:
    # calls with no row yet (nix-offload's share and its start, pain-points'
    # sessions and send, system's machines and health)
    # aren't asked. Each call callers.nix lists is asked
    # of the locked mycelium for its help, each caller's apart. Help shows
    # what mycelium's parser refuses (a command, a flag or a value of a
    # kind it lacks) and no more: a flag the lock newly requires, what
    # follows `--`, and a value it checks once parsed pass here. So what
    # receptor-say tells, each source in each state with the words slack,
    # repos and call-transcripts add, is also run for real where no node
    # listens, which mycelium keeps in a receptor's file itself. So is a
    # review's item by an address, in the form mycelium's PROTOCOL.md gives
    # a reviews receptor (`--item OWNER/NAME#N@ADDRESS`), which no program
    # in this tree says: those rows are no caller's word. Each call's
    # marks, its text as its file writes it, must still be there, so a call
    # that drops or changes a word fails until its row moves; one that
    # gains a word, or a new call, isn't seen, so callers.nix is read again
    # beside any call to mycelium a change adds. receptor-say's spelling of
    # sources and states is held to sources.nix, which the check of the
    # locked mycelium's own sources holds. Kept in Nix because each call's
    # table and the locked program come from this evaluation.
    mycelium-takes-its-callers-words =
      assert lib.assertMsg (spelled == sources ++ states) (
        "receptor-say spells sources and states as ${lib.concatStringsSep " " spelled}, where "
        + "modules/mycelium/sources.nix names ${lib.concatStringsSep " " sources} and the states "
        + "mycelium takes are ${lib.concatStringsSep " " states}"
      );
      pkgs.runCommandLocal "mycelium-takes-its-callers-words" { } ''
        ${lib.optionalString (unmarked != [ ]) ''
          echo ${lib.escapeShellArg moved}
          exit 1
        ''}
        failed=
        ${asks}
        bash ${./takes-each-receptor-s-say.sh} ${mycelium} ${sayings} || failed=1
        [ -z "$failed" ]
        touch $out
      '';

    # Each call's marks are in the file its row in callers.nix names, asked
    # apart from the locked program. The check above says the same first,
    # but builds mycelium, so it waits for a gate or the net; this one reads
    # the tree's text alone, so `merge-net ready` builds it at what a head
    # lands as (tools/merge-net/at-the-merge.txt), which is where a row and
    # the file it marks meet when two changes moved them apart. On 10
    # December a lock added two rows marking pineapple's calls, a change cut
    # before it rewrote those calls, each passed its own gate, and main's
    # check of its callers' words stopped evaluating at the second merge.
    every-call-to-mycelium-is-where-its-row-says =
      holds "every-call-to-mycelium-is-where-its-row-says" moved
        (unmarked == [ ]);

    # What reads the rows is held on two planted ones: a mark this file
    # holds beside one it lacks, and a file that isn't there. A reading
    # that found every mark, or none, or threw on the file, fails here.
    a-call-s-row-names-what-its-file-lacks =
      let
        absent = "a mark no line of " + "callers.nix holds";
        said = lacking [
          {
            file = ./callers.nix;
            marks = [
              "holds = file: marks: command: words: {"
              absent
            ];
          }
          {
            file = ./no-such-callers.nix;
            marks = [ "anything" ];
          }
        ];
        meant = [
          "modules/mycelium/callers.nix holds no ${absent}"
          "modules/mycelium/no-such-callers.nix is gone"
        ];
      in
      holds "a-call-s-row-names-what-its-file-lacks" (
        "Two planted rows were read as lacking ${builtins.toJSON said}, "
        + "where they lack ${builtins.toJSON meant}."
      ) (said == meant);

    # The script that runs each saying is held too
    # (tests/takes-each-receptor-s-say.sh): on a stand-in mycelium that
    # keeps who put each change up whole it passes, and on one that keeps
    # none, part of an address, or other than was said, it fails naming
    # the item, as it does naming the saying on one that refuses an
    # address's item, keeps another state or another of the three counts
    # than the table's, or keeps no file, a source's second saying
    # among them. A last line that ends in no newline is asked, alone
    # or after another. Each saying's home, state and runtime go under
    # the folder the script was given, empty of what a saying before it
    # left, and none of the script's work is left there once it
    # passed, failed, was asked nothing or was given no table. The
    # stand-in's own marks, which those cases lean on, are held too.
    mycelium-fails-a-saying-kept-wrong =
      pkgs.runCommandLocal "mycelium-fails-a-saying-kept-wrong" { }
        ''
          $BASH ${./tests/takes-each-receptor-s-say.sh} ${./takes-each-receptor-s-say.sh}
          touch $out
        '';
  }
)
