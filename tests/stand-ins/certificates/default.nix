# The stand-in certificates as the folder the Wi-Fi tests' servers read:
# each certificate as the tree keeps it, and each key as openssl wrote it,
# from the base64 the tree keeps of it (README.md says why, and
# ../armoured.nix how). Every builder makes the same folder, since
# nothing in it is drawn by chance.
{ pkgs }:
let
  armoured = import ../armoured.nix;
  key =
    name: base64: pkgs.writeText "${name}-key.pem" (armoured "PRIVATE KEY" (builtins.readFile base64));
in
pkgs.runCommandLocal "stand-in-certificates" { } ''
  mkdir $out
  cp ${./authority.pem} $out/authority.pem
  cp ${key "authority" ./authority-key.base64} $out/authority-key.pem
  cp ${./radius.pem} $out/radius.pem
  cp ${key "radius" ./radius-key.base64} $out/radius-key.pem
  cp ${./page.pem} $out/page.pem
  cp ${key "page" ./page-key.base64} $out/page-key.pem
''
