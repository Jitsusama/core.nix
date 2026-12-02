# `counts`, as held-counts.nix gives them, refused unless every figure in
# `held` has its day in `setOn`, as YYYY-MM-DD, and `setOn` names no count
# that isn't held. A reader of `core.lib.heldCounts` takes a week's records
# from that day on, so a figure with no day, or a day it can't read, would
# hold core at a figure from records before it was set; refused here, the
# flake fails where the figure was edited rather than in that reader.
counts:
let
  inherit (counts) held setOn;
  # A day of the Gregorian calendar's form, with a month and day that can
  # be one.
  aDay =
    day:
    builtins.isString day
    && builtins.match "[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])" day != null;
  undated = builtins.filter (count: !(setOn ? ${count})) (builtins.attrNames held);
  misdated = builtins.filter (count: !(aDay setOn.${count})) (
    builtins.filter (count: setOn ? ${count}) (builtins.attrNames held)
  );
  unheld = builtins.filter (count: !(held ? ${count})) (builtins.attrNames setOn);
  joined = builtins.concatStringsSep ", ";
  said = what: names: if names == [ ] then [ ] else [ "${what}: ${joined names}" ];
  wrong =
    said "held with no day it was set on" undated
    ++ said "set on no day in YYYY-MM-DD form" misdated
    ++ said "given a day but not held" unheld;
in
if wrong == [ ] then counts else throw "held-counts.nix: ${builtins.concatStringsSep "; " wrong}"
