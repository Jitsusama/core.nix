# The body Compute Engine's API takes for the create of a VM, made of
# the words gcloud's `instances create` would be given for it, so one
# list of words says what a machine is made as by either road
# (provider.sh's asks_create, api.sh's api_body). Given the VM's
# $name, its $zone and $project, the API's address as $api, the files
# its --metadata-from-file words name as $files, each a key and the
# file's whole text, and the words after `--args`.
#
# Each word is translated as gcloud translates it, read off the
# request gcloud 593 writes with --log-http for these words (18
# December), down to the fields it sends that no word names, and
# gcloud-creates.json holds what it wrote. A word this holds no
# translation of, one said twice and one of them left out each end
# it with an error and no body: the create is then gcloud's, so a
# word a make comes to say is made by gcloud until this learns it.
def said($word):
  [$ARGS.positional[] | select(startswith("--" + $word + "=")) | ltrimstr("--" + $word + "=")];
def one($word): said($word) | if length == 1 then .[0] else error("no one " + $word) end;
def bare($word): [$ARGS.positional[] | select(. == "--" + $word)] | length == 1;
def needs($word): if bare($word) then true else error("no " + $word) end;
def pairs: split(",") | map(capture("^(?<key>[^=]+)=(?<value>.*)$") // error("no pair"));
def only($keys): if (keys - $keys) == [] then . else error("a disk said otherwise") end;
def gib: capture("^(?<n>[1-9][0-9]*)GB$").n // error("no size");
($api + "/projects/" + $project) as $of
| ($of + "/zones/" + $zone) as $at
| [
    "machine-type", "provisioning-model", "instance-termination-action", "max-run-duration",
    "maintenance-policy", "subnet", "tags", "image", "image-project", "boot-disk-size",
    "boot-disk-type", "create-disk", "disk", "service-account", "scopes", "labels", "metadata",
    "metadata-from-file"
  ] as $valued
| [
    "no-address", "shielded-vtpm", "shielded-integrity-monitoring", "no-shielded-secure-boot",
    "enable-nested-virtualization", "restart-on-failure", "no-restart-on-failure",
    "no-service-account", "no-scopes"
  ] as $plain
| [$ARGS.positional[] | select(startswith("--") and contains("=")) | ltrimstr("--") | split("=")[0]] as $given
# A plain word is one only with its dashes, as gcloud reads it:
# without them it is in neither list, and the count refuses it.
| [$ARGS.positional[] | select(startswith("--") and (contains("=") | not)) | ltrimstr("--")] as $flags
| (($given - $valued) + ($flags - $plain)) as $unknown
| if $unknown != [] then error("no translation of " + ($unknown | join(", ")))
  elif ($given + $flags | length) != ($ARGS.positional | length) then error("a word that is no flag")
  elif ($given + $flags | length) != ($given + $flags | unique | length) then error("a word said twice")
  else . end
# The files given are the ones the words name, each once: a body
# is never made of a file no word asked for, nor without one.
| (said("metadata-from-file") | map(pairs | map(.key)) | add // [] | sort) as $named
| if ($files | map(.key) | sort) != $named or ($named | unique) != $named
  then error("files other than --metadata-from-file names") else . end
| {autoDelete: true, mode: "READ_WRITE", type: "PERSISTENT"} as $disk
# A data disk the create fills, of a snapshot where one is named.
| (said("create-disk") | map(
    pairs | from_entries
    | only(["auto-delete", "device-name", "name", "size", "source-snapshot", "type"])
    | select(.["auto-delete"] == "yes")
    | $disk + {
        boot: false,
        deviceName: .["device-name"],
        initializeParams: (
          {diskName: .name, diskSizeGb: (.size | gib), diskType: ($at + "/diskTypes/" + .type)}
          + if has("source-snapshot")
            then {sourceSnapshot: ($of + "/global/snapshots/" + .["source-snapshot"])} else {} end
        )
      }
  )) as $filled
# One made before the create, which the VM is given.
| (said("disk") | map(
    pairs | from_entries | only(["auto-delete", "device-name", "name"])
    | select(.["auto-delete"] == "yes")
    | $disk + {boot: false, deviceName: .["device-name"], source: ($at + "/disks/" + .name)}
  )) as $held
| if ($filled + $held | length) != (said("create-disk") + said("disk") | length)
  then error("a disk kept past its VM") else . end
| one("provisioning-model") as $model
| {
    name: $name,
    machineType: ($at + "/machineTypes/" + one("machine-type")),
    canIpForward: false,
    deletionProtection: false,
    advancedMachineFeatures: {enableNestedVirtualization: needs("enable-nested-virtualization")},
    disks: (
      [$disk + {
        boot: true,
        initializeParams: {
          diskSizeGb: (one("boot-disk-size") | gib),
          diskType: ($at + "/diskTypes/" + one("boot-disk-type")),
          sourceImage: ($api + "/projects/" + one("image-project") + "/global/images/" + one("image"))
        }
      }] + $filled + $held
    ),
    labels: (one("labels") | pairs | from_entries),
    metadata: {items: ((one("metadata") | pairs) + $files | sort_by(.key))},
    networkInterfaces: (
      needs("no-address")
      | [{subnetwork: ($of + "/regions/" + ($zone | sub("-[a-z]$"; "")) + "/subnetworks/" + one("subnet"))}]
    ),
    scheduling: (
      {
        provisioningModel: $model,
        onHostMaintenance: one("maintenance-policy"),
        automaticRestart: (
          bare("restart-on-failure")
          | if . == bare("no-restart-on-failure") then error("no word of a restart") else . end
        )
      }
      + if $model == "SPOT" then {preemptible: true} else {} end
      + (said("instance-termination-action") | map({instanceTerminationAction: .}) | add // {})
      + (said("max-run-duration")
        | map({maxRunDuration: {seconds: (capture("^(?<n>[1-9][0-9]*)s$").n // error("no seconds"))}})
        | add // {})
    ),
    shieldedInstanceConfig: {
      enableVtpm: needs("shielded-vtpm"),
      enableIntegrityMonitoring: needs("shielded-integrity-monitoring"),
      enableSecureBoot: (needs("no-shielded-secure-boot") | not)
    },
    tags: {items: (one("tags") | split(","))}
  }
  # An account is said whole, or left out whole.
  + if bare("no-service-account") and bare("no-scopes") and (said("service-account") + said("scopes")) == []
    then {}
    elif bare("no-service-account") or bare("no-scopes") then error("an account said twice")
    else {serviceAccounts: [{email: one("service-account"), scopes: (one("scopes") | split(","))}]} end
