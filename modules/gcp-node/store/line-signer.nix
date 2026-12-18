# The program that signs a line of a list of machines' own store
# keys (store-key-line-signs.sh), for the one machine a repository
# keeps the signer's secret half on: `store-key-line-signs SECRET
# LINE` prints the line a list holds beside that key, which the
# reader own-key.nix gives takes it by (store-keys-trusted.sh). No
# machine given gcp-node runs it; a repository gives it to whatever
# of its own holds the secret, by `core.lib.storeKeyLineSigner pkgs`.
{ pkgs }:
pkgs.writeShellApplication {
  name = "store-key-line-signs";
  runtimeInputs = [
    pkgs.coreutils
    pkgs.openssl
  ];
  # The script sets its own options, and says why above them.
  bashOptions = [ ];
  text = builtins.readFile ./store-key-line-signs.sh;
}
