# Nix's side of a builder lent to the machine while its machine queue has
# builds one could take: Nix's build hook reads the builder's line from
# /run/nix-offload/machines once, as each build command starts, and an
# empty list keeps that whole command here. The account's nix-offload
# (home.nix) writes it, and the queue reads it to count the builder's room.
# The file is empty while nothing is lent, so Nix never waits on a builder
# that isn't there. Standing builders are in machines-with-standing alone,
# which only a build that names it reads. The lent builder's store, which
# a build sent there as a command reaches it by, is named in
# /run/nix-offload/store, and the
# builder being made in /run/nix-offload/lending, so the queue holds the
# builds it could take until the line is there.
#
# Root reaches the builder with a key of its own, made once here and never
# held in a Nix value; where the builder is, and how root's ssh gets there,
# is the machine's to say.
#
# Writing the file chooses the builders root's Nix trusts, whose outputs
# come back unsigned. That's a trusted user's power already, since Nix lets
# one name builders for any build, so only a trusted account may write it:
# the file then gives it nothing it didn't have.
#
# Once a machine says what `lines` trusts, root reads the lines from
# /run/nix-offload-lines instead, which an account of their own writes
# (src/lines.rs): it copies the lender's lines there, passing only those
# naming a builder it can vouch for, asking a standing one only for the
# systems and builds at once it's trusted with, so the lender's account
# needs no trust to keep root safe. A build reaches the standing builders then
# through a door of root's, /run/nix-offload-standing.sock, since Nix
# heeds builders named by a trusted account alone.
#
# An agent's build goes through a door of its own,
# /run/nix-offload-agents.sock, which names the lent builders for any build,
# so a compile an agent starts goes to a builder rather than onto the
# machine Joel works at. Twice on 30 November an
# agent's build ran here by mistake, at load 64 to 80. The door tells an
# agent's build from his only by the socket it comes through. The pi
# hosts point their conversations at it, by NIX_REMOTE, through
# `agentsDoor` (modules/pi/host.nix); the harness's fence clears
# NIX_REMOTE and names this door to a fenced command where the socket is
# its account's, else the sandboxes' door. A build goes to a lent builder
# while one has room, and runs here as before while none is lent or all are full,
# since Nix builds here what its builders decline. A caller with
# `NIX_CONFIG='max-jobs = 0'` never builds here: with no builder lent,
# what no cache holds is refused instead. A daemon takes each caller's
# max-jobs over a door's, so no door can hold it. Every build it sends,
# private work included, goes to the lent builders, as `nix-offload
# there` already sends private checks to them; the standing builders get
# only public work, so this door doesn't name them, root's copier keeps
# them and those beside out of the list it names, and only this door
# passes the credentials a private fetch needs.
#
# What `nix-offload there` built on a lent builder, as the lender's
# account, comes back through a third door of root's,
# /run/nix-offload-bring.sock: root copies it over its own link to the
# builder, the one its build hook takes outputs back on, whatever signs
# it. So Nix here trusts neither the account nor a key the builders sign
# with, which whatever reads a builder's secrets could sign anything
# with. The asker names a lender, the host key its store pins and store
# paths; the builder's store, its user and root's key are the settings'
# own, and root copies only from a builder its lent file vouches for
# now (offload/src/bring.rs). A machine that names `builderKeys` trusts
# those keys instead, and the account's own Nix copies back, checked.
{
  config,
  pkgs,
  lib,
  ...
}:
let
  keys = config.jitsusama.nix-offload.builderKeys;
  keysFile = "/run/nix-offload/builder-keys";
  lines = config.jitsusama.nix-offload.lines;
  linesFolder = "/run/nix-offload-lines";
  # Where every lender keeps its cloud token, named by its own folder
  # (src/cloud.rs): one folder, there from boot, so a fence hides every
  # lender's token by one name, a lender made later included.
  tokensFolder = "/run/nix-offload-tokens";
  # The list the agents' door names, which root's copier keeps every
  # standing and beside builder out of: named once, so the door and the
  # copier can't name different files.
  forAnyWork = "machines-for-anything";
  lineFiles = [
    "machines"
    "machines-with-standing"
    "machines-beside"
    forAnyWork
  ];
  offload = pkgs.callPackage ./offload/package.nix { };
  # The standing builders root proves, with no lines settings none.
  proven = if lines == null then [ ] else lines.standing;
  # The door to them: the Nix daemon's own command, taking its caller as
  # untrusted, as the sandboxes' door does (nix-daemon/nixos.nix), but run
  # as root and naming root's list of the standing builders, which the
  # daemon behind it heeds from root alone.
  standingDoor = "/run/nix-offload-standing.sock";
  doorNaming =
    options:
    builtins.concatStringsSep " " (
      [
        "${config.nix.package}/bin/nix"
        "--extra-experimental-features nix-command"
        "--extra-experimental-features daemon-trust-override"
        "--extra-experimental-features mounted-ssh-store"
      ]
      ++ options
      ++ [ "daemon --stdio --force-untrusted --process-ops" ]
    );
  door = doorNaming [ "--option builders @${linesFolder}/machines-with-standing" ];
  # The agents' door: the same command, naming the lent builders that take
  # any build, which an untrusted caller can't name itself. What builds
  # here is the caller's to say: a daemon takes each caller's max-jobs over
  # its own, trusted or not. On 30 November a door given `max-jobs 0`
  # still built a caller's derivation here, and a caller's own
  # `max-jobs = 0` refused it. So a caller coming through it with
  # `max-jobs = 0` has anything no lent builder takes refused, and one
  # without, as the pi hosts' conversations come for now, builds it here.
  agentsDoor = "/run/nix-offload-agents.sock";
  # Root's door for what `there` built on a lent builder, where
  # offload/src/bring.rs asks.
  bringDoor = "/run/nix-offload-bring.sock";
  impureNames = config.jitsusama.nix-daemon.untrustedImpureEnvNames or [ ];
  agentsDoorCommand = doorNaming [ "--option builders @${linesFolder}/${forAnyWork}" ];
  # A door's unit, one a connection, running `command`, passing the
  # credentials a private fetch needs where `credited` says so.
  doorService = description: command: credited: {
    inherit description;
    after = [ "nix-daemon.socket" ];
    # One unit a connection, gone once it ends, even failed, as the
    # sandboxes' door's are (modules/nix-daemon/nixos.nix says why).
    unitConfig.CollectMode = "inactive-or-failed";
    # A switch leaves each open connection to end by itself, on the
    # door it was opened through, and the next gets the new one. Its
    # unit changes with every nix-offload now, and a switch stops each
    # running unit of a changed template, which would end every build
    # an agent had going through a door. So a change to a door, a fix
    # to its Nix or its settings among them, reaches a connection held
    # open only once its caller ends it or someone stops its unit by
    # hand (`systemctl stop 'nix-offload-*@*'`).
    restartIfChanged = false;
    # Through the daemon, said rather than left to Nix finding the store
    # unwritable, since root could open the store itself and build here,
    # outside the daemon's slice and settings.
    environment = {
      NIX_REMOTE = "daemon";
      # A home it may read, since root's is hidden.
      HOME = "/var/empty";
    }
    # The credentials a private download needs pass as through the
    # sandboxes' door, by the names the machine gives the daemon
    # (modules/nix-daemon/nixos.nix), or a private fetch through the
    # agents' door would fail. A machine without that module names none.
    # The standing door passes none: its builders get only public work,
    # and a credential passed may ride a fetch to them.
    // lib.optionalAttrs (credited && impureNames != [ ]) {
      NIX_CONFIG = "untrusted-impure-env-names = ${builtins.concatStringsSep " " impureNames}";
    };
    serviceConfig = {
      # Run by nix-offload, which ends clean where the daemon ended 1
      # for its caller's leaving, as a build stopped mid-way leaves it:
      # on 7 December two dozen such were told as failed units in a day.
      # A daemon that ends 1 with its caller still there, or having said
      # an error other than a caller's leaving, fails its unit as before,
      # so a door shut to everyone is still told (offload/src/door.rs).
      ExecStart = "${lib.getExe offload} door -- ${command}";
      StandardInput = "socket";
      StandardOutput = "socket";
      StandardError = "journal";
      ProtectSystem = "strict";
      ProtectHome = true;
      PrivateTmp = true;
      PrivateNetwork = true;
      RestrictAddressFamilies = "AF_UNIX";
      NoNewPrivileges = true;
      # It needs only the daemon's socket, and stays root so the daemon
      # heeds the builders it names.
      CapabilityBoundingSet = "";
      RestrictSUIDSGID = true;
      LockPersonality = true;
      SystemCallFilter = "@system-service";
    };
  };
  # What src/lines.rs reads, as JSON.
  linesSettings = {
    from = "/run/nix-offload";
    into = linesFolder;
    files = lineFiles;
    inherit forAnyWork;
    key = "/etc/nix/offload_ed25519";
    inherit (lines)
      project
      prefix
      zones
      images
      ;
    startupScript = if lines.startupScript == null then null else "${lines.startupScript}";
    hookKey = "/etc/nix/offload_ed25519.pub";
    standing = map (builder: {
      inherit (builder)
        uri
        key
        hostKey
        systems
        maxJobs
        ;
    }) lines.standing;
    lent = map (builder: {
      inherit (builder) uri;
      instance = "${builder.folder}/instance";
      token = "${tokensFolder}/${baseNameOf builder.folder}";
    }) lines.lent;
    gcloud = lib.getExe' lines.gcloud "gcloud";
  };
