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
  # The module beside nixpkgs' own Compute Engine image, which a made
  # machine is built as and which turns on what the module turns off:
  # alone, a machine has no OS Login or guest agent for it to force off.
  node = bareNixos [
    self.nixosModules.gcp-node
    ../gcp-image/as-compute-image.nix
    { jitsusama.gcp-node.declared = declared; }
  ];
  inherit (node) config pkgs;
  unit = config.systemd.services.node-keys;
  # What the checks' machine declares: no agents, and the three fences
  # a made machine declares, so a word node-said wrote under one shows.
  declared = {
    agents = [ ];
    fence = {
      strict = { };
      fence = { };
      none = { };
    };
  };
  # node-said as the machine builds it, which its unit must run.
  nodeSaid = import ./node-said.nix { inherit pkgs; };
  # The same program over a stand-in metadata server and that
  # declaration as a file, for the test to run all node-said.nix makes
  # of it, the server it asks included; given `also`, over a system that
  # declares that too. The file is written out, its fences in the order
  # the test reads them back in, which builtins.toJSON would sort.
  nodeSaidOver =
    also:
    import ./node-said.nix {
      inherit pkgs;
      curl = pkgs.writeShellScriptBin "curl" (builtins.readFile ./metadata-stands-in.sh);
      # Each start of the node again is a line in the file the test
      # names, so the test counts them, and no manager of the builder's
      # is asked.
      restartsNode = ''printf 'again\n' >>"''${restarted:?}"'';
      declared = pkgs.writeText "declared.json" ''
        {"agents":[],"fence":{"strict":{},"fence":{},"none":{}}${also}}
      '';
    };
  # How the machine asks its guest attributes, with no .curlrc and no
  # proxy, as plain words to look for in a unit's script.
  asksAttribute = builtins.unsafeDiscardStringContext "${lib.getExe pkgs.curl} -q --noproxy '*' -fsS --max-time 30";
  script = unit: builtins.unsafeDiscardStringContext unit.script;
  said = config.systemd.services.node-said;
  published = config.systemd.services.host-key-published;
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
          ${lib.getExe (nodeSaidOver "")} ${config.i18n.defaultLocale} \
          ${lib.getExe (nodeSaidOver '',"system":"later"'')}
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
  # two minutes after boot and each minute on; and the node's account's
  # manager started again when it fails.
  a-made-machine-says-its-own-key-and-its-node =
    holds "a-made-machine-says-its-own-key-and-its-node"
      "A machine given gcp-node no longer publishes its host key or its node's word as it must, so its maker could link to a machine it can't tell, or never hear that its node is down."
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
}
