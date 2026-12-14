# The checks of disko, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
{
  # The machine's swap file is made its size by a unit that runs before
  # anything swaps to it, with the program the VM test of it runs, built
  # of the machine's own packages. It stays active once it has run, so
  # a switch that starts what swap wants finds it started, and one that
  # changes it restarts it, which says at that switch what the next
  # start does with the file, in use by then and left as it is.
  the-swap-file-is-sized-before-swap-starts =
    let
      machine = bareNixos [
        self.nixosModules.disko
        {
          jitsusama.disk = {
            device = "/dev/disk/by-id/nvme-example";
            swapSize = "4G";
          };
        }
      ];
      unit = machine.config.systemd.services.swap-file-sized;
      sized = machine.pkgs.callPackage ./swap-file-sized.nix { };
    in
    holds "the-swap-file-is-sized-before-swap-starts"
      "The swap file isn't made the machine's size before swap starts, by the program its VM test runs, or every switch would start that again, or one that changes it wouldn't."
      (
        unit.serviceConfig.ExecStart == "${sized}/bin/swap-file-sized /swap/swapfile 4G"
        && unit.wantedBy == [ "swap-swapfile.swap" ]
        && lib.elem "swap-swapfile.swap" unit.before
        && unit.unitConfig.RequiresMountsFor == "/swap"
        && unit.restartIfChanged
        && unit.serviceConfig.RemainAfterExit
      );

  # Data chunks are balanced only while too little of the disk is in no
  # chunk, a step fuller each time, stopping as soon as enough is free,
  # and metadata chunks are packed only with enough in no chunk and while
  # they hold empty more than half of what's in them; a night with
  # nothing to balance or pack says the figures it judged by. A step moves a
  # few chunks and is gone over again while it gives more. Neither is
  # balanced while someone is at the machine: a step under way is ended
  # as they come, and run again once they have gone. Only data chunks
  # with under a fifth of the room wanted in no chunk don't wait: they
  # are balanced a chunk at a time with someone there, a GiB past that
  # fifth. A night that ends with under that fifth in no chunk ends as
  # it otherwise would, says the room and the fifth, and keeps them in
  # the folder its unit names with when it ended, which a night that ends with
  # the fifth or more removes and a start that read no room leaves.
  # Packing begins over and stops at what its unit names, where it
  # names them, pairs that would pack for nothing refused; and a night
  # that ran a step of it says what the chunks take less and what the
  # device under the mount was written as its steps ran. Where its
  # unit names a room in no chunk to pack the fuller chunks under, it
  # goes by that room as each reading leaves it.
  # The chunks a step moved are read from btrfs's own sentence,
  # which the stand-in only repeats: the btrfs a machine is given must
  # hold it still, where there is one.
  chunks-are-given-back-only-while-short =
    pkgs.runCommandLocal "chunks-are-given-back-only-while-short" { }
      ''
        for check in ${./chunks-given-back-check.sh} ${./chunks-given-back-floor-check.sh} \
          ${./chunks-given-back-packing-check.sh} ${./chunks-given-back-room-check.sh}; do
          PATH=${pkgs.gawk}/bin:$PATH ${pkgs.bash}/bin/bash \
            "$check" ${./chunks-given-back.sh} ${./chunks-given-back-stand-ins.sh} \
            ${./chunks-given-back-expects.sh}
        done
        ${lib.optionalString pkgs.stdenv.hostPlatform.isLinux ''
          grep -qaF 'had to relocate %llu out of' ${pkgs.btrfs-progs}/bin/btrfs || {
            echo "btrfs no longer says 'had to relocate N out of' of a balance, which" \
              "chunks-given-back.sh reads the chunks a step moved from"
            exit 1
          }
        ''}
        touch $out
      '';

  # A disk's partitions and its open volume go by its name, so a machine's
  # drive and a stick attached beside it are never taken for each other.
  disks-go-by-their-name =
    let
      machine = bareNixos [
        self.nixosModules.disko
        {
          jitsusama.disk = {
            name = "stick";
            device = "/dev/disk/by-id/usb-example";
            swapSize = "4G";
          };
        }
      ];
      inherit (machine.config.disko.devices.disk.main.content.partitions) boot system;
    in
    holds "disks-go-by-their-name" "A disk's partitions or volume don't carry its name." (
      boot.label == "stick-boot"
      && system.label == "stick"
      && machine.config.boot.initrd.luks.devices ? stick
    );

  # Btrfs finds a damaged block only when something reads it, so the disk is
  # scrubbed on a schedule, whole, from its root.
  disks-are-scrubbed =
    let
      machine = bareNixos [
        self.nixosModules.disko
        {
          jitsusama.disk = {
            device = "/dev/disk/by-id/nvme-example";
            swapSize = "4G";
          };
        }
      ];
      inherit (machine.config.services.btrfs) autoScrub;
    in
    holds "disks-are-scrubbed" "The disk's Btrfs is never scrubbed, so damage stays hidden." (
      autoScrub.enable && autoScrub.fileSystems == [ "/" ]
    );

  # The root's empty chunks are given back each night, from a bounded unit
  # that waits behind other work, keeps what a step says in memory and can
  # read the mark each account keeps while someone is at the machine.
  # It names the folder the word of a night that ended short is kept
  # in and asks systemd for no state folder, which a disk with no room
  # for one would fail the unit over before it balanced, and sends what
  # it says where the journal reads a line's priority from its opening,
  # as systemd does for a unit that says nothing else. It names how
  # much empty room in metadata chunks begins a night's packing and how
  # much the packing leaves, the script's own where the machine says
  # neither, and a machine that would pack down to no less than it
  # begins over, in either number, is refused as it is evaluated, with
  # its numbers said; one that would pack over nothing, or by a number
  # longer than the script reads, is no setting. It names the room in
  # no chunk under which the fuller metadata chunks are packed too only
  # where the machine names one, since the script takes a unit that
  # names none to pack as far as any; none at all is a room, and one
  # longer than the script reads, or under nothing, is no setting.
  chunks-are-given-back-each-night =
    let
      packing =
        metadataPacked:
        bareNixos [
          self.nixosModules.disko
          {
            jitsusama.disk = {
              device = "/dev/disk/by-id/nvme-example";
              swapSize = "4G";
              inherit metadataPacked;
            };
          }
        ];
      machine = packing { };
      named = packing {
        over = {
          percent = 100;
          gib = 16;
        };
        to.gib = 6;
      };
      namedAs = named.config.systemd.services.chunks-given-back.environment;
      # Whether a machine packing over and down to these is refused, by
      # the words that name the setting.
      refusedAs =
        over: to:
        lib.any (
          check: !check.assertion && lib.hasPrefix "jitsusama.disk.metadataPacked.to" check.message
        ) (packing { inherit over to; }).config.assertions;
      # The refusal ends with the numbers it weighed, so whoever reads
      # it sees which of the two the machine's own number fell beside.
      weighed = " It is 25% and 4 GiB, beside 20% and 8 GiB.";
      refusedByNumbers =
        lib.any (check: !check.assertion && lib.hasSuffix weighed check.message)
          (packing { over.percent = 20; }).config.assertions;
      # A night can't pack over nothing, nor by a number longer than
      # the script reads: the setting's own type turns each away as
      # the unit's environment is read, before any comparing, and
      # takes the longest the script does. What a night packs down to
      # may be nothing in one number.
      packsOver =
        over:
        (builtins.tryEval
          (packing { inherit over; })
          .config.systemd.services.chunks-given-back.environment.CHUNKS_GIVEN_BACK_PACKED_OVER
        ).success;
      packsToNothing =
        (packing { to.percent = 0; })
        .config.systemd.services.chunks-given-back.environment.CHUNKS_GIVEN_BACK_PACKED_TO == "0 4";
      # The room under which the fuller chunks are packed as it
      # reaches the unit of a machine that names it, and whether the
      # setting takes it at all.
      fuller = "CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER";
      fullerUnder =
        gib:
        let
          packed = packing { fullerUnder = gib; };
        in
        packed.config.systemd.services.chunks-given-back.environment.${fuller};
      takesFullerUnder = gib: (builtins.tryEval (fullerUnder gib)).success;
      unit = machine.config.systemd.services.chunks-given-back;
      service = unit.serviceConfig;
      timer = machine.config.systemd.timers.chunks-given-back;
      inherit (timer) timerConfig;
      # What would keep the unit from seeing an account's mark: a setting
      # that hides the accounts' runtime folders or puts others in their
      # place, and one that runs it as an account that may not look in
      # them. One set to false hides nothing. Named, and not every
      # setting but the unit's own refused, since NixOS gives a unit
      # settings of its own that a list of ours would have to follow.
      hides =
        settings: name:
        (settings.${name} or false) != false
        && (settings.${name} or false) != "no"
        && (settings.${name} or false) != "off";
      names = [
        "PrivateUsers"
        "ProtectHome"
        "DynamicUser"
        "User"
        "InaccessiblePaths"
        "TemporaryFileSystem"
        "RootDirectory"
        "RootImage"
        "BindPaths"
        "BindReadOnlyPaths"
        "MountImages"
      ];
      unseen = settings: lib.filter (hides settings) names;
      # The refusal itself, tried here since the unit sets none of them:
      # each name set is refused, as a word or as a list, and set off as
      # false, no or off it isn't. So is a unit sent to look elsewhere,
      # in its environment or its settings, and one sent nowhere isn't.
      refused = name: value: unseen { ${name} = value; } == [ name ];
      refuses =
        lib.all (name: refused name true && refused name [ "/run/user" ]) names
        && lib.all (off: unseen (lib.genAttrs names (_: off)) == [ ]) [
          false
          "no"
          "off"
        ]
        && elsewhere { CHUNKS_GIVEN_BACK_RUNTIME = "/tmp"; } { }
        && elsewhere { } { Environment = [ "CHUNKS_GIVEN_BACK_RUNTIME=/tmp" ]; }
        && elsewhere { CHUNKS_GIVEN_BACK_MOUNTS = "/tmp"; } { }
        && elsewhere { } { Environment = [ "CHUNKS_GIVEN_BACK_BLOCKS=/tmp" ]; }
        && !elsewhere { PATH = "/bin"; } { Environment = [ "LANG=C" ]; };
      # The script's own names for another folder of runtime folders,
      # and for another place the mount's device and its sectors
      # written are read, are its check's alone: a unit given one,
      # among its environment or in its settings, would look for marks
      # there, or say another device's writes.
      elsewhere =
        environment: settings:
        let
          set = builtins.toJSON (settings.Environment or "");
        in
        lib.any (name: environment ? ${name} || lib.hasInfix name set) [
          "CHUNKS_GIVEN_BACK_RUNTIME"
          "CHUNKS_GIVEN_BACK_MOUNTS"
          "CHUNKS_GIVEN_BACK_BLOCKS"
        ];
    in
    holds "chunks-are-given-back-each-night"
      (
        "The root's empty chunks aren't given back each night by a bounded unit behind other"
        + " work, which keeps a step's words in its runtime folder and can see each account's mark,"
        + " or the word of a night that ended short has no folder named, a state folder systemd"
        + " must make before the night runs, or no priority; or the room that begins and"
        + " ends its packing isn't the script's own, a machine's own doesn't reach it, or one"
        + " that packs down to no less than it begins over isn't refused with its numbers said,"
        + " or one that packs over nothing is taken; or the room under which it packs the"
        + " fuller chunks reaches a unit whose machine names none, doesn't reach one whose"
        + " machine names it, or is taken longer than the script reads."
      )
      (
        lib.hasSuffix "/bin/chunks-given-back /" service.ExecStart
        && service.Type == "oneshot"
        && service.Slice == "background.slice"
        && lib.elem "timers.target" timer.wantedBy
        && timerConfig.OnCalendar == "*-*-* 03:00"
        && !(timerConfig.Persistent or false)
        && service.TimeoutStartSec == "6h 5min"
        && service.IOWeight == 1
        && service.CPUWeight == 1
        && (service.RuntimeDirectory or "") == "chunks-given-back"
        && (unit.environment.CHUNKS_GIVEN_BACK_STATE or "") == "/var/lib/chunks-given-back"
        && (unit.environment.CHUNKS_GIVEN_BACK_PACKED_OVER or "") == "50 8"
        && (unit.environment.CHUNKS_GIVEN_BACK_PACKED_TO or "") == "25 4"
        && (namedAs.CHUNKS_GIVEN_BACK_PACKED_OVER or "") == "100 16"
        && (namedAs.CHUNKS_GIVEN_BACK_PACKED_TO or "") == "25 6"
        && !refusedAs { } { }
        && refusedAs { } { percent = 50; }
        && refusedAs { } { gib = 8; }
        && refusedAs { percent = 20; } { }
        && refusedAs { gib = 3; } { }
        && refusedByNumbers
        && !packsOver { percent = 0; }
        && !packsOver { percent = 10000; }
        && !packsOver { gib = 1000000; }
        && packsOver {
          percent = 9999;
          gib = 999999;
        }
        && packsToNothing
        && !(unit.environment ? ${fuller})
        && fullerUnder 100 == "100"
        && fullerUnder 0 == "0"
        && fullerUnder 999999 == "999999"
        && !takesFullerUnder 1000000
        && !takesFullerUnder (-1)
        && !(service ? StateDirectory)
        && !(service ? SyslogLevelPrefix)
        && !(service ? StandardError)
        && !(service ? StandardOutput)
        && unseen service == [ ]
        && refuses
        && !elsewhere unit.environment service
      );
}
# What follows builds Linux's disk unlocking or runs Linux's own mkswap,
# which a Mac has none of.
// onLinux {
  # A swap file is made the size asked for as the machine starts, grown
  # by one made beside it or cut down where it stands, and is otherwise
  # left untouched: in use, holding a hibernation, short of room to grow,
  # asked to be smaller than the memory, or already that size by its
  # length and its header both. mkswap is the real one, since the script
  # reads the header it writes, for the pages of the machine it runs on,
  # and only Linux has one.
  swap-file-is-sized-only-when-it-may =
    pkgs.runCommandLocal "swap-file-is-sized-only-when-it-may"
      {
        nativeBuildInputs = [
          pkgs.getconf
          pkgs.util-linux
        ];
      }
      ''
        ${pkgs.bash}/bin/bash ${./swap-file-sized-check.sh} ${./swap-file-sized.sh}
        touch $out
      '';

  # The cryptsetup a person types reads a disk's YubiKey tokens through
  # systemd's plugin: its dump of one says what the key asks for, which
  # cryptsetup alone can't. The plugin writes its part to stderr.
  cryptsetup-finds-systemds-plugins =
    let
      machine = bareNixos [
        self.nixosModules.disko
        {
          jitsusama.disk = {
            device = "/dev/disk/by-id/nvme-example";
            swapSize = "4G";
          };
        }
      ];
      token = builtins.toJSON {
        type = "systemd-fido2";
        keyslots = [ "0" ];
        fido2-credential = "AAAA";
        fido2-salt = "AAAA";
        fido2-rp = "io.systemd.cryptsetup";
        fido2-clientPin-required = true;
        fido2-up-required = true;
        fido2-uv-required = false;
      };
    in
    pkgs.runCommandLocal "cryptsetup-finds-systemds-plugins" { } ''
      cryptsetup=${machine.config.system.path}/bin/cryptsetup
      truncate -s 20M disk.img
      printf pw | $cryptsetup luksFormat -q --disable-locks --type luks2 --pbkdf pbkdf2 \
        --pbkdf-force-iterations 1000 --key-file - disk.img
      printf '%s' '${token}' | $cryptsetup token import --disable-locks --json-file - disk.img
      $cryptsetup luksDump --disable-locks disk.img > dump 2>&1
      grep -q 'fido2-clientPin-required' dump || {
        echo "cryptsetup on the machine's path read the YubiKey token without systemd's plugin:"
        sed -n '/^Tokens:/,/^Digests:/p' dump
        exit 1
      }
      touch $out
    '';
}
