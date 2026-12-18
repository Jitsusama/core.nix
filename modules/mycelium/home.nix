# mycelium carries the harness mesh between a realm's machines, so a session
# on one shows on the others and a message reaches it wherever it runs. Every
# workstation gets the program, which the other end of a link runs over SSH.
# A machine joins a realm by naming it, and then runs the node, which holds
# its sessions, starts the ones other machines ask of it, hears its pis and
# dials each machine it names: a user service on Linux, and on a Mac an agent
# in the login session. A machine sets both in its own repository:
#
#   jitsusama.mycelium.realm = "personal";
#   jitsusama.mycelium.links = [ "other-machine" ];
#
# A link written so is proved by that word alone. One written with the
# name its machine says and the key its SSH host answers with is held to
# both, the key taken from nowhere else (links/held.nix):
#
#   jitsusama.mycelium.links = [
#     {
#       to = "other-machine";
#       named = "other-machine";
#       hostKey = "ssh-ed25519 AAAA...";
#     }
#   ];
#
# A machine SSH can't reach, such as one a provider lent, is dialled through
# that provider's program instead, as `PROGRAM:PLACE`, the program by its store path:
#
#   jitsusama.mycelium.vias = [ "${cistern-link}/bin/cistern-link:sandbox-1" ];
#
# A provider's program can make such machines as well, for a start no
# machine of the realm takes, from the shapes it offers when the node asks:
#
#   jitsusama.mycelium.providers = [ "${cistern-cell}/bin/cistern-cell" ];
#
# A machine may join further realms too, each run by a node of its own,
# with its own state, mesh, steer inboxes, socket and key, where the harness
# keeps a realm that isn't the machine's home one. A pi is in one realm, MYCELIUM_REALM, and PI_HOME_REALM tells it
# which realm keeps the harness's usual folders:
#
#   jitsusama.mycelium.alsoJoins.other.links = [ "third-machine" ];
#
# Its links sign in with the realm's own key, served by tpm-signing as
# other-link, which no session's agent reaches.
#
# Nothing crosses between realms but along a flow, a one-way road for text
# a session names for the other realm, never opening its reverse:
#
#   jitsusama.mycelium.flows = [ { from = "personal"; to = "work"; } ];
#
# Both realms' nodes keep it, the sending one handing text across only
# under it and the receiving one taking text only under it, so a fault at
# one end can't open the other way.
#
# Each link is an SSH destination the machine can already reach without a
# prompt, its host key pinned. On Linux the node signs in with the agents'
# key from the TPM (../tpm-signing), which asks nothing, so the far machine
# authorizes that key: Joel's own asks for its PIN, and the node dialling at
# login would hold every agent's signature up until he answered. On a Mac it
# signs in with the agents' key from the Secure Enclave
# (../secure-enclave-signing), by the options that module gives for it, so
# the far machine authorizes that key too, and the login session's agent,
# which may ask for an approval, is never asked.
#
# A machine also declares what its node can't measure of it, for work to be
# placed by: the networks work there always reaches, a probe for each it
# reaches only some of the time (a laptop's home), what a held session
# outlives, whether work costs money, and what it refuses. Only this
# configuration says it, as a file every end of a link on the machine reads:
#
#   jitsusama.mycelium.declares = {
#     reach = [ "internet" ];
#     probes.home = "router.lan:53";
#     probes.office = [ "/run/current-system/sw/bin/test" "-e" "/run/office" ];
#     taints = [ { key = "person-works"; effect = "prefer_not"; why = "..."; } ];
#   };
#
# With it goes the command an agent session starts with in each realm, which
# pi's module sets where pi is installed (jitsusama.mycelium.agents).
#
# Each node also serves the harness's files of its realm to whoever asks it,
# as the launcher does, and hears each change: its quests and the sessions
# to restore, and on the home realm's the machine's waiting, verdicts and
# queue.
#
# Long because a realm's options, the words its node is started with and
# the assertions that refuse a wrong one change together: each option is
# read in the words and checked in the assertions, so splitting them would
# part what one change touches.
{
  mycelium,
  # When core's own commit was made, in seconds since 1970 began, or
  # null where nothing says: the bound on a kit's date (`kitMade`).
  coreMade ? null,
}:
{
  config,
  options,
  lib,
  pkgs,
  osConfig ? { },
  ...
}:
let
  cfg = config.jitsusama.mycelium;
  inherit (config.jitsusama.signing) signer;
  package = mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  # What this machine's nodes start as and are judged by: the mycelium
  # the machine names for them (`nodeFrom`), or the one everything that
  # asks a node here is built from.
  nodeFrom = if cfg.nodeFrom == null then mycelium else cfg.nodeFrom;
  nodePackage = nodeFrom.packages.${pkgs.stdenv.hostPlatform.system}.default;
  # The swarm's teams completed by the names a person types, which only the
  # node knows (completion.zsh).
  completion = pkgs.runCommandLocal "mycelium-zsh-completion" { } ''
    install -D -m 444 ${./completion.zsh} $out/share/zsh/site-functions/_mycelium
  '';
  inherit (pkgs.stdenv.hostPlatform) isDarwin isLinux;
  linking = cfg.links != [ ] || cfg.vias != [ ] || cfg.providers != [ ];
  serving = cfg.realm != null;
  # Whether `made` is a date: seconds since 1970 from 2020 on. A tree
  # with edits says 0 or 1, and a build named at such a count says no
  # revision.
  counts = made: builtins.isInt made && made >= 1577836800;
  agentsKey = config.systemd.user.sockets ? agent-signing;
  callIsOnPackage = pkgs.callPackage ../calls/package.nix { };
  # The probe names a-call-is-on where the system links the account's
  # packages, not by its store path: a change to its crate's sources, a test
  # in a crate it builds on included, would otherwise move the declared file
  # and restart the node, though the node runs nothing new. Only root writes
  # that link, as under ~/.nix-profile the account could repoint it, and the
  # switch that moves it moves the program at once. Share pacing names it the
  # same way, in settings the account keeps, which pace.nix argues for.
  callIsOn = "/etc/profiles/per-user/${config.home.username}/bin/${callIsOnPackage.meta.mainProgram}";
  fenceRunPackage = pkgs.callPackage ../pi/fence-run/package.nix { };
  # A Mac names pi-fence by that same link. pi-fence is the harness as
  # this repository holds it, so its store path moves with every change
  # under the harness's lib, and a Mac's launch agent starts its node
  # again whenever the declared file it is told moves: named by its store
  # path, each such change would end every session on a Mac at the switch
  # that brought it. By the link the declared file stays as it was, and the
  # fence a run is laid by moves at the switch, under a node that goes on
  # running. The node follows the link each time it reads its launcher and
  # takes it only where it leads into the store. It judges where the link
  # leads, never who may write the way there: that only root writes it is
  # the system's to hold, as it does under /etc/profiles, and the node
  # holds none of it. Linux keeps the store path: no switch starts a node
  # again there, so its fence moves with its node, at the node's next
  # start, and a home with no such link still fences its runs. A Mac's
  # home with no system to link its packages is refused below, as it would
  # run nothing fenced. A node a Mac names for itself (`nodeFrom`) must be
  # a build that follows such a link, as the one core holds does; no check
  # here builds an older one to tell what it would do with the name.
  fenceRun =
    if isDarwin then
      "/etc/profiles/per-user/${config.home.username}/bin/${fenceRunPackage.meta.mainProgram}"
    else
      lib.getExe fenceRunPackage;
  # What the machine declares, saying the acts given it.
  declaring =
    acts:
    import ./declaration.nix {
      inherit lib callIsOn acts;
      # What the nodes start as, and what the link keys run: the build the
      # system names for them (`linkEndFrom`) where one holds this home and
      # names one, else core's own, which the account's path names first.
      builds = [
        nodeFrom
        (
          let
            named = osConfig.jitsusama.mycelium.linkEndFrom or null;
          in
          if named == null then mycelium else named
        )
      ];
    } cfg;
  # With the system's acts, where this home is a machine's and is the
  # account the machine lets do them: another account's node would be
  # told of acts it is refused, and an account set up apart from any
  # system has no root to ask.
  declaration = declaring (
    lib.optionalAttrs ((osConfig.jitsusama.mycelium.account or null) == config.home.username) (
      osConfig.jitsusama.mycelium.actsDeclared or { }
    )
  );
  # A realm's node reads the declaration from the store, where only root
  # writes, never from the account's config folder: anything running as
  # the account could repoint that link and widen how agents' commands
  # run. The home realm's node alone reads the acts in it. A further
  # realm's reads the same words with no act among them, so it answers
  # an act's name as one the machine doesn't declare: told the acts, it
  # would run one for a session of a realm whose text may not cross into
  # the home one, and answer it what the act read there.
  declaredArgs =
    realm:
    lib.optionals (cfg.declares != null) [
      "--declared"
      "${pkgs.writeText "mycelium-declared.json" (
        if realm == cfg.realm then declaration else declaring { }
      )}"
    ];
  # The tools every machine of every realm has, whatever its own
  # configuration adds: what a session or run another machine starts here
  # reaches for. ssh stays the system's, which a Mac's keychain and enclave
  # options need. git, git-lfs and gh stay the account's own, since the kit
  # goes first and an account may wrap them, as one whose repositories
  # need their own git or gh does; a realm that wants them adds them.
  # curl speaks WebSockets, since a Mac's websocat reaches TLS only through
  # Secure Transport, which stops at 1.2, and a front taking 1.3 alone needs
  # a wss:// client over OpenSSL there. Going first changes nothing else:
  # the account's curl is core's own, the same build without WebSockets,
  # trusting the same certificates.
  shared = [
    package
    (pkgs.curl.override { websocketSupport = true; })
    pkgs.fd
    pkgs.jq
    pkgs.ripgrep
    pkgs.websocat
  ];
  # Each realm's kit as one folder, and the words that give a node its
  # own (kits/given.nix). The home realm's is named last, so no further realm
  # of its name, which is refused below, stands in for it.
  kits = import ./kits/given.nix {
    inherit
      config
      lib
      pkgs
      osConfig
      ;
    made = kitMade;
    tools = lib.mapAttrs (_: joined: joined.kit) cfg.alsoJoins // {
      ${cfg.realm} = cfg.kit;
    };
  };
  # When the sources the kit's programs are built from were made, in
  # seconds since 1970 began, which the node reads from the file `made`
  # at the kit's root and says in its machine's record, so work that
  # weighs kits is placed where the newest stands: the later of what
  # the machine says of its own (`kitSourcesMade`) and the date of the
  # mycelium it names for its nodes (`nodeFrom`), held to core's own
  # where a node is named ahead of core. The kit's command is built
  # from the mycelium core holds, which says no date of its own, so
  # the node's stands for it: that share of a kit's date may be
  # earlier than its command's sources and is never later, and what
  # the machine says of its own inputs is the machine's word, held
  # to nothing here. The node's date moves only
  # when a node is named, which starts the node again anyway. Core's
  # own commit alone is never said: it moves at every pin of core,
  # whatever the commit touched, and written into the kit it moves
  # the kit's path, a word of each node given its kit by the folder,
  # so such a Mac's node would start again at every switch that moved
  # core; a machine whose node is named ahead of core pays that at
  # each pin until core passes the node. Never a build's clock. A count from before 2020 began is no
  # date, as a tree with edits says 0 or 1, and is left out; where
  # none counts no file is laid and the node says none.
  kitMade =
    let
      named = if cfg.nodeFrom == null then null else cfg.nodeFrom.lastModified or null;
      nodeMade = if counts named && counts coreMade then lib.min named coreMade else null;
      dated = lib.filter counts [
        nodeMade
        cfg.kitSourcesMade
      ];
    in
    if dated == [ ] then null else lib.foldl' lib.max 0 dated;
  # What the home realm's node lends the worker machines it made, from the
  # store as the declaration is, so the lend is the one the machine's
  # configuration says, not a file in the account's config folder that a
  # command run as the account could change in passing. It guards the lend
  # from the machines lent to, not from the account itself: a command run as
  # the account unfenced could as well give the node words of its own, or
  # bind the relay's socket in the runtime folder, and it already reaches
  # every key that account holds, so the lend opens it nothing new. A key
  # left out is left out of the file, as mycelium reads a budget whose
  # upstream adds its own. Only Linux lends: model-relay, the upstream a lend
  # is built for, is Linux's alone. And on a Mac the node's runtime folder,
  # onto which the lender joins the upstream, is the account's cache folder,
  # DARWIN_USER_CACHE_DIR: nothing yet shows that a fenced agent there can't
  # bind a socket at the upstream and be handed the key.
  #
  #
  # The node is told the store file itself, not a link to it in the
  # account's folders: mycelium reads a lend only where root alone could
  # have written every folder and link on its way, and the account's home
  # is the account's. So a switch that changes the lend takes hold at the
  # node's next start, as its build does (units.nix).
  lendWritten = pkgs.writeText "mycelium-lend.json" (
    builtins.toJSON {
      vms = map (lib.filterAttrs (_: value: value != null)) cfg.lend.vms;
      # A price's unset cache fields are left out too, as serde reads
      # each Option the file leaves out as none.
      budgets = lib.mapAttrs (
        _: budget:
        lib.filterAttrs (_: value: value != null) (
          budget
          // lib.optionalAttrs (budget.prices != null) {
            prices = lib.mapAttrs (_: lib.filterAttrs (_: value: value != null)) budget.prices;
          }
        )
      ) cfg.lend.budgets;
    }
  );
  lendArgs =
    lib.optionals (isLinux && cfg.lend != null) [
      "--lend"
      "${lendWritten}"
      # A stop waits this long for the calls in flight, and ends sooner once
      # none is. The default minute cut 174 of 201 at a restart on
      # 2026-11-29, each charged and asked again, since an opus call runs
      # past 150 s. No switch stops the node (units.nix), which sizes the
      # stop timeout past this.
      "--lends-drain-within"
      "240"
    ]
    # The tokens fed beside the lend go in a store file of their own, as
    # the lend does: the node runs each command it names, so it takes the
    # file only where root alone could have written it.
    ++ lib.optionals (isLinux && cfg.lend != null && cfg.lend.feeds != { }) [
      "--feeds"
      "${feedsWritten}"
    ];
  feedsWritten = pkgs.writeText "mycelium-feeds.json" (
    builtins.toJSON (
      lib.mapAttrs (_: lib.filterAttrs (_: value: value != null)) (
        if cfg.lend == null then { } else cfg.lend.feeds
      )
    )
  );
  # The person's table of which receptors' climbs the node says, from the
  # store as the declaration is: the node refuses one any other account
  # could write, and a table naming nothing is no table, so every source is
  # silent.
  # The table names the person's desks too, where the machine names any:
  # the same file, since the node takes the two as one word of his. A
  # desk's `in` is left out where it names no repository, since the node
  # reads one said and empty as a desk out of shape, and refuses the
  # whole table over it. A desk says `starts` only where it starts its
  # cells, which a node from before starts refuses. With no desk the
  # file is as it was, which a node from before desks still takes.
  repoPart = "[A-Za-z0-9._-]*[A-Za-z0-9_-][A-Za-z0-9._-]*";
  # An author a desk may name, as the node takes each: a person's login
  # as GitHub gives one, letters and digits with single dashes between,
  # at most 39 characters; or an address as another host gives one, one
  # `@` with letters, digits, `.`, `-`, `_` and `+` either side, a
  # letter or digit at each end of both, at most 254. A login holds no
  # `@`, so which an author is reads from that alone.
  loginShape = "[A-Za-z0-9]+(-[A-Za-z0-9]+)*";
  addressSide = "[A-Za-z0-9]([A-Za-z0-9._+-]*[A-Za-z0-9])?";
  isAddress = lib.hasInfix "@";
  namesBy = kind: lib.any (desk: lib.any kind desk.by) cfg.desks;
  stimuliTable = {
    say = cfg.stimuli;
  }
  // lib.optionalAttrs (cfg.desks != [ ]) {
    desks = map (
      desk:
      {
        inherit (desk) quest by;
        reason = "review-asked";
      }
      // lib.optionalAttrs (desk."in" != [ ]) { inherit (desk) "in"; }
      // lib.optionalAttrs desk.starts { starts = true; }
    ) cfg.desks;
  };
  stimuliArgs = lib.optionals (cfg.stimuli != [ ]) [
    "--stimuli"
    "${pkgs.writeText "mycelium-stimuli.json" (builtins.toJSON stimuliTable)}"
  ];
  # Which units of outside sources the machine's cells may sense
  # (senses.nix).
  senses = import ./senses.nix {
    inherit config lib pkgs;
    mycelium = nodeFrom;
  };
  # What reads the outside sources those cells sense, and the unit that
  # makes its rounds (readers/default.nix).
  readers = import ./readers {
    inherit
      config
      lib
      pkgs
      package
      realms
      ;
  };
  # The heads of the refs those cells may sense, and the reader that
  # reads them, made as the changes reader's rounds are (readers/refs.nix).
  refs = import ./readers/refs.nix {
    inherit
      config
      lib
      pkgs
      realms
      ;
    inherit (readers) rounds;
    mycelium = nodeFrom;
  };
  # That the person typed a line to a session here, and the reader that
  # reads it from the harness's record for the home realm's cells
  # (readers/typed.nix).
  typed = import ./readers/typed.nix {
    inherit config lib pkgs;
    inherit (readers) roundsIn;
  };
  # How the runs kept for those cells ended, by the name each was laid
  # under, and the reader that reads it from the folder a road lays
  # them in, a round as soon as it moves (readers/runs.nix).
  runs = import ./readers/runs.nix {
    inherit
      config
      lib
      pkgs
      realms
      ;
    inherit (readers) rounds;
    mycelium = nodeFrom;
  };
  # The readers of the sources a module says for itself, each made as
  # the changes reader's rounds are (readers/said.nix).
  saidReaders = import ./readers/said.nix {
    inherit
      config
      lib
      pkgs
      realms
      ;
    inherit (readers) roundsIn host;
    inherit (refs) readsNames;
  };
  # What the account's AI use has cost, in whole dollars, and the reader
  # that reads it from what spend-watch keeps (readers/spend.nix).
  spend = import ./readers/spend.nix {
    inherit config lib pkgs;
    inherit (readers) roundsIn;
  };
  sources = import ./sources.nix;
  name = lib.types.strMatching "[a-z0-9-]+";
  reaches = import ./links/reaches.nix { inherit lib; };
  # What a link over SSH may be written as, and what a node is given for
  # those held to a host key (links/held.nix).
  dials = import ./links/held.nix { inherit lib; };
  lend = import ./lend.nix { inherit lib; };
  further = lib.types.submodule (
    { name, ... }:
    {
      options = {
        links = lib.mkOption {
          type = lib.types.listOf dials.link;
          default = [ ];
          description = "The machines of this realm this machine dials, as `links` names them.";
        };
        inherit (reaches) vias providers;
        kit = lib.mkOption {
          type = lib.types.listOf lib.types.package;
          description = kitDescription;
        };
        signsInWith = lib.mkOption {
          type = lib.types.nullOr (lib.types.strMatching "[a-z0-9-]+");
          # tpm-signing serves each realm's link key so, apart from the
          # agents' key every session's agent reaches.
          default = "${name}-link";
          defaultText = lib.literalExpression ''"<realm>-link"'';
          description = ''
            The socket unit whose agent, at `<name>.sock` in the user's runtime
            folder, holds the key this realm's links sign in with on Linux, or
            null for none, so its links can't sign in. Keep it a key no other
            realm's machines authorize, and out of every session's reach. A
            Mac's node uses its login session's agent.
          '';
        };
      };
      # Every realm's kit holds the shared tools; a machine adds its own.
      config.kit = shared;
    }
  );
  kitDescription = ''
    The tools every session and run this realm's node starts here finds
    first on its path, whatever the login profile sets: the realm's kit,
    which its machine record names, so work needing a tool goes where the
    kit holds it. It holds the tools every machine shares, and a machine's
    own configuration adds to it, such as an account's cloud tools, a
    tool given as `lib.hiPrio` winning over a shared one of the same name;
    empty, the node is given no kit. A node whose system links its
    account's packages, a Mac's as a Linux machine's, is given the kit by
    a link the system lays, which a switch repoints, so a session the node
    holds finds a kit changed since without the node starting again; a run
    it starts, and its machine's record, keep the kit as the node found it
    when it started, which its service roots then. Any other node is given
    the kit's own folder, and holds its sessions to it.
  '';
  # What a machine may say of itself, and the flows between realms
  # (declares.nix).
  inherit (import ./declares.nix { inherit lib isLinux name; })
    declares
    flow
    provesSurfaces
    provesKeys
    ;
  # The flows a realm's node keeps: each realm its text may cross into,
  # and each whose text it takes.
  flowsOf =
    realm:
    lib.concatMap (one: [
      "--flow-to"
      one.to
    ]) (lib.filter (one: one.from == realm) cfg.flows)
    ++ lib.concatMap (one: [
      "--flow-from"
      one.from
    ]) (lib.filter (one: one.to == realm) cfg.flows);
  # The words that run a realm's node, given what keeps it apart.
  nodeIn =
    realm: links: vias: providers: apart:
    [
      (lib.getExe nodePackage)
      "--realm"
      realm
      "node"
    ]
    ++ apart
    ++ declaredArgs realm
    ++ stimuliArgs
    ++ senses.args
    ++ flowsOf realm
    # What holds each dial to its link's host key comes before every
    # other option, since SSH takes the first it is told of each. Linux's
    # unit doubles the `%` of SSH's `%n`, which systemd would otherwise
    # read as its own; a Mac's agent is given its words as written.
    ++ lib.concatMap (option: [
      "--ssh-option"
      option
    ]) (dials.holds (linkKeys realm) (if isLinux then "%%n" else "%n") links)
    ++ lib.optionals (isDarwin && signer != null) (
      lib.concatMap (option: [
        "--ssh-option"
        option
      ]) signer.agentSshOptions
    )
    ++ lib.concatMap (machine: [
      "--ssh"
      machine
    ]) (dials.bareOf links)
    # The links held to a host key go in a file the node reads again as
    # it does the vias', each line with the name of the machine it
    # reaches, so the node holds the far end to that name before it says
    # one. A realm's first such link adds the words, so it takes hold at
    # the node's next start.
    ++ lib.optionals (dials.heldOf links != [ ]) [
      "--ssh-file"
      (linksFile realm)
    ]
    # The vias go in a file the node reads again every 30 seconds, so a
    # switch that adds one changes only the file and the node dials it
    # without starting again. A realm's first via still adds the words,
    # so it takes hold at the node's next start.
    ++ lib.optionals (vias != [ ]) [
      "--vias-file"
      (viasFile realm)
    ]
    ++ lib.concatMap (program: [
      "--provider"
      program
    ]) providers
    # Every realm's node reads its cells' waits from the one folder the
    # home realm's node serves, so the two can't drift apart.
    ++ [
      "--waiting"
      (servesIn cfg.realm).waiting.folder
      "--serves"
      (servesFile realm)
    ]
    ++ lib.optionals (cfg.healthSocket != null) [
      "--health-socket"
      cfg.healthSocket
    ]
    # Every realm's node paces what it shares (pace.nix).
    ++ pace.args
    # Every realm's node says whether the person is at the machine, from
    # the file that holds the word (here.nix): the word is of the
    # machine.
    ++ here.args;
  # The harness's files a realm's node serves, and on the home realm's the
  # machine's own, the balance's latest reading and the vita's latest
  # count (serves.nix).
  servesIn = import ./serves.nix { inherit config cfg lib; };
  servesFile = realm: "${config.xdg.configHome}/mycelium/serves-${realm}.json";
  # Where a realm's node reads the machines it reaches through a provider's
  # program, one `PROGRAM:PLACE` a line. home-manager links it into the
  # store, where root owns it. mycelium takes a file root or the node's
  # own account owns, and none its group or anyone may write: unlike the
  # lend and the declaration, it widens nothing, since each line runs a
  # program as the account, which whatever can write the account's
  # config folder can already do through its own user units.
  viasFile = realm: "${config.xdg.configHome}/mycelium/vias-${realm}";
  viasOf = {
    ${cfg.realm} = cfg.vias;
  }
  // lib.mapAttrs (_: joined: joined.vias) cfg.alsoJoins;
  # Where a realm's node reads the links held to a host key, and the
  # folder of their key files, one named for each host dialled
  # (links/held.nix). home-manager links each into the store, as it does
  # the vias' file, and they widen nothing the account's own
  # configuration couldn't.
  linksFile = realm: "${config.xdg.configHome}/mycelium/links-${realm}";
  linkKeys = realm: "${config.xdg.configHome}/mycelium/link-keys-${realm}";
  linksOf = {
    ${cfg.realm} = cfg.links;
  }
  // lib.mapAttrs (_: joined: joined.links) cfg.alsoJoins;
  realms = lib.optional serving cfg.realm ++ lib.attrNames cfg.alsoJoins;
  builders = import ./builders.nix;
  # What the home realm's node may do to ease the machine (eases.nix).
  eases = import ./eases.nix {
    inherit config lib;
    mycelium = nodeFrom;
  };
  # What the home realm's node runs to answer a search of what this
  # machine's sessions wrote (node-readers/recalls.nix).
  recalls = import ./node-readers/recalls.nix {
    inherit config lib;
    mycelium = nodeFrom;
  };
  # What the home realm's node runs to say the entries of a session's
  # log on this machine (node-readers/entries.nix).
  entries = import ./node-readers/entries.nix {
    inherit config lib;
    mycelium = nodeFrom;
  };
  # What the home realm's node runs for a secret a session on another
  # machine asks of this one (secret-asks.nix).
  secretAsks = import ./secret-asks.nix { inherit config lib; };
  # Where the machine's nodes read whether the person is at it (here.nix).
  here = import ./here.nix {
    inherit config lib;
    mycelium = nodeFrom;
  };
  # The file the home realm's node reads taints from
  # (placement/taints.nix).
  taints = import ./placement/taints.nix {
    inherit config lib;
    mycelium = nodeFrom;
  };
  # The hyphae the account's configuration names by their ids, listed
  # for a rename to read (harness/hyphae-named.nix).
  hyphaeNamed = import ./harness/hyphae-named.nix { inherit config lib realms; };
  # Where the machine says its sessions' harness keeps its work
  # (harness/state.nix).
  harnessState = import ./harness/state.nix {
    inherit config lib;
    mycelium = nodeFrom;
  };
  # The networks the home realm's node guards (placement/guards.nix).
  guards = import ./placement/guards.nix {
    inherit config lib;
    mycelium = nodeFrom;
  };
  # Whom the machine tells each hour what paid machines carried (tells/tells.nix).
  tells = import ./tells/tells.nix {
    inherit
      config
      lib
      pkgs
      package
      ;
  };
  agentsSocket = import ./agents-socket.nix { inherit config lib isLinux; };
  gates = import ./gates.nix { inherit config lib isLinux; };
  pace = import ./pace.nix {
    inherit
      config
      options
      lib
      osConfig
      isLinux
      callIsOn
      ;
  };
  # The home realm's node alone eases the machine, since a further realm's
  # sessions aren't its to move, alone lends, since the machines it
  # lends to are the ones it made, and alone is given a reader of what
  # sessions wrote, since that reads the home realm's logs. It alone is
  # told the taints file a machine names, since the file names machines
  # as they say hello in one realm.
  node =
    nodeIn cfg.realm cfg.links cfg.vias cfg.providers [ ]
    ++ eases.args
    ++ lendArgs
    ++ agentsSocket.args
    ++ gates.args
    ++ recalls.args
    ++ entries.args
    ++ secretAsks.args
    ++ taints.args
    ++ guards.args
    ++ lib.optionals isLinux builders
    ++ ownAgent cfg.signsInWith
    ++ kits.args cfg.realm;
  # Where the harness and mycelium keep a realm that isn't the home one.
  apartIn = realm: [
    "--state"
    "${config.xdg.stateHome}/mycelium/${realm}"
    "--mesh"
    "${config.xdg.stateHome}/pi/agentic-harness.pi/realms/${realm}/mesh-workflow"
    "--steer"
    "${config.xdg.stateHome}/pi/agentic-harness.pi/realms/${realm}/steer"
  ];
  furtherNodes = lib.mapAttrs (
    realm: joined:
    nodeIn realm joined.links joined.vias joined.providers (apartIn realm)
    ++ ownAgent joined.signsInWith
    ++ kits.args realm
  ) cfg.alsoJoins;
  # A Linux node's ssh asks the agent at SSH_AUTH_SOCK, its realm's key,
  # rather than one the account's SSH config names for the machine: that
  # config's IdentityAgent wins over SSH_AUTH_SOCK, so on 2026-11-20 the
  # node asked Joel's own agent, whose gate refuses agents' work, and the
  # work realm lost its Mac. IdentitiesOnly=no lets it offer what that
  # agent holds rather than only the config's IdentityFile. ForwardAgent=no
  # keeps that key, which asks nothing, from being lent to the machine it
  # dials, whatever the config says for it, and AddKeysToAgent=no keeps a
  # key file the config names from being added to the agent agents reach.
  # A node with no key, and a Mac's, which is given its own options, is
  # given none of them.
  ownAgent =
    key:
    lib.optionals (isLinux && key != null) (
      lib.concatMap
        (option: [
          "--ssh-option"
          option
        ])
        [
          "IdentityAgent=SSH_AUTH_SOCK"
          "AddKeysToAgent=no"
          "IdentitiesOnly=no"
          "ForwardAgent=no"
        ]
    );
  units = import ./units.nix {
    inherit
      config
      lib
      pkgs
      servesIn
      kits
      ;
  };
  inherit (units) linuxNode macNode;
  describe = realm: "Carries the harness mesh between the machines of the ${realm} realm";
  # Each machine reads, each minute, how evenly the home realm's machines
  # carry its work, and keeps each reading a file a day in mycelium's state,
  # so placement can be judged and its weights tuned from what it did. Each
  # node holds the whole realm's facts, so every machine keeps the same
  # record and none is central. Its stdout repeats what it keeps, so it goes
  # nowhere; what it can't read, it says on stderr.
  balance = [
    (lib.getExe package)
    "--realm"
    cfg.realm
    "balance"
    "--follow"
  ];
  # Each machine counts, each minute, the home realm's health from its
  # node's own records (cells and how they stand, ends, questions, talk,
  # receptors, what waits on the person) and keeps the latest count where
  # its node serves it and each a line of its day beside it. A surface
  # then reads one small record at any number of cells, and the day's
  # lines say whether it was read each minute and how long it took, with
  # no cell keeping that count (`mycelium vita --day`).
  vita = [
    (lib.getExe package)
    "--realm"
    cfg.realm
    "vita"
    "--follow"
  ];
