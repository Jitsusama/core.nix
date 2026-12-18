# gcp-provider, the program a node asks for machines it makes as spot VMs
# in a project of Compute Engine (provider.sh says how), given to this
# account's node as one of its realm's providers. Each machine boots an
# image the account names, which the account's own repository builds and
# puts in the project: the name is all this needs, so the machine it runs
# on never builds the image itself. Its machines join the realm this
# account's node is of, and know this machine by the name `from`, its
# node's in that realm.
#
# Everything that names a project, an account, a network or a machine is
# the account's to say, in jitsusama.gcp-provider, and has no default
# here. Until the account names a project the node is given no provider.
{ mycelium }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.gcp-provider;
  inherit (lib) mkOption types;
  gib = types.ints.between 1 65536;
  provider = pkgs.callPackage ./package.nix {
    inherit (config.jitsusama.mycelium) realm;
    inherit (cfg)
      project
      actsAs
      zones
      subnet
      labels
      namePrefix
      networkTag
      stateFolder
      image
      imageFloor
      imageLandedAs
      declared
      from
      tokenFile
      roomReadsCache
      roomAccount
      placesAtMost
      diskGib
      diskType
      dataDisk
      dataGib
      dataType
      dataClones
      roomBar
      afterMake
      metadataFiles
      feeders
      sessionsAtMost
      offered
      machineType
      tunnelGcloud
      iapTunnel
      apiToken
      gcloudPath
      ;
    # Where the realm's necromass gatherer is linked below, run before
    # each release deletes a VM: linked, not named by its store path,
    # since the gatherer is built from the node's providers, this one
    # among them. For the same reason it is named whether or not one is
    # linked there: whether the account has a gatherer is read from the
    # node's providers, so the provider can't be built on the answer.
    # The path is under the account's configuration, which core's fence
    # lets no fenced command write.
    gather = "${config.xdg.configHome}/gcp-provider/necromass-gather";
  };
