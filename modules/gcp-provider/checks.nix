# The checks of gcp-provider, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves. Each
# runs the provider as package.nix builds it, on made-up settings, against
# stand-ins for gcloud, curl, ssh and systemd-run put first on its path,
# so none reaches a cloud.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
let
  # gcloud as stand-in-gcloud.sh answers it, ssh as stand-in-ssh.sh,
  # which writes down its words where gcloud's stand-in does, and
  # systemd-run as stand-in-systemd-run.sh, first on the provider's path.
  standInGcloud = pkgs.writeShellScriptBin "gcloud" ''
    exec ${lib.getExe pkgs.bash} ${./stand-in-gcloud.sh} "$@"
  '';
  standInSsh = pkgs.writeShellScriptBin "ssh" ''
    exec ${lib.getExe pkgs.bash} ${./stand-in-ssh.sh} "$@"
  '';
  standInSystemdRun = pkgs.writeShellScriptBin "systemd-run" ''
    exec ${lib.getExe pkgs.bash} ${./stand-in-systemd-run.sh} "$@"
  '';
  # curl as stand-in-curl.sh answers it, Compute Engine's API from the
  # stand-in cloud's own folder, which only a provider built with a
  # token program asks; and that program, as stand-in-api-token.sh.
  standInCurl = pkgs.writeShellScriptBin "curl" ''
    STAND_IN_GCLOUD=${./stand-in-gcloud.sh} \
      exec ${lib.getExe pkgs.bash} ${./stand-in-curl.sh} "$@"
  '';
  standInApiToken = pkgs.writeShellScriptBin "api-token" ''
    exec ${lib.getExe pkgs.bash} ${./stand-in-api-token.sh} "$@"
  '';
  standIns = pkgs.symlinkJoin {
    name = "gcp-provider-stand-ins";
    paths = [
      standInGcloud
      standInCurl
      standInSsh
      standInSystemdRun
    ];
  };
  # The settings every check's provider is built on, each made up
  # (made-up.nix), with the stand-ins first on its path.
  madeUp = import ./made-up.nix { inherit pkgs; } // {
    gcloudPath = "${standIns}/bin";
    # The light tunnel, a stand-in that is the stand-in gcloud, so a
    # check sees which of the two a place's tunnel goes by.
    iapTunnel = pkgs.writeShellScriptBin "iap-tunnel" ''exec gcloud "$@"'';
  };
  # The provider of script, for an image reading a cache through an
  # account or not, on the boot disk above, and on the `disk` named: a
  # size and kind that aren't it, or one it must refuse.
  provider = providerOn false { };
  providerReading = roomReadsCache: providerOn roomReadsCache { };
  providerOn =
    roomReadsCache: disk: script:
    pkgs.callPackage ./package.nix (
      madeUp
      // {
        inherit roomReadsCache;
        # The script as a file, or its text as `hurried` gives it.
        text = if builtins.isPath script then builtins.readFile script else script;
      }
      // disk
    );
  # Whether package.nix refuses the settings `disk`, as it's evaluated.
  refusesDisk = disk: !(builtins.tryEval (providerOn false disk ./provider.sh).drvPath).success;

  # The check's commands for the provider, given its script. Its machines
  # hold 40 sessions at most, and 44 of them may run at once, each said
  # here as `madeUp` says them. The second provider is for an image
  # reading the cache.
  spot = script: ''
    ${lib.getExe pkgs.bash} ${./a-made-machine-is-spot-and-holds-no-account.sh} \
      ${lib.getExe (provider script)} 40 ${lib.getExe (providerReading true script)} 44
  '';
  # The check's commands for a provider making one machine type,
  # n2-standard-96, given its script, and the locale a machine gives
  # its units, which the provider is started in once there.
  oneType = script: ''
    LOCALE_ARCHIVE=${given.config.i18n.glibcLocales}/lib/locale/locale-archive \
      ${lib.getExe pkgs.bash} ${./a-provider-makes-one-machine-type.sh} \
      ${
        lib.getExe (
          providerOn false {
            machineType = "n2-standard-96";
            offered = [ "n2-standard-96-room" ];
          } script
        )
      } ${given.config.i18n.defaultLocale}
  '';
  # The check's commands for the join of the image's make and the
  # provider, given its script: a provider reading the field gcp-image's
  # tests build theirs with, from the first image logged, and the one
  # line those tests hold a make to.
  logged = script: ''
    ${lib.getExe pkgs.bash} ${./a-provider-boots-the-image-a-make-logged.sh} \
      ${
        lib.getExe (
          providerOn false {
            imageLandedAs = "landed";
            imageFloor = 1;
          } script
        )
      } ${../gcp-image/tests/a-make-logged.json}
  '';
  # Settings the program refuses on every word it is asked, or offers
  # nothing for, or a made machine refuses at its boot, each of which
  # package.nix is to refuse as it's evaluated; and the first of them
  # it takes, if any.
  metOnAMachine = [
    { offered = [ ]; }
    { offered = [ "c3-standard-4-spott" ]; }
    {
      machineType = "n2-standard";
      offered = [ "n2-standard-96-room" ];
    }
    { project = ""; }
    { project = "a lab"; }
    { actsAs = ""; }
    { roomAccount = ""; }
    { subnet = ""; }
    { networkTag = ""; }
    { image = ""; }
    { labels = ""; }
    { labels = "owner"; }
    { imageFloor = 0; }
    { imageFloor = 1000000; }
    { placesAtMost = 10000; }
    { sessionsAtMost = 1000; }
    { realm = null; }
    { realm = "-work"; }
    { realm = "work,room-wake=off"; }
    { zones = [ ]; }
    { zones = [ "europe-west4-a" ]; }
    { zones = [ "us-central1-a --quiet" ]; }
    { feeders = [ "two words" ]; }
    { gcloudPath = ""; }
    { gcloudPath = "bin"; }
    { gcloudPath = "/bin/$(id)"; }
    { dataDisk = "read"; }
  ];
  taken = lib.findFirst (settings: !refusesDisk settings) null metOnAMachine;
  # The check's commands for a make's waits on the cloud, given the
  # provider's script, apart from `spot`'s so spot waits out none of
  # them: a provider whose makes have six seconds for the cloud, and
  # one whose makes have none. Six, so a make's start, its create and
  # its first asks fit before that end on a builder under load, where
  # four left two or three seconds for them.
  waits = script: ''
    ${lib.getExe pkgs.bash} ${./a-make-ends-its-waits-on-the-cloud-in-time.sh} \
      ${lib.getExe (provider (hurried 6 script))} 6 ${lib.getExe (provider (hurried 0 script))}
  '';
  # Whether `text` holds `words` anywhere. Not lib.hasInfix, which
  # matches `.*words.*` with the evaluator's regex engine, whose depth
  # grows with the text: past about 100 KB, as provider.sh is, it
  # overflows the evaluator's stack. A plain replace walks it flat.
  writtenIn = words: text: builtins.replaceStrings [ words ] [ "" ] text != text;
  # The provider's script with its waits on the cloud cut to seconds: a
  # make's own end `seconds` from its start, a create waited on forty,
  # far past that end, an insert by the API four before the make answers
  # with it running, a first link's wait on that insert three, and an
  # ask a second after the last. So a check
  # sees a wait run to its end, and which end stopped it, in seconds,
  # and the provider keeps no setting a caller could shorten. Refused
  # when a wait is no longer written as it is here.
  hurried =
    seconds: script:
    let
      text = builtins.readFile script;
      written = [
        "create_within=120\n"
        "answer_within=240\n"
        "insert_within=15\n"
        "insert_runs_for=540\n"
        "insert_every=10\n"
        "ask_every=5\n"
      ];
    in
    assert lib.assertMsg (lib.all (wait: writtenIn wait text) written)
      "provider.sh no longer holds each wait the check hurries: create_within, answer_within, insert_within, insert_runs_for, insert_every and ask_every";
    lib.replaceStrings written [
      "create_within=40\n"
      "answer_within=${toString seconds}\n"
      "insert_within=4\n"
      "insert_runs_for=3\n"
      "insert_every=1\n"
      "ask_every=1\n"
    ] text;
  # The provider's script with the seconds a make gives a clone cut to
  # six, and an ask a second after the last, so the case of a clone
  # the cloud never ends sees the make give it up in seconds, and the
  # case of a zone come back to sees it wait those seconds out, which
  # fewer wouldn't tell from the make's own. Refused when either is no
  # longer written as it is here.
  hastyClone =
    script:
    let
      text = builtins.readFile script;
      written = [
        "clone_within=25\n"
        "ask_every=5\n"
      ];
    in
    assert lib.assertMsg (lib.all (
      wait: writtenIn wait text
    ) written) "provider.sh no longer holds each wait the check hurries: clone_within and ask_every";
    lib.replaceStrings written [
      "clone_within=6\n"
      "ask_every=1\n"
    ] text;
  # The provider's script with a start's wait on its boot cut to eight
  # seconds, read each second, so the case of a boot that never says
  # it answers sees the start give it up in seconds, and the case of a
  # boot said late sees it read again with room to spare on a busy
  # builder, where three seconds left it one; and with gcloud given two
  # seconds to read the word, so the case of a read that hangs sees it
  # cut off. Refused when any is no longer written as it is here.
  hastyBoot =
    script:
    let
      text = builtins.readFile script;
      written = [
        "boot_within=240\n"
        "boot_every=7\n"
        "boot_read_within=20\n"
      ];
    in
    assert lib.assertMsg (lib.all (
      wait: writtenIn wait text
    ) written) "provider.sh no longer holds each boot wait the check hurries";
    lib.replaceStrings written [
      "boot_within=8\n"
      "boot_every=1\n"
      "boot_read_within=2\n"
    ] text;
  # The provider's script with one word more in its create than the
  # API's body holds a translation of (create-body.jq), as a make
  # comes to say one before that program learns it, so the case sees
  # such a create asked of gcloud. Refused when the word it is put
  # after is no longer written as it is here.
  wordy =
    script:
    let
      text = builtins.readFile script;
      written = "      --enable-nested-virtualization\n";
    in
    assert lib.assertMsg (writtenIn written text)
      "provider.sh no longer writes --enable-nested-virtualization on a line of its own, which the check adds a word after";
    lib.replaceStrings [ written ] [ "      --enable-nested-virtualization --can-ip-forward\n" ] text;
  # The check's commands for the provider's let-read, read and unread,
  # given its script.
  reads = script: ''
    ${lib.getExe pkgs.bash} ${./a-place-reads-a-stopped-places-disks-as-copies.sh} \
      ${lib.getExe (provider script)}
  '';
  # The check's commands for the provider's adopt-boot, given its script.
  adopts = script: ''
    ${lib.getExe pkgs.bash} ${./a-swapped-boot-disk-is-adopted-by-its-id.sh} \
      ${lib.getExe (provider script)}
  '';
  # The check's commands for a start and a stop by Compute Engine's API,
  # given the provider's script: a provider built with the stand-in
  # token program, and `spot`'s own, which names none, each with its
  # start's wait on the boot hurried.
  starts = script: ''
    ${lib.getExe pkgs.bash} ${./a-start-reaches-the-cloud-by-its-api.sh} \
      ${lib.getExe (providerOn false { apiToken = standInApiToken; } (hastyBoot script))} \
      ${lib.getExe (provider (hastyBoot script))}
  '';
  # The check's commands for a make by Compute Engine's API,
  # given the provider's script: a provider built with the stand-in
  # token program and told to clone its data disks, `spot`'s own, one
  # with the token program that isn't told to clone, and one told to
  # that gives a clone two seconds; then two with the token program,
  # one whose makes have twenty seconds for the cloud and one whose
  # create says a word more than the API's body is made of. The first names a startup script
  # of 206,250 bytes, as home's is larger than the 131,072 one word of
  # a command may be, so a create's body that went to curl as a word
  # would make no VM by the API there.
  makes = script: ''
    ${lib.getExe pkgs.bash} ${./a-make-reads-the-cloud-by-its-api.sh} \
      ${
        lib.getExe (
          providerOn false {
            apiToken = standInApiToken;
            dataClones = true;
            roomBar = pkgs.writeText "room-bar-large-stand-in.sh" (
              lib.concatStrings (lib.genList (_: "# A stand-in for the rooms' bar.\n") 6250)
            );
          } script
        )
      } \
      ${lib.getExe (provider script)} \
      ${lib.getExe (providerOn false { apiToken = standInApiToken; } script)} \
      ${
        lib.getExe (
          providerOn false {
            apiToken = standInApiToken;
            dataClones = true;
          } (hastyClone script)
        )
      } \
      ${lib.getExe (providerOn false { apiToken = standInApiToken; } (hurried 20 script))} \
      ${lib.getExe (providerOn false { apiToken = standInApiToken; } (wordy script))}
  '';
  # The check's commands for a tunnel's kept file, given the provider's
  # script, whose text it reads the tunnel's bash from.
  tunnels = script: ''
    ${lib.getExe pkgs.bash} ${./a-tunnel-says-how-it-ended.sh} ${script}
    ${lib.getExe pkgs.bash} ${./a-tunnel-file-outlives-no-tunnel.sh} ${script}
    ${lib.getExe pkgs.bash} ${./a-link-rides-a-tunnel-of-its-own-age.sh} ${script} ${lib.getExe pkgs.socat}
  '';
  # The check's commands for the provider's keep, given keep.sh's text
  # as package.nix reads it into provider.sh, and the 44 places that may
  # run at once, said here as `spot` says them.
  keeps = keepScript: ''
    ${lib.getExe pkgs.bash} ${./a-kept-machine-is-the-persons.sh} \
      ${lib.getExe (providerOn false { inherit keepScript; } ./provider.sh)} 44
  '';
  # The check's commands for the provider's list, given list.sh's text as
  # package.nix reads it into provider.sh.
  lists = listScript: ''
    ${lib.getExe pkgs.bash} ${./a-list-says-every-rented-machine.sh} \
      ${lib.getExe (providerOn false { inherit listScript; } ./provider.sh)}
  '';
  # The check's commands for a provider built for a machine that is fed
  # its access token, given its script: one whose token is there, one
  # whose token isn't, and `spot`'s own, which names none and so can't
  # tell a provider that never says the file to gcloud; and last one
  # whose token's file is there and empty.
  fed =
    script:
    let
      token = pkgs.writeText "access-token-stand-in" "a stand-in for a fed access token\n";
      empty = pkgs.writeText "access-token-stand-in-empty" "";
    in
    ''
      ${lib.getExe pkgs.bash} ${./a-fed-machine-asks-the-cloud-from-its-token.sh} \
        ${lib.getExe (providerOn false { tokenFile = "${token}"; } script)} ${token} \
        ${lib.getExe (providerOn false { tokenFile = "/var/empty/no-access-token"; } script)} \
        ${lib.getExe (provider script)} \
        ${lib.getExe (providerOn false { tokenFile = "${empty}"; } script)}
    '';
  # The check's commands for the provider built on a boot disk that
  # isn't `madeUp`'s, 250 GiB of pd-ssd, given its script: what `spot`,
  # run on those, can't tell from words written in. It's built on a data
  # disk that isn't `madeUp`'s either, 350 GiB of pd-ssd, naming a
  # startup script and a room's door as a metadata file, and offering
  # the 96-core and 88-core rooms, none of which `spot`'s provider does;
  # the second provider names a startup script that isn't there. The
  # third's disks are of two kinds, neither package.nix's own, which a
  # provider offering the n2 room can't be built on; it names no startup
  # script and no metadata file, and offers no room. The next two name a
  # startup script that is a folder, and one that is a file whose path
  # holds a comma; the last a room's door that isn't there.
  onDisk =
    script:
    let
      roomBar = pkgs.writeText "room-bar-stand-in.sh" "# A stand-in for the rooms' bar.\n";
      door = pkgs.writeText "room-door-stand-in.sh" "# A stand-in for the rooms' door.\n";
      bars = pkgs.runCommandLocal "room-bar-stand-ins" { } ''
        mkdir -p "$out/a-folder.sh"
        printf '%s\n' "# A stand-in for the rooms' bar." >"$out/room,bar.sh"
      '';
      twoKinds = {
        diskGib = 250;
        diskType = "pd-ssd";
        dataGib = 350;
        dataType = "hyperdisk-balanced";
        offered = [ "c3-standard-4-spot" ];
      };
      disks = {
        diskGib = 250;
        diskType = "pd-ssd";
        dataGib = 350;
        dataType = "pd-ssd";
        offered = [
          "c3-standard-4-spot"
          "n2-standard-96-room"
          "c3-standard-88-room"
        ];
      };
    in
    ''
      ${lib.getExe pkgs.bash} ${./a-made-machine-boots-the-disk-package-nix-says.sh} \
        ${
          lib.getExe (
            providerOn false (
              disks
              // {
                inherit roomBar;
                metadataFiles.room-door = door;
              }
            ) script
          )
        } \
        250 pd-ssd 350 pd-ssd ${roomBar} \
        ${lib.getExe (providerOn false (disks // { roomBar = "/var/empty/no-room-bar.sh"; }) script)} \
        ${lib.getExe (providerOn false twoKinds script)} pd-ssd hyperdisk-balanced \
        ${lib.getExe (providerOn false (disks // { roomBar = "${bars}/a-folder.sh"; }) script)} \
        ${lib.getExe (providerOn false (disks // { roomBar = "${bars}/room,bar.sh"; }) script)} \
        ${door} \
        ${lib.getExe (
          providerOn false (disks // { metadataFiles.room-door = "/var/empty/no-room-door.sh"; }) script
        )}
    '';
  inputs = {
    nativeBuildInputs = [
      pkgs.jq
      pkgs.diffutils
      pkgs.openssl
      pkgs.util-linux
    ];
  };

  # Every setting the module takes, each one that has a default given
  # another value, so a setting the module didn't hand to the program
  # would leave the program its default and show.
  everySetting = removeAttrs madeUp [ "realm" ] // {
    tokenFile = "/run/made-up/access-token";
    roomReadsCache = true;
    roomBar = "/etc/made-up/room-bar.sh";
    metadataFiles.room-door = "/etc/made-up/room-door.sh";
    machineType = "c3-standard-4";
    offered = [ "c3-standard-4-spot" ];
    diskType = "pd-ssd";
    dataDisk = "kept";
    dataType = "pd-ssd";
    dataClones = true;
    tunnelGcloud = standInGcloud;
    apiToken = standInApiToken;
    afterMake = afterMakeStandIn;
  };
  # A stand-in for the program a make starts after it, writing down its
  # words and the provider's settings it was given where AFTER_MADE names.
  afterMakeStandIn = pkgs.writeShellScriptBin "after-make-stand-in" ''
    printf '%s\n' "words $*" "project $GCP_PROVIDER_PROJECT" "acts-as $GCP_PROVIDER_ACTS_AS" \
      "token-program $GCP_PROVIDER_API_TOKEN" >>"$AFTER_MADE"
  '';
  # An account given the module with every setting it takes, and the
  # realm its node is of.
  given = bareNixos [
    self.nixosModules.workstation
    {
      home-manager.sharedModules = [
        self.homeModules.gcp-provider
        {
          jitsusama.mycelium.realm = "made-up";
          jitsusama.gcp-provider = everySetting;
        }
      ];
    }
  ];
  account = given.config.home-manager.users.someone.jitsusama;
  inherit (account.mycelium) providers;
  # What the account's provider is told, as the lines its script opens
  # with say each: the settings given above, not package.nix's own or
  # another account's.
  told = builtins.unsafeDiscardStringContext account.gcp-provider.package.text;
  # gcp-provider-act as a repository built on core builds it, on made-up
  # settings and any `settings` given, its gcp-image a stand-in found by
  # the check's environment (a-provider-act-does-only-what-its-ask-names.sh).
  actsOn =
    settings:
    self.lib.gcpProviderActs pkgs (
      {
        project = "made-up-project";
        actsAs = "made-agents@made-up-project.iam.gserviceaccount.com";
        imagePrefix = "made-gcp-machine-node-";
        imagesBucket = "made-images";
        carryBucket = "made-carry";
        stateFolder = "kept-apart/gcp-provider";
        dataDisk = "world";
        landedAs = "landed";
        gcpImage = pkgs.writeShellScriptBin "gcp-image" ''
          exec ${lib.getExe pkgs.bash} "$STAND_IN_GCP_IMAGE" "$@"
        '';
        family = "made-family";
        labels = "made=up";
        checkout = "/made/checkout";
      }
      // settings
    );
  # Whether the output refuses `settings` as it's evaluated.
  actsRefuse = settings: !(builtins.tryEval (actsOn settings).drvPath).success;

  # The program built on those settings with no module between, the
  # realm the account's and the gatherer where the module links it: the
  # module's own is to be this one, whole.
  asGiven = pkgs.callPackage ./package.nix (
    everySetting
    // {
      realm = "made-up";
      gather = "${given.config.home-manager.users.someone.xdg.configHome}/gcp-provider/necromass-gather";
    }
  );
in
# The provider's masters and tunnels are Linux's, as its checks' stand-ins
# are.
onLinux {
  # A machine gcp-provider makes is spot, deleted at its end and never kept
  # past twelve hours, told that end to declare as when it leaves, on a
  # boot disk of the size and kind package.nix says, with no public
  # address, the firewall's network tag, no account and the cell's
  # labels, and is made only for an asker who is said, of an image no
  # larger than that disk, package.nix refusing a kind of disk it
  # doesn't name, and never while package.nix's most places are
  # short of their end, one whose VM is stopped counting for none; a
  # zone out of stock is passed for the next; its keys are kept where
  # the fence shows nothing; its link and runs ssh pinned, forwarding
  # nothing and
  # compressed, over one master to a place and account that knows a dead
  # path in fifteen seconds, ridden only once a word asked through it
  # comes back from the place, and one no word comes back from ended
  # alone and dialled anew; its host key read once and kept, each run
  # opened for its VM's asker or the person, on every VM, an agent's
  # included, and only
  # for the person on a place keeping no asker, and written down with
  # who asked, as each refusal is; its offers declaring pi's strict fence
  # for strict and fenced agents alike and no other kind; its stop stops
  # it, deleting nothing, for its asker or the person alone, written down
  # in `stops`; its link says a VM stopped or suspended stopped, and one
  # Compute Engine no longer has gone, in mycelium's words and before any
  # tunnel, saying neither of one it can't ask about and asking nothing
  # over a master that answers, and passes a far
  # end's same words on marked as the far end's; and its release deletes
  # it (modules/gcp-provider/a-made-machine-is-spot-and-holds-no-account.sh).
  # A stopped place's disks are read at another place only as copies,
  # attached read-only, once its asker let that place's asker read them,
  # the stopped VM never started, written or detached; an unread deletes
  # the copies alone, and of those only a disk the cloud labels as read
  # of that place and says no VM but the reader's uses, refusing any
  # other; one place at a time reads a stopped place; a place that
  # reads isn't started, nor one being started read, and its release
  # deletes the copies it read
  # (modules/gcp-provider/a-place-reads-a-stopped-places-disks-as-copies.sh).
  # A boot disk swapped onto a stopped place boots only once its asker
  # adopts it by its numeric id: the instance made and stopped, the disk
  # attached to it alone as its boot disk and not detached since, kept
  # for no other place, and either the disk made or one from a logged
  # image; any attach or detach after refuses the place again
  # (modules/gcp-provider/a-swapped-boot-disk-is-adopted-by-its-id.sh).
  # A tunnel's kept file opens with its start, holds what gcloud said,
  # and ends with its status and time; a hangup, term or interrupt to
  # the tunnel ends gcloud too, and a file that won't open keeps nothing
  # (modules/gcp-provider/a-tunnel-says-how-it-ended.sh). The sweep never
  # deletes a file a process holds open, nor within its day one saying
  # how its WebSocket closed or an error, a master keeps its own words in
  # a file, and one ended for its silence is said in a line
  # (modules/gcp-provider/a-tunnel-file-outlives-no-tunnel.sh). A link is
  # given a master of its own past five hours, any other call past
  # eleven hours, the older left to its riders, and `masters` says each
  # (modules/gcp-provider/a-link-rides-a-tunnel-of-its-own-age.sh). A
  # provider of one machine type offers and makes only that type, and
  # package.nix refuses to offer a shape of another
  # (modules/gcp-provider/a-provider-makes-one-machine-type.sh). Given
  # the line gcp-image's tests hold its make to, it falls back to the
  # image that line names, by its id
  # (modules/gcp-provider/a-provider-boots-the-image-a-make-logged.sh).
  a-made-machine-is-spot-and-holds-no-account =
    assert lib.assertMsg (taken == null)
      "package.nix took ${builtins.toJSON taken}, which its program or a made machine refuses once it runs";
    assert lib.assertMsg (refusesDisk {
      machineType = "n2-standard-96";
      offered = [
        "n2-standard-96-room"
        "c3-standard-88-room"
      ];
    }) "package.nix offered a c3 room though it makes n2-standard-96 alone";
    assert lib.assertMsg (refusesDisk {
      diskType = "pd-standard";
    }) "package.nix took pd-standard, a kind of boot disk it doesn't name";
    assert lib.assertMsg (lib.all (diskGib: refusesDisk { inherit diskGib; }) [
      0
      (-1)
      65537
      "100"
      100.5
    ]) "package.nix took a boot disk's size that isn't a whole number of GiB from 1 to 65,536";
    assert lib.assertMsg (refusesDisk {
      dataType = "pd-standard";
    }) "package.nix took pd-standard, a kind of data disk it doesn't name";
    assert lib.assertMsg (lib.all (dataGib: refusesDisk { inherit dataGib; }) [
      0
      65537
      "200"
    ]) "package.nix took a data disk's size that isn't a whole number of GiB from 1 to 65,536";
    assert lib.assertMsg (refusesDisk {
      offered = [ "n2-standard-96-room" ];
      dataType = "hyperdisk-balanced";
    }) "package.nix took hyperdisk-balanced for an n2 room, a kind none has been made with";
    assert lib.assertMsg (lib.all (tokenFile: refusesDisk { inherit tokenFile; }) [
      ""
      "access-token"
    ]) "package.nix took a fed token's file that isn't the whole path of one";
    assert lib.assertMsg (lib.all (roomBar: refusesDisk { inherit roomBar; }) [
      ""
      "room-bar.sh"
    ]) "package.nix took a startup script that isn't the whole path of one";
    # A key the provider writes itself would reach Compute Engine twice,
    # or stand in for the provider's own word, and a comma, `=` or space
    # in a key or a path would have gcloud read it as two.
    assert lib.assertMsg
      (lib.all
        (
          metadataFiles:
          refusesDisk {
            inherit metadataFiles;
            roomBar = "/etc/made-up/room-bar.sh";
          }
        )
        [
          { startup-script = "/etc/made-up/room-bar.sh"; }
          { mycelium-link-key = "/etc/made-up/key.pub"; }
          { mycelium-run-key = "/etc/made-up/run.pub"; }
          { mycelium-realm = "/etc/made-up/realm"; }
          { mycelium-carries = "/etc/made-up/carries"; }
          { block-project-ssh-keys = "/etc/made-up/keys"; }
          { room-wake = "/etc/made-up/wake"; }
          { room-kept = "/etc/made-up/kept"; }
          { room-no-seats = "/etc/made-up/no-seats"; }
          { room-builder = "/etc/made-up/builder"; }
          { "room,door" = "/etc/made-up/room-door.sh"; }
          { "room=door" = "/etc/made-up/room-door.sh"; }
          { "room door" = "/etc/made-up/room-door.sh"; }
          { "" = "/etc/made-up/room-door.sh"; }
          { room-door = "/etc/made-up/room,door.sh"; }
          { room-door = "/etc/made-up/room=door.sh"; }
          { room-door = "/etc/made-up/room door.sh"; }
          { room-door = "room-door.sh"; }
          { room-door = ""; }
        ]
      )
      "package.nix took a metadata file under a key the provider writes itself, or whose key or path gcloud would read as two";
    # With no startup script of the provider's own, the key is free.
    assert lib.assertMsg (
      !refusesDisk { metadataFiles.startup-script = "/etc/made-up/room-bar.sh"; }
    ) "package.nix refused a startup script given as a metadata file by a provider naming none";
    assert lib.assertMsg
      (lib.all (namePrefix: refusesDisk { inherit namePrefix; }) [
        ""
        "made-gcp-machine"
        "Made-"
        "made.*-"
      ])
      "package.nix took a name's opening that isn't small letters, digits and hyphens ending at a hyphen";
    assert lib.assertMsg (lib.all (stateFolder: refusesDisk { inherit stateFolder; }) [
      ""
      "/var/lib/gcp-provider"
      "../gcp-provider"
    ]) "package.nix took a state folder that isn't a path from the top of the account's state";
    assert lib.assertMsg (refusesDisk {
      roomReadsCache = true;
      roomAccount = null;
    }) "package.nix took a room reading the cache with no account to make it as";
    assert lib.assertMsg (lib.all (from: refusesDisk { inherit from; }) [
      ""
      "Desk"
      "desk.lan"
      "my_desk"
      "desk,room-wake=off"
    ]) "package.nix took a maker's name a made machine would keep no maker by";
    assert lib.assertMsg
      (lib.all (imageLandedAs: refusesDisk { inherit imageLandedAs; }) [
        ""
        "Landed"
        "landed from"
        "9th"
        "id"
        "image"
      ])
      "package.nix took a field of the image's log that the image's make would write under no such name";
    assert lib.assertMsg (lib.all (dataDisk: refusesDisk { inherit dataDisk; }) [
      ""
      "big-data"
      "Data"
    ]) "package.nix took a data disk's name that isn't one word, which a read would pass over";
    assert lib.assertMsg (refusesDisk {
      namePrefix = "a-name-as-long-as-one-may-be-";
      dataDisk = "sixteenletters16";
    }) "package.nix took names that put a disk's copy past Compute Engine's 63 characters";
    assert lib.assertMsg (refusesDisk { dataClones = true; })
      "package.nix took a provider told to clone its data disks with no token program to ask a clone by";
    pkgs.runCommandLocal "a-made-machine-is-spot-and-holds-no-account" inputs ''
      ${spot ./provider.sh}
      ${onDisk ./provider.sh}
      ${fed ./provider.sh}
      ${reads ./provider.sh}
      ${adopts ./provider.sh}
      ${tunnels ./provider.sh}
      ${waits ./provider.sh}
      ${oneType ./provider.sh}
      ${logged ./provider.sh}
      touch $out
    '';

  # The person alone keeps a machine made for him, until its release: it
  # becomes a standard VM with no end, its end put off in the metadata
  # with its own room-keep saying yes, labelled as his, started again
  # with the host key kept, and answered as the node reads it; a
  # stockout leaves it stopped for keep to go on
  # (modules/gcp-provider/a-kept-machine-is-the-persons.sh).
  a-kept-machine-is-the-persons = pkgs.runCommandLocal "a-kept-machine-is-the-persons" inputs ''
    ${keeps ./keep.sh}
    touch $out
  '';

  # A provider built with a program that says the agents' account's
  # token starts and stops a place by Compute Engine's API and starts no
  # gcloud: one token, the VM, its boot disk and its boot's word read by
  # three GETs, the start asked by one POST and its operation waited
  # out, each guard held on what the API said, how long after the ask
  # the cloud heard written down, the start said only once the new boot
  # says it answers or its bound is past, a stop's label laid before
  # its stop; where no token
  # is said, or the API answers a read, an ask or the wait on one with
  # anything but what it asked for, it goes by gcloud as it stood and
  # says why in `stops`; a start or stop the cloud took and ended with
  # an error is never asked of gcloud, and the token is in no file. At
  # the most a start counts by a list asked of the API beside its
  # reads, or by one kept within ten minutes, and refuses nothing on a
  # kept one alone; a make counts by a fresh list always
  # (modules/gcp-provider/a-start-reaches-the-cloud-by-its-api.sh).
  a-start-reaches-the-cloud-by-its-api =
    pkgs.runCommandLocal "a-start-reaches-the-cloud-by-its-api" inputs
      ''
        ${starts ./provider.sh}
        touch $out
      '';

  # A provider built with that token program asks what a make asks of
  # the cloud by the API: the image, the data snapshot and, at the
  # most, the list it counts by in one curl before the create, the
  # create by one POST and one wait on its insert, and the disks it
  # made in one curl after; each guard holds on what the API said, what the
  # API doesn't answer for is gcloud's with a line in `stops` saying
  # why, and how long the make took is written there. Told to clone,
  # it gives the machine its data disk by a clone of the one disk its
  # zone keeps filled of the snapshot, made before the create and
  # attached by it, and fills as it always did where there is none
  # ready or the clone isn't had, asking the zone to keep one
  # (modules/gcp-provider/a-make-reads-the-cloud-by-its-api.sh).
  a-make-reads-the-cloud-by-its-api =
    pkgs.runCommandLocal "a-make-reads-the-cloud-by-its-api" inputs
      ''
        ${makes ./provider.sh}
        touch $out
      '';

  # The program a create's body is made by makes, of the words gcloud's
  # create is given, the body gcloud itself sent for them, for each
  # kind of machine a make asks for, and none of words it holds no
  # translation of, which are gcloud's to ask
  # (modules/gcp-provider/a-create-by-the-api-asks-what-gcloud-asks.sh).
  a-create-by-the-api-asks-what-gcloud-asks =
    pkgs.runCommandLocal "a-create-by-the-api-asks-what-gcloud-asks"
      { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        ${lib.getExe pkgs.bash} ${./a-create-by-the-api-asks-what-gcloud-asks.sh} \
          ${./create-body.jq} ${./gcloud-creates.json}
        touch $out
      '';

  # Each stop, start and release is said to the node by `mycelium made`
  # once, the provider and its asker named, a release written down in
  # the provider's `stops` log too, and run past the realm's necromass
  # gatherer first where one is linked, going whatever it ends; one the
  # node answered nothing to is said once more, one it refused or that
  # never ends is not, cut off at five seconds, and the act ends well
  # whatever the node says, or with no mycelium on the path
  # (modules/gcp-provider/a-provider-tells-its-node-what-it-did.sh).
  a-provider-tells-its-node-what-it-did =
    let
      # A stand-in for the realm's necromass gatherer: it writes down its
      # words where GATHERED names, says GATHER_SAYS last on its error
      # output, as the gatherer says what is owed, and ends as
      # GATHER_ENDS says.
      gatherer = pkgs.writeShellScript "necromass-gather-stand-in" ''
        printf '%s\n' "$*" >>"$GATHERED"
        [ -z "''${GATHER_SAYS:-}" ] || printf '%s\n' "$GATHER_SAYS" >&2
        exit "''${GATHER_ENDS:-0}"
      '';
    in
    pkgs.runCommandLocal "a-provider-tells-its-node-what-it-did" inputs ''
      ${lib.getExe pkgs.bash} ${./a-provider-tells-its-node-what-it-did.sh} \
        ${lib.getExe (provider ./provider.sh)} \
        ${lib.getExe (providerOn false { gather = "${gatherer}"; } ./provider.sh)}
      touch $out
    '';

  # A make starts the program its provider names after it, unwaited, or
  # says it started none (modules/gcp-provider/a-make-starts-what-follows-it.sh).
  a-make-starts-what-follows-it = pkgs.runCommandLocal "a-make-starts-what-follows-it" inputs ''
    AFTER_MADE_BY=${lib.getExe afterMakeStandIn} \
      ${lib.getExe pkgs.bash} ${./a-make-starts-what-follows-it.sh} \
      ${lib.getExe (providerOn false { afterMake = afterMakeStandIn; } ./provider.sh)} \
      ${lib.getExe (provider ./provider.sh)}
    touch $out
  '';

  # The provider's list says every machine rented here, whichever
  # machine made it: one read of Compute Engine within twenty seconds,
  # a line each by name with its shape, cores, memory, state, times,
  # asker and disks, and no machine at all of a read it can't trust
  # whole (modules/gcp-provider/a-list-says-every-rented-machine.sh).
  a-list-says-every-rented-machine = pkgs.runCommandLocal "a-list-says-every-rented-machine" inputs ''
    ${lists ./list.sh}
    touch $out
  '';

  # An account given the module, with every setting it takes, gives its
  # node the one provider, built on each of those settings.
  gcp-provider-is-one-of-its-nodes-providers =
    holds "gcp-provider-is-one-of-its-nodes-providers"
      "an account given gcp-provider's module names ${toString providers} as its node's providers, not the one gcp-provider, or its provider isn't the one each setting it gave builds"
      (
        providers == [ "${account.gcp-provider.package}/bin/gcp-provider" ]
        && told == builtins.unsafeDiscardStringContext asGiven.text
        && writtenIn "export GCP_PROVIDER_DATA_DISK='kept'\n" told
      );

  # gcp-provider-act signs, makes, joins, lays and reads only what its
  # ask names, and refuses every other ask before it asks the cloud
  # (modules/gcp-provider/a-provider-act-does-only-what-its-ask-names.sh).
  a-provider-act-does-only-what-its-ask-names =
    pkgs.runCommandLocal "a-provider-act-does-only-what-its-ask-names" inputs
      ''
        ${lib.getExe pkgs.bash} ${./a-provider-act-does-only-what-its-ask-names.sh} \
          ${lib.getExe (actsOn { })}
        touch $out
      '';

  # It builds on the settings a machine gives, and refuses as it's
  # evaluated each it would misread: a carry bucket that is the images
  # bucket, a prefix or field gcp-image refuses, a state folder from
  # the top of the machine, and a project or account of another shape.
  gcp-provider-act-refuses-settings-it-would-misread =
    holds "gcp-provider-act-refuses-settings-it-would-misread"
      "core.lib.gcpProviderActs built on settings it would misread, or refused the ones a machine gives"
      (
        !actsRefuse { }
        && !actsRefuse {
          gcpImage = null;
          family = null;
          labels = null;
          checkout = null;
        }
        && lib.all actsRefuse [
          { carryBucket = "made-images"; }
          { imagePrefix = "made-gcp-machine-node"; }
          { landedAs = "id"; }
          { stateFolder = "/home/someone/state"; }
          { dataDisk = "world disk"; }
          { project = "Made Up"; }
          { actsAs = "someone@example.com"; }
          { carryBucket = "gs://made-carry"; }
          { checkout = "made/checkout"; }
        ]
      );
}