in
{
  # A machine still naming the pack loop's option, which went with the
  # loop, is told why nothing reads it now.
  imports = [
    ../mycelium-repositories/home.nix
    ../signing/home.nix
    # The hour's runs that keep what they told in the nodes' state
    # folder are named to its move, as its other writers are.
    (import ./state-subvolume {
      hourly = [
        tells.unneeded.unit
        tells.unlisted.unit
      ];
    })
    (lib.mkRemovedOptionModule
      [
        "jitsusama"
        "mycelium"
        "packs"
      ]
      "mycelium runs no pack loop now: the loop that acted on the balance's pack verdict went with the verb it called."
    )
  ];

  options.jitsusama.mycelium = {
    realm = lib.mkOption {
      type = lib.types.nullOr name;
      default = null;
      example = "personal";
      description = ''
        The realm this machine belongs to, the set of machines whose nodes
        link with nothing crossing between realms, or null for a machine in
        none. A machine keeps the realm it first joined, so changing it later
        is refused until mycelium's state is cleared. This is its home realm,
        whose sessions keep the harness's usual folders.
      '';
    };
    signsInWith = lib.mkOption {
      type = lib.types.nullOr name;
      default = if agentsKey then "agent-signing" else null;
      defaultText = lib.literalExpression ''"agent-signing", where the agents' key is served, else null'';
      example = "work-link";
      description = ''
        The socket unit whose agent, at `<name>.sock` in the user's runtime
        folder, holds the key the home realm's links sign in with on Linux,
        or null for none. The agents' key by default; a key of the realm's
        own (link-keys) lets the machines it links to pin it, which they
        can't do to a key sessions use too. A Mac's node uses its login
        session's agent.
      '';
    };
    alsoJoins = lib.mkOption {
      type = lib.types.attrsOf further;
      default = { };
      example = {
        other.links = [ "third-machine" ];
      };
      description = ''
        Further realms this machine belongs to, by name, each run by a node
        of its own, with its own state, mesh, steer inboxes, socket and key,
        so no session or message crosses between realms. What the machine
        declares of itself is the same in each, but for its acts
        (`jitsusama.mycelium.acts`), which the home realm's node alone is
        told: a further realm's node answers an act's name as one the
        machine doesn't declare.
      '';
    };
    links = lib.mkOption {
      type = lib.types.listOf dials.link;
      default = [ ];
      example = lib.literalExpression ''
        [
          {
            to = "other-machine";
            named = "other-machine";
            hostKey = "ssh-ed25519 AAAA...";
          }
        ]
      '';
      description = ''
        The machines of the realm this machine dials and keeps linked. Two
        machines link once, so only one of each pair names the other. With
        none, the machine's node answers links and dials nothing.

        Each is an SSH destination alone, or a set of `to`, that
        destination, `named`, the name the machine's node says, and
        `hostKey`, the public key its SSH host answers with. A destination
        alone is proved by its name and no key, as far as the account's and
        the system's SSH configuration hold it to one. A set is dialled
        held to its key, taken from nowhere but here, and to its name: its
        lines go in a file the node reads again every 30 seconds, so a
        switch that adds one links it without the node starting again,
        while a realm's first takes hold when its node next starts. A realm
        names its links one way or the other, never both, since what holds
        one dial to its key holds every dial of the realm's node. A key
        that is wrong, or that the machine has changed, is a refused
        login, which the node dials no more until its record is removed.
      '';
    };
    inherit (reaches) vias providers;
    flows = lib.mkOption {
      type = lib.types.listOf flow;
      default = [ ];
      example = [
        {
          from = "personal";
          to = "work";
        }
      ];
      description = ''
        The one-way roads between realms this machine's nodes keep, each
        letting text a session names for `to` cross from `from`, and never
        the reverse. Only a fyi, finding or question to peers by address
        crosses, and only on a machine joining both realms, between their
        two nodes; a machine joining `from` alone keeps what is sent for a
        link to carry to one. Realms are apart wherever no flow is named.
      '';
    };
    stimuli = lib.mkOption {
      type = lib.types.listOf (lib.types.enum sources);
      default = [ ];
      example = [ "github" ];
      description = ''
        The sources whose receptors say on their outside network when more
        is asked of the person, as counts alone, in every realm this
        machine joins. A source left out stays silent, and so does every
        source when none is named. mycelium's PROTOCOL.md says what a
        signal holds.
      '';
    };
    desks = lib.mkOption {
      type = lib.types.listOf (
        lib.types.submodule {
          options = {
            quest = lib.mkOption {
              type = lib.types.strMatching "[A-Za-z0-9_-]{1,64}";
              example = "QEST-20260101-ABC123";
              description = "The hypha whose live cells on this machine are fed.";
            };
            by = lib.mkOption {
              # A login or an address, which is all the node takes.
              type = lib.types.nonEmptyListOf (
                lib.types.addCheck (lib.types.strMatching "${loginShape}|${addressSide}@${addressSide}") (
                  author: builtins.stringLength author <= (if isAddress author then 254 else 39)
                )
              );
              example = [
                "osprey-dev"
                "heron@harbour.example"
              ];
              description = ''
                The authors whose changes go to this desk, each matched
                whole, ASCII case aside: a GitHub login for a change
                GitHub's receptor reads, or the address another host
                gives its author for one the reviews receptor reads.
                Naming an author sets which reviews the node feeds the
                desk's cells, and proves nothing of who wrote a change:
                the node knows a change's author only by its receptor's
                word, and whoever may write that receptor's file can
                say any author. Nothing here makes a cell check that
                word. So give a desk only to a cell that, before it
                acts on a fed review, reads who wrote the change and
                that the review is asked from where the change is kept:
                GitHub for a login, and for an address the host the
                reviews receptor reads.
              '';
            };
            "in" = lib.mkOption {
              # An owner and a name as the node takes each: GitHub's
              # letters, not dots alone, at most 100 characters.
              type = lib.types.listOf (
                lib.types.addCheck (lib.types.strMatching "${repoPart}/${repoPart}") (
                  repo: lib.all (part: builtins.stringLength part <= 100) (lib.splitString "/" repo)
                )
              );
              default = [ ];
              example = [ "jsama/tern" ];
              description = ''
                The repositories, as owner/name, the desk takes those
                authors' changes in, or none for every repository the
                machine's receptors read.
              '';
            };
            starts = lib.mkOption {
              type = lib.types.bool;
              default = false;
              description = ''
                Whether the node starts a cell for the desk where it
                holds changes and none of its hypha's cells runs, one
                ask in ten minutes at the most. A node from before
                starts refuses a table naming it and says nothing at
                all, so set it only once every node of this machine
                runs a mycelium that takes it.
              '';
            };
          };
        }
      );
      default = [ ];
      description = ''
        The person's desks: hyphae fed the reviews asked of the person on
        changes no hypha here claims, each on those a receptor says are
        by an author it names and on no other. A receptor's word of an
        author proves none, as `by` says. The desks are the person's
        word alone, in the same store file as `stimuli`, so a desk is
        fed only while the source that says its authors is among those:
        GitHub for a login, reviews for an address. A node from before desks refuses a table naming one and
        says nothing at all, and so does one from before addresses with
        a desk naming an address, so name either only once every node of
        this machine runs a mycelium that takes it. mycelium's
        PROTOCOL.md says how a desk is fed.
      '';
    };
    declares = lib.mkOption {
      type = lib.types.nullOr declares;
      default = null;
      description = ''
        What this machine says of itself that its node can't measure, for
        work to be placed by, or null to declare nothing, which mycelium
        reads as unknown.
      '';
    };
    kit = lib.mkOption {
      type = lib.types.listOf lib.types.package;
      description = kitDescription;
    };
    kitSourcesMade = lib.mkOption {
      type = lib.types.nullOr (lib.types.ints.between 0 99999999999);
      default = null;
      example = 1796947200;
      description = ''
        When the sources this machine's own part of each kit is built
        from were made, in seconds since 1970 began: the newest
        `lastModified` its repository's lock says of the inputs its
        nixpkgs and the tools it adds to a kit are built from. Its pin
        of core counts among them on a machine whose switch starts no
        node, since the kit's command is built from core. Not the
        repository's own date, since a change of it that moves no
        program of a kit should rank no kit over another, and never a
        build's clock. Each kit says the later of this and the date of
        the mycelium the machine names for its nodes (`nodeFrom`), or
        core's own where that is the earlier, in the file `made` at its
        root, which the node reads and says in its machine's record,
        so work that weighs kits goes where the newest stands. The
        node's share of a kit's date may so be earlier than the
        sources its command is built from, and is never later; this
        option's share is the machine's own word, held to nothing
        here. Null,
        the default, leaves the node's date alone. A count from
        before 2020 began is taken as no date, as an input with edits
        says 0 or 1, and where neither counts the kit says none. A
        count of a hundred billion or more is refused: no seconds of
        this age count so many, and one in milliseconds would rank
        its kit over every other. A
        later date moves each kit's path: a node given its kit by a link
        says it at its next start, and one given the folder, of whose
        words it is one, takes it at its next start on Linux and is
        started again by the switch on a Mac.
      '';
    };
    nodeFrom = lib.mkOption {
      type = lib.types.nullOr lib.types.raw;
      default = null;
      example = lib.literalExpression "inputs.core-for-nodes.lib.myceliumNamed";
      description = ''
        The mycelium this machine's nodes start as, a source with its
        builds as a flake's input is, or null for the one core holds
        and builds everything else here from, which says no commit
        and so is never taken. A core pinned for the nodes alone
        gives its own as the build of that commit
        (`lib.myceliumNamed`). Where it is set, a node's own build
        and what the switch reads of a node's source come from it: the
        guards a node carries by, the mark of the person's being here,
        its taints' file, the networks it guards and its two readers,
        each told only where that source names its flag; and whether
        it reads the words a source says stay (`stays`), which a
        machine saying one is refused without. Every other word a node is told is the
        one core's module writes, held to the mycelium core holds alone, so a
        build from before such a word ends as it starts: name a build
        that knows them. The command, each program that asks a node and the
        kit stay core's, as the end of a link does where the system names
        none (`linkEndFrom`); the kit's date is this source's
        (`kitSourcesMade`). A machine that takes builds (`takeKey`) must
        name one here that says its commit. So a machine can hold its nodes
        at a build it has named while what asks them moves with core. A
        named node is told no reader by default, as pi's module would tell
        it one: the machine says `recallsWith` and `entriesWith` itself. A
        Linux node takes it at its next start, since no switch restarts it,
        and one a take pointed at a build starts as that build whichever
        this is, for as long as it is given a key (`takeKey`).
      '';
    };
    takeKey = lib.mkOption {
      # A name and base64, as nix writes a key, so nothing in it is a
      # word systemd's ExecStart would rewrite, as % and $ are.
      type = lib.types.nullOr (lib.types.strMatching "[A-Za-z0-9._-]+:[A-Za-z0-9+/=]+");
      default = null;
      example = "cache-1:AAAAC3NzaC1lZDI1NTE5AAAAIExampleKeyOnly=";
      description = ''
        The one key a take of mycelium must be signed by, as nix writes a
        key it trusts (NAME:KEY), or null for none, so every take of
        mycelium is refused before nix runs. A Linux node given a key
        starts as the build its own link names, and one given none
        starts as its unit's own build whatever its link names; it is
        given the key at its next start, since no switch restarts it.
        To go back from a take, set this to null, switch and start the
        node again: it starts as its own build while it is given no
        key. Its link stays, and a start given a key again goes by it,
        so to stay back remove first the files its journal then names
        in the node's state folder, the roots of the taken build and
        the one before it last, as the script's help says. A Mac's node
        reads none of this yet, so it is left unset there. A node
        judges each take by the revision its own build says and lets a
        taken build go for a newer own one, and the build core holds
        says none, so where a node is given a key it is refused unless
        `nodeFrom` names a build that says its commit and its date.
      '';
    };
    takeKeysAlso = lib.mkOption {
      type = lib.types.listOf (lib.types.strMatching "[A-Za-z0-9._-]+:[A-Za-z0-9+/=]+");
      default = [ ];
      example = [ "cache-2:AAAAC3NzaC1lZDI1NTE5AAAAIExampleKeyOnly=" ];
      description = ''
        The keys beside takeKey a take of mycelium may be signed by,
        each as nix writes a key it trusts: a build any one of them
        signed is taken, so whoever holds any one decides what the node
        runs as. They are for crossing from one signing key to another:
        name the key the nodes take by now as takeKey and the one they
        cross to here, and once every node runs a build the new key
        signed, make that one takeKey and leave this empty. A build of
        mycelium from before a node could hold more keys than one reads
        takeKey alone, so until a node has taken a build that reads
        these it takes by takeKey as before. A node is given its keys
        as it starts, so a key named or taken away here counts on each
        node only from its next start: a key taken away is trusted by a
        node still running until then. They stand only beside
        takeKey: a node with no takeKey takes no build, so naming keys
        here with takeKey unset is refused.
      '';
    };
    # The word is a term mycelium's lead set for a desktop's nodes, so
    # neither this default nor a desktop's own setting takes it off
    # without a line of his (KP0L6A, 2026-12-11 [8f0ad883]).
    bootBeginsNone = lib.mkOption {
      type = lib.types.bool;
      # Whether the account declares what brings its person's sessions
      # back after a boot itself, each through the node: on Linux the
      # desktop's shell (modules/quickshell's Sessions.qml), a systemd
      # unit; on a Mac the login's sessions-come-back agent
      # (modules/sessions-come-back), which the workstation role loads
      # for an account in a realm and which brings back its pi
      # sessions. The shell is read by its unit's name and the agent
      # by whether it is enabled, so a Mac that drops the agent or
      # turns it off stops the word with it; a Mac's node that begins
      # sessions again after a boot would otherwise begin each beside
      # that agent (KP0L6A, 2026-12-11 [767abc3e]).
      default =
        (isLinux && config.systemd.user.services ? quickshell)
        || (isDarwin && (config.launchd.agents.sessions-come-back.enable or false));
      defaultText = lib.literalExpression "whether the account declares what brings sessions back";
      example = false;
      description = ''
        Whether each of this machine's nodes, the home realm's and each
        further realm's, begins no session again after a boot. A node
        that knows the word begins again the sessions the boot before
        it ended, each held with no window; the desktop's shell brings
        its person's sessions back too, and mycelium's own help for the
        word says that shell can't yet give a window to one the node
        began. So a machine whose account declares that shell's unit
        tells its nodes to begin none: each session the boot ended is
        kept and told as ever, and the shell, or a hand, begins it. A
        Mac whose account runs the sessions-come-back agent is told
        the same, since that agent starts again each pi session it
        kept from before a boot; a session that isn't pi's is begun
        again by neither there, as on a Mac before the word. By
        default set on those two and unset elsewhere,
        so a machine nobody sits at, such as a room, has its node bring
        its sessions back; a machine that declares the shell's unit and
        runs no shell sets it false.
        The word is said in each node's environment, as
        `MYCELIUM_BOOT_BEGINS_NONE`, rather than as a flag: a build from
        before the flag reads past it, where a flag would end that build
        as it starts, so a node its link starts as an older build is
        told safely. Such a build leaves the word in the environment of
        what it starts, where a newer one takes it out. On Linux, where
        no switch restarts a node, it takes hold at each node's next
        start; on a Mac the switch that sets or unsets it restarts each
        node. It comes off once the shell's press reaches a session the
        node began, and until then no machine that runs the shell
        unsets it; it comes off a Mac only together with that agent.
      '';
    };
    lend = lib.mkOption {
      type = lib.types.nullOr lend;
      default = null;
      example = lib.literalExpression ''
        {
          vms = [
            { prefix = "agents-"; budget = "models"; requests_a_day = 500; usd_a_day = 25; }
          ];
          budgets.models = {
            upstream = "model-relay/agents.sock";
            host = "models.example";
            paths = [ "/v1/messages" ];
            auth_header = "authorization";
            key = [ "''${models-key}/bin/models-key" ];
            prices.a-model = { input = 3; output = 15; most_output = 64000; };
            spend_watch = "models";
          };
        }
      '';
      description = ''
        What the home realm's node lends the worker machines it made, or
        null to lend nothing, so each one's lend is refused; only Linux
        lends. Its names are those of the file mycelium reads, a store file
        it reads at every request; mycelium's PROTOCOL.md says what each
        means. Lending a machine model calls through a budget hands it no
        key: the node adds the key to each request it carries upstream. A
        vm's hands is the one exception: the budget it names goes to the
        machine, key and all. The machine lends from it until the hand
        lapses 25 minutes after it was last sent or `mycelium lend cut`
        stops it, but it still knows the key, so only rotating the key
        recalls it. No switch restarts
        a Linux node, so a change takes hold at its next start. To stop
        lending, set it to null, switch, and restart the node
        (systemctl --user restart mycelium), which drains first.
      '';
    };
    healthSocket = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default =
        if isLinux then "%t/daemons/system.sock" else "${config.xdg.stateHome}/daemons/system.sock";
      defaultText = lib.literalExpression ''"%t/daemons/system.sock" on Linux, "''${config.xdg.stateHome}/daemons/system.sock" on a Mac'';
      description = ''
        The socket of the daemon that says how this machine stands, whose
        words each node carries in the machine record it shares, so every
        machine of the realm sees them; or null to carry none. The system
        daemon's (../system): on Linux in the user's runtime folder, `%t`,
        and on a Mac, which has none, in the account's state folder. A
        socket nobody answers reads as health unknown.
      '';
    };
    agents = lib.mkOption {
      type = lib.types.attrsOf lib.types.str;
      default = { };
      example = {
        work = "pi";
        personal = "pi-claude";
      };
      description = ''
        The command an agent session starts with here, by the realm it
        joins, for whatever starts one, such as the launcher. Each realm's
        node tells only its own. It is declared with the rest, so a machine
        declaring nothing says none, and whatever starts a session picks.
        Held fenced or strict, on Linux or on a Mac declaring
        `declares.piFencesItself`, it starts outside the fence's launcher,
        so it must fence its own commands, as pi does.
      '';
    };
    inherit provesSurfaces provesKeys;
    # Internal, so no machine widens it; only a test sets it otherwise. An
    # agent asking as fenced runs strict, which is stricter than it needs,
    # never looser; a Mac runs its strict for either, which writes the
    # run's folder and the account's temporary folder. For one release the
    # node's socket is there too, beside the cache folder's, for a session
    # that still looks there, so a fenced run can reach it.
    laidAt = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = kits.laid;
      defaultText = lib.literalExpression ''
        "/etc/profiles/per-user/\''${config.home.username}/share/mycelium" where the
        system links the account's packages and that folder of them, else null
      '';
      internal = true;
      readOnly = true;
      description = ''
        The folder the system lays what this home's packages hold under
        share/mycelium at, every folder and link on its way root's alone,
        or null where no system lays it. What a node is told by a path
        under it, as its kit is, follows what each switch lays there and
        moves no word of the node: a module that hands a node a program,
        as pi's hands it a reader of its sessions' logs, lays a link to
        it there and names the link.
      '';
    };
    fenceRuns = lib.mkOption {
      type = lib.types.nullOr (lib.types.listOf lib.types.str);
      default = [
        fenceRun
        "--kind"
        "strict"
        "--"
      ];
      defaultText = lib.literalExpression ''
        [ "\''${pi-fence}/bin/pi-fence" "--kind" "strict" "--" ] on Linux; on a Mac
        [ "/etc/profiles/per-user/\''${config.home.username}/bin/pi-fence" "--kind" "strict" "--" ]
      '';
      internal = true;
      description = ''
        The words an agent's `mycelium run` is put after to run in its
        fence here, as each fenced and strict fence the machine declares
        says them: pi's own fence,
        strict, on Linux and on a Mac, whose strict reads the home folder
        but what it hides, where Linux's reads only what it lists. The
        first is a program in the Nix store, named by its path there or,
        as a Mac's default is, by the system profile's link to it. The
        node holds a link only by where it leads, so name none whose way
        anyone but root may write. A held
        fenced or strict start goes after them too, except, on Linux and on a
        Mac declaring `declares.piFencesItself`, the realm's agent program,
        as `agents` names it or else pi, told its fence, fenced as it
        fences itself. Null refuses every agent's run and each held start
        that would go after them; the agent program held alone still starts.
      '';
    };
  }
  // senses.options
  # Each reader's options are under `readers`, so they are merged
  # beneath it rather than one taking another's place.
  // lib.foldl' lib.recursiveUpdate readers.options [
    refs.options
    typed.options
    runs.options
    saidReaders.options
    spend.options
  ]
  // eases.options
  // agentsSocket.options
  // gates.options
  // recalls.options
  // entries.options
  // secretAsks.options
  // here.options
  // taints.options
  // guards.options
  // pace.options
  // harnessState.options
  // hyphaeNamed.options
  // tells.options;

  config = lib.mkMerge [
    { inherit (eases) warnings; }
    { inherit (pace) warnings; }
    { inherit (agentsSocket) assertions; }
    { inherit (gates) assertions; }
    { inherit (recalls) assertions warnings; }
    { inherit (entries) assertions warnings; }
    { inherit (secretAsks) assertions; }
    { inherit (here) warnings; }
    { inherit (taints) warnings; }
    { inherit (harnessState) warnings; }
    {
      inherit (hyphaeNamed) assertions;
      xdg.configFile = hyphaeNamed.files;
    }
    { inherit (guards) assertions warnings; }
    { inherit (senses) assertions; }
    { inherit (readers) assertions warnings; }
    { inherit (refs) assertions warnings; }
    { jitsusama.mycelium.senses.sources = refs.source; }
    { inherit (typed) warnings; }
    { jitsusama.mycelium.senses.sources = typed.source; }
    { jitsusama.mycelium.stays = typed.stays; }
    { inherit (runs) assertions warnings; }
    { jitsusama.mycelium.senses.sources = runs.source; }
    { inherit (spend) warnings; }
    { jitsusama.mycelium.senses.sources = spend.source; }
    # The reader runs as a systemd unit, so it reads on Linux alone, where
    # the machine has a node to ask and opens a change to a cell's senses.
    (lib.mkIf isLinux {
      jitsusama.mycelium.readers.changes.hosts = readers.builtIn;
    })
    (lib.mkIf (isLinux && serving && readers.sensed) {
      systemd.user = readers.units;
    })
    (lib.mkIf (isLinux && serving && refs.sensed) {
      systemd.user = refs.units;
    })
    (lib.mkIf (isLinux && serving && typed.sensed) {
      systemd.user = typed.units;
    })
    (lib.mkIf (isLinux && serving && runs.sensed) {
      systemd.user = runs.units;
    })
    { inherit (saidReaders) assertions warnings; }
    (lib.mkIf (isLinux && serving) {
      systemd.user = saidReaders.units;
    })
    (lib.mkIf (isLinux && serving && spend.sensed) {
      systemd.user = spend.units;
    })
    # Warned of rather than refused, so a machine lending models before
    # its lend caps their spend still evaluates; mycelium refuses each such
    # model lend 403, so nothing is spent uncapped either way.
    (lib.mkIf (cfg.lend != null) {
      warnings =
        let
          models = lib.filterAttrs (_: budget: budget.kind == "models") cfg.lend.budgets;
          # A handed budget is refused uncapped rather than warned of, as
          # its calls skip the lender that would refuse them.
          lendsModels = vm: lib.any (budget: models ? ${budget}) ([ vm.budget ] ++ vm.also);
          missing =
            budget:
            lib.optional (budget.prices == null || budget.prices == { }) "prices"
            ++ lib.optional (budget.spend_watch == null) "spend_watch";
        in
        lib.mapAttrsToList (
          name: budget:
          "jitsusama.mycelium.lend.budgets.${name} names no ${lib.concatStringsSep " and no " (missing budget)}, so mycelium refuses every model lent through it."
        ) (lib.filterAttrs (_: budget: missing budget != [ ]) models)
        ++ map (
          vm:
          "jitsusama.mycelium.lend.vms' ${vm.prefix} names no usd_a_day, so mycelium lends its machines no model."
        ) (lib.filter (vm: lendsModels vm && vm.usd_a_day == null) cfg.lend.vms);
    })
    {
      assertions = [
        {
          # The call probe's link, and a Mac's to pi-fence, exist only where
          # the system links the account's packages; without them the node
          # would ask a missing file, and a Mac would run nothing fenced. So
          # a Mac's system must say it links them, where a Linux home with
          # no system to ask is let by, missing its call probe alone.
          assertion = osConfig.home-manager.useUserPackages or (!isDarwin);
          message =
            "jitsusama.mycelium names a-call-is-on, and on a Mac pi-fence, under"
            + " /etc/profiles/per-user, which only a system that sets"
            + " home-manager.useUserPackages writes: set it to true in the system this home"
            + " is a module of; a Mac's home that no system holds runs nothing fenced.";
        }
        {
          # The node reads desks from the table the sources are said in,
          # and feeds one only what the receptor that says its authors
          # keeps: GitHub's a login, the reviews receptor's an address.
          assertion = namesBy (author: !isAddress author) -> lib.elem "github" cfg.stimuli;
          message = "jitsusama.mycelium.desks names a desk by a login, which is fed only reviews GitHub's receptor reads: name github in jitsusama.mycelium.stimuli too.";
        }
        {
          assertion = namesBy isAddress -> lib.elem "reviews" cfg.stimuli;
          message = "jitsusama.mycelium.desks names a desk by an address, which is fed only what the reviews receptor reads: name reviews in jitsusama.mycelium.stimuli too.";
        }
        {
          assertion = cfg.takeKeysAlso != [ ] -> cfg.takeKey != null;
          message = "jitsusama.mycelium.takeKeysAlso names keys beside jitsusama.mycelium.takeKey, which is unset: a node with no takeKey takes no build, so name the first key there, or name no keys here to have the node take none.";
        }
        {
          # A node judges each take by the revision its own build says,
          # and lets a taken build go for a newer own one. Core's own
          # build says none, as does any source with no date or one
          # that is no date, so such a node would take any signed
          # build however old and keep starting it over what a switch
          # brings. Asked only where a node is given the key: a Mac's
          # is handed none, and an account in no realm runs no node.
          assertion =
            (isLinux && serving && cfg.takeKey != null)
            -> cfg.nodeFrom != null && counts (cfg.nodeFrom.lastModified or null);
          message = "jitsusama.mycelium.takeKey is set where jitsusama.mycelium.nodeFrom names no build that says its commit: such a node takes any signed build however old and keeps starting it over what a switch brings, so set jitsusama.mycelium.nodeFrom to a core pinned for the nodes at a commit (inputs.core-for-nodes.lib.myceliumNamed). A Linux node is given either at its next start, since no switch restarts it.";
        }
        {
          assertion = linking -> cfg.realm != null;
          message = "jitsusama.mycelium.links, vias and providers need jitsusama.mycelium.realm, the realm they link in.";
        }
      ]
      ++ lib.concatMap (realm: [
        {
          # The words that hold a dial to its key are the node's for
          # every dial it makes over SSH (links/held.nix), so a bare name
          # beside a held link would be refused as it is dialled.
          assertion = !(dials.mixes linksOf.${realm});
          message = "jitsusama.mycelium's links in the realm ${realm} name a machine held to its host key beside one that is a destination alone, which that realm's node would be refused at: what holds one dial to its key holds every dial of the node. Give each of that realm's links its key, as a set of to, named and hostKey.";
        }
        {
          assertion = dials.twice linksOf.${realm} == [ ];
          message = "jitsusama.mycelium's links in the realm ${realm} name the host ${
            lib.concatStringsSep ", " (dials.twice linksOf.${realm})
          } more than once, where each host has the one key file. Name each machine once.";
        }
      ]) realms
      ++ [
        {
          assertion = cfg.alsoJoins != { } -> cfg.realm != null;
          message = "jitsusama.mycelium.alsoJoins needs jitsusama.mycelium.realm, the home realm.";
        }
        {
          assertion = !(cfg.alsoJoins ? ${toString cfg.realm});
          message = "jitsusama.mycelium.alsoJoins names the home realm, which jitsusama.mycelium.realm already joins.";
        }
        {
          assertion = lib.all (realm: realm == cfg.realm || cfg.alsoJoins ? ${realm}) (
            lib.attrNames cfg.agents
          );
          message = "jitsusama.mycelium.agents names a realm this machine doesn't join.";
        }
        {
          assertion = lib.all (
            one: one.from != one.to && (lib.elem one.from realms || lib.elem one.to realms)
          ) cfg.flows;
          message = "jitsusama.mycelium.flows has a flow from a realm into itself, or between two realms this machine joins neither of.";
        }
        {
          assertion = cfg.lend != null -> cfg.realm != null;
          message = "jitsusama.mycelium.lend needs jitsusama.mycelium.realm, the realm whose node lends.";
        }
        {
          # Both reasons lendArgs gives are in the message, so neither
          # going alone reads as leave to lend from a Mac.
          assertion = isDarwin -> cfg.lend == null;
          message = "jitsusama.mycelium.lend is set on a Mac, where model-relay, the upstream a lend is built for, doesn't run, and nothing shows a fenced agent can't bind the upstream in the node's runtime folder and take the key: lend from Linux.";
        }
        {
          assertion =
            cfg.lend != null
            -> lib.all (
              vm:
              lib.all (budget: cfg.lend.budgets ? ${budget}) (
                [ vm.budget ] ++ vm.also ++ lib.optional (vm.hands != null) vm.hands
              )
            ) cfg.lend.vms;
          message = "jitsusama.mycelium.lend.vms names a budget, in budget, also or hands, jitsusama.mycelium.lend.budgets doesn't hold.";
        }
        {
          # A forge tells machines apart by the key its budget holds, so
          # handing that key to a lent machine would let it speak as any.
          assertion =
            cfg.lend != null
            -> lib.all (
              vm: vm.hands == null || (cfg.lend.budgets.${vm.hands}.kind or "models") == "models"
            ) cfg.lend.vms;
          message = "jitsusama.mycelium.lend.vms hands a forge budget, whose key tells machines apart: hand only a models budget.";
        }
        {
          # A handed budget's calls go straight up from the machine, never
          # through the lender, whose refusal of an uncapped lend they
          # skip, so the machine's usd_a_day is what holds them.
          assertion = cfg.lend != null -> lib.all (vm: vm.hands == null || vm.usd_a_day != null) cfg.lend.vms;
          message = "jitsusama.mycelium.lend.vms hands a budget to a machine naming no usd_a_day, whose calls skip the lender's caps: give it a usd_a_day.";
        }
        {
          # mycelium lends a machine by the longest prefix that starts its
          # name, and by none where two lends say that prefix. Core keeps
          # prefixes apart all the same, so which lend a machine has never
          # rests on a longer prefix said elsewhere in the list. Compared
          # by place, so a prefix named twice is caught too.
          assertion =
            cfg.lend != null
            -> (
              let
                prefixes = map (vm: vm.prefix) cfg.lend.vms;
                places = lib.range 0 (lib.length prefixes - 1);
                at = builtins.elemAt prefixes;
                apart = one: other: one == other || !(lib.hasPrefix (at one) (at other));
              in
              lib.all (one: lib.all (apart one) places) places
            );
          message = "jitsusama.mycelium.lend.vms has two prefixes where one starts the other, so a machine both match is lent by the longer alone, or by none where they are the same: name prefixes that stand apart.";
        }
        {
          assertion = !tells.untold;
          message = "jitsusama.mycelium.tellsPaid names groups on a machine that tells nothing: it is told on Linux, in a realm.";
        }
        {
          assertion = !(cfg.alsoJoins ? balance);
          message = "jitsusama.mycelium.alsoJoins names a realm balance, whose node's unit would be the one that reads the home realm's balance.";
        }
        {
          assertion = !(cfg.alsoJoins ? vita);
          message = "jitsusama.mycelium.alsoJoins names a realm vita, whose node's unit would be the one that counts the home realm's health.";
        }
        {
          assertion = lib.all (lib.types.strMatching "[a-z0-9-]+").check (lib.attrNames cfg.alsoJoins);
          message = "jitsusama.mycelium.alsoJoins names a realm in other than lowercase letters, digits and dashes.";
        }
      ];
      home.packages = [
        package
        completion
        # Where the declared probe finds it, whatever else the machine imports.
        callIsOnPackage
      ]
      # Where a Mac's declared launcher finds it; Linux names its store path.
      # Ahead of any other package holding a program of its name, so the
      # link the launcher names is never another's unsaid.
      ++ lib.optional isDarwin (lib.hiPrio fenceRunPackage)
      # The links a node is given its kits by, where the system lays
      # the account's packages (kits/given.nix).
      ++ kits.packages;
      # Every realm's kit holds the shared tools; a machine adds its own.
      jitsusama.mycelium.kit = shared;

      # So an agent asked what the sessions are doing answers from the node,
      # in words, the same model every other view draws.
      home.file.".pi/agent/skills/mycelium/SKILL.md".source = ./SKILL.md;
    }
    (lib.mkIf (cfg.realm != null) {
      home.sessionVariables = {
        MYCELIUM_REALM = cfg.realm;
        # A pi started in another realm keeps that realm's folders apart.
        PI_HOME_REALM = cfg.realm;
      };
    })
    (lib.mkIf (cfg.declares != null) {
      # Only a Mac's pi lays a sandbox profile round each command it runs,
      # and only a Mac's node acts on the word, so it is refused where it
      # can't be true.
      assertions = [
        {
          assertion = cfg.declares.piFencesItself -> isDarwin;
          message = "jitsusama.mycelium.declares.piFencesItself is set on Linux; it says pi fences each command it runs with a sandbox profile, which only a Mac's pi does; set it only on a Mac.";
        }
      ];
      # Where the account's commands read it: XDG_CONFIG_HOME's, or
      # ~/.config's. A node reads its own copy in the store
      # (declaredArgs), a further realm's with no act in it, and an end
      # of a link another machine dials asks the node.
      xdg.configFile."mycelium/declared.json".text = declaration;
    })
    (lib.mkIf serving {
      xdg.configFile =
        lib.listToAttrs (
          map (
            realm:
            lib.nameValuePair "mycelium/serves-${realm}.json" { text = builtins.toJSON (servesIn realm); }
          ) realms
          ++ map (
            realm: lib.nameValuePair "mycelium/vias-${realm}" { text = lib.concatLines viasOf.${realm}; }
          ) (lib.filter (realm: viasOf.${realm} != [ ]) realms)
          # Each realm's links held to a host key, and the key file of
          # each (links/held.nix).
          ++ map (
            realm: lib.nameValuePair "mycelium/links-${realm}" { text = dials.file linksOf.${realm}; }
          ) (lib.filter (realm: dials.heldOf linksOf.${realm} != [ ]) realms)
          ++ lib.concatMap (
            realm:
            lib.mapAttrsToList (
              host: text: lib.nameValuePair "mycelium/link-keys-${realm}/${host}" { inherit text; }
            ) (dials.keys linksOf.${realm})
          ) realms
        )
        # The pace every realm's node reads again as it runs (pace.nix).
        // pace.files;
    })
    (lib.mkIf (isLinux && serving) {
      systemd.user.services = {
        mycelium-balance = {
          Unit = {
            Description = "Reads how evenly the ${cfg.realm} realm's machines carry its work";
            # Not ordered after the node, so starting it never waits on
            # the node's start, nor a stop of the node on it. Where no
            # node answers yet, it ends and is started again below, every
            # 30 s, until one does.
          };
          Service = {
            ExecStart = lib.escapeShellArgs balance;
            StandardOutput = "null";
            # It reads again whatever ends it, as its node does, but no
            # faster than its node comes back.
            Restart = "always";
            RestartSec = "30s";
            Slice = "agents.slice";
          };
          Install.WantedBy = [ "default.target" ];
        };
        mycelium-vita = {
          # Unordered against the node, and begun again, as the balance's
          # reader is and for its reasons.
          Unit.Description = "Counts the ${cfg.realm} realm's health each minute, for its node to serve";
          Service = {
            ExecStart = lib.escapeShellArgs vita;
            StandardOutput = "null";
            Restart = "always";
            RestartSec = "30s";
            Slice = "agents.slice";
          };
          Install.WantedBy = [ "default.target" ];
        };
      }
      # Every session's socket goes through the machine's own node, so it
      # keeps a hard floor among the sessions it serves, which agents.slice
      # backs (modules/slices). On 2026-11-28 the sessions sat at their
      # slice's 28.1 GB ceiling with 22.7 GB more in swap, reclaimed with
      # the node among them: 2.63 million of its pages faulted back in its
      # first two and a half hours. With these floors set at 14:56 it held
      # 2.68 GB and faulted back about 1.5 pages a second, its soft floor
      # giving way 696 times while the hard one held. A further realm's
      # node keeps none, since that day's held 6 MB.
      // linuxNode "mycelium" (describe cfg.realm) node cfg.signsInWith {
        MemoryMin = "2560M";
        MemoryLow = "3G";
      }
      // lib.concatMapAttrs (
        realm: words:
        let
          inherit (cfg.alsoJoins.${realm}) signsInWith;
        in
        linuxNode "mycelium-${realm}" (describe realm) words signsInWith { }
      ) furtherNodes;
    })
    # Each hour, on the hour, the machine tells the groups it names what
    # the realm's machines that cost money carried over it (tells/tells.nix). A
    # run reads a file and sends a line, so one held past a minute by a
    # node that never answers is stopped, and the next hour's tells again.
    (lib.mkIf (isLinux && tells.start != null) {
      systemd.user.services.${tells.unit} = {
        Unit.Description = "Tells what the ${cfg.realm} realm's paid machines carried over the hour";
        Service = {
          Type = "oneshot";
          ExecStart = lib.escapeShellArgs tells.start;
          TimeoutStartSec = "1min";
          Slice = "agents.slice";
        };
      };
      systemd.user.timers.${tells.unit} = {
        Unit.Description = "Tells what the ${cfg.realm} realm's paid machines carried, each hour";
        Timer.OnCalendar = "hourly";
        Install.WantedBy = [ "timers.target" ];
      };
      # Each hour too, how many of them the work needed, told to the same
      # groups and shown as a notice where more than that were up
      # (tells/unneeded.sh). It reads a file and sends a line as the first
      # does, so it is stopped at a minute the same way.
      systemd.user.services.${tells.unneeded.unit} = {
        Unit.Description = "Tells when the ${cfg.realm} realm's paid machines outnumber its work";
        Service = {
          Type = "oneshot";
          ExecStart = lib.escapeShellArgs tells.unneeded.start;
          TimeoutStartSec = "1min";
          Slice = "agents.slice";
        };
      };
      systemd.user.timers.${tells.unneeded.unit} = {
        Unit.Description = "Tells when the ${cfg.realm} realm's paid machines outnumber its work, each hour";
        Timer.OnCalendar = "hourly";
        Install.WantedBy = [ "timers.target" ];
      };
      # Each hour too, its moves, each a session carried from one machine
      # to another, told to the same groups in a line of their own and
      # nothing where there were none (tells/moved.sh). It reads this
      # machine's folders and sends a line, so it is stopped at a minute
      # as the first is.
      systemd.user.services.${tells.moved.unit} = {
        Unit.Description = "Tells the ${cfg.realm} realm's moves over the hour";
        Service = {
          Type = "oneshot";
          ExecStart = lib.escapeShellArgs tells.moved.start;
          TimeoutStartSec = "1min";
          Slice = "agents.slice";
        };
      };
      systemd.user.timers.${tells.moved.unit} = {
        Unit.Description = "Tells the ${cfg.realm} realm's moves, each hour";
        Timer.OnCalendar = "hourly";
        Install.WantedBy = [ "timers.target" ];
      };
    })
    # Five minutes before each hour, a machine that asks providers asks
    # each which machines it rents, once, and mycelium lays them against
    # its node's book (tells/unlisted.sh), so the hour's line, on the
    # hour, ends with what that found. A provider answers within a
    # minute or is given up on, so a run held past two is stopped. It
    # rests while the machine is off its charger, as timed work that
    # isn't the person's does: what it kept grows old then, and the
    # hour's line says it as old rather than as now.
    (lib.mkIf (isLinux && tells.unlisted.start != null) {
      systemd.user.services.${tells.unlisted.unit} = {
        Unit = {
          Description = "Says the machines the ${cfg.realm} realm's providers rent on no list of its node";
          ConditionACPower = true;
        };
        Service = {
          Type = "oneshot";
          ExecStart = lib.escapeShellArgs tells.unlisted.start;
          TimeoutStartSec = "2min";
          Slice = "agents.slice";
        };
      };
      systemd.user.timers.${tells.unlisted.unit} = {
        Unit.Description = "Says the machines the ${cfg.realm} realm's providers rent on no list, each hour";
        Timer.OnCalendar = "*:55";
        Install.WantedBy = [ "timers.target" ];
      };
    })
    (lib.mkIf (isDarwin && serving) {
      launchd.agents = {
        mycelium = macNode node "mycelium" cfg.realm;
        mycelium-balance = {
          enable = true;
          config = {
            ProgramArguments = balance;
            RunAtLoad = true;
            KeepAlive = true;
            ThrottleInterval = 30;
            StandardErrorPath = "${config.home.homeDirectory}/Library/Logs/mycelium-balance.log";
          };
        };
        mycelium-vita = {
          enable = true;
          config = {
            ProgramArguments = vita;
            RunAtLoad = true;
            KeepAlive = true;
            ThrottleInterval = 30;
            StandardErrorPath = "${config.home.homeDirectory}/Library/Logs/mycelium-vita.log";
          };
        };
      }
      // lib.mapAttrs' (
        realm: words: lib.nameValuePair "mycelium-${realm}" (macNode words "mycelium-${realm}" realm)
      ) furtherNodes;
    })
  ];
}
