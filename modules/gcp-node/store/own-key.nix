# A machine's own store key and the list of such keys it trusts, as
# root's units run them (nixos.nix says what each is for). A file of
# its own so a repository that builds its machines without this module
# takes the very units a made machine runs, and the checks holding a
# made machine to them build the same programs: only the Nix and the
# systemctl they call, the metadata server, the marks, the three
# folders of the list and the keys its lines are signed by can be
# another (`core.lib.ownStoreKey`). The program that signs a line
# is line-signer.nix (`core.lib.storeKeyLineSigner`), for the one
# machine that holds the signer's secret half.
#
# These units give no machine its firewall. The maker says its key
# as a guest attribute, which is root's word only where the metadata
# server answers root alone: a machine given gcp-node carries the
# nftables table metadata-to-root for that (../nixos.nix), and a
# repository that takes the units alone carries its own, or any
# account on its machines can say a key as the machine's.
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
  # The folder of the keys trusted, the folder that drops one and the
  # folder of the lines' signatures, all named or none: the reader
  # of a list nothing can be dropped from, or of one no key signs,
  # doesn't evaluate.
  trusted ? null,
  dropped ? null,
  signed ? null,
  # The public lines of the keys a line of the list may be signed
  # by, each as Nix writes one, NAME:KEY. With none, no line is
  # taken: a list is read before its signer is named, and trusted
  # only after.
  signers ? [ ],
  # The file whose lying says the machine believes the list, or null
  # where it believes it whatever lies: for a machine that at times
  # signs with a key trusted further than the list's keys are.
  only ? null,
  # How many files either folder may hold.
  most ? 500,
}:
let
  inherit (pkgs) lib;
  # Where the machine keeps its own key and what it read of the list.
  folder = "/var/lib/room-store-key";
  # The guest attribute the machine says its key's public line as.
  attribute = "room/store-key";
  # A signer's public line as the reader takes one, so a line it
  # would pass over fails the build that names it.
  signs =
    line:
    if builtins.match "[a-z][a-z0-9-]{0,80}:[A-Za-z0-9+/]{43}=" line != null then
      line
    else
      throw "own-key.nix: ${builtins.toJSON line} is no public line of a key a list's lines are signed by";
  # And no two of one name: the reader knows a signer by its name,
  # so the second would be the only one it weighed by.
  carried =
    let
      names = map (line: lib.head (lib.splitString ":" line)) signers;
    in
    if lib.allUnique names then
      lib.concatMapStringsSep " " signs signers
    else
      throw "own-key.nix: two of the keys a list's lines are signed by bear one name, and a reader weighs by one key a name";
  # What the reader can't be made without, in its words.
  named =
    what: value:
    lib.escapeShellArg (
      if value == null then
        throw "own-key.nix: a list of trusted keys is named with no folder ${what}"
      else
        value
    );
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
    listed=${lib.escapeShellArg (if trusted == null then "" else trusted)}
    ${builtins.readFile ./own-store-key.sh}
  '';
  # The same of the reader, store-keys-trusted.sh.
  reader = pkgs.writeShellScript "store-keys-trusted" ''
    systemctl=${systemctl}
    openssl=${lib.getExe pkgs.openssl}
    from=${lib.escapeShellArg trusted}
    dropped=${named "that drops one" dropped}
    signed=${named "of its lines' signatures" signed}
    signers=${lib.escapeShellArg carried}
    folder=${folder}
    most=${toString most}
    only=${lib.escapeShellArg (if only == null then "" else only)}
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
  # or dropped is one the machines agree on within that. Where the
  # list is believed by a mark, the watch reads it at once when that
  # mark is laid or goes, so a machine that may believe it no longer
  # trusts its keys no minute longer. Read only where a list is
  # named, and the watch only where a mark is. A run is ended after
  # four minutes, inside the five between two: a list of as many
  # lines as it may hold, 500, is weighed in twelve seconds on a
  # disk of the machine's own, and each line is two reads more where
  # the list is a mount of somewhere far. A run ended so has laid
  # nothing: the keys trusted stay, less those dropped, and the unit
  # fails, on the console too.
  trusts = {
    service = {
      description = "Trust the store keys the list names, less those dropped";
      path = [ pkgs.coreutils ];
      serviceConfig = {
        Type = "oneshot";
        ExecStart = reader;
        TimeoutStartSec = 240;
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
    path = {
      description = "The mark by which this machine believes the list of store keys";
      wantedBy = [ "multi-user.target" ];
      pathConfig = {
        PathChanged = only;
        TriggerLimitIntervalSec = 0;
      };
    };
  };
}
