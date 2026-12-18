# The provider, provider.sh, as a program with its settings in place:
# home.nix builds it from the account's options, and the checks with a
# stand-in gcloud put first on the path. Every setting that names a
# project, an account or a place is asked for and has no default, since
# those are of whoever builds on this.
{
  lib,
  writeShellApplication,
  writeText,
  coreutils,
  curl,
  findutils,
  gawk,
  gnugrep,
  gnused,
  jq,
  openssh,
  util-linux,
  stdenv,
  systemd,
  # The gcloud that holds the link's tunnel, or none, which leaves it
  # the gcloud on the path.
  tunnelGcloud ? null,
  # The light tunnel, which holds it in a place whose `tunnel` file
  # names it (provider.sh's `iap_tunnel`).
  iapTunnel ? null,
  # The program that says the token of `actsAs` for Compute Engine's
  # API, asked in gcloud's own words (`auth print-access-token
  # --impersonate-service-account=NAME`), which a start and a stop then
  # ask the cloud by over HTTPS, in about a second where gcloud's calls
  # took sixteen, and a make reads the cloud and asks its create by
  # (api.sh); or none, which leaves every call to gcloud.
  apiToken ? null,
  # Put first on the path, for the gcloud that makes, finds and deletes
  # machines; none leaves the path as it's found.
  gcloudPath ? null,
  # The image its machines boot, by its name in the project, and what
  # each of its nodes declares.
  image,
  # The oldest image a make falls back to while `image` has no id logged,
  # by its place among the images the image's make logged with one and
  # a landed commit, the first being 1 (provider.sh's `logged_image`),
  # and the name each line of that log says its landed commit by.
  imageFloor,
  imageLandedAs,
  declared,
  # The realm a made machine's node joins, and this machine's name in it.
  realm,
  from,
  # The project its machines are made in, and the account every gcloud
  # call acts as, whoever runs the provider.
  project,
  actsAs,
  # What every machine's name opens with, ending at a hyphen, so the
  # account it acts as may be held to those names; a node image's name
  # opens with it and `node-`. And the network tag each machine carries,
  # which a firewall may hold it by.
  namePrefix,
  networkTag,
  # The folder of the account's state it keeps its places, keys and logs
  # under, from that state's top: one a fence empties for a fenced
  # command keeps a machine's private keys from it. It has no folder of
  # its own to fall to, since one nobody named is one no fence was told
  # to empty.
  stateFolder,
  # The file this machine is fed an access token in, which every call
  # starts from and still acts as `actsAs`, for a machine with no login
  # of gcloud's; or none, which leaves gcloud its own login
  # (provider.sh's `token_file`). A path as words, never a store
  # path: the token is fed long after this is built.
  tokenFile ? null,
  # Where the realm's necromass gatherer is linked
  # (jitsusama.necromass.gathers, by home.nix), which a release runs
  # before it deletes a VM; or none, which gathers nothing. A path as
  # words, never the gatherer's store path: the gatherer names this
  # provider among the node's, so it is linked after this is built.
  gather ? null,
  # The zones a make tries, in order, and the subnet its machines join:
  # one whose network gives a machine with no public address its way
  # out.
  zones,
  subnet,
  # The labels every machine made here carries, as gcloud takes them.
  labels,
  # Whether a room is made as `roomAccount`, the one account that may
  # only read a cache its image mounts, and that account, or none.
  roomReadsCache ? false,
  roomAccount ? null,
  # The most VMs made here that may run at once, for any askers: a
  # ceiling over what runs, since each bills; a stopped machine's place
  # isn't counted. Not `most`, which callPackage would fill with
  # nixpkgs' pager of that name.
  placesAtMost,
  # Each machine's boot disk: its size in GiB, a whole number from 1
  # to the 65,536 of Compute Engine's largest disk, which the provider
  # refuses under the image's own, and its kind, one of `diskTypes`
  # below (provider.sh's `disk_gib`).
  diskGib,
  diskType ? "pd-balanced",
  # Each machine's data disk, which its image mounts: its name, the
  # device's and, after the machine's, the disk's; its size in GiB and
  # its kind, held as the boot disk's are (provider.sh's `data_gib`).
  # A snapshot of a larger disk still makes one of the snapshot's size.
  dataDisk ? "data",
  dataGib,
  dataType ? "pd-balanced",
  # Whether a make gives a machine its data disk by a clone of a disk
  # kept filled of the data snapshot in its zone, in seconds where the
  # cloud fills one of the snapshot in minutes (provider.sh's
  # `clone_data`). Each zone a make lands in then keeps one disk of
  # the data disk's size and kind, which the realm pays for whether or
  # not a machine is made, so it is off unless said. Makes asked
  # inside forty seconds of each other each take another zone, since
  # the cloud makes one clone of a disk in thirty (provider.sh's
  # `turn_first`). Said no longer,
  # the next make with a token program deletes those disks. It is asked by Compute Engine's
  # API alone, so it needs `apiToken`.
  dataClones ? false,
  # A script every machine made here runs as root at each boot, passed
  # at its make as Compute Engine's startup-script, or none
  # (provider.sh's `room_bar`). A path, so
  # the provider holds a copy of the file as it was when it was built,
  # or a file's whole path as words; never a name alone, which would be
  # read from the folder of whoever runs the provider.
  roomBar ? null,
  # The program each make starts once its machine stands, as `PROGRAM
  # PLACE ZONE ID`, in a user unit of its own with the provider's
  # project, account and token program (provider.sh's `after_make`):
  # for what only a hand holding the cloud's account can lay on a
  # machine once it has booted, as its pool's signing key wrapped to its
  # own TPM. A package with a main program, or none, which starts
  # nothing.
  afterMake ? null,
  # Files every machine made here is given as keys of its metadata,
  # each key's value the file's words, passed at its make beside the
  # link's keys and the startup script (provider.sh's
  # `metadata_files`): for what its image reads at its first boot, as a
  # room's door. Each a path or a file's whole path as words, as
  # `roomBar` is. None by default.
  metadataFiles ? { },
  # The cells on this machine that feed an agents' shared machine its
  # session credentials: `run` opens for them on a machine listed in
  # agent-rooms or agent-machines, whoever made it (ISXEG8 5aee7820).
  # None by default.
  feeders ? [ ],
  # The most sessions one machine made here holds, each with a home and
  # a runs folder of its own.
  sessionsAtMost,
  # The shapes offered, of provider.sh's. A room is made only where
  # it's offered (provider.sh's make_machine).
  offered,
  # The one machine type made and offered: a shape of another type isn't
  # offered or made, whatever `offered` names. Null makes any type.
  machineType ? null,
  # The provider's script, as its text, which a check hurries its waits
  # in: text, so the hurried one is read from no build.
  text ? builtins.readFile ./provider.sh,
  # Its keep, read in before its dispatch, which asks for it, and after
  # the shellcheck lines that hold for the whole of provider.sh.
  keepScript ? ./keep.sh,
  # Its list, read in before its dispatch as its keep is.
  listScript ? ./list.sh,
  # Its road to Compute Engine's API, read in the same way.
  apiScript ? ./api.sh,
}:
let
  # The kinds of disk a c3 machine, the series of provider.sh's shapes
  # but the 96-core room, takes, by Compute Engine's tables of 1 December
  # 2026: pd-balanced and pd-ssd, which machines have been made with, and
  # hyperdisk-balanced, which none has yet. Not pd-standard or
  # pd-extreme, which those tables give c3 neither of. A shape of
  # another series changes this list with it. A kind outside it fails
  # here, as the provider is evaluated, before any machine is asked for.
  diskTypes = [
    "pd-balanced"
    "pd-ssd"
    "hyperdisk-balanced"
  ];
  # The kinds an n2 machine, the 96-core room's series, has been made
  # with: both disks of all 39 that stood on 3 December were pd-ssd or
  # pd-balanced. Those tables weren't read for n2, so a provider
  # offering that room takes one of these two for each disk.
  n2DiskTypes = [
    "pd-balanced"
    "pd-ssd"
  ];
  offersN2 = lib.any (lib.hasPrefix "n2-") offered;
  # Whether `gib` is a disk's size: a whole number of GiB that Compute
  # Engine makes a disk of.
  isGib = gib: builtins.isInt gib && gib >= 1 && gib <= 65536;
  imageShapes = import ../gcp-image/shapes.nix;
  # The shapes provider.sh prices, each as its name and its machine
  # type, read from the rows of its table: what it offers and makes is
  # held to them here, since a shape it doesn't price is passed over
  # by its offers without a word.
  priced = lib.filter (row: row != null) (
    map (builtins.match "  \"([a-z0-9-]+) ([a-z0-9-]+) [0-9]+ [0-9]+ [0-9.]+\"") (
      lib.splitString "\n" text
    )
  );
  typeOf =
    shape:
    lib.findFirst (row: row != null) null (
      map (row: if lib.head row == shape then lib.last row else null) priced
    );
  # Whether `value` is words of the shape `shape`, whole.
  shaped = shape: value: builtins.isString value && builtins.match shape value != null;
  # Whether `value` is a whole number from `least` to `most`.
  counted =
    least: most: value:
    builtins.isInt value && value >= least && value <= most;
  # A setting's refusal, which names it and says what it was given: the
  # program's own refusals of these name a variable of its script and
  # are met on a machine, on every word it is asked.
  refused =
    name: value: what:
    "gcp-provider's ${name} is ${builtins.toJSON value}, not ${what}";
  # A name as Compute Engine takes one for a network, a tag or an image,
  # and an account's address.
  named = "[a-z]([a-z0-9-]{0,61}[a-z0-9])?";
  address = "[a-z0-9][a-z0-9._-]*@[a-z0-9][a-z0-9.-]*";
  label = "[a-z][a-z0-9_-]{0,62}=[a-z0-9_-]{0,63}";
  # Each key of a made machine's metadata provider.sh writes itself,
  # read from its make's lines: the words of its --metadata and
  # --metadata-from-file, and the room's words it adds to them. Read
  # rather than listed, so a key a make comes to write is refused here
  # as a metadata file's from that make on.
  writtenKeys = lib.unique (
    lib.concatMap (
      line:
      let
        words = builtins.match ".*(room_words[+]?=\"?|\"--metadata(-from-file)?=)(.*)" line;
        keyOf = word: builtins.match "([a-z][a-z0-9-]*)=.*" word;
      in
      lib.optionals (words != null) (
        map lib.head (lib.filter (key: key != null) (map keyOf (lib.splitString "," (lib.last words))))
      )
    ) (lib.splitString "\n" text)
  );
  # The keys a metadata file may not take: those, but the startup
  # script's while the provider names none of its own.
  ownKeys = if roomBar == null then lib.remove "startup-script" writtenKeys else writtenKeys;
  # A key as Compute Engine takes one, and a file's whole path with no
  # comma, `=` or space, any of which gcloud would read a word apart at.
  metadataKey = "[A-Za-z0-9_-]{1,128}";
  wholePath = "/[^,= \t\n]*";
  dispatch = "\ncase \${1:-} in\n";
  provider = text;
  withKeep =
    lib.replaceStrings
      [ dispatch ]
      [
        (lib.concatStrings [
          "\n${builtins.readFile keepScript}"
          "\n${builtins.readFile listScript}"
          "\n${builtins.readFile apiScript}${dispatch}"
        ])
      ]
      provider;
  # What the script is told, each a variable it reads (provider.sh's
  # opening lines).
  settings = {
    GCP_PROVIDER_PROJECT = project;
    GCP_PROVIDER_ACTS_AS = actsAs;
    GCP_PROVIDER_ZONES = lib.concatStringsSep " " zones;
    GCP_PROVIDER_SUBNET = subnet;
    GCP_PROVIDER_IMAGE = image;
    GCP_PROVIDER_IMAGE_FLOOR = toString imageFloor;
    GCP_PROVIDER_IMAGE_LANDED = imageLandedAs;
    GCP_PROVIDER_PREFIX = namePrefix;
    GCP_PROVIDER_TAG = networkTag;
    GCP_PROVIDER_STATE = stateFolder;
    GCP_PROVIDER_LABELS = labels;
    GCP_PROVIDER_MOST = toString placesAtMost;
    GCP_PROVIDER_DISK_GIB = toString diskGib;
    GCP_PROVIDER_DISK_TYPE = diskType;
    GCP_PROVIDER_DATA_DISK = dataDisk;
    GCP_PROVIDER_DATA_GIB = toString dataGib;
    GCP_PROVIDER_DATA_TYPE = dataType;
    GCP_PROVIDER_DATA_CLONES = if dataClones then "yes" else "";
    GCP_PROVIDER_SESSIONS = toString sessionsAtMost;
    GCP_PROVIDER_OFFERED = lib.concatStringsSep " " offered;
    GCP_PROVIDER_MACHINE_TYPE = if machineType == null then "" else machineType;
    GCP_PROVIDER_REALM = realm;
    GCP_PROVIDER_FROM = from;
    GCP_PROVIDER_ROOM_READS_CACHE = if roomReadsCache then "1" else "0";
    GCP_PROVIDER_ROOM_ACCOUNT = if roomAccount == null then "" else roomAccount;
    GCP_PROVIDER_FEEDERS = lib.concatStringsSep " " feeders;
    GCP_PROVIDER_DECLARED = "${writeText "declared.json" (builtins.toJSON declared)}";
    # Each said on every build, blank where none is named: left unsaid,
    # the provider would read it from whoever runs it, and the script
    # is root's on every machine it makes, as a tunnel's program is what
    # ssh runs to reach one.
    GCP_PROVIDER_ROOM_BAR = if roomBar == null then "" else "${roomBar}";
    GCP_PROVIDER_AFTER_MAKE = if afterMake == null then "" else lib.getExe afterMake;
    GCP_PROVIDER_METADATA_FILES = lib.concatStringsSep "," (
      lib.mapAttrsToList (key: file: "${key}=${file}") metadataFiles
    );
    GCP_PROVIDER_TOKEN_FILE = if tokenFile == null then "" else tokenFile;
    GCP_PROVIDER_GATHER = if gather == null then "" else gather;
    GCP_PROVIDER_TUNNEL_GCLOUD = if tunnelGcloud == null then "" else "${tunnelGcloud}/bin/gcloud";
    GCP_PROVIDER_IAP_TUNNEL = if iapTunnel == null then "" else lib.getExe iapTunnel;
    GCP_PROVIDER_API_TOKEN = if apiToken == null then "" else lib.getExe apiToken;
    # The program that makes the body a create is asked of the cloud's
    # API by, of the words gcloud's would be given (api.sh's api_body).
    GCP_PROVIDER_CREATE_BODY = "${./create-body.jq}";
  };
  # The longest name a disk of a machine's may take: its opening, an
  # asker's sixteen letters, a hyphen and the ten digits of its time,
  # then a hyphen and the data disk's name, and the `-read` a copy of it
  # for another machine ends with.
  longestDisk = lib.stringLength namePrefix + 27 + 1 + lib.stringLength dataDisk + 5;
  # Each said in the script's own words, in single quotes, rather than
  # as writeShellApplication's runtimeEnv, which writes a plain word
  # bare: shellcheck reads a bare word with dashes in it, as a project's
  # name is, as a sum meant and not worked out, and fails the build.
  told = lib.concatStrings (
    lib.mapAttrsToList (
      name: value: "export ${name}='${lib.replaceStrings [ "'" ] [ "'\\''" ] value}'\n"
    ) settings
  );
