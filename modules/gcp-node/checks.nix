# The checks of gcp-node, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  self,
  ...
}:
let
  # The machines these checks and the folders' beside them read
  # (checks-machines.nix).
  inherit
    (import ./checks-machines.nix {
      inherit bareNixos self;
    })
    node
    least
    declared
    ;
  inherit (node) config pkgs;
  started = config.systemd.user.services.mycelium-node;
  lent = config.systemd.user.services.mycelium-lend;
  unit = config.systemd.services.node-keys;
  # node-said as the machine builds it, which its unit must run.
  nodeSaid = import ./node-said.nix { inherit pkgs; };
  # The same program over a stand-in metadata server, a stand-in for
  # the drop to worker that answers for the machine's pi-carry
  # (setpriv-stands-in.sh), since no builder becomes worker, and so a
  # pi-carry never run, there for its name alone, for the tests to run
  # all node-said.nix makes of it, the server it asks included; given
  # `also` beside those.
  nodeSaidWith =
    also:
    import ./node-said.nix (
      {
        inherit pkgs;
        curl = pkgs.writeShellScriptBin "curl" (builtins.readFile ./metadata-stands-in.sh);
        setpriv = pkgs.writeShellScriptBin "setpriv" (builtins.readFile ./setpriv-stands-in.sh);
        piCarry = pkgs.writeShellScriptBin "pi-carry" "exit 70";
      }
      // also
    );
  # That over the checks' declaration as a file, given `also`, over a
  # system that declares that too, and `beside` with it. The file is
  # written out, its fences in the order the test reads them back in,
  # which builtins.toJSON would sort.
  nodeSaidOver =
    also: beside:
    nodeSaidWith (
      {
        # Each start of the node again is a line in the file the test
        # names, so the test counts them, and no manager of the builder's
        # is asked.
        restartsNode = ''printf 'again\n' >>"''${restarted:?}"'';
        declared = pkgs.writeText "declared.json" ''
          {"agents":[],"fence":{"strict":{},"fence":{},"none":{}}${also}}
        '';
      }
      // beside
    );
  # node-said given `named` as its lists of machines kept and set aside,
  # over a system that declares `taints`, and saying in a file beside
  # what it keeps each time it starts the node again, for the named
  # machines' test to see whose declaration a list reaches and whose
  # node it starts again.
  nodeSaidNaming =
    taints: named:
    nodeSaidWith {
      inherit named;
      declared = pkgs.writeText "declared.json" (builtins.toJSON (declared // { inherit taints; }));
      restartsNode = ''printf 'again\n' >>"''${said:?}.started-again"'';
    };
  # A system's own taints for that test, a `cordoned` that only prefers
  # not among them, so the one the list lays is seen laid over it and
  # beside the other.
  taintsOfItsOwn = [
    {
      key = "person-works";
      effect = "prefer_not";
      why = "the person works here";
    }
    {
      key = "cordoned";
      effect = "prefer_not";
      why = "the system's own";
    }
  ];
  # Two names no machine has, for that test's lists, each beside another
  # that names nothing either, so a list of more than one is read.
  standInKept = "made-gcp-machine-stand-1700000001";
  standInAside = "made-gcp-machine-stand-1700000002";
  standInNamed = {
    kept = [
      "made-gcp-machine-stand-1700000000"
      standInKept
    ];
    setAside = [
      standInAside
      "made-gcp-machine-stand-1700000003"
    ];
  };
  # Whether node-said, as the machine builds it, starts the node again
  # by these words, written here again, in mycelium's own manager and
  # only if it runs: its test counts the starts through a stand-in, so
  # nothing else reads the words a machine runs. A plain replace, since
  # the program is long for the evaluator's own matching.
  restartsItsNode =
    let
      words = "\nrestarts_node() { ${pkgs.systemd}/bin/systemctl --user --machine=mycelium@ try-restart mycelium-node.service; }\n";
      text = builtins.unsafeDiscardStringContext nodeSaid.text;
    in
    builtins.replaceStrings [ (builtins.unsafeDiscardStringContext words) ] [ "" ] text != text;
  noneNamed = {
    kept = [ ];
    setAside = [ ];
  };
  # Whether node-said.nix refuses the lists `named`, as it's evaluated.
  refusesNamed =
    named: !(builtins.tryEval (import ./node-said.nix { inherit pkgs named; }).drvPath).success;
  # Whether node-starts.nix refuses `settings`, as it's evaluated.
  refusesStart =
    settings:
    !(builtins.tryEval (import ./node-starts.nix ({ inherit pkgs mycelium; } // settings)).drvPath)
    .success;
  # How the machine asks its guest attributes, with no .curlrc and no
  # proxy, as plain words to look for in a unit's script.
  asksAttribute = builtins.unsafeDiscardStringContext "${lib.getExe pkgs.curl} -q --noproxy '*' -fsS --max-time 30";
  script = unit: builtins.unsafeDiscardStringContext unit.script;
  said = config.systemd.services.node-said;
  published = config.systemd.services.host-key-published;
  # The mycelium this core builds, which a made machine's node is.
  mycelium = self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  # A stand-in mycelium that says the words it was given, a line each,
  # for the test running all node-starts.nix makes of the node's start;
  # asked for help, it knows --guards, so a start built to name a
  # network names it.
  saying = pkgs.writeShellApplication {
    name = "mycelium";
    text = ''
      for word in "$@"; do
        [[ $word != --help ]] || { echo '      --guards <GUARDS>'; exit 0; }
      done
      printf '%s\n' "$@"
    '';
  };
  # The node's start over that stand-in, built with `settings` through
  # the output a repository built on core calls, so that output is
  # evaluated here.
  nodeStartsSaying = settings: self.lib.nodeStarts pkgs (settings // { mycelium = saying; });
  # Stand-in builds of mycelium in the store for the node's start's
  # tests: the machine's own, a trial and the build it replaced, each
  # saying which it is, whether its start was counted and which build
  # it was told is the unit's own.
  startStandIn =
    which:
    pkgs.writeShellScriptBin "mycelium" ''
      echo "${which} counted=''${MYCELIUM_START_COUNTED-} own=''${MYCELIUM_OWN_BUILD-}"
    '';
  startStandIns = "${startStandIn "pin"} ${startStandIn "trial"} ${startStandIn "old"}";
  # The network mycelium guards by name whatever a node says, read from
  # its source, or none once it names none; a source saying it in a
  # shape this can't read stops the check, rather than leaving the
  # start's word untried against it.
  alwaysGuarded =
    let
      source = builtins.readFile ../../mycelium/src/guarded.rs;
      named = lib.concatMap (
        line:
        let
          found = builtins.match ''const ALWAYS: &str = "([a-zA-Z0-9._-]+)";'' line;
        in
        if found == null then [ ] else found
      ) (lib.splitString "\n" source);
    in
    if lib.length named == 1 then
      lib.head named
    else if lib.hasInfix "const ALWAYS" source then
      throw "a-nodes-start-names-the-guarded-network can't read the one network mycelium/src/guarded.rs names as `const ALWAYS`"
    else
      "";
  # What node-keys asks the metadata with, written here word for word
  # rather than built from attribute.nix, so attribute.nix losing -q,
  # --noproxy or its time limit, or asking elsewhere, fails the hold.
  attribute = pkgs.writeShellScript "attribute" ''
    exec ${lib.getExe pkgs.curl} -q --noproxy '*' -fsS --max-time 5 \
      -H 'Metadata-Flavor: Google' \
      "http://169.254.169.254/computeMetadata/v1/instance/attributes/$1"
  '';
  # The rule that leaves the metadata server to root, written here again,
  # so a line lost from the module's fails the hold.
  toRoot = ''
    chain output {
      type filter hook output priority 0; policy accept;
      ip daddr 169.254.169.254 udp dport 123 accept
      ip daddr 169.254.169.254 meta l4proto { tcp, udp } th dport != 53 meta skuid != 0 drop
      ip6 daddr fd20:ce::254 meta l4proto { tcp, udp } th dport != 53 meta skuid != 0 drop
    }
  '';
in
onLinux {
  # node-said keeps what the metadata says once, in the shapes the
  # provider writes and no other, an end put off taken and a sooner one
  # not, the declaration following the system's, a kept machine saying
  # so, and each folder synced, in the locale the machine gives its
  # units (modules/gcp-node/a-made-machine-keeps-what-its-metadata-says.sh).
  a-made-machine-keeps-what-its-metadata-says =
    pkgs.runCommandLocal "a-made-machine-keeps-what-its-metadata-says"
      {
        nativeBuildInputs = [
          pkgs.coreutils
          pkgs.gnused
          pkgs.jq
        ];
      }
      ''
        LOCALE_ARCHIVE=${config.i18n.glibcLocales}/lib/locale/locale-archive \
          ${lib.getExe pkgs.bash} ${./a-made-machine-keeps-what-its-metadata-says.sh} \
          ${lib.getExe (nodeSaidOver "" { })} ${config.i18n.defaultLocale} \
          ${lib.getExe (nodeSaidOver '',"system":"later"'' { })} \
          ${lib.getExe (nodeSaidOver "" { takesWithin = 3; })}
        touch $out
      '';

  # The machines a system's lists name kept or set aside say so, each
  # alone: node-said, as node-said.nix builds it over lists made here,
  # declares `kept` on the machine whose name is on the one and the
  # `cordoned` taint, refusing never, on the machine whose name is on
  # the other, at its first boot and at the switch that brings the
  # list, starting the node again once; takes the word away at the
  # switch that names the machine no more, unless root's mark keeps it;
  # says of any other name what it says with empty lists; and never
  # says a machine root's mark keeps is set aside
  # (modules/gcp-node/a-named-machine-alone-says-it-is-kept-or-set-aside.sh).
  # And lists that name a machine twice, on one or between them, or by
  # no machine's name, are refused as node-said.nix is evaluated.
  a-named-machine-alone-says-it-is-kept-or-set-aside =
    assert lib.assertMsg (
      lib.all refusesNamed [
        (
          noneNamed
          // {
            kept = [
              standInKept
              standInKept
            ];
          }
        )
        {
          kept = [ standInKept ];
          setAside = [ standInKept ];
        }
        (noneNamed // { setAside = [ "1700000001 else" ]; })
        (noneNamed // { kept = [ 7 ]; })
      ]
      && !refusesNamed standInNamed
    ) "node-said.nix takes lists naming a machine twice or by no machine's name, or refuses sound ones";
    pkgs.runCommandLocal "a-named-machine-alone-says-it-is-kept-or-set-aside"
      { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        ${lib.getExe pkgs.bash} ${./a-named-machine-alone-says-it-is-kept-or-set-aside.sh} \
          ${lib.getExe (nodeSaidNaming taintsOfItsOwn standInNamed)} \
          ${lib.getExe (nodeSaidNaming taintsOfItsOwn noneNamed)} \
          ${standInKept} ${standInAside} \
          ${lib.getExe (nodeSaidNaming [ ] standInNamed)}
        touch $out
      '';

  # The node of a made machine starts on what root kept and on nothing
  # else, the very folder node-said keeps: in the kept realm, under the
  # kept name, lending from the kept maker alone, guarding the network
  # and writing the feeds it was built with in their order, and none
  # where built with none, and not at all before anything is kept or
  # where the realm or the maker is no plain name, in the machine's
  # locale
  # (modules/gcp-node/a-made-machines-node-starts-on-what-root-kept.sh).
  # And a network or feeds of a shape mycelium would refuse as the node
  # starts are refused as node-starts.nix is evaluated.
  a-made-machines-node-starts-on-what-root-kept =
    assert lib.assertMsg (
      lib.all refusesStart [
        { guards = "my net"; }
        { guards = "-x"; }
        { guards = ""; }
        {
          feeds = [
            "a=/x"
            "a=/y"
          ];
        }
        {
          feeds = [
            "a=/x"
            "b=/x"
          ];
        }
        { feeds = [ "a=" ]; }
        { feeds = [ "/x" ]; }
        { feeds = [ "a=/var/lib/my feed" ]; }
        { feeds = [ "a=/x\nb=/y" ]; }
        { feeds = [ "--a=/x" ]; }
        { feeds = [ "a=x" ]; }
        { feeds = "a=/x"; }
      ]
      && !refusesStart {
        guards = "made-up.net_1";
        feeds = [
          "a=/x"
          "b-2=/var/lib/y.z"
        ];
      }
    ) "node-starts.nix takes a network or feeds mycelium starts no node with, or refuses sound ones";
    pkgs.runCommandLocal "a-made-machines-node-starts-on-what-root-kept"
      { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        LOCALE_ARCHIVE=${config.i18n.glibcLocales}/lib/locale/locale-archive \
        LANG=${config.i18n.defaultLocale} \
          ${lib.getExe pkgs.bash} ${./a-made-machines-node-starts-on-what-root-kept.sh} \
          ${
            lib.getExe (nodeStartsSaying {
              guards = "made-up-network";
              feeds = [
                "first=/run/first-feed"
                "second=/var/lib/second-feed"
              ];
            })
          } \
          ${lib.getExe (nodeStartsSaying { })} \
          ${lib.getExe (nodeSaidOver "" { })} \
          ${lib.getExe (
            import ./lend-serves.nix {
              inherit pkgs;
              mycelium = saying;
            }
          )}
        touch $out
      '';

  # The machine starts its node and its lend in mycelium's own manager,
  # which runs from boot with nobody logged in: each wanted there, for
  # that account alone, by the program core builds for it over the
  # machine's mycelium, again 5 s after each end, the node with no start
  # limit, and neither stopped or started by a switch. The node's unit
  # is the one node-said starts again and node-down-said asks of, given
  # nix and ssh on its path and told only what the machine names; the
  # lend is told where it listens and the budget it asks by. Root's
  # watch starts a node marked alone again when the room bar's file
  # changes. And the folders the start and the link's key name are
  # laid, each to whom they say, with the machine's mycelium on the
  # system's path, where that key runs it from.
  a-made-machine-starts-its-node-and-its-lend =
    let
      bar = config.systemd.services.mycelium-node-bar;
      # What a unit is told beyond what NixOS tells every unit.
      told =
        unit:
        removeAttrs unit.environment [
          "LOCALE_ARCHIVE"
          "PATH"
          "TZDIR"
        ];
      inManager =
        unit: program:
        unit.wantedBy == [ "default.target" ]
        && unit.unitConfig.ConditionUser == "mycelium"
        && !unit.restartIfChanged
        &&
          removeAttrs unit.serviceConfig [ "ExecStopPost" ] == {
            ExecStart = lib.getExe program;
            Restart = "always";
            RestartSec = 5;
          };
    in
    holds "a-made-machine-starts-its-node-and-its-lend"
      "A machine given gcp-node no longer starts its node or its lend as it must, names its node what it wasn't told to, or lays no folder its start names, so a made machine would boot with no node, or one that reaches no lender."
      (
        inManager started (
          self.lib.nodeStarts pkgs {
            inherit mycelium;
            guards = "made-up-network";
            feeds = [ "first=/run/first-feed" ];
          }
        )
        &&
          (started.serviceConfig.ExecStopPost or null) == import ./runs/end-run-scopes.nix { inherit pkgs; }
        && started.unitConfig.StartLimitIntervalSec == 0
        &&
          lib.take 2 started.path == [
            config.nix.package
            pkgs.openssh
          ]
        &&
          told started == {
            said = "/var/lib/mycelium-said";
            kit = "/etc/mycelium/kits/made";
            senses = "${./checks-machines.nix}";
            workerUid = "1001";
            taints = "/var/lib/mycelium-taints/vias-taints";
            MYCELIUM_TAKE_KEY = "made-up-key";
          }
        &&
          lib.attrNames (told least.config.systemd.user.services.mycelium-node) == [
            "kit"
            "said"
            "senses"
            "workerUid"
          ]
        && inManager lent (
          import ./lend-serves.nix {
            inherit pkgs mycelium;
          }
        )
        && lent.wants == [ "mycelium-node.service" ]
        && lent.after == [ "mycelium-node.service" ]
        &&
          told lent == {
            said = "/var/lib/mycelium-said";
            listen = "/run/user/1000/lend/agents.sock";
            budget = "made";
          }
        && config.systemd.paths.mycelium-node-bar.wantedBy == [ "multi-user.target" ]
        &&
          config.systemd.paths.mycelium-node-bar.pathConfig == {
            PathChanged = "/var/lib/room-bar/link/args";
            TriggerLimitIntervalSec = 0;
          }
        && bar.unitConfig.StartLimitIntervalSec == 0
        &&
          bar.serviceConfig == {
            Type = "oneshot";
            ExecCondition = "${pkgs.coreutils}/bin/test -f /run/user/1000/mycelium-node.alone";
            ExecStart = "${config.systemd.package}/bin/systemctl --user --machine=mycelium@.host try-restart --no-block mycelium-node.service";
          }
        && lib.elem mycelium config.environment.systemPackages
        && lib.all (rule: lib.elem rule config.systemd.tmpfiles.rules) [
          "d /var/lib/mycelium-steer 2770 root mesh -"
          "A+ /var/lib/mycelium-steer - - - - group:mesh:rwx,mask::rwx,default:group:mesh:rwx,default:mask::rwx"
          "d /var/lib/mycelium-ease 2750 mycelium mesh -"
          "d /run/mycelium 0755 mycelium root -"
          "d /run/mycelium-way 0755 root root -"
          "d /var/lib/mycelium-ways 0755 mycelium users -"
          "d /home/mycelium/.local/state/mycelium 0700 mycelium users -"
          "d /home/mycelium/.local/state/mycelium/links 0700 mycelium users -"
        ]
      );

  # A made machine's node keeps the maker its metadata names as its
  # record of who made it: written where none stands, laid anew with the
  # mark taken away where a link's hello kept it on its first word, left
  # where the image wrote it, and never written for a maker that isn't a
  # plain name
  # (modules/gcp-node/a-node-keeps-its-maker-from-its-metadata.sh).
  a-node-keeps-its-maker-from-its-metadata =
    pkgs.runCommandLocal "a-node-keeps-its-maker-from-its-metadata" { }
      ''
        ${lib.getExe pkgs.bash} ${./a-node-keeps-its-maker-from-its-metadata.sh} \
          ${lib.getExe (import ./node-maker.nix { inherit pkgs; })} ${./node-starts.sh}
        touch $out
      '';

  # The node's start gives the node the room's reader, by --recalls-with
  # and a JSON list of its one word, and the entries' reader by
  # --entries-with, each only where the unit names it by a store path of
  # plain names and the mycelium that starts, the build taken where there
  # is one, knows that word, since an unknown word stops the node
  # starting
  # (modules/gcp-node/a-node-gives-its-reader-to-a-mycelium-that-knows-it.sh).
  a-node-gives-its-reader-to-a-mycelium-that-knows-it =
    let
      knowing = pkgs.writeShellScriptBin "mycelium" ''
        for word in "$@"; do
          [[ $word != --help ]] || { echo '      --recalls-with <JSON>'; exit 0; }
        done
        printf 'taken %s\n' "$@"
      '';
    in
    pkgs.runCommandLocal "a-node-gives-its-reader-to-a-mycelium-that-knows-it" { } ''
      begins=${./a-nodes-start-begins.sh} \
      ${lib.getExe pkgs.bash} ${./a-node-gives-its-reader-to-a-mycelium-that-knows-it.sh} \
        ${./node-starts.sh} ${knowing}
      touch $out
    '';

  # The node's start names the network it was built to name, by one
  # --guards and its name, the one mycelium guards by name whatever a
  # node says while its source names one, only to a mycelium whose help
  # knows the word whole, and names none where it was built to name
  # none; and this core's mycelium takes the word and its node says as
  # it starts that it guards that network
  # (modules/gcp-node/a-nodes-start-names-the-guarded-network.sh).
  a-nodes-start-names-the-guarded-network =
    pkgs.runCommandLocal "a-nodes-start-names-the-guarded-network" { }
      ''
        begins=${./a-nodes-start-begins.sh} \
        ${lib.getExe pkgs.bash} ${./a-nodes-start-names-the-guarded-network.sh} \
          ${./node-starts.sh} ${lib.getExe mycelium} '${alwaysGuarded}'
        touch $out
      '';

  # The node's start tells the node the taints file root lays, by
  # --vias-taints and the file, only where the unit names it by an
  # absolute path of plain names and the mycelium that starts knows the
  # word, asking once beside a reader, since an unknown word stops the
  # node starting (modules/gcp-node/a-node-reads-the-taints-root-lays.sh).
  a-node-reads-the-taints-root-lays = pkgs.runCommandLocal "a-node-reads-the-taints-root-lays" { } ''
    begins=${./a-nodes-start-begins.sh} \
    ${lib.getExe pkgs.bash} ${./a-node-reads-the-taints-root-lays.sh} ${./node-starts.sh}
    touch $out
  '';

  # The node's start counts a build of mycelium on trial and points back
  # one that never committed: the first start beside mycelium.was is
  # counted, the second points links/mycelium back at what .was names, or
  # at the machine's own where it names no build, leaving
  # mycelium.pointed-back naming the trial, a mycelium.started left with
  # no .was is taken away, each start counted says so to the node, and
  # every start tells it the unit's own build
  # (modules/gcp-node/a-node-points-back-a-build-that-never-committed.sh).
  a-node-points-back-a-build-that-never-committed =
    pkgs.runCommandLocal "a-node-points-back-a-build-that-never-committed"
      { nativeBuildInputs = [ pkgs.diffutils ]; }
      ''
        begins=${./a-nodes-start-begins.sh} \
        ${lib.getExe pkgs.bash} ${./a-node-points-back-a-build-that-never-committed.sh} \
          ${./node-starts.sh} ${startStandIns}
        touch $out
      '';

  # The node's start runs a build it took only while a key its unit
  # names now signs it, by nix's own check against a store of the
  # test's, so taking a key out of the unit withdraws the builds it let
  # in (modules/gcp-node/a-node-starts-no-build-its-keys-dont-sign.sh).
  a-node-starts-no-build-its-keys-dont-sign =
    let
      registered = pkgs.closureInfo {
        rootPaths = [
          (startStandIn "trial")
          (startStandIn "old")
        ];
      };
    in
    pkgs.runCommandLocal "a-node-starts-no-build-its-keys-dont-sign"
      { nativeBuildInputs = [ pkgs.nix ]; }
      ''
        ${lib.getExe pkgs.bash} ${./a-node-starts-no-build-its-keys-dont-sign.sh} \
          ${./node-starts.sh} ${startStandIns} ${registered}/registration
        touch $out
      '';

  # The node's start gives the node, after its own words, only the
  # siblings the room bar's file names, each word whole with its value's
  # shape, and starts with none of the file's words where it is of any
  # other shape, the ways' known hosts beside the bar's and the
  # machine's five ssh options last either way
  # (modules/gcp-node/a-node-takes-only-the-bars-words.sh).
  a-node-takes-only-the-bars-words = pkgs.runCommandLocal "a-node-takes-only-the-bars-words" { } ''
    ${lib.getExe pkgs.bash} ${./a-node-takes-only-the-bars-words.sh} \
      ${./node-starts.sh} ${lib.getExe saying}
    touch $out
  '';

  # What root keeps of the metadata is kept on the boot disk, never in
  # /run, which a reset clears, so metadata changed and the VM reset
  # would be read again; by node-said.nix's program, the one the test
  # above runs, wanted at boot, run again 10 s after a failed run, five
  # runs in fifteen minutes at most, started again when the declaration
  # or the program is another, saying on the console why it failed; and
  # what a boot cut off while keeping is cleared before the next keeps.
  a-made-machine-keeps-its-metadata-on-its-boot-disk =
    holds "a-made-machine-keeps-its-metadata-on-its-boot-disk"
      "A machine given gcp-node keeps what the node reads of its metadata elsewhere than /var/lib/mycelium-said, or by another program than node-said.nix's, or its node-said unit no longer runs as it must, so metadata changed after the machine was made could reach its node."
      (
        config.jitsusama.gcp-node.said == "/var/lib/mycelium-said"
        && said.environment.said == "/var/lib/mycelium-said"
        && restartsItsNode
        && said.wantedBy == [ "multi-user.target" ]
        && said.after == [ "network-online.target" ]
        && said.wants == [ "network-online.target" ]
        &&
          said.restartTriggers == [
            config.environment.etc."mycelium/declared.json".source
            nodeSaid
          ]
        && said.unitConfig.StartLimitIntervalSec == 900
        && said.unitConfig.StartLimitBurst == 5
        &&
          said.serviceConfig == {
            Type = "oneshot";
            RemainAfterExit = true;
            ExecStart = lib.getExe nodeSaid;
            Restart = "on-failure";
            RestartSec = 10;
            StandardError = "journal+console";
          }
        && config.environment.etc."mycelium/declared.json".text == builtins.toJSON declared
        && lib.all (rule: lib.elem rule config.systemd.tmpfiles.rules) [
          "R /var/lib/mycelium-keys.taking-* - - - - -"
          "R /var/lib/mycelium-said.taking-* - - - - -"
          "R /var/lib/mycelium-said.later-* - - - - -"
        ]
      );

  # The machine says its host key and whether its node runs by its guest
  # attributes, each asked as node-said asks, with no .curlrc and no
  # proxy: the key once the network is up, read first so none is
  # published empty, asked again while it fails; the node's word from
  # two minutes after boot and each minute on; the boot's own id once
  # its target, sshd and the host key's word are reached and the node
  # runs, or a minute has gone waiting for it; and the node's account's
  # manager started again when it fails.
  a-made-machine-says-its-own-key-and-its-node =
    let
      booted = config.systemd.services.boot-answers-said;
    in
    holds "a-made-machine-says-its-own-key-and-its-node"
      "A machine given gcp-node no longer publishes its host key, its node's word or that its boot answers as it must, so its maker could link to a machine it can't tell, never hear that its node is down, or say a machine started that doesn't answer yet."
      (
        published.wantedBy == [ "multi-user.target" ]
        && published.serviceConfig.Restart == "on-failure"
        && published.unitConfig.StartLimitBurst == 20
        && lib.hasInfix ''[[ "$key" == ssh-ed25519\ ?* ]] || exit 1'' published.script
        && lib.hasInfix asksAttribute (script published)
        && lib.hasInfix "http://169.254.169.254/computeMetadata/v1/instance/guest-attributes/hostkeys/ssh-ed25519" published.script
        && lib.hasInfix asksAttribute (script config.systemd.services.node-down-said)
        && lib.hasInfix "http://169.254.169.254/computeMetadata/v1/instance/guest-attributes/room/node" config.systemd.services.node-down-said.script
        && config.systemd.timers.node-down-said.wantedBy == [ "timers.target" ]
        &&
          config.systemd.timers.node-down-said.timerConfig == {
            OnBootSec = "2min";
            OnUnitActiveSec = "1min";
          }
        && config.systemd.services."user@1000".serviceConfig.Restart == "on-failure"
        && config.users.users.mycelium.uid == 1000
        && config.users.users.mycelium.linger
        && config.users.users.worker.uid == 1001
        && config.users.users.worker.linger
        && config.users.users.worker.group == "worker"
        && config.users.groups.worker.gid == 1001
        && config.users.users.mycelium.group != "worker"
        && lib.elem "mesh" config.users.users.mycelium.extraGroups
        && lib.elem "mesh" config.users.users.worker.extraGroups
        && config.users.groups.mesh.gid == 1500
        && config.jitsusama.gcp-node.nodeUnit == "mycelium-node.service"
        && lib.hasInfix "is-active mycelium-node.service " (script config.systemd.services.node-down-said)
        && booted.wantedBy == [ "multi-user.target" ]
        && lib.all (unit: lib.elem unit booted.after) [
          "multi-user.target"
          "sshd.service"
          "host-key-published.service"
          "user@1000.service"
        ]
        && booted.serviceConfig.Restart == "on-failure"
        && lib.hasInfix "boot=$(</proc/sys/kernel/random/boot_id)" booted.script
        && lib.hasInfix "is-active mycelium-node.service " (script booted)
        && lib.hasInfix asksAttribute (script booted)
        && lib.hasInfix ''--data "$boot"'' booted.script
        && lib.hasInfix "http://169.254.169.254/computeMetadata/v1/instance/guest-attributes/room/boot" booted.script
      );

  # A machine given the module takes no account from its metadata: its
  # accounts are its configuration's alone, with OS Login, Google's guest
  # agent and the metadata's shutdown scripts off.
  a-made-machine-takes-no-account-from-its-metadata =
    holds "a-made-machine-takes-no-account-from-its-metadata"
      "A machine given gcp-node lets its accounts change once made, or runs OS Login, Google's guest agent or the metadata's shutdown scripts, so whoever holds the project's account could add an account or run as root by metadata."
      (
        !config.users.mutableUsers
        && !config.security.googleOsLogin.enable
        && !(config.systemd.services.google-guest-agent.enable or true)
        && !(config.systemd.services.google-shutdown-scripts.enable or true)
      );

  # And only root reaches its metadata server, at either address, but
  # for the names and the time every account's programs ask there.
  only-root-asks-a-made-machines-metadata =
    holds "only-root-asks-a-made-machines-metadata"
      "A machine given gcp-node lets an account other than root ask its metadata server, so what a node runs could read the project's metadata or write the attributes a host key is published in."
      (
        config.networking.nftables.enable
        && (config.networking.nftables.tables.metadata-to-root.enable or false)
        && config.networking.nftables.tables.metadata-to-root.family == "inet"
        && config.networking.nftables.tables.metadata-to-root.content == toRoot
      );

  # A machine given the module lets in by sshd only the keys node-keys
  # kept: sshd reads the kept folder's file for an account and no file in
  # a home, and node-keys runs once before sshd, asking the metadata by
  # its address with no proxy and no .curlrc, each ask ended in 5 s, the
  # run in 150 s, five starts at most in fifteen minutes, saying on the
  # console why it failed.
  a-made-machine-lets-in-only-the-keys-it-kept =
    holds "a-made-machine-lets-in-only-the-keys-it-kept"
      "A machine given gcp-node lets in a key node-keys didn't keep at its first boot, or its node-keys unit no longer runs once before sshd as it must, so whoever writes the VM's metadata later could be let in."
      (
        config.services.openssh.enable
        && !config.services.openssh.authorizedKeysInHomedir
        && config.services.openssh.authorizedKeysFiles == [ "/var/lib/mycelium-keys/%u" ]
        && unit.wantedBy == [ "sshd.service" ]
        && unit.before == [ "sshd.service" ]
        && unit.after == [ "network-online.target" ]
        && unit.wants == [ "network-online.target" ]
        && unit.unitConfig.StartLimitIntervalSec == 900
        && unit.unitConfig.StartLimitBurst == 5
        &&
          unit.serviceConfig == {
            Type = "oneshot";
            RemainAfterExit = true;
            ExecStart = lib.concatStringsSep " " [
              (lib.getExe (pkgs.callPackage ../node-keys/package.nix { }))
              "${attribute}"
              "/var/lib/mycelium-keys"
              "/run/current-system/sw/bin/mycelium"
              "120"
            ];
            Restart = "on-failure";
            RestartSec = 10;
            TimeoutStartSec = 150;
            StandardError = "journal+console";
          }
      );

  # What dates a made machine's kit (kit-made.nix), evaluated as
  # `core.lib.kitMade` gives it over stand-ins for a kit's sources:
  # it says the newest whichever it is, a source with no date counting
  # as older than any, and is refused where the newest is before 2020
  # began or none says a date, so no evaluation lays a date nobody
  # meant.
  a-made-machines-kit-is-dated-by-its-newest-source =
    let
      dated = lastModified: { inherit lastModified; };
      # What it says of the sources given: its count, or null where
      # evaluating it throws.
      says =
        sources:
        let
          said = builtins.tryEval (self.lib.kitMade sources);
        in
        if said.success then said.value else null;
      early = dated 1796774401;
      late = dated 1796774403;
    in
    holds "a-made-machines-kit-is-dated-by-its-newest-source"
      "What dates a made machine's kit no longer says the newest date among its sources, or takes a date from before 2020 began, so a kit would be ranked by a build's clock or by a date nobody meant."
      (
        says [
          late
          early
        ] == 1796774403
        &&
          says [
            early
            { }
            late
          ] == 1796774403
        &&
          says [
            (dated 1577836800)
            (dated 1)
          ] == 1577836800
        &&
          says [
            (dated 1577836799)
            (dated 315532800)
          ] == null
        && says [ { } ] == null
        && says [ ] == null
      );
}
