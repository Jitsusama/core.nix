# The node as a made machine's mycelium account runs it, of the realm and
# lending from the maker root kept of the metadata (node-starts.sh). A
# file of its own so a machine's unit and the checks running its cases
# build the very same program (checks.nix); only the mycelium it starts
# can be another, for a test's stand-in. What differs by who makes the
# machine is given here and written into the program: the network its
# node guards by name, or none, and where each feed its lender sends is
# written, a word for each as the feed's name, `=` and its folder, in
# the order they are given to the node. The kit comes from the unit's
# environment, since only the machine builds that kit.
#
# Both are held here to the shapes mycelium takes, since it refuses any
# other only as the node starts, on a machine already made and billed
# that nobody logs in to: a network by the name mycelium guards one by
# (mycelium/src/guarded.rs), and each feed by a name a feed may have
# (mycelium/src/lend/lender/feeds.rs), a folder of its own by its whole
# path, in plain names so the start's one line of them splits at each
# feed and nowhere else, and no feed or folder twice
# (mycelium/src/lend/lender/fed.rs).
{
  pkgs,
  mycelium,
  guards ? null,
  feeds ? [ ],
}:
let
  inherit (pkgs) lib;
  shown = builtins.toJSON;
  feedOf =
    feed:
    if builtins.isString feed then
      builtins.match "([a-z][a-z0-9-]{0,31})=((/[A-Za-z0-9+_.-]+)+)" feed
    else
      null;
  # Feeds given as other than a list are unfit whole.
  unfit = if builtins.isList feeds then lib.filter (feed: feedOf feed == null) feeds else [ feeds ];
  parts = at: map (feed: lib.elemAt (feedOf feed) at) (lib.filter (feed: feedOf feed != null) feeds);
  twice = list: lib.unique (lib.filter (one: lib.count (other: other == one) list > 1) list);
in
assert lib.assertMsg
  (
    guards == null
    || (builtins.isString guards && builtins.match "[A-Za-z0-9][A-Za-z0-9._-]*" guards != null)
  )
  "gcp-node's guards is ${shown guards}, not null or one network's name of letters, digits, dots, dashes and underscores, begun by a letter or digit, which is all mycelium starts a node guarding";
assert lib.assertMsg (unfit == [ ])
  "gcp-node's feeds holds ${shown unfit}, not each a feed's name of small letters, digits and hyphens, begun by a letter and 32 at most, `=` and its folder's whole path in plain names";
assert lib.assertMsg (twice (parts 0) == [ ] && twice (parts 1) == [ ])
  "gcp-node's feeds names ${
    shown (twice (parts 0) ++ twice (parts 1))
  } twice, and mycelium starts no node given a feed two folders or two feeds one folder";
pkgs.writeShellApplication {
  name = "mycelium-node";
  runtimeInputs = [ pkgs.coreutils ];
  text = ''
    mycelium=${lib.getExe mycelium}
    maker=${lib.getExe (import ./node-maker.nix { inherit pkgs; })}
    nix=${lib.getExe pkgs.nix}
    guards=${lib.escapeShellArg (if guards == null then "" else guards)}
    feeds=${lib.escapeShellArg (lib.concatStringsSep " " feeds)}
    ${builtins.readFile ./node-starts.sh}
  '';
}