in
assert lib.assertMsg (priced != [ ]) "provider.sh holds no table of shapes to hold offered to";
# None offered ends every word the provider is asked, its help among
# them, and one the table doesn't price is never offered.
assert lib.assertMsg (
  builtins.isList offered && offered != [ ] && lib.all (shape: typeOf shape != null) offered
) (refused "offered" offered "one or more of the shapes provider.sh prices");
# The program compares the type whole, so the opening of one, which
# every shape's name would still open with, makes and offers nothing.
assert lib.assertMsg (machineType == null || lib.all (shape: typeOf shape == machineType) offered)
  "gcp-provider offers ${toString offered}, but makes ${toString machineType} alone, so a shape of another type would be offered and refused";
# Each of these reaches a line of ssh's or gcloud's as it is written,
# and the program takes blank for unsaid and ends on it.
assert lib.assertMsg (shaped "[a-z][a-z0-9-]{4,28}[a-z0-9]" project) (
  refused "project" project "a project's id of small letters, digits and hyphens"
);
assert lib.assertMsg (shaped address actsAs) (
  refused "actsAs" actsAs "a service account's address"
);
assert lib.assertMsg (roomAccount == null || shaped address roomAccount) (
  refused "roomAccount" roomAccount "null or a service account's address"
);
# The costs provider.sh and keep.sh say are us-central1's list, and are
# rounded up so none is below what a machine bills: in a dearer region
# each would be. A zone of another waits for the table to be a setting.
assert lib.assertMsg
  (builtins.isList zones && zones != [ ] && lib.all (shaped "us-central1-[a-z]") zones)
  (
    refused "zones" zones
      "one or more zones of us-central1, the region whose list prices provider.sh says its costs by"
  );
