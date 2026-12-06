# What an owner line must be for cadence to take it, held once: home.nix
# asserts by it, and checks.nix tries each form on the rule itself, where
# building a machine for every word took the check a minute and five
# gigabytes to evaluate.
{ lib }:
{
  # Whether the line `prefix` = `address` goes whole, as typed, into a
  # unit's command and owners.txt: no bare `hour:`, no `=` in the prefix,
  # and none of the marks systemd or a reader of lines takes for its own
  # (home.nix says what each would do).
  carried =
    prefix: address:
    prefix != "hour:"
    && !(lib.hasInfix "=" prefix)
    && lib.all (mark: !(lib.hasInfix mark "${prefix}${address}")) [
      "\n"
      "\r"
      "\\"
      "%"
      "$"
    ];
  # Whether `named`, what the `nones` line names, is blank or reads as a
  # session's address, as the hour holds it (src/hour/owing.rs,
  # `address`): six to eight capitals and digits, a capital among them.
  # tests/readers.json holds the words both are tried on, so one that
  # moved without the other fails a suite.
  reader =
    named:
    let
      word = lib.trim named;
      shaped = builtins.match "[A-Z0-9]{6,8}" word != null;
      digits = builtins.match "[0-9]+" word != null;
    in
    word == "" || (shaped && !digits);
}
