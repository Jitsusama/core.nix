# Which units of outside sources this machine's cells may sense
# (home.nix's `senses`), and the argument that names the table to every
# realm's node, with the sources no build of the node knows, which the
# table says to it (`senses.sources`), and what of that table a machine
# this one made may say in its own (`madeSenses`). It changes only when
# what a table may hold does, apart from how the node is run.
{
  config,
  lib,
  # The mycelium this machine's nodes are built from, read for whether
  # it takes a table whose source says `stays`, and one whose source
  # says what it is in sentences.
  mycelium,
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
        table opens to a strictly fenced cell. Of a unit that
        `jitsusama.mycelium.stays` keeps here it is told a line only
        where the node shows the session it names to be the realm's
        work. From the lock at 5e529f18 the node takes that word of
        a fence from two kinds of machine it did not make, each
        reached by a provider's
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
        "name"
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
    ) "${name} says a field mycelium takes none of"
    ++ lib.optional (
      !(
        (source.about == null || isSentence 480 source.about)
        && lib.all (field: source.fields ? ${field}) (lib.attrNames source.means)
        && lib.all (isSentence 240) (lib.attrValues source.means)
      )
    ) "${name} says of itself or of a field a sentence mycelium takes none of";
  # A sentence as mycelium holds one (its src/sense/sources/described.rs):
  # 1 to `most` bytes of plain text on one line, so none of the control
  # characters, those of one byte and those written in two.
  isSentence =
    most: said:
    let
      long = builtins.stringLength said;
    in
    long >= 1
    && long <= most
    && builtins.match "[^[:cntrl:]]+" said != null
    && !lib.any (control: lib.hasInfix control said) laterControls;
  # U+0080 to U+009F, which no class of one byte names.
  laterControls = lib.genList (
    at: builtins.fromJSON "\"\\u00${lib.toLower (lib.toHexString (128 + at))}\""
  ) 32;
  # Whether the source the node is built from reads a source's sentences
  # in a table, `about` and `means`: the file that holds them is there.
  # One built before it takes no table that says either, and a sentence
  # opens and shuts nothing, so for such a node they are left out and
  # the table is the one it reads.
  readsSentences =
    mycelium ? outPath && builtins.pathExists "${mycelium}/src/sense/sources/described.rs";
  # A source as a table says it: its shapes and fields, and its
  # sentences only where it says one and the node reads them, so a
  # source that says none is written as it always was.
  written =
    source:
    removeAttrs source [
      "about"
      "means"
    ]
    // lib.optionalAttrs (readsSentences && source.about != null) { inherit (source) about; }
    // lib.optionalAttrs (readsSentences && source.means != { }) { inherit (source) means; };
  sources = lib.mapAttrs (_: written) cfg.senses.sources;
  # Why the node would take no table that says the words `words` stay
  # of the source `name`, or nothing where it would: each is a word a
  # first part of some shape of that source may be, so one misspelt is
  # refused here and not left to tell a made machine what should stay.
  # A shape of no level has no first part, and is the source's own
  # fault to name.
  firsts =
    name:
    lib.concatMap (
      shape: lib.concatMap (level: lib.optionals (builtins.isList level) level) (lib.take 1 shape)
    ) (cfg.senses.sources.${name}.units or [ ]);
  # Two modules may each say a word stays, and a list joins what
  # each says, so the words are judged and written once each.
  staying = lib.mapAttrs (_: lib.unique) cfg.stays;
  strays =
    name: words:
    lib.optional (
      !(cfg.senses.sources ? ${name})
    ) "${name} is no source jitsusama.mycelium.senses.sources says"
    ++ lib.optional (
      cfg.senses.sources ? ${name} && !isWords words
    ) "${name} holds no word, more than 16 or what is no word"
    ++ lib.optional (
      cfg.senses.sources ? ${name} && isWords words && !lib.all (word: lib.elem word (firsts name)) words
    ) "${name} holds a word no unit of ${name} opens with after its source";
  unkept = lib.concatLists (lib.mapAttrsToList strays staying);
  # Whether the source the node is built from reads `stays` in a table:
  # the field's own line in what a source is read into, matched whole
  # and read as text, as node-readers/told.nix reads a flag's. One with
  # no such file to read doesn't.
  readsStays =
    let
      read = "${mycelium}/src/sense/sources/mod.rs";
    in
    mycelium ? outPath
    && builtins.pathExists read
    && lib.any (line: builtins.match "[[:space:]]*stays: Option<[A-Za-z]+>,.*" line != null) (
      lib.splitString "\n" (builtins.readFile read)
    );
  faulty = lib.concatLists (lib.mapAttrsToList faults cfg.senses.sources);
  # Whether the row `said` names a unit that stays here: one whose first
  # part after its source is a word that source's `stays` holds, which
  # this machine's node tells a machine it made only what it judges
  # that machine may be told, and a strictly fenced cell there never.
  staysHere =
    said:
    let
      parts = lib.splitString "/" said;
      kept = staying.${lib.head parts} or [ ];
    in
    builtins.length parts >= 2 && lib.elem (builtins.elemAt parts 1) kept;
  # What a machine this one made may say in its own table: the sources
  # whole, and each row in the list this machine says it in, but a row
  # that stays here, which is said under `fenced` whichever list holds
  # it here, so no strictly fenced cell of the made machine is opened
  # it. It says `sources` only where this machine says one, as its own
  # table does, and never `stays`, which is this machine's word of what
  # it keeps.
  made =
    let
      lists = [
        "open"
        "fenced"
        "unfenced"
      ];
      rest = lib.genAttrs lists (list: lib.filter (said: !staysHere said) cfg.senses.${list});
      kept = lib.filter staysHere (lib.concatMap (list: cfg.senses.${list}) lists);
    in
    rest
    // {
      fenced = lib.unique (rest.fenced ++ kept);
    }
    // lib.optionalAttrs (cfg.senses.sources != { }) { inherit sources; };
  # A table says `sources` only where the machine says one, so a machine
  # that says none names its nodes the table every build of them reads;
  # and a source says `stays` only where a word of it does, so a table
  # with none is one a node built before the word reads too.
  table =
    removeAttrs cfg.senses [ "sources" ]
    // lib.optionalAttrs (cfg.senses.sources != { }) {
      sources = lib.mapAttrs (
        name: source: source // lib.optionalAttrs (staying ? ${name}) { stays = staying.${name}; }
      ) sources;
    };
