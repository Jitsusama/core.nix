# Which units of outside sources this machine's cells may sense
# (home.nix's `senses`), and the argument that names the table to every
# realm's node, with the sources no build of the node knows, which the
# table says to it (`senses.sources`). It changes only when what a table
# may hold does, apart from how the node is run.
{
  config,
  lib,
  pkgs,
}:
let
  cfg = config.jitsusama.mycelium;
  # A unit as mycelium reads one (its src/sense/mod.rs): a source of 1 to
  # 16 lowercase letters, then 1 to 8 parts, each 1 to 100 letters, digits,
  # `.`, `_` and `-`, not only dots and not opening with `-`, the whole at
  # most 256 bytes.
  isUnit =
    said:
    builtins.match "[a-z]{1,16}(/[A-Za-z0-9._][A-Za-z0-9._-]{0,99}){1,8}" said != null
    && builtins.stringLength said <= 256
    && lib.all (part: builtins.match "[.]+" part == null) (lib.splitString "/" said);
  # Each list is an option of its own holding plain strings, so a
  # repository built on core can see that the list is there and set it
  # from a list of its own without core's type; what is no unit is refused
  # below, as the machine is built.
  units =
    to: example:
    lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      inherit example;
      description = ''
        The units of outside sources open to ${to}, in every realm this
        machine joins: a unit is `source/part/part`, such as a
        repository's changes as `changes/HOST/OWNER/NAME`, and naming one
        opens it and everything beneath it. A sense grants no reading, so
        the list names only what every cell so fenced could read itself.
        That is how a cell of this machine is judged. A cell of a
        machine this one made is judged by that machine's own lists
        before it asks here, and from the lock at mycelium's 71f90dc9
        this node then tells it a unit that any of the three lists
        names, unless its machine says the cell runs strictly fenced,
        or says nothing of its fence: then it is told only what the
        table opens to a strictly fenced cell. From the lock at
        5e529f18 the node takes that word of a fence from two kinds
        of machine it did not make, each reached by a provider's
        program this node runs: one reached at a place that is the
        machine's own name letter for letter, as the PLACE of an
        entry of `vias` can be, and one whose name any machine said
        before over the same program and place. Whether such a name
        is ever forgotten was not read, so taking the entry out is
        not known to undo the second. A Linux node takes a lock at
        its next start, which no switch brings.
        A unit that neither this list nor the others under `senses` name
        is shut, and so is every unit while none is named. The node reads
        them as it starts, and no switch restarts a Linux node, so a
        change holds from its next start. mycelium's PROTOCOL.md says how
        a cell's fence is judged.
      '';
    };
  named = cfg.senses.open ++ cfg.senses.fenced ++ cfg.senses.unfenced;
  # What a table may say of a source, as mycelium reads one (its
  # src/sense/sources/mod.rs): a name and a field's name are 1 to 16
  # lowercase letters, a word 1 to 32 lowercase letters, digits and `-`,
  # a letter first, and the kinds are the node's own, never a table's.
  isName = said: builtins.match "[a-z]{1,16}" said != null;
  isWord = said: builtins.match "[a-z][a-z0-9-]{0,31}" said != null;
  isWords =
    said:
    builtins.isList said
    && said != [ ]
    && builtins.length said <= 16
    && lib.all isWord said
    && lib.unique said == said;
  fieldKinds = [
    "count"
    "time"
    "stamp"
    "hex"
    "id"
  ];
  within =
    most: held:
    let
      count = builtins.length held;
    in
    count >= 1 && count <= most;
  isLevel =
    level:
    if builtins.isString level then
      lib.elem level [
        "id"
        "stamp"
      ]
    else
      isWords level;
  isShape = shape: within 8 shape && lib.all isLevel shape;
  isKind = kind: if builtins.isString kind then lib.elem kind fieldKinds else isWords kind;
  # Why the node would take no table that says `source` so, or nothing
  # where it would.
  faults =
    name: source:
    lib.optional (
      !isName name
      || lib.elem name [
        "changes"
        "sensed"
        "mycelium"
        "node"
      ]
    ) "${name} is no name a table may say a source by"
    ++ lib.optional (
      !(within 8 source.units && lib.all isShape source.units)
    ) "${name} says a shape of unit mycelium takes none of"
    ++ lib.optional (
      !(
        within 16 (lib.attrNames source.fields)
        && lib.all (field: isName field && field != "on") (lib.attrNames source.fields)
        && lib.all isKind (lib.attrValues source.fields)
      )
    ) "${name} says a field mycelium takes none of";
  faulty = lib.concatLists (lib.mapAttrsToList faults cfg.senses.sources);
  # A table says `sources` only where the machine says one, so a machine
  # that says none names its nodes the table every build of them reads.
  table =
    removeAttrs cfg.senses [ "sources" ]
    // lib.optionalAttrs (cfg.senses.sources != { }) { inherit (cfg.senses) sources; };
