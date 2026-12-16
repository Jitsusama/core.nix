# The reader of the mycelium's own strain (home.nix's `readers.strain`):
# the rounds that read, for each realm a machine names, which of its own
# cells are overloaded, sent far more in the hour than their share. Such a
# thing was found by a cell that read the mesh again and again, by a lead
# or by the person; with this it is read where it is, by a program of the
# machine a round a minute, kept in the reader's own record and put to the
# network as a need (strain-reader/src/lib.rs says how).
#
# A realm is read once the machine names the folder its mesh keeps its
# messages in, since where that lies is the machine's to say: the account's
# own state on a workstation, another folder on a machine whose sessions
# run as another account. Naming none reads nothing, so no machine's units
# change until it names one. A round is of one realm, with a unit, a timer
# and a state folder of its own, so a realm whose node is down fails its
# own rounds alone.
#
# A need is put through a door, a program the machine names, since the
# road a need goes by is the harness's own and not the reader's. A machine
# naming none records each strain and says that no need was put, and puts
# it once it names one while the strain still stands.
{
  config,
  lib,
  pkgs,
  # The mycelium every realm's node of this machine runs.
  package,
  # Each realm the machine has a node in.
  realms,
}:
let
  cfg = config.jitsusama.mycelium;
  inherit (cfg.readers) strain;
  reader = pkgs.callPackage ./strain-reader/package.nix { };
  # A round asks the node four times, half a minute each and five seconds
  # between, and may put four needs, two minutes each and two more to be
  # ended in (strain-reader/src/round.rs and door.rs), so the longest
  # is under eleven minutes.
  longest = 4 * 30 + 3 * 5 + 4 * 122 + 30;
  unnamed = lib.filter (realm: !lib.elem realm realms) (lib.attrNames strain.messages);
in
{
  options.readers.strain.door = lib.mkOption {
    type = lib.types.nullOr (lib.types.strMatching "(/[A-Za-z0-9@_+=:,.-]+)+");
    default = null;
    example = "/run/current-system/sw/bin/a-door";
    description = ''
      The program a strain's need is put through, by its path: handed
      the need as a JSON line on its input, it puts it to the network
      as the harness puts any need and answers, a JSON line, the need's
      id and the cell that took it or was started for it
      (`modules/mycelium/readers/strain-reader/src/door.rs`). Null by default,
      and then each strain is recorded and no need is put.
    '';
  };

  options.readers.strain.messages = lib.mkOption {
    # A whole path of plain words, as `harnessState` is: none a unit
    # would rewrite (`%`) or read as more than one word.
    type = lib.types.attrsOf (lib.types.strMatching "(/[A-Za-z0-9@_+=:,.-]+)+");
    default = { };
    example = {
      home = "/home/someone/.local/state/a-harness/mesh-workflow/messages";
    };
    description = ''
      The folder each realm's mesh keeps its messages in, by the realm:
      the one that holds a file a message and a folder a day. Naming a
      realm's has this machine read that realm's own state for strain,
      a round a minute: which of the cells running on this machine were
      sent far more in the last hour than their share. Each is kept in
      the reader's record, under the account's state as
      `strain-reader/REALM/record/DAY.jsonl`. A realm named here is one
      the machine has a node in. None by default, and with none nothing
      is read.
    '';
  };

  # Whether any realm of the machine is read.
  sensed = strain.messages != { };

  units = {
    services = lib.mapAttrs' (
      realm: messages:
      lib.nameValuePair "strain-reader-${realm}" {
        Unit.Description = "Reads which of the ${realm} realm's cells on this machine are overloaded";
        Service = {
          Type = "oneshot";
          ExecStart = lib.escapeShellArgs (
            [
              (lib.getExe reader)
              "--messages"
              messages
              "--mycelium"
              (lib.getExe package)
              "--realm"
              realm
            ]
            ++ lib.optionals (strain.door != null) [
              "--door"
              strain.door
            ]
          );
          # What stands and the record of what was sensed, for the
          # account alone.
          StateDirectory = "strain-reader/${realm}";
          StateDirectoryMode = "0700";
          TimeoutStartSec = "${toString longest}s";
          # It reads what every session of the account wrote and asks
          # the node as the person does, outside every slice agents run
          # in, so this is the account's daemons' slice.
          Slice = "background.slice";
        };
      }
    ) strain.messages;
    timers = lib.mapAttrs' (
      realm: _:
      lib.nameValuePair "strain-reader-${realm}" {
        Unit.Description = "Reads the ${realm} realm's cells here for strain each minute";
        Timer = {
          OnStartupSec = "2min";
          # Counted from a round's end, failed or not, so a slow round
          # is never followed at once by the next.
          OnUnitInactiveSec = "60s";
          AccuracySec = "1s";
        };
        Install.WantedBy = [ "timers.target" ];
      }
    ) strain.messages;
  };

  assertions = [
    {
      assertion = unnamed == [ ];
      message = "jitsusama.mycelium.readers.strain.messages names a realm this machine has no node in: ${lib.concatStringsSep ", " unnamed}. Name the home realm or one of alsoJoins.";
    }
  ];
}
