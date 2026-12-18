# A machine's own store key and the list of such keys it trusts, as
# root's units run them (nixos.nix says what each is for). A file of
# its own so a repository that builds its machines without this module
# takes the very units a made machine runs, and the checks holding a
# made machine to them build the same programs: only the Nix and the
# systemctl they call, the metadata server, the mark and the two
# folders of the list can be another (`core.lib.ownStoreKey`).
{
  pkgs,
  # The Nix whose daemon signs, and the systemctl that starts it again.
  nix,
  systemctl,
  # The metadata server the machine's own instance is asked at, for
  # its name and to say its key.
  metadata ? import ../metadata.nix,
  # The file whose lying says the machine makes a key, or null.
  mark ? null,
  # The folder of the keys trusted and the folder that drops one,
  # both named or neither: the reader of a list nothing can be
  # dropped from doesn't evaluate.
  trusted ? null,
  dropped ? null,
  # How many files either folder may hold.
  most ? 500,
}:
let
  inherit (pkgs) lib;
  # Where the machine keeps its own key and what it read of the list.
  folder = "/var/lib/room-store-key";
  # The guest attribute the machine says its key's public line as.
  attribute = "room/store-key";
  # Kept in Nix because each line but the last sets a path the maker
  # reads, and the maker itself is own-store-key.sh.
  maker = pkgs.writeShellScript "own-store-key" ''
    nix=${nix}
    systemctl=${systemctl}
    curl=${pkgs.curl}/bin/curl
    mark=${lib.escapeShellArg mark}
    metadata=${metadata}
    attribute=${attribute}
    folder=${folder}
    dropped=${lib.escapeShellArg (if dropped == null then "" else dropped)}
    ${builtins.readFile ./own-store-key.sh}
  '';
  # The same of the reader, store-keys-trusted.sh.
  reader = pkgs.writeShellScript "store-keys-trusted" ''
    systemctl=${systemctl}
    from=${lib.escapeShellArg trusted}
    dropped=${
      lib.escapeShellArg (
        if dropped == null then
          throw "own-key.nix: a list of trusted keys is named with no folder that drops one"
        else
          dropped
      )
    }
    folder=${folder}
    most=${toString most}
    ${builtins.readFile ./store-keys-trusted.sh}
  '';
in
{
  inherit folder attribute;

  # What nix.conf includes: the machine's own key and the keys of the
  # list, each by a file root writes, so a switch that lays nix.conf
  # anew keeps both. A file not there yet is read as nothing.
  includes =
    lib.optionalString (mark != null) ''
      !include ${folder}/signs.conf
    ''
    + lib.optionalString (trusted != null) ''
      !include ${folder}/trusted.conf
    '';

  # The machine's own key: made at the boot or switch after its mark
  # lies, and at once when the mark is laid later, which the watch
  # starts it for. It runs at every boot, mark or none, so a key
  # already kept is said to the maker again; without a key or a mark
  # it does nothing. Tried again, with no limit, where it ends on
  # what passes by itself (no answer from the metadata server, the
  # dropped keys not yet there to read, a maker it couldn't tell),
  # and not where it ends 78, on what only a hand mends. A run is
  # ended after five minutes, so a server that never answers holds no
  # boot longer. Its failures go to the console too, where a machine
  # nobody is signed in to is read. Read only where a mark is named.
  makes = {
    service = {
      description = "Make this machine's own store key once its mark lies, and say its public half";
      wantedBy = [ "multi-user.target" ];
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      unitConfig.StartLimitIntervalSec = 0;
      path = [ pkgs.coreutils ];
      serviceConfig = {
        Type = "oneshot";
        ExecStart = maker;
        Restart = "on-failure";
        RestartSec = 30;
        RestartPreventExitStatus = 78;
        TimeoutStartSec = 300;
        StandardError = "journal+console";
      };
    };
    path = {
      description = "The mark that says this machine makes a store key of its own";
      wantedBy = [ "multi-user.target" ];
      pathConfig = {
        PathChanged = mark;
        TriggerLimitIntervalSec = 0;
      };
    };
  };

  # The list is read a minute after boot and each five minutes on: it
  # lies where no watch of a file's change reaches, and a key added
  # or dropped is one the machines agree on within that. Read only
  # where a list is named.
  trusts = {
    service = {
      description = "Trust the store keys the list names, less those dropped";
      path = [ pkgs.coreutils ];
      serviceConfig = {
        Type = "oneshot";
        ExecStart = reader;
        TimeoutStartSec = 120;
        StandardError = "journal+console";
      };
    };
    timer = {
      wantedBy = [ "timers.target" ];
      timerConfig = {
        OnBootSec = "1min";
        OnUnitActiveSec = "5min";
      };
    };
  };
}
