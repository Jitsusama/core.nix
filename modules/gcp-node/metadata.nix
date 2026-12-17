# The VM's metadata server, as every unit of a machine gcp-provider makes
# asks it (nixos.nix, attribute.nix): by its address, the one nixpkgs'
# google-compute-config maps metadata.google.internal to, so no hosts
# entry can name another server for it.
"http://169.254.169.254/computeMetadata/v1"
