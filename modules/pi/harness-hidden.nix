# Whether a machine's `workplace` section, as it declares it for the
# harness, names the places it hides of its own in the shape the harness
# reads (harness/lib/internal/workplace/hidden.ts). The fence runs nothing
# on a machine whose rows it can't read, so a row out of shape is refused
# here, at the build, before it reaches one.
#
# Nix judges what it can: a length is counted in bytes, so a row near its
# limit in other than ASCII is refused sooner here, and a character nobody
# sees that is no control character passes here and is refused there. The
# cases both are held to are the harness's own
# (harness/tests/lib/internal/workplace/hidden-cases.json).
{ lib }:
let
  mostRows = 16;
  mostHome = 1024;
  mostRoute = 400;

  # A key in another case or with its words parted, as a hand slips.
  folded = key: lib.toLower (builtins.replaceStrings [ "-" "_" " " ] [ "" "" "" ] key);
  meant = known: key: key != known && folded key == lib.toLower known;

  # One line with no space at either end, at most `most` long.
  isLine =
    most: value:
    builtins.isString value
    && builtins.stringLength value <= most
    && builtins.match "[^[:cntrl:]]+" value != null
    && builtins.match "[[:space:]].*|.*[[:space:]]" value == null;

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
in
{
  # Whether `section`, a machine's `workplace` or null where it declares
  # none, is one the harness reads its hidden places from.
  shaped =
    section:
    section == null
    || (
      builtins.isAttrs section
      && !(lib.any (key: meant "hidden" key || key == "alsoHidden" || meant "alsoHidden" key) (
        lib.attrNames section
      ))
      && (!(section ? hidden) || isHidden section.hidden)
    );

  # The shape in words, for whoever a build refuses.
  rule = "a list of at most ${toString mostRows} rows, no two naming one place, each holding home, a path from the home folder with no part empty, \".\" or \"..\", not opening with \"/\", \"~\" or \"$\", a folder's ending in \"/\", and, where it has one, route, one line of at most ${toString mostRoute} characters";
}
