# Gives the node's state a Btrfs subvolume of its own, beside home.nix
# rather than in it, which is long enough already. The node writes its
# claims and what it shares all day, so on Linux it waits for its state to
# move into a tree of its own as the account's manager starts, rather than
# holding the home's root lock on every write beside Chrome's
# (modules/subvolumes/home.nix says what that lock cost).
#
# The move is told every unit of this module that writes in the folder
# (state-writers.nix says why): the nodes, the balance, and the readers
# of outside sources, whose rounds say how each stands by writing its
# record there every half minute or so, and whose stand writes it once
# more as it's stopped. The daemons that say a receptor name themselves
# from their own modules.
{ config, lib, ... }:
let
  cfg = config.jitsusama.mycelium;
  # Every reader's units are made in one place, readers/rounds.nix, which
  # names each `sense-reader-SOURCE` and its stand `sense-reader-SOURCE-stands`
  # whatever module says the source. So the readers are read here from
  # the services the account has, not listed again: one more reader is
  # named to the move by being declared.
  readers = lib.filter (lib.hasPrefix "sense-reader-") (lib.attrNames config.systemd.user.services);
in
{
  imports = [
    (import ./state-writers.nix {
      when = cfg.realm != null;
      writers = [
        "mycelium.service"
        "mycelium-balance.service"
      ]
      ++ map (realm: "mycelium-${realm}.service") (lib.attrNames cfg.alsoJoins)
      ++ map (reader: "${reader}.service") readers;
    })
  ];
}
