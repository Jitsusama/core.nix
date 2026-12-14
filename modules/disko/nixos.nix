# The disk of a machine Joel carries: a boot partition, then one encrypted
# partition holding Btrfs. The systemd initrd unlocks it with the TPM and a
# PIN, a YubiKey when the TPM refuses, or the recovery key. disko writes the
# layout when the machine is installed and declares its mounts from then on.
# The partitions and the open volume are found by the disk's name, so two
# disks attached at once, such as a machine's drive and a stick it was
# installed from, need names of their own. The cryptsetup typed by hand
# reads the disk's YubiKey and TPM tokens, as the boot does. A disk shared
# with another system, as an Apple silicon Mac's is with macOS, keeps that
# system's partitions: the layout formats only the machine's own.
{ disko }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.disk;
  packed = cfg.metadataPacked;
  swapFileSized = pkgs.callPackage ./swap-file-sized.nix { };
  chunksGivenBack = pkgs.writeShellApplication {
    name = "chunks-given-back";
    runtimeInputs = [
      pkgs.btrfs-progs
      pkgs.coreutils
      pkgs.gawk
    ];
    text = builtins.readFile ./chunks-given-back.sh;
  };
  # The file system the night balances, and the folder it keeps its word
  # in.
  balanced = "/";
  kept = "/var/lib/chunks-given-back";
  initrdSystemd = config.boot.initrd.systemd.package;

  # Where the initrd says, for each volume in its crypttab that a YubiKey
  # opens, that systemd-cryptsetup should leave its token plugins alone.
  keyed = "/run/cryptsetup-keyed";
  findKeyed = pkgs.writeShellScript "cryptsetup-find-keyed" ''
    while read -r name device _; do
      case "$name" in "" | "#"*) continue ;; esac
      slots=$(${initrdSystemd}/bin/systemd-cryptenroll "$device") || continue
      if [[ $slots =~ (^|[[:space:]])fido2([[:space:]]|$) ]]; then
        ${pkgs.coreutils}/bin/mkdir -p ${keyed}
        echo SYSTEMD_CRYPTSETUP_USE_TOKEN_MODULE=0 > "${keyed}/$name"
      fi
    done < /etc/crypttab
  '';

  # cryptsetup as typed by hand, given systemd's token plugins. Its own
  # build looks for them in a folder of its own that holds none, and
  # --external-tokens-path doesn't move it, so without them it passes over
  # every YubiKey and TPM token on the disk.
  cryptsetup = lib.hiPrio (
    pkgs.runCommand "cryptsetup-with-systemds-tokens"
      { nativeBuildInputs = [ pkgs.makeBinaryWrapper ]; }
      ''
        mkdir -p $out/bin
        makeBinaryWrapper ${lib.getExe' pkgs.cryptsetup "cryptsetup"} $out/bin/cryptsetup \
          --prefix LD_LIBRARY_PATH : ${config.systemd.package}/lib/cryptsetup
      ''
  );

  # Light compression, no access-time writes, and discards in the background
  # rather than on every delete.
  btrfs = [
    "compress=zstd:1"
    "noatime"
    "discard=async"
  ];

  boot = {
    type = "filesystem";
    format = "vfat";
    mountpoint = "/boot";
    mountOptions = [ "umask=0077" ];
  };

  system = {
    type = "luks";
    inherit (cfg) name;
    # Encrypt in 4 KiB sectors, the size Btrfs writes, rather than the
    # 512 bytes a disk formatted for old systems reports, so each block
    # is one encryption instead of eight.
    extraFormatArgs = [
      "--sector-size"
      "4096"
    ];
    settings = {
      allowDiscards = true;
      # NVMe is fast enough that dm-crypt's queues only add latency.
      bypassWorkqueues = true;
      crypttabExtraOpts = [
        "tpm2-device=auto"
        "fido2-device=auto"
      ];
    };
    passwordFile = lib.mkIf (cfg.installKey != null) cfg.installKey;
    content = {
      type = "btrfs";
      extraArgs = [ "-f" ];
      subvolumes = {
        "@" = {
          mountpoint = "/";
          mountOptions = btrfs;
        };
        "@home" = {
          mountpoint = "/home";
          mountOptions = btrfs;
        };
        "@nix" = {
          mountpoint = "/nix";
          mountOptions = btrfs;
        };
        "@log" = {
          mountpoint = "/var/log";
          mountOptions = btrfs;
        };
        # A swap file can't be compressed or snapshotted, so it gets a
        # subvolume of its own.
        "@swap" = {
          mountpoint = "/swap";
          swap.swapfile.size = cfg.swapSize;
        };
      };
    };
  };
in
{
  imports = [ disko.nixosModules.disko ];

  options.jitsusama.disk = {
    name = lib.mkOption {
      # Short enough that "<name>-boot" fits a GPT partition's 36 characters.
      type = lib.types.strMatching "[a-z][a-z0-9-]{0,30}";
      default = "system";
      example = "stick";
      description = ''
        What the disk's partitions and encrypted volume are called: the labels
        <name>-boot and <name>, and /dev/mapper/<name> once it's open.
      '';
    };
    device = lib.mkOption {
      type = lib.types.str;
      example = "/dev/disk/by-id/nvme-SK_hynix_PVC10_SK_hynix_1TB_AJE7N523610207C3V";
      description = "The disk to install onto, by a name that doesn't change between boots.";
    };
    swapSize = lib.mkOption {
      type = lib.types.str;
      example = "64G";
      description = ''
        The size of the swap file, at least the memory's, so the machine can
        hibernate: what programs hold that doesn't fit in the image is swapped
        first and the image is written beside it, so the file has to hold a
        memory full of programs and whatever is swapped already. A machine
        that changes it has its file made this size as it next starts: bigger
        where the disk has room for the new file beside the old one and
        20 GiB more, and smaller where the size is still at least the
        memory's. A smaller size than that, or too little room, changes
        nothing: the file stays as it was and the unit that sizes it fails,
        saying so, at the switch that set the size and at each start after.
      '';
    };
    installKey = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      example = "/run/guide/install-key";
      description = ''
        A file the layout reads the encrypted volume's first key from when
        it formats the disk, rather than asking for a passphrase. The guide
        makes it in memory and takes its slot off the disk once the
        YubiKeys and the recovery key are enrolled. Only formatting reads
        it; the installed machine never does.
      '';
    };
    metadataPacked =
      let
        # What a night packs down to may be nothing in one number,
        # which leaves the other alone to say it; what it packs over
        # is at least 1 in both, being more than that in both.
        room = least: percent: gib: when: {
          percent = lib.mkOption {
            type = lib.types.ints.between least 9999;
            default = percent;
            description = ''
              The percentage of the metadata in the root's metadata chunks
              that ${when}, where it is more than the GiB beside it.
            '';
          };
          gib = lib.mkOption {
            type = lib.types.ints.between least 999999;
            default = gib;
            description = ''
              The GiB that ${when}, where it is more than the percentage
              beside it comes to.
            '';
          };
        };
      in
      {
        over = room 1 50 8 "the chunks must hold empty, a copy, before a night packs them";
        to = room 0 25 4 "a night that packs the chunks packs them down to, a copy";
        fullerUnder = lib.mkOption {
          type = lib.types.nullOr (lib.types.ints.between 0 999999);
          default = null;
          example = 100;
          description = ''
            The GiB in no chunk under which a night that packs the root's
            metadata chunks packs those over 40% full too, up to 70% full.
            With that much or more in no chunk as a step up to 40% full is
            about to start, read again after a wait for someone or a step
            run, it stops at chunks 40% full, since the fuller a chunk, the
            more is written to hand back what it holds empty. A reading
            after a step that finds less than a night wants before it
            packs sends the night to the data chunks, as one after a wait
            does, whatever is set here: every night reads before each
            further step. A night sent there packs no more, so a disk
            that rests just above what a night wants before it packs may
            be packed a step a night, and one sent there after a step
            that failed otherwise than for want of room ends failed.
            Null packs up to 70% full while what a night wants before it
            packs is in no chunk. 0 never
            packs the fuller chunks, and neither does a room no larger than
            a night wants in no chunk before it packs at all: a tenth of
            the disk, 50 GiB at the most. A disk that stops at 40% may
            begin packing each night and find little to move, which is how
            it rests.
          '';
        };
      };
    chunksShort = lib.mkOption {
      type = lib.types.attrsOf lib.types.str;
      readOnly = true;
      default = {
        file = "${kept}/short";
        of = balanced;
      };
      description = ''
        Where the night's balance keeps its word while it ended with a
        file system short of room in no chunk, and which file system
        that is: a `file` there only while it is short, and `of`, its
        mount point. Read by whatever says so of the disk, as the disk
        guard's account does; nothing sets it.
      '';
    };
    shared = lib.mkOption {
      type = lib.types.bool;
      default = false;
      example = true;
      description = ''
        Whether the disk keeps another system's partitions beside this
        one's, as an Apple silicon Mac's keeps macOS's and the boot
        partition Asahi's installer made. The guide then makes the partition
        <name> in the disk's free space and names that boot partition
        <name>-boot, leaving every other partition as it is, and the layout
        formats only <name>, mounting the boot partition as it finds it.
      '';
    };
  };

  # Btrfs checks a block's checksum only when something reads it, so damage
  # to a file nobody opens stays hidden until the day it's needed. A monthly
  # scrub reads every block, mends metadata from the second copy Btrfs keeps
  # of it, and names damaged data in the journal. It reads at idle priority,
  # so other work goes first, and a month missed while the machine was off
  # runs at the next boot.
  config.services.btrfs.autoScrub = {
    enable = true;
    interval = "monthly";
    fileSystems = [ "/" ];
  };

  # The TPM and the YubiKeys each have a PIN of their own, so each PIN must
  # reach only its own device. systemd's first pass through libcryptsetup's
  # token plugins asks once ("LUKS2 token PIN") and tries what's typed on
  # every token. When the TPM refuses a start with a YubiKey plugged in,
  # the TPM's PIN goes to the key as well, is asked for again as wrong, and
  # three tries block the key. Without the plugins, systemd asks "TPM2 PIN"
  # for the TPM alone, once, then "security token PIN" for the key alone,
  # through its own TPM2 and FIDO2 support, as it does when it's built
  # without them.
  #
  # That support takes fido2-device=auto to mean a YubiKey is enrolled, and
  # on a disk with none it stops rather than asking for the passphrase
  # (systemd 261's cryptsetup.c treats acquire_fido2_key_auto's ENXIO as
  # fatal, where the plugin falls back). So the plugins go only for a disk
  # whose header lists a YubiKey, read as the volume is opened. A disk with
  # none has no key for the TPM's PIN to reach, and keeps the plugins and
  # their passphrase prompt. Should the reading fail, nothing is written and
  # the disk opens as it would with the plugins.
  config.environment.systemPackages = [ cryptsetup ];

  # The swap file is made the machine's size as it starts, before anything
  # swaps to it (swap-file-unit.nix says how and why).
  config.systemd.services.swap-file-sized = import ./swap-file-unit.nix {
    sized = swapFileSized;
    size = cfg.swapSize;
  };

  # Deletes leave data chunks part empty, and Btrfs never gives one back
  # to metadata by itself, so a disk can be all chunks with a sixth of it
  # free, and then fail writes as full (chunks-given-back.sh says how).
  # Deletes leave metadata chunks part empty too, and the room they hold
  # empty reads as used, so with enough of the disk in no chunk the same
  # script packs them and gives the emptied ones back; a night with
  # nothing to balance or pack says in one line what it judged by, so
  # the unit's journal shows the disk was read. It runs at night,
  # so a balance's reads and writes seldom land on someone's work, and
  # where someone is at the machine it waits for them to go: it reads
  # the mark an account's session keeps while its owner is there
  # (`someone-at-the-machine` in the account's runtime folder), balances
  # only with none, and ends a step under way within seconds of one
  # appearing, to run it again once they have gone. A balance holds
  # every write to the chunks it moves, which someone typing feels as
  # the machine stopping. A night someone is there until 06:00 balances
  # nothing, says so and ends well, and each wait is said as it begins
  # and as it ends. The mark is narrower than what a
  # followed switch waits on (an unlocked session too): hands off the
  # keys two minutes reads as gone, which a balance may take since it
  # ends at the next key, and a session left unlocked all night doesn't
  # keep the disk from being mended.
  # A step moves a few chunks, ten of data or four of metadata, and is
  # gone over again while it moved that many and left more room, so one
  # ended for someone loses little, and each says what it moved; a
  # count btrfs doesn't say is said once and taken as that many. Only a
  # half-full step that ran out of chunks, or of room, says files must
  # go. Under
  # a fifth of the room wanted in no chunk the disk can't wait for
  # whoever is there: data chunks are then balanced with them there, a
  # chunk at a time with ten seconds between, until a GiB past that
  # fifth is in no chunk, and the night says what was in no chunk before
  # and after. Metadata chunks are packed only with nobody there, and
  # a wait of theirs gives way to the data chunks once the room falls
  # under the fifth. A night that ends with under that fifth in no chunk
  # says the room it last read and the fifth at error priority, and
  # keeps them with when it ended in the folder it is named until a night
  # ends with the fifth or more: the disk is then short of room in no
  # chunk, which df doesn't show. It ends as it otherwise would, since
  # a unit left failed fails every switch that ends while it is, and
  # its failed mark is gone at its next start with the disk as short.
  # The timer fires at 03:00, and the script itself balances only from
  # 01:00 to 06:00, ending a step still running at 06:00, since a laptop
  # asleep at 03:00 fires it on waking and a switch can fire it at any
  # hour. Its own 06:00 bounds it; systemd's bound is the longest night,
  # six hours from 01:00 when the clocks go back, and five minutes for
  # the step 06:00 ends to die in, which it does once the kernel has
  # cancelled its balance, so it fails no night the script would end
  # well but one whose last step takes that long to die.
  # Packing is paid for in writes, a night's of them said beside what
  # its chunks take less, so how much empty room begins it and how much
  # it leaves are the machine's to set (`metadataPacked`): a drive that
  # would sooner be written less packs over more, and one that would
  # sooner hold less empty packs down to less. Packing down to no less
  # than it begins over would pack a step every night for nothing, so
  # it is refused here, as the script refuses it. The fuller a chunk,
  # the more a night writes to hand back what it holds empty, so a
  # machine may name the room in no chunk under which the chunks over
  # 40% full are packed too (`metadataPacked.fullerUnder`); the unit
  # of one that names none is given none, and packs as far as any.
  # Stopping it cancels the balance, as the kernel does for a balance
  # whose process is dying. A stop is given systemd's own time, a minute
  # and a half unless the machine says another, and then kills the
  # script where it waits for a step of packing's to die: the word of
  # a short night is kept or forgotten before that wait, which says
  # itself as it begins, and what the night cost then goes unsaid. The
  # wait lasts as long as the step, since timeout is run to stay until
  # the step is gone. So do the script's two waits by night, for a step
  # 06:00 ended and for one ended as someone came: neither is bounded
  # by the minute timeout gives a step before it kills it, and neither
  # says anything while it stands, so a unit seen starting past 06:00
  # with no line since its step began waits for the kernel to let the
  # step go. The weights put it behind other work wherever
  # io.cost or the processor's shares hold; an NVMe disk's own scheduler
  # honours no I/O class. What a step says is kept in the unit's runtime
  # folder, in memory, since a disk short of room may take no new file.
  # The unit reads the accounts' runtime folders as root, so it sets
  # nothing that hides them, maps root to another account or runs it
  # as one: a folder it couldn't look in is taken for someone there,
  # and the night ends failed for it. It names the folder the word of a
  # night that ended short is kept in, which the night makes: asked of
  # systemd as a state folder, one it couldn't make on a disk with no
  # room for it would fail the unit before it balanced anything.
  config.systemd.services.chunks-given-back = {
    description = "Give back the chunks Btrfs holds empty";
    restartIfChanged = false;
    environment = {
      CHUNKS_GIVEN_BACK_STATE = kept;
      CHUNKS_GIVEN_BACK_PACKED_OVER = "${toString packed.over.percent} ${toString packed.over.gib}";
      CHUNKS_GIVEN_BACK_PACKED_TO = "${toString packed.to.percent} ${toString packed.to.gib}";
    }
    // lib.optionalAttrs (packed.fullerUnder != null) {
      CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER = toString packed.fullerUnder;
    };
    serviceConfig = {
      Type = "oneshot";
      ExecStart = "${chunksGivenBack}/bin/chunks-given-back ${balanced}";
      TimeoutStartSec = "6h 5min";
      RuntimeDirectory = "chunks-given-back";
      Slice = "background.slice";
      CPUWeight = 1;
      IOWeight = 1;
    };
  };
  config.assertions = [
    {
      assertion = packed.to.percent < packed.over.percent && packed.to.gib < packed.over.gib;
      message =
        "jitsusama.disk.metadataPacked.to must be less than metadataPacked.over in both its"
        + " percentage and its GiB, or a night would pack metadata chunks down to no less"
        + " than it begins over. It is ${toString packed.to.percent}% and"
        + " ${toString packed.to.gib} GiB, beside ${toString packed.over.percent}% and"
        + " ${toString packed.over.gib} GiB.";
    }
  ];
  config.systemd.timers.chunks-given-back = {
    description = "Give back the chunks Btrfs holds empty each night";
    wantedBy = [ "timers.target" ];
    timerConfig = {
      OnCalendar = "*-*-* 03:00";
    };
  };

  config.boot.initrd.systemd.storePaths = [ findKeyed ];
  config.boot.initrd.systemd.services."systemd-cryptsetup@" = {
    overrideStrategy = "asDropin";
    serviceConfig = {
      ExecStartPre = [ "-${findKeyed}" ];
      EnvironmentFile = [ "-${keyed}/%I" ];
    };
  };

  # Beside another system: each partition by the name the guide gave it,
  # as disko names a whole disk's, so the machine's mounts and crypttab are
  # the same either way. disko's own table would renumber and rename the
  # other system's partitions, so it's never written here. The boot
  # partition is formatted only when it holds no filesystem, which one
  # Asahi's installer made always does, and never destroyed.
  config.disko.devices.disk =
    if cfg.shared then
      {
        boot = {
          type = "disk";
          device = "/dev/disk/by-partlabel/${cfg.name}-boot";
          destroy = false;
          content = boot;
        };
        system = {
          type = "disk";
          device = "/dev/disk/by-partlabel/${cfg.name}";
          content = system;
        };
      }
    else
      {
        # The whole disk, a table and both partitions made afresh.
        main = {
          type = "disk";
          inherit (cfg) device;
          content = {
            type = "gpt";
            partitions = {
              boot = {
                label = "${cfg.name}-boot";
                size = "1G";
                type = "EF00";
                content = boot;
              };
              system = {
                label = cfg.name;
                size = "100%";
                content = system;
              };
            };
          };
        };
      };
}
