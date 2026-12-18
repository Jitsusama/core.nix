# Gives the node's state a Btrfs subvolume of its own, beside home.nix
# rather than in it, which is long enough already. The node writes its
# claims and what it shares all day, so on Linux it waits for its state to
# move into a tree of its own as the account's manager starts, rather than
# holding the home's root lock on every write beside Chrome's
# (modules/subvolumes/home.nix says what that lock cost).
#
# The move is told every unit of this module that writes in the folder
# on a clock of its own (writers.nix says why): the nodes; the balance
# and the count of the realm's health, each of which keeps a reading
# there every minute; the hour's runs home.nix names, which keep what
# they told there; and the readers of outside sources, whose rounds say
# how each stands by writing its record there every half minute or so,
# and whose stand writes it once more as it's stopped. The daemons that
# say a receptor name themselves from their own modules.
{
  # The runs a timer starts, each by its service's name less `.service`,
  # that keep a record in the folder, told where the machine declares
  # them.
  hourly,
}:
{ config, lib, ... }:
let
  cfg = config.jitsusama.mycelium;
  declared = lib.attrNames config.systemd.user.services;
  # Every reader's units are made in one place, ../readers/rounds.nix,
  # which names each `sense-reader-SOURCE` and its stand
  # `sense-reader-SOURCE-stands` whatever module says the source. So the
  # readers are read here from the services the account has, not listed
  # again: one more reader is named to the move by being declared.
  readers = lib.filter (lib.hasPrefix "sense-reader-") declared;
  timed = lib.filter (unit: lib.elem unit declared) hourly;
in
{
  imports = [
    (import ./writers.nix {
      when = cfg.realm != null;
      writers = [
        "mycelium.service"
        "mycelium-balance.service"
        "mycelium-vita.service"
      ]
      ++ map (realm: "mycelium-${realm}.service") (lib.attrNames cfg.alsoJoins)
      ++ map (unit: "${unit}.service") (timed ++ readers);
    })
  ];
}
