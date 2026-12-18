# The checks of a made machine's store: its signing as it was laid and
# its one collector. checks.nix gathers them with every other folder's,
# and says in its opening comment what each kind of check proves.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  self,
  ...
}:
let
  shared = import ../checks-machines.nix { inherit bareNixos self; };
  inherit (shared) least mycelium;
  inherit (shared.node) config pkgs;
  nix = config.nix.settings;
  signs = config.systemd.services.laid-store-signs;
  free = config.systemd.services.room-nix-free;
  collects = config.systemd.services.room-store-collects;
  makes = config.systemd.services.own-store-key;
  trusts = config.systemd.services.store-keys-trusted;
  # A machine given gcp-node and these words of its own key.
  keyed =
    ownKey:
    bareNixos [
      self.nixosModules.gcp-node
      {
        jitsusama.gcp-node = {
          inherit (shared) declared mycelium;
          inherit ownKey;
          kit = "/etc/mycelium/kits/made";
          senses = ./checks.nix;
          lend.budget = "made";
        };
      }
    ];
  # One naming a list of keys and no folder that drops one, one
  # naming a list and its drops and no folder of signatures, one
  # naming a list and neither a mark nor a signer's key, and one
  # naming a mark and no list.
  undropped = keyed { trusted = "/run/made-list/keys"; };
  unsigned = keyed {
    trusted = "/run/made-list/keys";
    dropped = "/run/made-list/dropped";
  };
  listed =
    (keyed {
      trusted = "/run/made-list/keys";
      dropped = "/run/made-list/dropped";
      signed = "/run/made-list/signed";
    }).config;
  # The units as a repository's own machines take them, given a list
  # and its drops and these words more. Its reader, as text, is what
  # a word the reader would misread must fail to make.
  taken =
    words:
    (import ./own-key.nix (
      {
        inherit pkgs;
        nix = "nix";
        systemctl = "systemctl";
        trusted = "/run/made-list/keys";
        dropped = "/run/made-list/dropped";
      }
      // words
    )).trusts.service.serviceConfig.ExecStart.text;
  refused = words: !(builtins.tryEval (taken words)).success;
  one = "made-signer-1:0123456789abcdefghijklmnopqrstuvwxyzABCDEFG=";
  # A signer's line that is no key's, which the reader would pass
  # over; two signers of one name, of which it would weigh by the
  # last alone; and no folder of signatures.
  misnamed = {
    signed = "/run/made-list/signed";
    signers = [ "made-signer-1:short=" ];
  };
  twice = {
    signed = "/run/made-list/signed";
    signers = [
      one
      "made-signer-1:ABCDEFG0123456789abcdefghijklmnopqrstuvwxyz="
    ];
  };
  # The signer of a list's lines as a repository is given it, which
  # the tests below sign with.
  lineSigner = lib.getExe (self.lib.storeKeyLineSigner pkgs);
  marked = (keyed { mark = "/run/made-mark/signs"; }).config;
  daemons = [
    "nix-daemon.socket"
    "nix-daemon.service"
    "nix-untrusted-worker.socket"
  ];
  conf = "/run/room-nix-free/free.conf";
  # A string as its words alone, so one naming a store path is read
  # for what it says and builds nothing.
  plain = builtins.unsafeDiscardStringContext;
