# The settings gcp-provider's checks build their providers on, each made
# up, and what their made machines' nodes declare, in the shape one takes:
# a project, the account acted as and the one a room reading a cache is
# made as, the names and the tag its machines carry, and a folder of state
# that isn't package.nix's own, so a provider that read none of them would
# show. A file of its own since two folders' checks take them: this
# folder's, and the rule that runs every command for its help.
{ pkgs }:
let
  # A launcher's stand-in, by the name a made machine's would be found by:
  # the checks read only that an offer says it as it was declared.
  launcher = name: "${pkgs.writeShellScript name ''exec "$@"''}";
  # What cuts a tree there, and one of another repository, each a
  # stand-in too, under bin as a real one is found. A file written out,
  # not a writeShellScriptBin: it is no command a person runs, which
  # commands-agree reads each of those in a file outside the tests as.
  cuts =
    name:
    "${
      pkgs.writeTextFile {
        inherit name;
        destination = "/bin/${name}";
        executable = true;
        text = ''
          #!${pkgs.runtimeShell}
          exec "$@"
        '';
      }
    }/bin/${name}";
  # The gcloud a provider built on these settings finds first, which
  # asks nothing of any cloud and says why.
  refuses = pkgs.writeTextFile {
    name = "gcloud-asks-no-cloud";
    destination = "/bin/gcloud";
    executable = true;
    text = ''
      #!${pkgs.runtimeShell}
      echo "gcloud: this provider is built on made-up settings and asks no cloud" >&2
      exit 69
    '';
  };
  # What a made machine's node declares, made up in the shape one takes:
  # where it reaches, that it costs, and how each kind of fence runs a
  # command there.
  declared =
    let
      strict = {
        builders = [ ];
        forges = [ ];
        secrets = [ ];
        runs = [
          (launcher "run-as-worker-strict")
          "--"
        ];
        runs_beside = [
          (launcher "run-as-worker-beside")
          "--beside"
          "--"
        ];
      };
    in
    {
      reach = [
        "made-up-network"
        "model-gateway"
      ];
      outlives = [ ];
      costs_money = true;
      taints = [ ];
      arrives_fenced = true;
      trees.cut = cuts "cut-a-tree";
      trees.repository = cuts "cut-a-repositorys-tree";
      fence = {
        inherit strict;
        fence = strict // {
          runs = [
            (launcher "run-as-worker-fence")
            "--"
          ];
        };
        none = strict // {
          runs = [
            (launcher "run-as-worker-none")
            "--"
          ];
        };
      };
    };
  settings = {
    project = "made-up-project";
    actsAs = "maker@made-up-project.iam.gserviceaccount.com";
    roomAccount = "cache-reader@made-up-project.iam.gserviceaccount.com";
    zones = [
      "us-central1-a"
      "us-central1-b"
      "us-central1-c"
      "us-central1-f"
    ];
    subnet = "made-up-subnet";
    labels = "owner=somebody,cell=gcp-provider";
    namePrefix = "made-gcp-machine-";
    networkTag = "made-gcp-machine";
    stateFolder = "kept-apart/gcp-provider";
    image = "made-gcp-machine-node-standin";
    # The second image the check's logs hold an id and a landed commit
    # for, so a log's first falls below it.
    imageFloor = 2;
    # Not the word a provider that read no setting would guess.
    imageLandedAs = "landed-from";
    inherit declared;
    realm = "work";
    from = "home";
    placesAtMost = 44;
    diskGib = 100;
    dataGib = 200;
    sessionsAtMost = 40;
    # Any machine type, offering the small c3 shapes the stand-ins
    # make: what one type refuses is `oneType`'s.
    machineType = null;
    offered = [
      "c3-standard-4-spot"
      "c3-standard-8-spot"
      "c3-standard-22-spot"
      "c3-standard-22-room"
    ];
    feeders = [ "Feeder_1" ];
    # A provider built on these as they stand asks no cloud: its project
    # is made up but in a real one's shape, so it could be somebody's.
    # The checks that run it put their stand-ins here instead.
    gcloudPath = "${refuses}/bin";
  };
in
settings