assert lib.assertMsg (shaped named subnet) (
  refused "subnet" subnet "a subnet's name of small letters, digits and hyphens"
);
assert lib.assertMsg (shaped named networkTag) (
  refused "networkTag" networkTag "a network tag of small letters, digits and hyphens"
);
assert lib.assertMsg (shaped named image) (
  refused "image" image "an image's name of small letters, digits and hyphens"
);
assert lib.assertMsg (shaped "${label}(,${label})*" labels) (
  refused "labels" labels
    "labels as gcloud takes them, each a key, = and a value, with commas between"
);
assert lib.assertMsg (counted 1 999999 imageFloor) (
  refused "imageFloor" imageFloor "the place of a logged image, a whole number from 1 to 999999"
);
assert lib.assertMsg (counted 1 9999 placesAtMost) (
  refused "placesAtMost" placesAtMost "a whole number of machines from 1 to 9999"
);
assert lib.assertMsg (counted 1 999 sessionsAtMost) (
  refused "sessionsAtMost" sessionsAtMost "a whole number of sessions from 1 to 999"
);
# The realm is written to each machine beside its maker, and a made
# machine keeps neither in another shape, so its node would never start.
assert lib.assertMsg (shaped "[a-z0-9][a-z0-9-]*" realm) (
  refused "realm" realm
    "a realm's name of small letters, digits and hyphens, which a made machine keeps its realm by"
);
# A feeder is read as one word of a line of them.
assert lib.assertMsg (builtins.isList feeders && lib.all (shaped "[A-Za-z0-9_-]+") feeders) (
  refused "feeders" feeders "cells, each by its one word of letters, digits, hyphens and underscores"
);
# Blank or a folder from elsewhere would put the folder of whoever runs
# the provider first on its path, ahead of its own tools.
assert lib.assertMsg (gcloudPath == null || shaped "/[A-Za-z0-9/._+-]*" gcloudPath) (
  refused "gcloudPath" gcloudPath "null or a folder by its whole path, of plain letters"
);
assert lib.assertOneOf "gcp-provider's diskType" diskType diskTypes;
assert lib.assertOneOf "gcp-provider's dataType" dataType diskTypes;
assert lib.assertMsg (!offersN2 || (lib.elem diskType n2DiskTypes && lib.elem dataType n2DiskTypes))
  "gcp-provider offers an n2 room on ${diskType} and ${dataType} disks, not each one of ${toString n2DiskTypes}";