in
{
  options.senses = {
    open = units "every cell, whatever its fence" [ "changes/git.example/someone" ];
    fenced = units "a cell that isn't strictly fenced" [ "changes/git.example/someone/tern" ];
    unfenced = units "a cell in no fence" [ "changes/forge.example" ];
    sources = lib.mkOption {
      type = lib.types.attrsOf (
        lib.types.submodule {
          options = {
            units = lib.mkOption {
              type = lib.types.listOf (
                lib.types.listOf (lib.types.either lib.types.str (lib.types.listOf lib.types.str))
              );
              description = ''
                Each shape a unit of the source takes, a level for each
                part after the source: a list of words the part is one
                of, or the kind `id` or `stamp`.
              '';
            };
            fields = lib.mkOption {
              type = lib.types.attrsOf (lib.types.either lib.types.str (lib.types.listOf lib.types.str));
              description = ''
                Each field a reader may say of a unit, with the kind of
                what it holds: `count`, `time`, `stamp`, `hex`, `id`, or
                a list of words it is one of.
              '';
            };
          };
        }
      );
      default = { };
      example = {
        threads = {
          units = [
            [
              [ "harbour" ]
              [ "channels" ]
              "id"
            ]
          ];
          fields = {
            latest = "stamp";
            replies = "count";
          };
        };
      };
      description = ''
        The outside sources this machine's nodes take readings of beside
        the changes they know themselves, by name: the shapes a unit of
        each takes and the fields a reader may say of one, each of a kind
        the node has, so no reader can say a sentence. A module that
        reads a source says it here, and saying one opens nothing: its
        units are shut until `open`, `fenced` or `unfenced` names them.

        A mycelium built before it read `sources` takes no table that
        says one and shuts every unit, those of changes too. So say a
        source only on a machine whose mycelium reads them; with none
        said, the table is written without the word.
      '';
    };
  };

  # The person's table from the store, as the stimuli table is: the node
  # shuts every unit where any other account could write the file, and a
  # table opening nothing is no table.
  args = lib.optionals (named != [ ]) [
    "--senses"
    "${pkgs.writeText "mycelium-senses.json" (builtins.toJSON table)}"
  ];

  # The node shuts every unit over one entry it can't read as a unit, with
  # nothing failing, so one is refused here.
  assertions = [
    {
      assertion = lib.all isUnit named;
      message = "jitsusama.mycelium.senses names what mycelium reads as no unit, which would shut every unit: ${
        lib.concatStringsSep ", " (lib.filter (said: !isUnit said) named)
      }. A unit is a source of 1 to 16 lowercase letters, then 1 to 8 parts after a '/' each, of letters, digits, '.', '_' and '-', not only dots and not opening with '-', at most 256 bytes in all.";
    }
    # The node takes a table whole or not at all, so a source it would
    # refuse shuts every unit too.
    {
      assertion = faulty == [ ] && builtins.length (lib.attrNames cfg.senses.sources) <= 16;
      message = "jitsusama.mycelium.senses.sources says what mycelium takes no table with, which would shut every unit: ${
        if faulty == [ ] then "more than 16 sources" else lib.concatStringsSep "; " faulty
      }. A source and a field are named in 1 to 16 lowercase letters; a source has 1 to 8 shapes of unit, each of 1 to 8 levels, a level 'id', 'stamp' or 1 to 16 words; and 1 to 16 fields, each 'count', 'time', 'stamp', 'hex', 'id' or 1 to 16 words.";
    }
  ];
}
