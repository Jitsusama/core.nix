# One of the VM's own metadata, as node-keys asks for each key it keeps
# (nixos.nix): printed when the server says it, or curl's own failure, by
# its exit code, which node-keys says on the serial console: 22 for an
# attribute the server doesn't hold, 28 for an ask it never answered, 7
# for a server not up. It asks with -q, first as curl needs it, so it
# reads no .curlrc, and --noproxy asks through no proxy, whatever
# variable the manager or the kernel gives the unit, since a proxy
# answering here would choose who sshd lets in. Each ask ends within 5 s,
# so a server that takes the connection and never answers is asked again,
# and node-keys' run, which its unit ends within 150 s, isn't spent on
# one ask. checks.nix holds it to these words, written there again, so a
# word lost here fails it.
{ pkgs }:
pkgs.writeShellScript "attribute" ''
  exec ${pkgs.lib.getExe pkgs.curl} -q --noproxy '*' -fsS --max-time 5 \
    -H 'Metadata-Flavor: Google' \
    "${import ./metadata.nix}/instance/attributes/$1"
''