# A size that isn't one fails here too, rather than in the arithmetic of
# an offer or at Compute Engine's create.
assert lib.assertMsg (isGib diskGib)
  "gcp-provider's diskGib is ${builtins.toJSON diskGib}, not a whole number of GiB from 1 to 65536";
assert lib.assertMsg (isGib dataGib)
  "gcp-provider's dataGib is ${builtins.toJSON dataGib}, not a whole number of GiB from 1 to 65536";
assert lib.assertMsg
  (tokenFile == null || (builtins.isString tokenFile && lib.hasPrefix "/" tokenFile))
  "gcp-provider's tokenFile is null or the whole path of a file, as words: blank or a path from elsewhere would have gcloud use its own login";
assert lib.assertMsg (gather == null || (builtins.isString gather && lib.hasPrefix "/" gather))
  "gcp-provider's gather is null or the whole path of a link, as words: a store path would make the gatherer, which names this provider, a part of it";
assert lib.assertMsg (roomBar == null || lib.hasPrefix "/" "${roomBar}")
  "gcp-provider's roomBar is null or a file by its whole path: a name alone would be read from the folder of whoever runs the provider, and the script is root's on every machine it makes";
# A make whose lines no longer read as they did would refuse nothing
# the provider writes, so the reading is held to the keys it must find.
assert lib.assertMsg (lib.all (key: lib.elem key writtenKeys) [
  "mycelium-realm"
  "mycelium-link-key"
  "startup-script"
  "room-wake"
  "room-no-seats"
]) "provider.sh's make no longer reads as the lines package.nix reads the metadata it writes from";
# A key the provider writes would reach Compute Engine twice, which it
# refuses, or stand in for the provider's own word; a key or a path
# gcloud would read as two gives some other key, or none.
assert lib.assertMsg (builtins.isAttrs metadataFiles) (
  refused "metadataFiles" metadataFiles "files by the metadata key each is given as"
);
assert lib.all (
  key:
  let
    file = metadataFiles.${key};
  in
  lib.assertMsg (
    !lib.elem key ownKeys
  ) "gcp-provider's metadataFiles names ${key}, a key of the metadata the provider writes itself"
  && lib.assertMsg (shaped metadataKey key) (
    refused "metadataFiles" key "a key of small and large letters, digits, hyphens and underscores"
  )
  && lib.assertMsg (lib.isStringLike file && shaped wholePath "${file}") (
    refused "metadataFiles.${key}" file
      "a file by its whole path, with no comma, = or space, which gcloud would read a word apart at"
  )
) (builtins.attrNames metadataFiles);
assert lib.assertMsg (!roomReadsCache || roomAccount != null)
  "gcp-provider's roomReadsCache is set with no roomAccount, the account a room reading the cache is made as";