in
onLinux {
  # A machine's store keeps free by its root disk's size
  # (a-rooms-store-keeps-free-by-its-disk.sh).
  a-rooms-store-keeps-free-by-its-disk =
    pkgs.runCommandLocal "a-rooms-store-keeps-free-by-its-disk" { }
      ''
        ${lib.getExe pkgs.bash} ${./a-rooms-store-keeps-free-by-its-disk.sh} ${./room-nix-free.sh}
        touch $out
      '';

  # A machine's one collector takes one pass of nix-store --gc only
  # once less than its keep is free
  # (a-rooms-store-collects-once-under-its-floor.sh).
  a-rooms-store-collects-once-under-its-floor =
    pkgs.runCommandLocal "a-rooms-store-collects-once-under-its-floor" { }
      ''
        ${lib.getExe pkgs.bash} ${./a-rooms-store-collects-once-under-its-floor.sh} \
          ${./room-store-collects.sh}
        touch $out
      '';

  # Root's signer of the laid store signs, at a first boot alone, the
  # booted system and each path named as laid with it, by closure, with
  # a key of the machine's given as a file, removes the secret before
  # its trust file is in place, and stops at a trust file it can't
  # take, a machine id naming no laid key or a sign that fails
  # (the-laid-store-signer-signs-once.sh).
  the-laid-store-signer-signs-once = pkgs.runCommandLocal "the-laid-store-signer-signs-once" { } ''
    ${lib.getExe pkgs.bash} ${./the-laid-store-signer-signs-once.sh} ${./laid-store-signs.sh}
    touch $out
  '';

  # Root's maker of a machine's own store key makes one key, named for
  # the machine, only where its mark lies as root's, keeps the secret
  # as root's alone, lays the line the daemon signs by last and starts
  # the daemon again once, says the public line to the machine's
  # maker, and signs no longer with a key named for another machine
  # (a-machines-own-store-key-is-made-once.sh).
  a-machines-own-store-key-is-made-once =
    pkgs.runCommandLocal "a-machines-own-store-key-is-made-once" { }
      ''
        ${lib.getExe pkgs.bash} ${./a-machines-own-store-key-is-made-once.sh} ${./own-store-key.sh}
        touch $out
      '';

  # Root's reader of the keys a machine trusts takes each file of the
  # list that is the one public line of the key it is named for and
  # is signed beside it by a key the machine is given, as the signer
  # of a list's lines signs one, leaves out for good a key the
  # dropped folder names, starts the daemon again only when its line
  # changed, and changes nothing at a list it can't read
  # (a-machine-trusts-the-store-keys-its-list-names.sh).
  a-machine-trusts-the-store-keys-its-list-names =
    pkgs.runCommandLocal "a-machine-trusts-the-store-keys-its-list-names" { }
      ''
        ${lib.getExe pkgs.bash} ${./a-machine-trusts-the-store-keys-its-list-names.sh} \
          ${./store-keys-trusted.sh} ${lineSigner} ${lib.getExe pkgs.openssl}
        touch $out
      '';

  # The real Nix makes a key the maker, the signer of a list's lines
  # and the reader take, and reads a nix.conf including the files
  # they write as adding the machine's key to those it signs with and
  # the list's to those it trusts; and its daemon, reading what the
  # reader wrote, refuses a path signed by a key whose line lies in
  # the list unsigned (nix-reads-a-machines-own-key-and-list.sh).
  nix-reads-a-machines-own-key-and-list =
    pkgs.runCommandLocal "nix-reads-a-machines-own-key-and-list" { }
      ''
        ${lib.getExe pkgs.bash} ${./nix-reads-a-machines-own-key-and-list.sh} \
          ${./own-store-key.sh} ${./store-keys-trusted.sh} ${lib.getExe config.nix.package} \
          ${lineSigner} ${lib.getExe pkgs.openssl}
        touch $out
      '';

  # A machine makes a store key of its own only where its repository
  # names a mark, by root's unit run at each boot and when the mark
  # is laid, the very script its test runs, given the metadata server
  # it asks its name of and says its key to, the folder of root's and
  # the dropped keys it numbers its own past; and trusts other
  # machines' keys only where its repository names their list, its
  # drops and its lines' signatures, read each five minutes and
  # weighed by the signers' keys it names, each a key's public line.
  # The signer of a line is the script its test runs. Each is told to
  # Nix by a file
  # nix.conf includes, never by a line of nix.conf itself, so a switch
  # keeps both. A machine naming neither has no such unit and no such
  # line, one naming only a mark or only a list has that one's alone,
  # and one naming a list with no drops or no signatures doesn't
  # evaluate.
  a-made-machine-signs-by-its-own-key-where-marked =
    let
      made = plain makes.serviceConfig.ExecStart.text;
      read = plain trusts.serviceConfig.ExecStart.text;
      bare = least.config;
    in
    holds "a-made-machine-signs-by-its-own-key-where-marked"
      "A machine given gcp-node that names a mark no longer makes its own store key by root's unit at boot and when the mark is laid, or one that names a list no longer reads the keys it trusts from it each five minutes and when the mark it is believed by changes, weighing each line's signature by the signers' keys it names, or either is told to Nix other than by a file nix.conf includes, or a machine naming neither now holds one of them, so a run machine would sign nothing, trust no other's builds, take a line of the list nobody signed, or a machine never marked would make a key."
      (
        lib.hasInfix "!include /var/lib/room-store-key/signs.conf\n" config.nix.extraOptions
        && lib.hasInfix "!include /var/lib/room-store-key/trusted.conf\n" config.nix.extraOptions
        && (nix.secret-key-files or [ ]) == [ ]
        && makes.wantedBy == [ "multi-user.target" ]
        && lib.elem "network-online.target" makes.after
        && makes.unitConfig.StartLimitIntervalSec == 0
        &&
          removeAttrs makes.serviceConfig [ "ExecStart" ] == {
            Type = "oneshot";
            Restart = "on-failure";
            RestartSec = 30;
            RestartPreventExitStatus = 78;
            TimeoutStartSec = 300;
            StandardError = "journal+console";
          }
        && lib.hasInfix "\nmark=/run/made-mark/signs\n" made
        && lib.hasInfix "\nmetadata=http://169.254.169.254/computeMetadata/v1\n" made
        && lib.hasInfix "\nattribute=room/store-key\n" made
        && lib.hasInfix "\nfolder=/var/lib/room-store-key\n" made
        && lib.hasInfix "\ndropped=/run/made-list/dropped\n" made
        && lib.hasInfix "\nlisted=/run/made-list/keys\n" made
        && lib.hasInfix "\n${builtins.readFile ./own-store-key.sh}" made
        && lib.hasInfix "\n${builtins.readFile ./store-keys-trusted.sh}" read
        && shared.watched "own-store-key" "/run/made-mark/signs"
        && trusts.serviceConfig.Type == "oneshot"
        && trusts.serviceConfig.TimeoutStartSec == 240
        && lib.hasInfix "\nfrom=/run/made-list/keys\n" read
        && lib.hasInfix "\ndropped=/run/made-list/dropped\n" read
        && lib.hasInfix "\nsigned=/run/made-list/signed\n" read
        && lib.hasInfix "\nsigners='${lib.concatStringsSep " " shared.signers}'\n" read
        && lib.length shared.signers == 2
        && lib.hasInfix "\nopenssl=${plain (lib.getExe pkgs.openssl)}\n" read
        && lib.hasInfix "\nfolder=/var/lib/room-store-key\n" read
        && lib.hasInfix "\nmost=500\n" read
        && lib.hasInfix "\nonly=/run/made-mark/believes\n" read
        && shared.watched "store-keys-trusted" "/run/made-mark/believes"
        && config.systemd.timers.store-keys-trusted.wantedBy == [ "timers.target" ]
        &&
          config.systemd.timers.store-keys-trusted.timerConfig == {
            OnBootSec = "1min";
            OnUnitActiveSec = "5min";
          }
        && !(lib.hasInfix "room-store-key" bare.nix.extraOptions)
        && !(bare.systemd.services ? own-store-key)
        && !(bare.systemd.paths ? own-store-key)
        && !(bare.systemd.services ? store-keys-trusted)
        && !(bare.systemd.timers ? store-keys-trusted)
        && !(bare.systemd.paths ? store-keys-trusted)
        && bare.nix.extraOptions == "!include /var/lib/room-laid-key/trusted.conf\n"
        && lib.hasInfix "!include /var/lib/room-store-key/trusted.conf\n" listed.nix.extraOptions
        && !(lib.hasInfix "signs.conf" listed.nix.extraOptions)
        && listed.systemd.services ? store-keys-trusted
        && lib.hasInfix "\nonly=''\n" (
          plain listed.systemd.services.store-keys-trusted.serviceConfig.ExecStart.text
        )
        && lib.hasInfix "\nsigners=''\n" (
          plain listed.systemd.services.store-keys-trusted.serviceConfig.ExecStart.text
        )
        && lib.hasInfix "\nsigners='${one}'\n" (
          plain (taken {
            signed = "/run/made-list/signed";
            signers = [ one ];
          })
        )
        && refused misnamed
        && refused twice
        && refused { }
        && lib.hasInfix "\n${builtins.readFile ./store-key-line-signs.sh}" (
          plain (self.lib.storeKeyLineSigner pkgs).text
        )
        && !(listed.systemd.paths ? store-keys-trusted)
        && !(listed.systemd.services ? own-store-key)
        && !(listed.systemd.paths ? own-store-key)
        && lib.hasInfix "!include /var/lib/room-store-key/signs.conf\n" marked.nix.extraOptions
        && !(lib.hasInfix "room-store-key/trusted.conf" marked.nix.extraOptions)
        && lib.hasInfix "\ndropped=''\n" (
          plain marked.systemd.services.own-store-key.serviceConfig.ExecStart.text
        )
        && marked.systemd.services ? own-store-key
        && !(marked.systemd.services ? store-keys-trusted)
        && !(marked.systemd.timers ? store-keys-trusted)
        &&
          lib.all
            (
              made:
              lib.any (
                held: !held.assertion && lib.hasInfix "trusted, dropped and" held.message
              ) made.config.assertions
            )
            [
              undropped
              unsigned
            ]
      );

  # The machine signs the store it was laid with before either Nix
  # daemon opens, and neither opens without it: a oneshot both require,
  # bounded so a hung one can't hold the boot, naming the machine's
  # mycelium as laid, its key trusted by the one line of root's file
  # and no other way. Its store links a file it already holds, by a
  # Nix new enough that an add outlives a collector taking that link
  # from under it. Its daemons collect nothing as they build:
  # root's one collector does, started by a change to the store, its
  # start ended as its look begins so no boot waits on it, and waiting
  # half a minute after each look, reading what root writes by the
  # root disk's size before either daemon opens. Neither daemon
  # requires that write, so one that fails leaves the machine's Nix
  # open.
  a-made-machine-signs-and-keeps-its-store =
    let
      start = toString free.serviceConfig.ExecStart;
      collectsStart = toString collects.serviceConfig.ExecStart;
    in
    holds "a-made-machine-signs-and-keeps-its-store"
      "A machine given gcp-node no longer signs the store it was laid with before its Nix daemons open, no longer links a file its store already holds or does so by a Nix before 2.35, or no longer keeps that store free by root's one collector, so a take of a build laid with it would be refused, or the store would fill with copies or be collected by every build at once."
      (
        lib.hasInfix "!include /var/lib/room-laid-key/trusted.conf\n" config.nix.extraOptions
        && (nix.secret-key-files or [ ]) == [ ]
        && signs.requiredBy == daemons
        && lib.all (unit: lib.elem unit signs.before) ([ "sysinit.target" ] ++ daemons)
        && !signs.unitConfig.DefaultDependencies
        &&
          removeAttrs signs.serviceConfig [ "ExecStart" ] == {
            Type = "oneshot";
            RemainAfterExit = true;
            RuntimeDirectory = "laid-store-signs";
            RuntimeDirectoryMode = "0700";
            TimeoutStartSec = 300;
            StandardError = "journal+console";
          }
        && lib.hasSuffix "-laid-store-signs" (toString signs.serviceConfig.ExecStart)
        && lib.hasInfix "\nlaid=${plain "${mycelium}"}\n" (plain signs.serviceConfig.ExecStart.text)
        && nix.auto-optimise-store
        && lib.versionAtLeast config.nix.package.version "2.35"
        && !(nix ? min-free)
        && !(nix ? max-free)
        && !free.unitConfig.DefaultDependencies
        && free.wantedBy == [ "sysinit.target" ]
        && free.requiredBy == [ ]
        && lib.all (unit: lib.elem unit free.before) daemons
        &&
          removeAttrs free.serviceConfig [ "ExecStart" ] == {
            Type = "oneshot";
            RemainAfterExit = true;
            RuntimeDirectory = "room-nix-free";
            RuntimeDirectoryMode = "0755";
            UMask = "0022";
            TimeoutStartSec = 60;
          }
        && lib.hasSuffix "-room-nix-free/bin/room-nix-free ${conf}" start
        && collects.serviceConfig.Type == "exec"
        && collects.serviceConfig.RuntimeMaxSec == "2h"
        && !(collects.serviceConfig ? ExecStartPost)
        && lib.hasSuffix "-room-store-collects/bin/room-store-collects ${conf}" collectsStart
        && lib.hasSuffix "/bin/sleep 30" (toString collects.serviceConfig.ExecStopPost)
        && lib.elem "room-nix-free.service" collects.after
        && config.systemd.paths.room-store-collects.pathConfig.PathChanged == "/nix/store"
        && config.systemd.paths.room-store-collects.wantedBy == [ "paths.target" ]
      );
}