in
{
  # Beside `senses` and not in it, so what a repository built on core
  # reads of `senses` and of each source is as it was.
  options.stays = lib.mkOption {
    type = lib.types.attrsOf (lib.types.listOf lib.types.str);
    default = { };
    example = {
      typed = [ "kestrel" ];
    };
    description = ''
      For a source `senses.sources` says, the words whose units stay
      on this machine: a unit of that source whose first part is one
      of them is told to this machine's own cells, as `senses` opens
      it, and its second part is the address of a session here. A
      machine this one made may ask of it by its fence as of any
      unit, and is told a line of it only where the node's judge of
      what leaves this machine shows every session that goes by that
      address to be the realm's work, as it is asked before a
      session's words are sent: a line of any other session is left
      out, the unit staying taken, and each answer is a line of the
      node's day record of what leaves, under the road `sense`. A
      node from before it asked that judge of a sense answers every
      such unit shut. Without the word a made machine is told any
      unit one of the three lists names, its own table being the
      only judge of what it asks, and that table is the made
      machine's to change. So a module that reads something of the
      person where they sit, as that they typed a line or were on a
      call, says its word here. Each word is one a first part of a
      shape of its source may be, and a word two modules say is
      written once.

      The table says `stays` only for a source named here, and a
      mycelium built before it read the word takes no table that says
      it and shuts every unit. So the machine is refused as it is
      built where the mycelium its nodes start as
      (`jitsusama.mycelium.nodeFrom`) reads no such word: move that
      build with core, both to one that reads it. The node reads its
      table as it starts, and no switch restarts a Linux node, so the
      words stay from its next start and not before.
    '';
  };

  # Beside `senses` too, and for the same reason. Read and never set:
  # it is made of `senses` and `stays`, so a source a module says and
  # a row a machine opens reach a made machine's table with no line
  # of their own wherever that table is written.
  options.madeSenses = lib.mkOption {
    type = lib.types.attrsOf lib.types.anything;
    default = made;
    defaultText = lib.literalMD "`senses`, with each row that `stays` under `fenced`";
    readOnly = true;
    description = ''
      What a machine this one made may say in its own table of
      senses, for a repository built on core that builds such a
      machine to write that table from: `sources` as `senses.sources`
      says them, with no `sources` at all where it says none, and
      `open`, `fenced` and `unfenced` as `senses` says them, but a
      row at or beneath a word `stays` names. Such a row is said
      under `fenced`, whichever list holds it here, and under no
      other: this machine's node tells a made machine of such a unit
      only what it judges that machine may be told, and a strictly
      fenced cell there nothing, so the made machine's table opens
      it to no such cell. So a source a module says here, and a row
      this machine opens, are in the made machine's table as soon as
      that machine is built again, with nothing written a second
      time, and a word that comes to stay or stops staying moves its
      rows by that change alone. Where else a row goes on the made
      machine is that machine's to say: it may hold no cell in no
      fence, and then opens to every cell what this machine opens
      to such a cell alone. The made machine's node asks this one of
      each unit no reader of its own reads.

      It never says `stays`, and it is a table the mycelium this
      machine's nodes start as reads, since each source in it is one
      this machine's own table says. A made machine whose node is
      another build has to read each shape here too.
    '';
  };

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
                of, the kind `id` or `stamp`, or `name`, a part a cell
                spells for itself, as a branch's name is, which the
                node keeps and tells only for a sense of that very
                unit. A mycelium built before it read `name` takes no
                table that says it and shuts every unit.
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
            about = lib.mkOption {
              type = lib.types.nullOr lib.types.str;
              default = null;
              example = "A channel's threads: threads/WORD/channels/ID is one thread.";
              description = ''
                What the source is and how its units are read, in one
                sentence of plain text on one line, 480 bytes at most.
                A cell that asks its machine what it may sense is told
                it beside the source's shapes and fields, so a source
                new to a machine explains itself and nothing else has
                to know it. The node holds it to that bound and never
                reads it.
              '';
            };
            means = lib.mkOption {
              type = lib.types.attrsOf lib.types.str;
              default = { };
              example = {
                replies = "How many replies the thread has.";
              };
              description = ''
                What a field holds, by the field's name: one sentence
                of plain text on one line each, 240 bytes at most, of
                a field `fields` names. Told with `about`, and held and
                never read the same way.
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
        said, the table is written without the word. One built before
        it read a source's sentences is given the table without them.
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
      }. A source and a field are named in 1 to 16 lowercase letters; a source has 1 to 8 shapes of unit, each of 1 to 8 levels, a level 'id', 'stamp', 'name' or 1 to 16 words; and 1 to 16 fields, each 'count', 'time', 'stamp', 'hex', 'id' or 1 to 16 words. Its 'about' is one line of plain text of 1 to 480 bytes, and 'means' says one of 1 to 240 of a field it names.";
    }
    # What stays is the same table's, so a word that would refuse it
    # shuts every unit as well, and one the node would take that names
    # no first part would keep nothing home.
    {
      assertion = unkept == [ ];
      message = "jitsusama.mycelium.stays says what mycelium takes no table with, which would shut every unit: ${lib.concatStringsSep "; " unkept}. The words that stay are 1 to 16 of the words a unit of a source jitsusama.mycelium.senses.sources says may open with after its source.";
    }
    # A node built before `stays` takes no table that says it. Leaving
    # the word out for such a node would build, and tell a made machine
    # what should stay, so the switch is refused and says both ways on.
    {
      assertion = staying == { } || cfg.senses.sources == { } || readsStays;
      message = "jitsusama.mycelium.stays keeps units of ${lib.concatStringsSep ", " (lib.attrNames staying)} on this machine, and the mycelium its nodes start as (jitsusama.mycelium.nodeFrom) reads no `stays` in a table of senses: such a node takes no table that says it and shuts every unit to every cell. Move nodeFrom, with core, to a build that reads it, or hold core back with it. `jitsusama.mycelium.stays = lib.mkForce { }` builds without the word, and then each unit of those sources that `senses` names is told to any machine this one made that asks.";
    }
  ];
}
