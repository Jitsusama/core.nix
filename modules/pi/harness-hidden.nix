# Whether the settings a machine declares for the harness name the places
# it hides of its own in the shape the harness reads
# (harness/lib/internal/workplace/hidden.ts). The fence runs nothing on a
# machine whose rows it can't read, so what it would refuse is refused
# here, at the build, before it reaches one: a row out of shape, a key or
# the section's own name spelt another way, the section written beside
# `sections`, and a root the harness's loader won't take.
#
# Nix judges what it can, and where the two part, a build passes what the
# machine then refuses, never the other way but for a length: that is
# counted in bytes, so a row near its limit in other than ASCII is refused
# sooner here. A character nobody sees passes here and is refused there,
# as does a control character past ASCII, the three that break a line
# aside; and a name's case is folded as ASCII's alone, so a name written
# with the Kelvin sign for its k passes here and is refused there. It
# judges what is declared, and the file on a machine holds more: what a
# person or the harness wrote there is kept at a switch, so a file broken
# by hand is still refused on the machine alone. The cases both are held
# to are the harness's own
# (harness/tests/lib/internal/workplace/hidden-cases.json).
{ lib }:
let
  mostRows = 16;
  mostHome = 1024;
  mostRoute = 400;

  # A key in another case or with its words parted, as a hand slips.
  folded = key: lib.toLower (builtins.replaceStrings [ "-" "_" " " ] [ "" "" "" ] key);
  meant = known: key: key != known && folded key == lib.toLower known;
  # Whether a key beside `sections` is that key spelt another way, or as
  # one section: the loader passes over a key it doesn't know, so every
  # section under it would go unread and nothing would say so.
  meantSections = key: meant "sections" key || key == "section" || meant "section" key;

  # The spaces the harness trims that Nix's own class doesn't know, each
  # as its bytes, written by their numbers so none sits unseen here.
  edgeSpaces = map (code: builtins.fromJSON ''"\u${code}"'') [
    "00a0"
    "1680"
    "2000"
    "2001"
    "2002"
    "2003"
    "2004"
    "2005"
    "2006"
    "2007"
    "2008"
    "2009"
    "200a"
    "2028"
    "2029"
    "202f"
    "205f"
    "3000"
    "feff"
  ];

  # What breaks a line past ASCII, which Nix's class of control
  # characters doesn't know: the next-line character and the line and
  # paragraph separators.
  lineBreaks = map (code: builtins.fromJSON ''"\u${code}"'') [
    "0085"
    "2028"
    "2029"
  ];

  # One line with no space at either end, at most `most` long.
  isLine =
    most: value:
    builtins.isString value
    && builtins.stringLength value <= most
    && builtins.match "[^[:cntrl:]]+" value != null
    && builtins.match "[[:space:]].*|.*[[:space:]]" value == null
    && !(lib.any (space: lib.hasPrefix space value || lib.hasSuffix space value) edgeSpaces)
    && !(lib.any (broken: lib.hasInfix broken value) lineBreaks);

  unstroked = lib.removeSuffix "/";

  isHome =
    value:
    isLine mostHome value
    && builtins.match "[/~$].*" value == null
    && lib.all (
      part:
      !(lib.elem part [
        ""
        "."
        ".."
      ])
    ) (lib.splitString "/" (unstroked value));

  isRow =
    row:
    builtins.isAttrs row
    && !(lib.any (key: meant "home" key || meant "route" key) (lib.attrNames row))
    && isHome (row.home or null)
    && (!(row ? route) || isLine mostRoute row.route);

  isHidden =
    hidden:
    builtins.isList hidden
    && builtins.length hidden <= mostRows
    && lib.all isRow hidden
    && builtins.length (lib.unique (map (row: unstroked row.home) hidden)) == builtins.length hidden;

  # Whether a section names its list under another key than `hidden`:
  # that key spelt another way, or the passwords module's option's name.
  slipped =
    section:
    lib.any (key: meant "hidden" key || key == "alsoHidden" || meant "alsoHidden" key) (
      lib.attrNames section
    );

  # What a section says of `hidden`: told in shape, untold, or unread.
  keyIn =
    section:
    if slipped section then
      "unread"
    else if !(section ? hidden) then
      "untold"
    else if isHidden section.hidden then
      "told"
    else
      "unread";

  # What mends `settings` where the harness wouldn't read its hidden
  # places from them, by the first way they fail, or null where it
  # would: judged as its loader and its reader settle them, the section
  # in `sections` first, and one written beside `sections` refused where
  # it names the key or can't be seen not to, whether the one in place
  # names it or not.
  unshaped =
    settings:
    let
      sections = settings.sections or { };
      beside = removeAttrs settings [
        "version"
        "sections"
      ];
      strayUntold =
        !(beside ? workplace) || (builtins.isAttrs beside.workplace && keyIn beside.workplace == "untold");
    in
    if !builtins.isAttrs settings then
      "Declare the settings as a set."
    else if
      settings ? version && !(builtins.isInt settings.version || builtins.isFloat settings.version)
    then
      "Declare version as a number, or leave it out."
    else if !builtins.isAttrs sections then
      "Declare sections as a set, each section a name in it."
    else if lib.any (meant "workplace") (lib.attrNames sections ++ lib.attrNames beside) then
      "Name the section workplace, spelt so, in sections."
    else if lib.any meantSections (lib.attrNames beside) then
      "Name the key that holds the sections sections, spelt so."
    else if sections ? workplace && !builtins.isAttrs sections.workplace then
      "Declare sections.workplace as a set of its keys."
    else if sections ? workplace && slipped sections.workplace then
      "Name the list hidden, spelt so, in sections.workplace."
    else if sections ? workplace && keyIn sections.workplace == "unread" then
      "Declare sections.workplace.hidden in that shape, or leave it out."
    else if !strayUntold then
      "Move workplace into sections, where the harness reads it, or take it away."
    else
      null;
in
{
  # Whether `settings`, all a machine declares for the harness, are ones
  # the harness reads its hidden places from, as its loader and its
  # reader settle them: the section in `sections` first, and one written
  # beside `sections` refused where it names the key or can't be seen
  # not to, whether the one in place names it or not.
  shaped = settings: unshaped settings == null;

  # What mends settings `shaped` refuses, in words for whoever a build
  # refuses: the first way they fail it, since the shape's rule alone
  # sends a slipped name's reader to rows that are in shape.
  mend =
    settings:
    let
      how = unshaped settings;
    in
    if how == null then "" else how;

  # The shape in words, for whoever a build refuses.
  rule = "a list of at most ${toString mostRows} rows, no two naming one place, each holding home, a path from the home folder with no part empty, \".\" or \"..\", not opening with \"/\", \"~\" or \"$\", a folder's ending in \"/\", and, where it has one, route, one line of at most ${toString mostRoute} characters, counted here as bytes";
}