# A name that doesn't end at a hyphen would run into the asker's, and one
# of other letters is no VM's name; provider.sh reads it into patterns.
assert lib.assertMsg (builtins.match "[a-z][a-z0-9-]{0,30}-" namePrefix != null)
  "gcp-provider's namePrefix is ${builtins.toJSON namePrefix}, not small letters, digits and hyphens ending at a hyphen";
# The data disk's name is one word: a read copies a machine's disks by
# its name and one word after it, and would pass over a disk of two.
assert lib.assertMsg (builtins.match "[a-z][a-z0-9]{0,15}" dataDisk != null)
  "gcp-provider's dataDisk is ${builtins.toJSON dataDisk}, not one short word of small letters and digits";
# A read names its copies by a disk's name and `-read`, so a data disk
# of that name would be passed over as a copy and then stand in the way
# of the boot disk's.
assert lib.assertMsg (
  dataDisk != "read"
) "gcp-provider's dataDisk is \"read\", the word a read ends its copies' names with";
# Compute Engine names nothing past 63 characters, and would refuse the
# disk at a make or its copy at a read, for an asker of a long name alone.
assert lib.assertMsg (longestDisk <= 63)
  "gcp-provider's namePrefix and dataDisk would name a disk's copy in ${toString longestDisk} characters, past Compute Engine's 63";
