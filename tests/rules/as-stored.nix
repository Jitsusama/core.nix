# A tree a check reads whole, as the store already holds it. A flake's tree
# lies in the store before anything of it is evaluated, and a path that lies
# there, put in a string, is copied in whole once more under the first
# copy's name. On 17 December 2026 each head of core evaluated left two
# copies of its 290 MB so, and one machine held 266 second copies, 68.7 GB.
# Asked for under the name it has, the tree comes to the store path it lies
# at and nothing is written. Anything else is given back as it came: a
# folder not yet in the store or inside one of its entries, which is copied
# as before, a source cut from a tree, and the shell word rules-here reads
# its tree by (tools/rules-here/rules.nix).
src:
let
  # The name of the store entry `src` is, or null where it is no whole entry.
  named = builtins.match "${builtins.storeDir}/[0-9a-z]{32}-([^/]+)" (toString src);
in
if builtins.isPath src && named != null then
  builtins.path {
    path = src;
    name = builtins.head named;
  }
else
  src
