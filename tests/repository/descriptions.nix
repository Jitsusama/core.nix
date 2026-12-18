# What each check proves, read from a folder, check-descriptions/ for core's
# own, which holds a README.md saying why and one file for each check, named
# for it, holding what it proves as a sentence's predicate. They were one
# table once, which nearly every change adding a check edited, so two changes
# describing checks near each other conflicted, and the second waited on a
# rebase and a fresh review; now two changes meet in one file only when they
# describe the same check. A repository built on core keeps its own the same
# way, through `core.lib.checkDescriptions` and `core.lib.everyCheckIsDescribed`
# (lib-outputs.nix).
#
# A description is read as text, never imported: its lines are what two
# changes meet in, so they are what is judged, and a slip in one is named by
# its file and line rather than ending the evaluation of every check, since
# each check's meta.description is read from here. Each file is one indented
# string as nixfmt lays it, and only the one asked for is read, so a check
# evaluated alone reads its own description and no other.
#
# `of` is the reader, a function of what a folder holds: `descriptions` gives
# each file's sentence, its lines joined by a blank each, or null where it
# holds none, and `wrong` says what isn't as it should be, each thing in a
# sentence of its own. `folder` reads a folder of the tree for it, and says
# too of the table come back beside the folder, as a rebase keeping a
# change's edit to it would bring it: nothing reads it, so that edit would be
# lost without a sound. It looks beside the folder it's given, so the folder
# has to be a path in the tree, not a copy of the folder alone. `check` is
# the check that nothing is wrong. descriptions-planted/plantings.nix holds
# the reader to refusing each fault in its own words.
{ lib }:
let
  marks = [
    ","
    ";"
    ":"
    "."
  ];
  listed = lib.concatStringsSep ", ";
  isEntry = name: entry: entry.type == "regular" && lib.hasSuffix ".nix" name;

  # A description's lines, or the line its file stops being one at. It is
  # one indented string: a line of two quotes, the sentence's lines each
  # two blanks in, none blank and none with a blank more at either end, and
  # a line of two quotes that ends the file.
  shapeOf =
    text:
    let
      rows = lib.splitString "\n" text;
      count = lib.length rows;
      closing = 1 + lib.lists.findFirstIndex (row: row == "''") (count - 1) (lib.tail rows);
      sentence = lib.sublist 1 (closing - 1) rows;
      isALine =
        row:
        let
          line = lib.removePrefix "  " row;
        in
        lib.hasPrefix "  " row && line != "" && !lib.hasPrefix " " line && !lib.hasSuffix " " line;
      misshapen = lib.lists.findFirstIndex (row: !isALine row) null sentence;
      # The file's last line, which is where one never closed is told at
      # unless a line before it was no line of a sentence already.
      ends = if lib.last rows == "" then count - 1 else count;
    in
    if lib.head rows != "''" then
      { at = 1; }
    else if closing >= count then
      { at = if misshapen == null then ends else lib.min (misshapen + 2) ends; }
    else if misshapen != null then
      { at = misshapen + 2; }
    else if sentence == [ ] then
      { at = 2; }
    else if closing != count - 2 || lib.last rows != "" then
      { at = lib.min (closing + 2) count; }
    else
      { lines = map (lib.removePrefix "  ") sentence; };

  # A line is one clause: every code span on it closes on it, it holds no
  # mark before a blank outside a code span, and it ends after a mark unless
  # it is the last.
  isOneClause =
    isLast: line:
    let
      parts = lib.splitString "`" line;
      outsideCode = lib.concatStringsSep "`" (
        lib.imap0 (at: part: lib.optionalString (lib.mod at 2 == 0) part) parts
      );
    in
    lib.mod (lib.length parts) 2 == 1
    && !lib.any (mark: lib.hasInfix "${mark} " outsideCode) marks
    && (isLast || lib.any (mark: lib.hasSuffix mark line) marks);

  # A line as Nix would read it, and whether that is what it says: an
  # interpolation and a pair of quotes are written escaped, and nothing
  # else is.
  escaped = [
    "''\${"
    "'''"
  ];
  asRead = lib.replaceStrings escaped [
    "\${"
    "''"
  ];
  readsAsWritten =
    line:
    let
      bare = lib.replaceStrings escaped [ "" "" ] line;
    in
    !(lib.hasInfix "\${" bare || lib.hasInfix "''" bare);

  # The first cell of each row of the first table under a heading, but its
  # header's and its rule's: a second table there is of something else. A
  # heading that says otherwise leaves no row.
  cellsOf =
    { text, heading, ... }:
    let
      isARow = lib.hasPrefix "|";
      rowsOf =
        section:
        let
          lines = lib.splitString "\n" section;
          from = lib.drop (lib.lists.findFirstIndex isARow (lib.length lines) lines) lines;
          table = lib.take (lib.lists.findFirstIndex (line: !isARow line) (lib.length from) from) from;
        in
        lib.optionals (lib.hasInfix heading (lib.head lines)) (lib.drop 1 table);
      firstCell =
        row: lib.trim (lib.replaceStrings [ "`" ] [ "" ] (lib.elemAt (lib.splitString "|" row) 1));
      isRule = cell: builtins.match "[-: ]*" cell != null;
    in
    lib.filter (cell: !isRule cell) (
      map firstCell (lib.concatMap rowsOf (lib.splitString "\n## " text))
    );

  of =
    {
      # The folder's entries but its README, each with its `type` and, a
      # file ending .nix, its `text`.
      entries,
      # What the folder is called, as a fault names it.
      said ? "check-descriptions",
      # Whether a sentence is written a clause a line: a break after every
      # comma, semicolon, colon and full stop a blank follows outside a
      # code span, and nowhere else, so two changes to one description
      # meet only in the same clause or the one beside it.
      clauseALine ? false,
      # Whether the descriptions as one table lie beside the folder again.
      back ? false,
      # Every check's name, or null where the names aren't judged.
      named ? null,
      # The checks among them that say what they prove somewhere else, as
      # those made for each module by a pattern: each may have a file, and
      # needs none.
      saidElsewhere ? [ ],
      # Whether the names are every check there is, so a file naming none
      # of them names no check. A system given only some of them says not.
      everyCheckIsNamed ? true,
      # The Markdown table the folder took the place of, where it lives on
      # for the checks said elsewhere: what its file is `said` as, its
      # `text`, the words its `heading` holds and the `rows` it keeps, each
      # by its first cell. Any other row is one come back.
      table ? null,
    }:
    let
      shapes = lib.mapAttrs' (
        name: entry: lib.nameValuePair (lib.removeSuffix ".nix" name) (shapeOf entry.text)
      ) (lib.filterAttrs isEntry entries);
      sentences = lib.mapAttrs (_: shape: shape.lines) (lib.filterAttrs (_: shape: shape ? lines) shapes);
      asFiles = names: listed (map (name: "${name}.nix") names);

      strays = lib.attrNames (lib.filterAttrs (name: entry: !isEntry name entry) entries);
      unwritten = lib.mapAttrsToList (name: shape: "${name}.nix:${toString shape.at}") (
        lib.filterAttrs (_: shape: shape ? at) shapes
      );
      # The lines of each description that a test fails, by its file and
      # their lines there: each of them, since a writer laying a long
      # sentence is told once what a run apiece would cost a gate.
      linesFailing =
        passes:
        lib.concatLists (
          lib.mapAttrsToList (
            name: lines:
            let
              failing = lib.filter (at: !passes (at == lib.length lines) (lib.elemAt lines (at - 1))) (
                lib.range 1 (lib.length lines)
              );
            in
            lib.optional (failing != [ ])
              "${name}.nix:${lib.concatMapStringsSep "," (at: toString (at + 1)) failing}"
          ) sentences
        );
      misbroken = lib.optionals clauseALine (linesFailing isOneClause);
      misread = linesFailing (_: readsAsWritten);

      names = lib.optionals (named != null) named;
      undescribed = lib.filter (name: !(shapes ? ${name})) (lib.subtractLists saidElsewhere names);
      unchecked = lib.optionals (named != null && everyCheckIsNamed) (
        lib.subtractLists names (lib.attrNames shapes)
      );
      # A name left among those said elsewhere once its check is gone would
      # excuse the next check of that name, so the list only shrinks.
      unsaid = lib.optionals (named != null && everyCheckIsNamed) (lib.subtractLists names saidElsewhere);

      cells = lib.optionals (table != null) (cellsOf table);
      kept = lib.optionals (table != null) table.rows;
      returned = lib.subtractLists kept cells;
      gone = lib.subtractLists cells kept;
      tabled = "${table.said}'s table of checks, under the heading that says ${table.heading},";

      # Each thing that can be wrong, with what was found of it and what to do.
      faults = [
        {
          found = undescribed;
          says =
            "these checks have no file in ${said}/ saying what they prove, each named for its "
            + "check and ending .nix: ${listed undescribed}";
        }
        {
          found = unchecked;
          says = "these files in ${said}/ name no check: ${asFiles unchecked}";
        }
        {
          found = unsaid;
          says = "these are said to say what they prove elsewhere and name no check: ${listed unsaid}";
        }
        {
          found = strays;
          says = "these files in ${said}/ are no check's description: ${listed strays}";
        }
        {
          found = unwritten;
          says =
            "these files in ${said}/ hold no sentence, which is a line of two single quotes, its own "
            + "lines each two blanks in with no blank more at either end and none blank, and a line "
            + "of two single quotes that ends the file, each at the line it stops being one: "
            + listed unwritten;
        }
        {
          found = misbroken;
          says =
            "these lines in ${said}/ aren't one clause each, so break a sentence after every comma, "
            + "semicolon, colon and full stop a blank follows outside a code span, and nowhere else, "
            + "and close each code span on its line: ${listed misbroken}";
        }
        {
          found = misread;
          says =
            "these lines in ${said}/ would read otherwise as Nix, so write a dollar sign and brace "
            + "after two single quotes, and two single quotes as three: ${listed misread}";
        }
        {
          found = lib.optional back said;
          says =
            "${said}.nix is back beside ${said}/, and read by nothing: "
            + "put each sentence it changes in a file of ${said}/ and delete it";
        }
        {
          found = returned;
          says =
            "${tabled} has rows again, which nothing reads, so say what each proves in ${said}/, in a "
            + "file named for its check, and take the row out: ${listed returned}";
        }
        {
          found = gone;
          says = "${tabled} lacks the rows it keeps: ${listed gone}";
        }
      ];
    in
    {
      descriptions = lib.mapAttrs (
        _: shape: if shape ? lines then lib.concatMapStringsSep " " asRead shape.lines else null
      ) shapes;
      wrong = map (fault: fault.says) (lib.filter (fault: fault.found != [ ]) faults);
    };

  folder =
    {
      # The folder, a path in the repository's tree.
      folder,
      # The table's `file`, a path in the tree, its `heading` and its `rows`.
      table ? null,
      ...
    }@given:
    of (
      removeAttrs given [ "folder" ]
      // {
        entries = lib.mapAttrs (name: type: {
          inherit type;
          text = lib.optionalString (type == "regular" && lib.hasSuffix ".nix" name) (
            builtins.readFile (folder + "/${name}")
          );
        }) (removeAttrs (builtins.readDir folder) [ "README.md" ]);
        said = baseNameOf folder;
        back = builtins.pathExists (folder + ".nix");
        table =
          if table == null then
            null
          else
            {
              said = baseNameOf table.file;
              text = builtins.readFile table.file;
              inherit (table) heading rows;
            };
      }
    );
in
{
  inherit of folder;

  # The check that nothing is wrong with a folder, given what `folder` is
  # and every check's name, which it refuses to go without: with none it
  # would pass having judged no check's name.
  check =
    { runCommandLocal, writeText }:
    {
      name ? "every-check-is-described",
      named,
      ...
    }@given:
    let
      inherit (folder (removeAttrs given [ "name" ] // { inherit named; })) wrong;
      message = "Of what the checks prove, ${lib.concatStringsSep "; and " wrong}.";
    in
    if wrong == [ ] then
      writeText name ""
    else
      runCommandLocal name { } ''
        echo ${lib.escapeShellArg message}
        exit 1
      '';
}