# A clone is asked of the cloud's API alone, so a provider told to
# clone with no token program would fill every data disk and say
# nothing of why. The disk kept filled for clones is named in fewer
# characters than a disk's copy is, held to 63 above: the opening,
# the data disk's name, `-filled-` and a snapshot's id of twenty
# digits at the most, 28 past the two where a copy's is 33.
assert lib.assertMsg (
  !dataClones || apiToken != null
) "gcp-provider's dataClones is set with no apiToken, the program a clone is asked of the cloud by";
# The made machine keeps a maker only by a plain name, and lets in no key
# said by another, so one it would refuse is refused before a machine is
# made and billed that nothing then reaches.
assert lib.assertMsg (builtins.match "[a-z0-9][a-z0-9-]*" from != null)
  "gcp-provider's from is ${builtins.toJSON from}, not a plain name of small letters, digits and hyphens, which a made machine keeps its maker by";
# The field is read into jq as a name, and held to the one shape the
# image's make is built to write it in (gcp-image's shapes.nix): a field
# the make refuses is one no line carries, and a make then finds no
# image to fall back to though every one is logged. The images' names
# open with this provider's own and `node-`, held the same way.
assert lib.assertMsg (imageShapes.isLandedField imageLandedAs)
  "gcp-provider's imageLandedAs: ${imageShapes.notALandedField imageLandedAs}";
assert lib.assertMsg (imageShapes.isPrefix "${namePrefix}node-")
  "gcp-provider's namePrefix and node-: ${imageShapes.notAPrefix "${namePrefix}node-"}";
assert lib.assertMsg
  (builtins.match "[a-z0-9][a-z0-9._-]*(/[a-z0-9][a-z0-9._-]*)*" stateFolder != null)
  "gcp-provider's stateFolder is ${builtins.toJSON stateFolder}, not a folder's path from the top of the account's state";
assert lib.assertMsg (
  withKeep != provider
) "provider.sh has no dispatch to read keep.sh, list.sh and api.sh in before";
writeShellApplication {
  name = "gcp-provider";
  # systemd-run gives each ssh master a scope of its own (provider.sh's
  # own_scope); a Mac has none, and dials its masters bare.
  runtimeInputs = [
    coreutils
    curl
    findutils
    gawk
    gnugrep
    gnused
    jq
    openssh
    util-linux
  ]
  ++ lib.optional stdenv.hostPlatform.isLinux systemd;
  text = ''
    ${told}
    ${lib.optionalString (gcloudPath != null) ''PATH='${gcloudPath}':"$PATH"''}
    ${withKeep}
  '';
}
