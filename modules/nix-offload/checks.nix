# The checks of nix-offload, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
onLinux {
  # When a builder is asked for and given back, from the queue's jobs, the
  # builder's line and the journal, its tests run as it builds.
  nix-offload-decides-when = pkgs.callPackage ./offload/package.nix { };

  # The dev shell's cargo, built over a stand-in that says its words, sends
  # only an agent's through nix-offload, and built over cargo itself, finds
  # the shell's subcommands ahead of its home's (tests/ says each case).
  agents-cargo-goes-through-nix-offload =
    let
      cargo = pkgs.writeShellScriptBin "cargo" ''printf '%s\n' cargo "$@"'';
      shim = pkgs.callPackage ./cargo.nix { inherit cargo; };
      real = pkgs.callPackage ./cargo.nix { };
    in
    pkgs.runCommandLocal "agents-cargo-goes-through-nix-offload" { } ''
      ${lib.getExe pkgs.bash} ${./tests/agents-cargo-goes-through-nix-offload.sh} \
        ${lib.getExe shim} ${lib.getExe cargo} ${lib.getExe real}
      touch $out
    '';

  # What a switch leaves where a grant for the machines nearby is read,
  # from each thing that may stand there (tests/ says each case).
  the-grants-folder-stays-its-own = pkgs.runCommandLocal "the-grants-folder-stays-its-own" { } ''
    PATH=${lib.makeBinPath [ pkgs.fakeroot ]}:$PATH \
      ${lib.getExe pkgs.bash} ${./tests/the-grants-folder-stays-its-own.sh} ${./keep-granted.sh}
    touch $out
  '';

  # A machine declared to build for itself has the file nix-offload reads
  # for it, saying where a fifth gate goes in its first line, and one that
  # declares nothing has none: made by hand it was lost with the machine,
  # and nothing said who had made it.
  nix-offload-builds-itself-is-declared =
    let
      file =
        settings:
        (account (bareNixos [
          {
            home-manager.users.someone = {
              imports = [ self.homeModules.nix-offload ];
              jitsusama.nix-offload = settings;
            };
          }
        ])).xdg.configFile."nix-offload/builds-itself" or null;
    in
    holds "nix-offload-builds-itself-is-declared"
      (
        "a machine declared to build for itself has no file saying so, or the file doesn't "
        + "open with where a fifth gate goes, or a machine that declares nothing has the file."
      )
      (
        file { } == null
        && (file { buildsItself = ""; }).text == ""
        && (file { buildsItself = "the second gate's machine"; }).text == "the second gate's machine\n"
      );

  # A machine declared to send its builds away has the file nix-offload
  # reads for it, naming the program a run is handed to and what a refused
  # one is told, by the names offload/src/away.rs reads, and one that
  # declares nothing has none: with a name moved on either side, the
  # machine would build here again and say nothing. A machine can't say
  # both that it sends its builds away and that it builds for itself,
  # which a gate would read as leave to build on the machine a person
  # sits at.
  nix-offload-sends-away-is-declared =
    let
      home =
        settings:
        account (bareNixos [
          {
            home-manager.users.someone = {
              imports = [ self.homeModules.nix-offload ];
              jitsusama.nix-offload = settings;
            };
          }
        ]);
      file = settings: (home settings).xdg.configFile."nix-offload/sends-away" or null;
      refused =
        settings:
        lib.any (
          check: !check.assertion && lib.hasInfix "can't be set beside" check.message
        ) (home settings).assertions;
      said = settings: builtins.fromJSON (file { sendsAway = settings; }).text;
      named = {
        through = "/run/a/hand-over";
        says = "start the work elsewhere";
      };
    in
    holds "nix-offload-sends-away-is-declared"
      (
        "a machine declared to send its builds away has no file saying so, or the file doesn't "
        + "name its program and its words as `through` and `says`, or a machine that declares "
        + "nothing has the file, or one that says it builds for itself too isn't refused."
      )
      (
        file { } == null
        &&
          said { } == {
            through = null;
            says = "";
          }
        && said named == named
        && !refused { sendsAway = { }; }
        && refused {
          sendsAway = { };
          buildsItself = "";
        }
      );

  # A machine declared to hold sessions has the file nix-offload reads for
  # it, naming the marks that say it holds none now and what a run turned
  # away is told, by the names offload/src/changed/sessions.rs reads, and
  # one that declares nothing has none: with a name moved on either side,
  # a run would be evaluated beside the sessions again and say nothing.
  nix-offload-holds-sessions-is-declared =
    let
      said =
        settings:
        (account (bareNixos [
          {
            home-manager.users.someone = {
              imports = [ self.homeModules.nix-offload ];
              jitsusama.nix-offload = settings;
            };
          }
        ])).xdg.configFile."nix-offload/holds-sessions".text or null;
      named = {
        unless = [
          "/run/kept-for-runs"
          "/run/lent-for-builds"
        ];
        says = "ask the machines kept for runs";
      };
    in
    holds "nix-offload-holds-sessions-is-declared"
      (
        "a machine declared to hold sessions has no file saying so, or the file doesn't name "
        + "its marks and its words as `unless` and `says`, or a machine that declares nothing "
        + "has the file."
      )
      (
        said { } == null
        &&
          builtins.fromJSON (said {
            holdsSessions = { };
          }) == {
            unless = [ ];
            says = "";
          }
        &&
          builtins.fromJSON (said {
            holdsSessions = named;
          }) == named
      );

  # With `lines` set, root's Nix reads its builders only from the folder
  # their own account writes, the service runs as that account with its
  # settings, and the lender's account needn't be trusted; unset, root
  # reads the lender's own and its account must be.
  nix-offload-lines-reach-root-alone =
    let
      machine =
        settings:
        bareNixos [
          self.nixosModules.nix-offload
          {
            users.users.someone = {
              isNormalUser = true;
              group = "users";
            };
            jitsusama.nix-offload = {
              account = "someone";
            }
            // settings;
          }
        ];
      lined = machine {
        lines = {
          project = "a-lab";
          prefix = "a-builder-";
          zones = [ "a-zone" ];
          startupScript = pkgs.writeText "startup-script" "echo a builder\n";
          images = [ "https://compute.example/images/a-" ];
          lent = [
            {
              uri = "ssh-ng://nix-offload?compress=true";
              folder = "/run/nix-offload";
            }
          ];
          standing = [
            {
              uri = "ssh-ng://a-standing-builder";
              key = "/etc/nix/offload_ed25519";
              hostKey = "SG9zdA==";
              systems = [
                "x86_64-linux"
                "aarch64-linux"
              ];
              maxJobs = 4;
            }
          ];
        };
      };
      bare = machine { };
      failing = config: lib.filter (assertion: !assertion.assertion) config.assertions;
      service = lined.config.systemd.services.nix-offload-lines.serviceConfig;
      # Read, not built: the settings name gcloud's store path, which
      # fromJSON won't take with its context.
      read = builtins.fromJSON (
        builtins.unsafeDiscardStringContext lined.config.environment.etc."nix-offload/lines.json".text
      );
    in
    holds "nix-offload-lines-reach-root-alone"
      (
        "with lines set, root's Nix reads builders the lender's account writes, "
        + "or the service doesn't run as its own account with its settings, "
        + "or a standing builder's systems and most builds at once don't reach the copier, "
        + "or the folder isn't that account's alone, or the lender's account must still be trusted; "
        + "or, unset, an untrusted lender's account is let through."
      )
      (
        lined.config.nix.settings.builders == "@/run/nix-offload-lines/machines"
        && service.User == "nix-offload-lines"
        && lib.hasSuffix " lines --config /etc/nix-offload/lines.json" service.ExecStart
        &&
          read.lent == [
            {
              uri = "ssh-ng://nix-offload?compress=true";
              instance = "/run/nix-offload/instance";
              token = "/run/nix-offload-tokens/nix-offload";
            }
          ]
        &&
          read.standing == [
            {
              uri = "ssh-ng://a-standing-builder";
              key = "/etc/nix/offload_ed25519";
              hostKey = "SG9zdA==";
              systems = [
                "x86_64-linux"
                "aarch64-linux"
              ];
              maxJobs = 4;
            }
          ]
        && read.hookKey == "/etc/nix/offload_ed25519.pub"
        && lib.hasSuffix "-startup-script" read.startupScript
        && read.images == [ "https://compute.example/images/a-" ]
        && lib.elem "d /run/nix-offload-lines 0755 nix-offload-lines nix-offload-lines -" lined.config.systemd.tmpfiles.rules
        && lib.elem "d /run/nix-offload-tokens 2750 someone nix-offload-lines -" lined.config.systemd.tmpfiles.rules
        && failing lined.config == [ ]
        && bare.config.nix.settings.builders == "@/run/nix-offload/machines"
        && failing bare.config != [ ]
      );

  # Root's ssh waits for a builder's first line longer than a relay goes on
  # dialling its tunnel for it, so a tunnel slow to open under load costs
  # the build a wait, not its builder.
  nix-offload-root-outwaits-the-relay =
    let
      machine = bareNixos [
        self.nixosModules.nix-offload
        {
          users.users.someone = {
            isNormalUser = true;
            group = "users";
          };
          jitsusama.nix-offload.account = "someone";
        }
      ];
      # The seconds the last line of `text` that `pattern` matches gives,
      # line by line, since a regex's `.` may not cross a line.
      seconds =
        pattern: text:
        lib.foldl' (
          found: line:
          let
            matched = builtins.match pattern line;
          in
          if matched == null then found else lib.toInt (builtins.head matched)
        ) 0 (lib.splitString "\n" text);
      root = seconds ".*-o ConnectTimeout=([0-9]+).*" (
        machine.config.systemd.services.nix-daemon.environment.NIX_SSHOPTS or ""
      );
      relay = seconds " *within: Duration::from_secs\\(([0-9]+)\\)," (
        builtins.readFile ./offload/src/main.rs
      );
    in
    holds "nix-offload-root-outwaits-the-relay"
      "root's ssh gives a builder ${toString root} s, no longer than its relay's ${toString relay} s"
      (relay > 9 && root > relay);

  # The door to the standing builders answers as Nix's daemon and takes its
  # caller as untrusted, run as its unit runs it, over a store of its own,
  # and names root's list of them; only the lender's account may open it,
  # in a folder only root writes. The agents' door holds to the same,
  # naming the lent builders that take any build and never the standing
  # ones, and alone passes the credentials a private fetch needs. A Nix
  # that renames a flag or a feature they need leaves a door shut, or
  # worse, open to a trusted caller. And each door's command ends 0 for
  # a caller that leaves before a word, where its daemon alone ends
  # otherwise, and fails when its daemon is given a flag it doesn't know,
  # so a caller's leaving isn't told as a failed unit and a door that
  # can't start still is. A stand-in that ends 1 with its caller still
  # there fails too, and one that prints its names has only those the
  # door was given. A caller gone mid-build is the VM test's, through
  # the unit itself (tests/vm/admin/offload-lines-vm-test.py).
  nix-offload-standing-door-trusts-no-one =
    let
      lender = {
        users.users.someone = {
          isNormalUser = true;
          group = "users";
        };
        jitsusama.nix-offload = {
          account = "someone";
          lines = {
            project = "a-lab";
            prefix = "a-builder-";
            zones = [ "a-zone" ];
            startupScript = pkgs.writeText "startup-script" "echo a builder\n";
            images = [ "https://compute.example/images/a-" ];
          };
        };
      };
      lined = bareNixos [
        self.nixosModules.nix-offload
        lender
      ];
      # The agents' door passes the credentials the daemon's names let
      # through, as the sandboxes' door does, or a private fetch through it
      # fails; the standing door passes none, since its builders get only
      # public work. Its doors' commands are also the ones run below for a
      # caller's leaving, so the Nix that ends there is the machines' own.
      credited =
        (bareNixos [
          self.nixosModules.nix-daemon
          self.nixosModules.nix-offload
          lender
          { jitsusama.nix-daemon.untrustedImpureEnvNames = [ "NIX_LISTED" ]; }
        ]).config;
      configOf = name: credited.systemd.services."${name}@".environment.NIX_CONFIG or "";
      passes = name: configOf name == "untrusted-impure-env-names = NIX_LISTED";
      doorOf = name: lined.config.systemd.services."${name}@";
      linesFolder = "/run/nix-offload-lines";
      # Whether the door `name` listens at `path`, one connection at a time,
      # opened by the lender's account alone, and runs as root through the
      # daemon naming the builders in `list`, left running by a switch:
      # its unit changes with every nix-offload, and a switch that
      # restarted it would end each build going through it.
      opens =
        name: path: list:
        let
          socket = lined.config.systemd.sockets.${name}.socketConfig;
          door = doorOf name;
        in
        socket.ListenStream == path
        && socket.Accept
        && socket.SocketUser == "someone"
        && socket.SocketMode == "0600"
        && !(door.serviceConfig ? User)
        && !door.restartIfChanged
        && door.environment.NIX_REMOTE == "daemon"
        && lib.hasInfix " --option builders @${linesFolder}/${list} " door.serviceConfig.ExecStart;
      named =
        holds "nix-offload-doors-are-the-accounts"
          (
            "the door to the standing builders, or the agents' door, isn't root's, taking one "
            + "connection at a time, in a folder only root writes, opened by the lender's account "
            + "alone, or it doesn't name its list of builders through the daemon, or a switch "
            + "would restart it under the builds going through it."
          )
          (
            opens "nix-offload-standing" "/run/nix-offload-standing.sock" "machines-with-standing"
            && opens "nix-offload-agents" "/run/nix-offload-agents.sock" "machines-for-anything"
          );
      # The agents' door takes private work, which the standing builders
      # mustn't get, so it names the list for any work and no other: every
      # other list may hold a standing or beside builder, and root's copier
      # keeps them out of that one alone (src/lines.rs). A list is named by
      # `@`, and any setting naming builders holds the word, `--builders`
      # and `extra-builders` too, so one of each, from any folder, is the
      # one list for any work: the one the copier's own settings say it
      # keeps every standing and beside builder out of. A harmless setting
      # holding the word, as builders-use-substitutes, fails it too, which
      # fails closed. Its name is a plain file's, as the copier refuses any
      # other: `../x` would point the door outside the copier's folder, a
      # `;` or `#` would have Nix read a builder or a comment after it, and
      # `lent` or a `.` would name a file the copier writes itself. A store
      # named in it would build wherever that store is, so none is, but the
      # store paths the command runs. Nix reads settings from the door's
      # environment too, through NIX_CONFIG, NIX_USER_CONF_FILES,
      # NIX_CONF_DIR or XDG_CONFIG_DIRS, so the unit's Environment lines
      # set no name but those it must, its NIX_CONFIG, with credentials
      # passed or not, names no builders, include or store, and it reads no
      # file of names. A door breaking each is refused, so it's seen to
      # catch what it's for. This reads what the module sets, and Nix has
      # more ways in than a scan can follow (files, hooks, the manager's
      # environment), so it is the early word: what proves the door never
      # offers a standing builder is a build through it, in
      # vm-root-builds-only-where-it-trusts.
      apartIn =
        config:
        let
          door = config.systemd.services."nix-offload-agents@";
          command = door.serviceConfig.ExecStart;
          setting = door.environment.NIX_CONFIG or "";
          unit = config.systemd.units."nix-offload-agents@.service".text or "";
          named = lib.concatMap (
            line:
            let
              name = builtins.match "Environment=\"?([A-Za-z0-9_]+)=.*" line;
            in
            if name == null then [ ] else name
          ) (lib.splitString "\n" unit);
          needed = [
            "HOME"
            "LOCALE_ARCHIVE"
            "NIX_CONFIG"
            "NIX_REMOTE"
            "PATH"
            "TZDIR"
          ];
          copiersSettings = config.environment.etc."nix-offload/lines.json".text;
          copied = builtins.fromJSON (builtins.unsafeDiscardStringContext copiersSettings);
          once = word: builtins.length (lib.splitString word command) == 2;
          # `--store x`, `--store=x` or `--option store x`, and the same
          # of eval-store; mounted-ssh-store, a feature, names none.
          storeNamed =
            word:
            builtins.elem (lib.removePrefix "--" (lib.head (lib.splitString "=" word))) [
              "store"
              "eval-store"
            ];
        in
        lib.hasInfix " builders @${copied.into}/${copied.forAnyWork} " command
        && builtins.elem copied.forAnyWork copied.files
        && builtins.match "[A-Za-z0-9_-]+" copied.forAnyWork != null
        && copied.forAnyWork != "lent"
        && once "@"
        && once "builders"
        && !lib.any storeNamed (lib.splitString " " command)
        && !lib.hasInfix "builders" setting
        && !lib.hasInfix "include" setting
        && !lib.hasInfix "store" setting
        && lib.hasInfix "ExecStart=" unit
        && lib.all (name: builtins.elem name needed) named
        && !lib.hasInfix "EnvironmentFile=" unit;
      leakedBy =
        module:
        (bareNixos [
          self.nixosModules.nix-offload
          lender
          module
        ]).config;
      leaked = unit: leakedBy { systemd.services."nix-offload-agents@" = unit; };
      started = (doorOf "nix-offload-agents").serviceConfig.ExecStart;
      startedWith = more: leaked { serviceConfig.ExecStart = lib.mkForce "${started} ${more}"; };
      standingNamed =
        lib.replaceStrings [ "/machines-for-anything " ] [ "/machines-with-standing " ]
          started;
      apart =
        holds "nix-offload-agents-door-names-no-standing-builder"
          (
            "the agents' door names a list other than the one the copier keeps standing "
            + "builders out of, or more than one, or this check takes a door that does."
          )
          (
            apartIn lined.config
            && apartIn credited
            && !lib.any apartIn [
              (startedWith "--option substituters @/x")
              (startedWith "--option extra-builders ssh-ng://x")
              (startedWith "--store ssh-ng://x")
              (leaked { serviceConfig.ExecStart = lib.mkForce standingNamed; })
              (leaked { environment.NIX_CONFIG = lib.mkForce "builders = @/x"; })
              (leaked { environment.NIX_CONFIG = lib.mkForce "include /x"; })
              (leaked { environment.NIX_CONFIG = lib.mkForce "store = ssh-ng://x"; })
              (leaked { environment.NIX_USER_CONF_FILES = "/x"; })
              (leaked { serviceConfig.EnvironmentFile = "/x"; })
            ]
          );
      credits = holds "nix-offload-only-the-agents-door-passes-credentials" (
        "the agents' door doesn't pass the impure-env names the daemon takes from an "
        + "untrusted caller, or the standing door passes some."
      ) (standingThere && configOf "nix-offload-standing" == "" && passes "nix-offload-agents");
      # A unit gone would pass none too, so it must be there.
      standingThere = credited.systemd.services ? "nix-offload-standing@";
      trustsNoOne = name: ''
        ${lib.getExe pkgs.bash} ${../nix-daemon/tests/the-sandboxes-door-trusts-no-one.sh} \
          ${lib.getExe' pkgs.systemd "systemd-socket-activate"} \
          ${lib.getExe' lined.config.nix.package "nix"} \
          ${(doorOf name).serviceConfig.ExecStart}
      '';
      leftClean = name: ''
        ${lib.getExe pkgs.bash} ${./tests/a-door-its-caller-left-ends-clean.sh} \
          ${credited.systemd.services."${name}@".serviceConfig.ExecStart}
      '';
    in
    # Kept in Nix because it only joins the store paths of the two doors'
    # starts and their held checks; the trust test itself is its own script.
    pkgs.runCommandLocal "nix-offload-standing-door-trusts-no-one" { } ''
      test -e ${named}
      test -e ${apart}
      test -e ${credits}
      # A folder each, so the second door's wait can't pass on the first's
      # socket before it listens.
      mkdir standing agents
      cd standing
      ${trustsNoOne "nix-offload-standing"}
      ${leftClean "nix-offload-standing"}
      cd ../agents
      ${trustsNoOne "nix-offload-agents"}
      ${leftClean "nix-offload-agents"}
      touch $out
    '';

  # What `nix-offload there` built on a lent builder comes back by root,
  # so Nix here trusts no key a builder signs with. Read: root's door is
  # where the program asks, opened by the lender's account alone, one
  # unit an asking that a switch leaves running, through the daemon with
  # the settings the copier reads, and only where root has lines to vouch
  # by; with no key named Nix trusts none and the file `there` reads is
  # written empty, so one a switch left can't keep the account copying.
  # Run: the door's own command with the machine's Nix, between two
  # stores, takes a path nothing signed that a checked copy refuses, over
  # the settings' own link and held to the host key root vouches for, and
  # refuses a builder root doesn't vouch for before its ssh starts
  # (tests/ says each case). The real units, as the account, are the VM
  # test's (tests/vm/admin/offload-lines-vm-test.py).
  nix-offload-root-brings-back-what-was-built =
    let
      machine =
        settings:
        (bareNixos [
          self.nixosModules.nix-offload
          {
            users.users.someone = {
              isNormalUser = true;
              group = "users";
            };
            jitsusama.nix-offload = {
              account = "someone";
            }
            // settings;
          }
        ]).config;
      lines = {
        project = "a-lab";
        prefix = "a-builder-";
        zones = [ "a-zone" ];
        startupScript = pkgs.writeText "startup-script" "echo a builder\n";
        images = [ "https://compute.example/images/a-" ];
        lent = [
          {
            uri = "ssh-ng://hook@nix-offload?compress=true";
            folder = "/run/nix-offload";
          }
        ];
      };
      lined = machine { inherit lines; };
      keyed = machine {
        inherit lines;
        builderKeys = [ "builders-1:AAAA" ];
      };
      bare = machine { };
      socket = lined.systemd.sockets.nix-offload-bring.socketConfig;
      door = lined.systemd.services."nix-offload-bring@";
      started = door.serviceConfig.ExecStart;
      # Where the program asks, line by line, since a regex's `.` may not
      # cross a line.
      asked = lib.concatMap (
        line:
        let
          found = builtins.match "pub const SOCKET: &str = \"(.+)\";" line;
        in
        if found == null then [ ] else found
      ) (lib.splitString "\n" (builtins.readFile ./offload/src/bring.rs));
      # Read, not built: the settings name gcloud's store path, which the
      # run needs nothing of.
      settings = pkgs.writeText "lines.json" (
        builtins.unsafeDiscardStringContext lined.environment.etc."nix-offload/lines.json".text
      );
      wired =
        holds "nix-offload-root-brings-back-is-wired"
          (
            "root's door for what a lent builder built isn't where the program asks, or isn't the "
            + "lender's account's alone, one unit an asking, root's, through the daemon with the "
            + "copier's settings, left running by a switch; or it stands on a machine with no lines to "
            + "vouch by; or a machine naming no builder's key still trusts one, or leaves the file "
            + "`there` reads as a switch found it."
          )
          (
            asked == [ socket.ListenStream ]
            && socket.Accept
            && socket.SocketUser == "someone"
            && socket.SocketMode == "0600"
            && !(door.serviceConfig ? User)
            && !door.restartIfChanged
            && door.serviceConfig.StandardInput == "socket"
            && door.environment.NIX_REMOTE == "daemon"
            && door.environment.NIX_SSHOPTS == lined.systemd.services.nix-daemon.environment.NIX_SSHOPTS
            && lib.hasSuffix " bring --config /etc/nix-offload/lines.json" started
            && !(bare.systemd.sockets ? nix-offload-bring)
            && !(bare.systemd.services ? "nix-offload-bring@")
            && !(lined.nix.settings ? extra-trusted-public-keys)
            && lib.elem "f+ /run/nix-offload/builder-keys 0644 root root -" lined.systemd.tmpfiles.rules
            && keyed.nix.settings.extra-trusted-public-keys == [ "builders-1:AAAA" ]
            && lib.elem "f+ /run/nix-offload/builder-keys 0644 root root - builders-1:AAAA" keyed.systemd.tmpfiles.rules
          );
    in
    # Kept in Nix because it only joins the door's start, the machine's
    # settings and the held check; the run itself is its own script.
    pkgs.runCommandLocal "nix-offload-root-brings-back-what-was-built"
      {
        nativeBuildInputs = [ lined.nix.package ];
      }
      ''
        test -e ${wired}
        ${lib.getExe pkgs.bash} ${./tests/root-brings-back-what-a-builder-built.sh} \
          ${lib.getExe' pkgs.systemd "systemd-socket-activate"} \
          ${lib.getExe pkgs.socat} ${lib.getExe pkgs.jq} ${settings} \
          ${started}
        touch $out
      '';

  # clippy finds nothing in nix-offload, its tests included.
  nix-offload-passes-clippy = passesClippy "nix-offload-passes-clippy" (
    pkgs.callPackage ./offload/package.nix { }
  );

  # A switch that changes a lender's unit reloads it rather than restarting
  # it, and the lender's own end starts the new one, handing over through
  # helpers that outlast the unit; nix-offload-decides-when holds when and
  # how. A VM lender runs
  # for each of vmTests.extra and no more. Every VM lender, and no other,
  # warms each builder it stands, by default with a check core still has.
  nix-offload-lenders-outlive-a-switch =
    let
      home = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.users.someone = {
            imports = [ self.homeModules.nix-offload ];
            jitsusama.nix-offload = {
              helper = pkgs.writeShellScript "a-helper" "";
              vmTests = {
                prefix = "a-vm-";
                more.prefix = "a-vm2-";
                extra = [ { prefix = "a-vm3-"; } ];
              };
              more.prefix = "a-more-";
            };
          };
        }
      ]);
      lenders = map (name: home.systemd.user.services.${name}) [
        "nix-offload"
        "nix-offload-vm"
        "nix-offload-vm-more"
        "nix-offload-vm-3"
        "nix-offload-more"
      ];
      warm = home.jitsusama.nix-offload.vmTests.warm;
      started = unit: lib.concatStringsSep " " (lib.toList unit.Service.ExecStart);
      warms = unit: lib.hasInfix " --warm " (started unit);
      named = lib.all (
        installable:
        lib.any (check: lib.hasSuffix "#checks.x86_64-linux.${check}.driver" installable) (
          lib.attrNames self.checks.x86_64-linux
        )
      ) warm;
      reloads =
        unit:
        unit.Unit.X-ReloadIfChanged
        && lib.hasSuffix " -HUP $MAINPID" unit.Service.ExecReload
        && unit.Service.RestartForceExitStatus == "75 100"
        && unit.Service.SuccessExitStatus == "75 100"
        && lib.hasInfix " --outlasting " (started unit);
    in
    holds "nix-offload-lenders-outlive-a-switch"
      (
        "a switch restarts a lender, cutting every build its builder runs, "
        + "or a lender that ends superseded isn't started again, "
        + "or its helpers don't outlast it to hand its builder over, "
        + "or a VM lender runs past those vmTests.extra names, "
        + "or a lender other than a VM one warms, or one doesn't, "
        + "or what warms a VM builder names a check core doesn't have."
      )
      (
        lib.all reloads lenders
        && !(home.systemd.user.services ? nix-offload-vm-4)
        && warm != [ ]
        && named
        && lib.all warms (lib.sublist 1 3 lenders)
        && !lib.any warms [
          (lib.head lenders)
          (lib.last lenders)
        ]
      );
}
# nix-offload builds for a Mac, which asks another machine to gate its
# commits. Its tests stay on Linux: they start a builder's services with
# setsid and systemd, which a Mac hasn't. check-descriptions/ holds only
# Linux's checks, so this one says what it proves here alone.
// lib.optionalAttrs pkgs.stdenv.hostPlatform.isDarwin {
  nix-offload-asks-from-a-mac = (pkgs.callPackage ./offload/package.nix { }).overrideAttrs {
    doCheck = false;
  };
}
