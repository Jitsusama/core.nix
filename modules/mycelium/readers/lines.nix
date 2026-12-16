# The lines a check hands the locked node for a source a module says by
# a grammar of its own (its senses.json), to be taken: every shape with
# every field the grammar says, once with plain values and once with the
# longest and largest a reader may say, so a grammar the node's table
# wouldn't take as the module writes it fails where it is written and not
# on a machine. A check adds the lines its own reader hands, by `said`,
# and those no reader may, and runs
# ../../slack/tests/locked-node-takes-senses.sh on both (google's and
# call-transcripts' checks.nix).
{ lib }:
{
  # The levels of a unit above the grammar's shapes: the source, then the
  # machine's word for what it reads.
  beneath,
  # The grammar, as the module's senses.json says it.
  grammar,
  # A value of each kind the grammar uses, plain.
  plain,
  # The longest id or stamp it uses; a count and a time are the node's own.
  longest,
}:
let
  most = {
    count = 999999999;
    # As late as the node's clock goes: it ends on 30 December 9999,
    # short of the year's end, and a time past it is refused.
    time = "9999-12-30T21:59:59Z";
  }
  // longest;
  path = lib.concatStringsSep "/";
  # What a level or a field of `kind` holds, from `of`: a word of a
  # list its first.
  value = of: kind: if lib.isList kind then lib.head kind else of.${kind};
  line =
    of: shape:
    builtins.toJSON {
      unit = path (beneath ++ map (value of) shape);
      fields = lib.mapAttrs (_: value of) grammar.fields;
    };
in
{
  # A line of the unit `tail` names beneath those levels, with `fields`
  # alone, as a reader hands one.
  said =
    tail: fields:
    builtins.toJSON {
      inherit fields;
      unit = path (beneath ++ [ tail ]);
    };
  # Every shape with every field, plain and then at the longest.
  whole = map (line plain) grammar.units ++ map (line most) grammar.units;
}