in
{
  imports = [ mycelium ];

  options.jitsusama.gcp-provider = {
    project = mkOption {
      type = types.nullOr types.str;
      default = null;
      example = "a-lab";
      description = ''
        The Google Cloud project the provider makes its machines in. None
        gives the node no provider, and asks for none of the settings
        beside it.
      '';
    };
    actsAs = mkOption {
      type = types.str;
      example = "agents@a-lab.iam.gserviceaccount.com";
      description = ''
        The service account every gcloud call acts as, whoever runs the
        provider, so the project's log tells its calls from the person's.
      '';
    };
    zones = mkOption {
      type = types.nonEmptyListOf types.str;
      example = [
        "us-central1-a"
        "us-central1-b"
      ];
      description = ''
        The zones a make tries, in order, passing one out of stock for the
        next: zones of us-central1 alone, since the costs the provider
        says are that region's list prices, rounded up so none is below
        what a machine bills.
      '';
    };
    subnet = mkOption {
      type = types.str;
      example = "made-machines";
      description = ''
        The subnet its machines join: one whose network gives a machine
        with no public address its way out.
      '';
    };
    labels = mkOption {
      type = types.str;
      example = "owner=someone,made-by=gcp-provider";
      description = ''
        The labels every machine made here carries, as gcloud takes them.
      '';
    };
    namePrefix = mkOption {
      type = types.strMatching "[a-z][a-z0-9-]{0,30}-";
      example = "made-";
      description = ''
        What every machine's name opens with, ending at a hyphen, before
        its asker and the time it was made, so the account acted as may
        be held to those names. A node image's name opens with it and
        `node-`.
      '';
    };
    networkTag = mkOption {
      type = types.str;
      example = "made-machine";
      description = ''
        The network tag every machine carries, which a firewall may hold
        it by.
      '';
    };
    stateFolder = mkOption {
      type = types.str;
      example = "kept-apart/gcp-provider";
      description = ''
        The folder of the account's state the provider keeps its places,
        their keys and its logs under, from that state's top. Name one
        the machine's fence empties for a fenced command, as a row of
        `jitsusama.pi.harness.settings`' hidden places does: in any
        other, what runs fenced reads each machine's private keys and
        writes the files the provider decides who may ask by.
      '';
    };
    image = mkOption {
      type = types.str;
      example = "made-node-0a1b2c";
      description = ''
        The image its machines boot, by its name in the project.
      '';
    };
    imageFloor = mkOption {
      type = types.ints.positive;
      example = 1;
      description = ''
        The oldest image a make falls back to while `image` has no id
        logged, by its place among the images logged with an id and a
        landed commit, the first being 1.
      '';
    };
    imageLandedAs = mkOption {
      type = types.strMatching "[a-z0-9_-]{1,32}";
      example = "landed";
      description = ''
        The name each line of the image's make log says by the commit the
        image was landed from.
      '';
    };
    declared = mkOption {
      type = types.attrsOf types.anything;
      description = ''
        What each made machine's node declares, and so what the
        provider's offers promise it will: where it reaches, whether it
        costs, its taints and how each kind of fence runs a command
        there, as mycelium reads a node's declaration.
      '';
    };
    from = mkOption {
      type = types.strMatching "[a-z0-9][a-z0-9-]*";
      example = "desk";
      description = ''
        This machine's name in the realm its node is of, which a made
        machine knows its maker by: small letters, digits and hyphens,
        since a made machine keeps no maker of another shape.
      '';
    };
    tokenFile = mkOption {
      type = types.nullOr types.str;
      default = null;
      description = ''
        The file this machine is fed an access token in, by its whole
        path, which every call starts from and still acts as `actsAs`,
        for a machine with no login of gcloud's. None leaves gcloud its
        own login.
      '';
    };
    roomReadsCache = mkOption {
      type = types.bool;
      default = false;
      description = ''
        Whether a room is made as `roomAccount`, for an image that mounts
        a cache that account alone may read. Nothing else is ever made
        with an account.
      '';
    };
    roomAccount = mkOption {
      type = types.nullOr types.str;
      default = null;
      example = "cache-reader@a-lab.iam.gserviceaccount.com";
      description = ''
        The one service account a room reading the cache is made as,
        scoped to reading Cloud Storage.
      '';
    };
    placesAtMost = mkOption {
      type = types.ints.between 1 9999;
      example = 4;
      description = ''
        The most machines made here that may run at once, for any askers:
        a ceiling over what bills. A stopped machine's place isn't
        counted.
      '';
    };
    diskGib = mkOption {
      type = gib;
      example = 100;
      description = ''
        Each machine's boot disk's size in GiB, which the provider
        refuses under the image's own.
      '';
    };
    diskType = mkOption {
      type = types.str;
      default = "pd-balanced";
      description = ''
        Each machine's boot disk's kind, one Compute Engine gives the
        shapes offered.
      '';
    };
    dataDisk = mkOption {
      type = types.strMatching "[a-z][a-z0-9]{0,15}";
      default = "data";
      description = ''
        Each machine's second disk's name, which its image mounts: the
        device's name and, after the machine's, the disk's, as one word
        of small letters and digits. A file of
        that name and `-snapshot` in the provider's state names the
        snapshot each is made of.
      '';
    };
    dataGib = mkOption {
      type = gib;
      example = 200;
      description = ''
        Each machine's data disk's size in GiB. A snapshot of a larger
        disk still makes one of the snapshot's size.
      '';
    };
    dataType = mkOption {
      type = types.str;
      default = "pd-balanced";
      description = ''
        Each machine's data disk's kind, held as the boot disk's is.
      '';
    };
    dataClones = mkOption {
      type = types.bool;
      default = false;
      description = ''
        Whether a make gives a machine its data disk by a clone of a
        disk kept filled of the data snapshot in its zone, which the
        cloud makes in seconds where it fills one of the snapshot in
        minutes. Each zone a make lands in then keeps one disk of
        `dataGib` and `dataType`, billed whether or not a machine is
        made. The cloud makes one clone of a disk in thirty seconds,
        so makes asked inside forty of each other each take another
        of `zones`, the first that keeps such a disk or else the
        first none of them took, and land there; one that finds
        every zone taken fills. It needs `apiToken`, by which alone a clone is asked; a
        make that finds no filled disk ready fills as it would
        without. Every make that ends with a machine deletes, in
        the zones it read, the filled disks no make here would
        clone: one of a snapshot kept before, and each of them once
        this is unset while `apiToken` stays. A provider built
        before this option, or with no `apiToken`, deletes none, so
        going back to one leaves them to be deleted by hand. So the
        providers of one `project` and
        `namePrefix` keep one snapshot, `dataGib` and `dataType`
        between them and set this alike, or each deletes the
        other's. One in a zone taken out of `zones`, or named by a
        `namePrefix` or `dataDisk` since changed, is seen by no make
        and is deleted by hand.
      '';
    };
    roomBar = mkOption {
      type = types.nullOr (types.either types.path types.str);
      default = null;
      description = ''
        A script every machine made here runs as root at each boot,
        passed at its make as Compute Engine's startup-script: a path,
        so the provider holds the file as it was when built, or a file's
        whole path as words.
      '';
    };
    afterMake = mkOption {
      type = types.nullOr types.package;
      default = null;
      description = ''
        A program each make starts once its machine stands, as
        `PROGRAM PLACE ZONE ID`, in a user unit of its own
        (`gcp-provider-after-PLACE`), given the provider's project,
        account and token program: for what only a hand holding the
        cloud's account can lay on a machine once it has booted. The
        make answers without waiting on it. None starts nothing.
      '';
    };
    metadataFiles = mkOption {
      type = types.attrsOf (types.either types.path types.str);
      default = { };
      example = lib.literalExpression "{ room-door = ./room-door.sh; }";
      description = ''
        Files every machine made here is given as keys of its metadata,
        by the key each is given as, passed at its make beside the
        startup script: for what its image reads at its first boot. Each
        a path, or a file's whole path as words, with no comma, `=` or
        space in it or its key; a key the provider writes itself, the
        startup script's among them while `roomBar` is set, is refused.
      '';
    };
    feeders = mkOption {
      type = types.listOf types.str;
      default = [ ];
      description = ''
        The cells on this machine that feed an agents' shared machine its
        session credentials, for which `run` opens on such a machine
        whoever made it.
      '';
    };
    sessionsAtMost = mkOption {
      type = types.ints.between 1 999;
      example = 8;
      description = ''
        The most sessions one machine made here holds, offered beside
        what its node declares, so a start past it has another machine
        made.
      '';
    };
    offered = mkOption {
      type = types.listOf types.str;
      example = [ "c3-standard-4-spot" ];
      description = ''
        The shapes offered, one or more of those provider.sh prices: a
        shape it doesn't price is refused as the provider is built.
      '';
    };
    machineType = mkOption {
      type = types.nullOr types.str;
      default = null;
      example = "n2-standard-96";
      description = ''
        The one machine type made and offered: a shape of another type is
        refused. None makes any type offered.
      '';
    };
    tunnelGcloud = mkOption {
      type = types.nullOr types.package;
      default = null;
      description = ''
        The gcloud that holds the link's tunnel, where it isn't the one
        on the path.
      '';
    };
    iapTunnel = mkOption {
      type = types.nullOr types.package;
      default = null;
      description = ''
        A lighter program that holds the tunnel, taking gcloud's own
        words, for a place whose `tunnel` file names it.
      '';
    };
    apiToken = mkOption {
      type = types.nullOr types.package;
      default = null;
      description = ''
        The program that says the token of `actsAs` for Compute
        Engine's API, asked as `auth print-access-token
        --impersonate-service-account=NAME`: a start and a stop then
        ask the cloud over HTTPS, and start no gcloud, and so does
        a make, its create among what it asks. None leaves every
        call to gcloud.
      '';
    };
    gcloudPath = mkOption {
      type = types.nullOr types.str;
      default = null;
      description = ''
        A folder put first on the provider's path, for the gcloud that
        makes, finds and deletes machines, where a node's path holds
        none. Name one that holds gcloud alone: whatever else is in it
        is run before the provider's own tools. None leaves the path as
        it's found.
      '';
    };
    package = mkOption {
      type = types.package;
      readOnly = true;
      default = provider;
      defaultText = lib.literalMD "the provider, built on the settings beside it";
      description = ''
        The provider as it is given to the node, for whatever else of the
        account's runs it by hand.
      '';
    };
  };

  config = lib.mkIf (cfg.project != null) {
    jitsusama.mycelium.providers = [ "${provider}/bin/gcp-provider" ];
    # The realm's necromass gatherer, where the provider runs it from
    # before a release (package.nix's `gather`), wherever the account
    # takes necromass's module for the realm this node makes machines in.
    xdg.configFile."gcp-provider/necromass-gather" = lib.mkIf (
      (config.jitsusama.necromass.gathers or { }) ? ${config.jitsusama.mycelium.realm}
    ) { source = config.jitsusama.necromass.gathers.${config.jitsusama.mycelium.realm}; };
  };
}