in
{
  options.jitsusama.nix-offload.account = lib.mkOption {
    type = lib.types.str;
    description = "The account whose nix-offload lends the builder, and so writes its line.";
  };

  # Read by the pi hosts (modules/pi/host.nix), which point their
  # conversations' Nix at it, so an agent's build goes to a lent builder
  # rather than onto the machine Joel works at.
  options.jitsusama.nix-offload.agentsDoor = lib.mkOption {
    type = lib.types.nullOr lib.types.str;
    readOnly = true;
    default = if lines == null then null else agentsDoor;
    defaultText = lib.literalExpression ''if lines == null then null else "${agentsDoor}"'';
    description = ''
      The socket of the agents' door to the lent builders, or null where
      `lines` is unset and there is none. Set by the module, never by a
      machine.
    '';
  };

  options.jitsusama.nix-offload.builderKeys = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    default = [ ];
    example = [ "builders-1:AAAA...=" ];
    description = ''
      The public keys the lent builders sign what they build with. Nix
      here trusts them, so whoever holds one's private half can sign
      anything into this store: name only a key nothing but the builders
      can read. With any named, the account's own Nix copies what
      `nix-offload there` built on a lent builder back into this store,
      and only when it's signed. With none, Nix here trusts no builder's
      key: where `lines` is set, root brings it back over its own link to
      the builder, whatever signs it, as its build hook takes what it
      sends there; where `lines` is unset, the account's Nix takes it
      unchecked, as an account Nix trusts may.
    '';
  };

  options.jitsusama.nix-offload.lines = lib.mkOption {
    type = lib.types.nullOr (
      lib.types.submodule {
        options = {
          project = lib.mkOption {
            type = lib.types.str;
            description = "The cloud project lent builders are made in.";
          };
          prefix = lib.mkOption {
            type = lib.types.str;
            example = "offload-";
            description = "What every lent builder's instance name starts with.";
          };
          zones = lib.mkOption {
            type = lib.types.listOf lib.types.str;
            description = "The zones a lent builder may be made in.";
          };
          startupScript = lib.mkOption {
            type = lib.types.nullOr lib.types.path;
            default = null;
            description = ''
              The startup script every lent builder is made with. An instance
              running any other, started again or changed since root first
              trusted it, whose audit log holds more than its making, or in a
              project setting metadata its own doesn't override, lends
              nothing. Each lent token must read the project's Admin Activity
              audit log. Unset, a lent builder is trusted on its host key
              alone, which anything able to change the instance can get
              round, and the machine warns so.
            '';
          };
          images = lib.mkOption {
            type = lib.types.listOf lib.types.str;
            default = [ ];
            example = [ "https://compute.example/projects/debian-cloud/global/images/debian-12-" ];
            description = "What a lent builder's boot disk's source image may start with.";
          };
          lent = lib.mkOption {
            type = lib.types.listOf (
              lib.types.submodule {
                options.uri = lib.mkOption {
                  type = lib.types.str;
                  example = "ssh-ng://nix-offload?compress=true";
                  description = "The URI its lender's lines name it by, whole.";
                };
                options.folder = lib.mkOption {
                  type = lib.types.str;
                  example = "/run/nix-offload";
                  description = ''
                    Its lender's folder, where the lender names its instance in
                    `instance`, `<name> <zone>`. The token gcloud asks with is
                    in /run/nix-offload-tokens, named by this folder's own name.
                  '';
                };
              }
            );
            description = "The lent builders whose lines may reach root, the first's and its stand-ins'.";
          };
          standing = lib.mkOption {
            type = lib.types.listOf (
              lib.types.submodule {
                options.uri = lib.mkOption { type = lib.types.str; };
                options.key = lib.mkOption { type = lib.types.str; };
                options.hostKey = lib.mkOption {
                  type = lib.types.str;
                  description = "Its host key as its line carries it, in base64.";
                };
                options.systems = lib.mkOption {
                  type = lib.types.nonEmptyListOf lib.types.str;
                  default = [ pkgs.stdenv.hostPlatform.system ];
                  description = ''
                    The systems it builds for; root proves it with the first, and passes no
                    line asking it for another.
                  '';
                };
                options.maxJobs = lib.mkOption {
                  type = lib.types.nullOr lib.types.ints.positive;
                  default = null;
                  description = ''
                    The most builds at once a line may ask of it, or null for any number,
                    so a line can't give a small machine more than it holds.
                  '';
                };
              }
            );
            default = [ ];
            description = "The standing and beside builders whose lines may reach root.";
          };
          gcloud = lib.mkPackageOption pkgs "google-cloud-sdk" { };
        };
      }
    );
    default = null;
    description = ''
      What may reach root's Nix of the lender's lines. Set, root reads them
      from ${linesFolder}, which only an account of their own writes,
      passing a line only when it names one of these builders, a lent one
      with the host key the cloud gives for its instance, while the cloud
      says that instance is still as its maker made it: the startup script
      and image named here, no metadata that makes accounts, and root's
      own key for its hook. Unset, root reads
      the lender's own, and the lender's account must be trusted.
    '';
  };

  config = {
    warnings = lib.optional (lines != null && lines.startupScript == null) ''
      jitsusama.nix-offload.lines.startupScript is unset, so root trusts a
      lent builder on its host key alone, whatever its instance became.
    '';

    assertions =
      let
        account = config.jitsusama.nix-offload.account;
        user = config.users.users.${account} or { };
        groups = [ (user.group or "") ] ++ (user.extraGroups or [ ]);
        trusted = config.nix.settings.trusted-users;
      in
      [
        {
          assertion =
            lines != null || lib.elem account trusted || lib.any (group: lib.elem "@${group}" trusted) groups;
          message = ''
            jitsusama.nix-offload.account (${account}) writes the builders root's Nix
            trusts, so it must be one of nix.settings.trusted-users, unless
            jitsusama.nix-offload.lines says which of its lines may reach root.
          '';
        }
      ];

    # NixOS gives Nix no builders unless builds are distributed. Its own
    # nix.buildMachines would go to /etc/nix/machines, which this file takes
    # the place of, so a machine's other builders belong in it too.
    nix.distributedBuilds = true;
    nix.settings = {
      builders = if lines == null then "@/run/nix-offload/machines" else "@${linesFolder}/machines";
      # The builder fetches what a cache holds itself, rather than being
      # sent it from here.
      builders-use-substitutes = true;
      # Each build's cores travel with it: Nix sends a builder this
      # machine's own `cores`, and its daemon takes it over the builder's
      # (2.34's daemon.cc), so a builder's own setting never reaches what is
      # sent from here. At the default, 0, every build took all of a
      # 32-core builder: on 2 November make and ninja ran at -j32 beside
      # five VM tests, at load 136, and the VM tests ran past their
      # timeouts. Eight lets four big builds fill such a builder, and a
      # build here still has half of a 16-thread laptop.
      cores = lib.mkDefault 8;
      # What no builder takes builds here, two at a time. At the default,
      # one per thread, a build every builder declined could put sixteen
      # of eight cores each on a laptop: on 10 November a session's
      # `nix fmt` compiled the formatter's Rust here, beside the desktop.
      # An update's builds say their own, as update-to-main gives them.
      max-jobs = lib.mkDefault 2;
      extra-trusted-public-keys = lib.mkIf (keys != [ ]) keys;
    };

    # Nix's build hook gives up on a builder for the build it was asked
    # about the first time it can't connect (2.34's build-remote.cc), and
    # with no other builder that build fails. A lent builder's relay dials
    # its tunnel again for 25 s (offload's main.rs), but ssh gave up at the
    # 10 s a machine's ssh_config gives it: on 14 November an update lost
    # its builder on four tries running, three of them while a relay hung
    # up on a caller its tunnel was slow to answer. Given on the command
    # line, it outranks the config.
    systemd.services.nix-daemon.environment.NIX_SSHOPTS = "-o ConnectTimeout=30";

    # A builder near its end hands over to a successor, whose relay shares
    # the old one's port until the old one stops listening; a connection
    # waiting on that listener as it closes then goes to the successor's,
    # rather than being refused.
    boot.kernel.sysctl."net.ipv4.tcp_migrate_req" = 1;

    systemd.tmpfiles.rules = [
      "d /run/nix-offload 0755 ${config.jitsusama.nix-offload.account} - -"
      "f /run/nix-offload/machines 0644 ${config.jitsusama.nix-offload.account} - -"
      "f /run/nix-offload/machines-with-standing 0644 ${config.jitsusama.nix-offload.account} - -"
      "f /run/nix-offload/store 0644 ${config.jitsusama.nix-offload.account} - -"
      "f /run/nix-offload/lending 0644 ${config.jitsusama.nix-offload.account} - -"
    ]
    # The keys the lent builders sign with, root's, where `there` reads
    # whether its own Nix copies back what they built, checked: the
    # account's tools can't read the daemon's settings. Empty, `there`
    # asks root's door to bring it where one stands. Written anew at
    # every switch, empty too: /run outlives a switch, so a machine that
    # stopped naming keys would otherwise keep the file, and `there`
    # would go on copying, checked for keys Nix no longer trusts.
    ++ [
      (
        if keys == [ ] then
          "f+ ${keysFile} 0644 root root -"
        else
          "f+ ${keysFile} 0644 root root - ${toString keys}"
      )
    ]
    ++ [
      # The folder of a second lender, for VM tests alone, whose files only
      # the account's `there` reads: Nix is never given its builder.
      "d /run/nix-offload-vm 0755 ${config.jitsusama.nix-offload.account} - -"
      # And of a second for VM tests, for those past the room of one before
      # it, or to stand warm ahead of the runs after.
      "d /run/nix-offload-vm-more 0755 ${config.jitsusama.nix-offload.account} - -"
    ]
    # And of those past it, to the last lane offload/last-vm-lane.txt names
    # (home.nix's vmTests.extra lends to as many, and `there` looks in as
    # many, from the same file), which stay empty until one lends.
    ++ map (
      let
        account = config.jitsusama.nix-offload.account;
      in
      number: "d /run/nix-offload-vm-${toString number} 0755 ${account} - -"
    ) (lib.range 3 (lib.toInt (lib.fileContents ./offload/last-vm-lane.txt)))
    ++ [
      # And of a third, for what `there` sends while the first is full.
      "d /run/nix-offload-more 0755 ${config.jitsusama.nix-offload.account} - -"
      # Where runs say they want a lender to lend, a folder each by its
      # folder's name (src/there.rs): beside the lender folders rather than
      # in them, and named apart from them, since a fence gives its
      # commands those folders only to read, and this one to write.
      "d /run/offload-wants 0755 ${config.jitsusama.nix-offload.account} - -"
      # Every lender's cloud token, which the lines' account alone may
      # enter besides the lender's, and the files in it take its group.
      (
        if lines == null then
          "d ${tokensFolder} 0700 ${config.jitsusama.nix-offload.account} - -"
        else
          "d ${tokensFolder} 2750 ${config.jitsusama.nix-offload.account} nix-offload-lines -"
      )
    ]
    # The lines root reads, which only their own account writes.
    ++ lib.optionals (lines != null) (
      [ "d ${linesFolder} 0755 nix-offload-lines nix-offload-lines -" ]
      ++ map (file: "f ${linesFolder}/${file} 0644 nix-offload-lines nix-offload-lines -") lineFiles
      # The lent builders root vouches for, which the fence's ssh agent
      # reads, there from boot so a reader never finds it missing.
      ++ [ "f ${linesFolder}/lent 0644 nix-offload-lines nix-offload-lines -" ]
    );

    # The lender leaves the cloud token readable by this account alone,
    # through an ACL naming it, rather than being in its group: a process
    # joins a group only when its account next logs in, and until then
    # couldn't hand the token over (offload/src/cloud.rs).
    users.users.nix-offload-lines = lib.mkIf (lines != null) {
      isSystemUser = true;
      group = "nix-offload-lines";
    };
    users.groups.nix-offload-lines = lib.mkIf (lines != null) { };

    environment.etc."nix-offload/lines.json" = lib.mkIf (lines != null) {
      text = builtins.toJSON linesSettings;
    };

    systemd.services.nix-offload-lines = lib.mkIf (lines != null) {
      description = "Passes root's Nix only the builder lines it can vouch for";
      wantedBy = [ "multi-user.target" ];
      after = [
        "network-online.target"
        "systemd-tmpfiles-setup.service"
      ];
      wants = [ "network-online.target" ];
      restartTriggers = [ config.environment.etc."nix-offload/lines.json".source ];
      serviceConfig = {
        ExecStart = "${lib.getExe offload} lines --config /etc/nix-offload/lines.json";
        User = "nix-offload-lines";
        Group = "nix-offload-lines";
        Restart = "always";
        RestartSec = 5;
        # gcloud keeps its state here, never in a home, and lines notes
        # what root trusts, so a switch can carry it over (offload/src/carry.rs).
        StateDirectory = "nix-offload-lines";
        StateDirectoryMode = "0700";
        ReadWritePaths = [ linesFolder ];
        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateTmp = true;
        NoNewPrivileges = true;
        CapabilityBoundingSet = "";
        RestrictSUIDSGID = true;
        LockPersonality = true;
      };
    };

    # What passed at each commit, which a session that could remove the
    # files once removed all of them (offload/src/keep.rs). Only this
    # account writes them, when the account asks through the socket, which
    # adds whole lines or forgets one commit's; every account reads them.
    users.users.nix-offload-passed = {
      isSystemUser = true;
      group = "nix-offload-passed";
    };
    users.groups.nix-offload-passed = { };

    systemd.sockets.nix-offload-keep = {
      description = "Where the account asks for what passed to be kept";
      wantedBy = [ "sockets.target" ];
      socketConfig = {
        ListenStream = "/run/nix-offload-keep.sock";
        SocketUser = config.jitsusama.nix-offload.account;
        SocketMode = "0600";
      };
    };

    # Started by its socket and ended a minute after it was last asked, so
    # it costs nothing while idle.
    systemd.services.nix-offload-keep = {
      description = "Keeps what passed at each commit, removing none it's not told to";
      serviceConfig = {
        ExecStart = "${lib.getExe offload} keep --folder /var/lib/nix-offload-passed";
        User = "nix-offload-passed";
        Group = "nix-offload-passed";
        StateDirectory = "nix-offload-passed";
        StateDirectoryMode = "0755";
        UMask = "0022";
        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateTmp = true;
        PrivateNetwork = true;
        RestrictAddressFamilies = "AF_UNIX";
        NoNewPrivileges = true;
        CapabilityBoundingSet = "";
        RestrictSUIDSGID = true;
        LockPersonality = true;
        SystemCallFilter = "@system-service";
      };
    };

    # Proving a standing builder means handing the daemon a builder line,
    # which it takes only from an account it trusts, so root proves them
    # and the lender reads what it says (offload/src/standing.rs). Nothing
    # but root writes there, and anyone may read it.
    systemd.services.nix-offload-prove-standing = lib.mkIf (proven != [ ]) {
      description = "Proves, as root, that each standing builder still builds";
      wantedBy = [ "multi-user.target" ];
      after = [ "nix-daemon.socket" ];
      restartTriggers = [ config.environment.etc."nix-offload/lines.json".source ];
      path = [ config.nix.package ];
      environment = {
        # A home of its own, since root's is hidden and, with no capability
        # to pass over that, Nix looking there for channels fails.
        HOME = "/var/cache/nix-offload-standing";
        XDG_CACHE_HOME = "/var/cache/nix-offload-standing";
        # Through the daemon, said rather than left to Nix finding the store
        # unwritable, since a proof built in this process proves nothing.
        NIX_REMOTE = "daemon";
      };
      serviceConfig = {
        ExecStart = "${lib.getExe offload} prove-standing --config /etc/nix-offload/lines.json";
        Restart = "always";
        RestartSec = 5;
        RuntimeDirectory = "nix-offload-standing";
        RuntimeDirectoryMode = "0755";
        # A restart, a switch's among them, keeps what was last said, so the
        # lender never falls back meanwhile; a stopped prover's file goes
        # stale within three minutes and drops every builder anyway.
        RuntimeDirectoryPreserve = true;
        CacheDirectory = "nix-offload-standing";
        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateTmp = true;
        NoNewPrivileges = true;
        # It needs only the daemon's socket, and stays root so the daemon
        # trusts the lines it passes.
        CapabilityBoundingSet = "";
        PrivateNetwork = true;
        RestrictAddressFamilies = "AF_UNIX";
        SystemCallFilter = "@system-service";
      };
    };

    # A door to the standing builders for the lender's account, which
    # needn't be trusted to reach them. Each connection gets a daemon of
    # its own, root's, which takes the caller as untrusted, so it names no
    # builders and sets nothing a trusted user may, and passes each
    # operation to the Nix daemon naming root's list of the standing
    # builders: the builds stay the daemon's, in its slice under its
    # settings, and only go to more builders. The socket is in root's /run,
    # not the lender's folder, so only root could put another there, and
    # only the lender's account may open it.
    #
    # What it doesn't hold: any process of the account's may send any
    # derivation through it, whatever code it builds, and a sandbox's fence
    # is what keeps the account's sandboxed sessions from it. That only
    # changed-checks asks, and only for public checks (`stands-alone`), is
    # a convention, as it was while the account was trusted and named the
    # builders itself. And root's build hook takes what a builder sends
    # back unchecked, so what comes back is as sound as root's trust in
    # the builder, here as for every build root sends.
    systemd.sockets.nix-offload-standing = lib.mkIf (lines != null) {
      description = "The account's door to the standing builders, which trusts no one";
      wantedBy = [ "sockets.target" ];
      socketConfig = {
        ListenStream = standingDoor;
        Accept = true;
        SocketUser = config.jitsusama.nix-offload.account;
        SocketMode = "0600";
      };
    };

    systemd.services."nix-offload-standing@" = lib.mkIf (lines != null) (
      doorService "The Nix daemon, for one untrusted connection to the standing builders" door false
    );

    # The agents' door, the standing door's twin but for the builders it
    # names. Nothing comes through it unless a session's NIX_REMOTE names
    # it, so it changes nothing until a session does.
    systemd.sockets.nix-offload-agents = lib.mkIf (lines != null) {
      description = "The account's agents' door to the lent builders, which trusts no one";
      wantedBy = [ "sockets.target" ];
      socketConfig = {
        ListenStream = agentsDoor;
        Accept = true;
        SocketUser = config.jitsusama.nix-offload.account;
        SocketMode = "0600";
      };
    };

    systemd.services."nix-offload-agents@" = lib.mkIf (lines != null) (
      doorService "The Nix daemon, for one agent's link to lent builders" agentsDoorCommand true
    );

    # Root's door for what `nix-offload there` built on a lent builder. A
    # unit for each asking, root's, since only a trusted caller's copy is
    # taken unsigned, and only root reads the key of its link to the
    # builders. Only the lender's account may open it, in a folder only
    # root writes. It holds the asker to a builder root vouches for and
    # to store paths (offload/src/bring.rs); what it doesn't hold is what
    # such a builder's store holds, which is as sound as root's trust in
    # the builder, here as for every build root's hook sends.
    systemd.sockets.nix-offload-bring = lib.mkIf (lines != null) {
      description = "The account's door for what its lent builders built, which root brings back";
      wantedBy = [ "sockets.target" ];
      socketConfig = {
        ListenStream = bringDoor;
        Accept = true;
        SocketUser = config.jitsusama.nix-offload.account;
        SocketMode = "0600";
      };
    };

    systemd.services."nix-offload-bring@" = lib.mkIf (lines != null) {
      description = "Brings back, as root, what a lent builder built, for one asking";
      after = [ "nix-daemon.socket" ];
      # One unit an asking, gone once it ends, and left running by a
      # switch, which would end a copy part way, as the doors' are.
      unitConfig.CollectMode = "inactive-or-failed";
      restartIfChanged = false;
      # Nix, and the ssh it reaches the builder with.
      path = [
        config.nix.package
        pkgs.openssh
      ];
      environment = {
        # Through the daemon, which takes root's copy unsigned, said rather
        # than left to Nix finding the store unwritable.
        NIX_REMOTE = "daemon";
        # A home of its own, since root's is hidden.
        HOME = "/var/cache/nix-offload-bring";
        XDG_CACHE_HOME = "/var/cache/nix-offload-bring";
        # As long for a builder's first line as root's hook waits.
        inherit (config.systemd.services.nix-daemon.environment) NIX_SSHOPTS;
      };
      serviceConfig = {
        ExecStart = "${lib.getExe offload} bring --config /etc/nix-offload/lines.json";
        # The asking is read from the connection and answered on it, and
        # what else the unit says is the journal's.
        StandardInput = "socket";
        StandardOutput = "journal";
        StandardError = "journal";
        CacheDirectory = "nix-offload-bring";
        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateTmp = true;
        # The builder is behind a port of this machine's, so it keeps the
        # network, and takes no more than a socket and a connection there.
        RestrictAddressFamilies = "AF_UNIX AF_INET AF_INET6";
        NoNewPrivileges = true;
        # It needs only the daemon's socket and root's key, and stays root
        # so the daemon takes what it copies.
        CapabilityBoundingSet = "";
        RestrictSUIDSGID = true;
        LockPersonality = true;
        SystemCallFilter = "@system-service";
      };
    };

    # After /etc, which /etc/nix belongs to.
    system.activationScripts.nix-offload-key = {
      deps = [ "etc" ];
      text = ''
        if [ ! -e /etc/nix/offload_ed25519 ]; then
          ${pkgs.openssh}/bin/ssh-keygen -q -t ed25519 -N "" -C nix-offload \
            -f /etc/nix/offload_ed25519
        fi
      '';
    };
  };
}
