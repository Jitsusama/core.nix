# The checks of who sshd lets into a made machine beyond its
# metadata's keys. Every folder's checks are gathered by checks.nix,
# which opens by saying what each kind of check proves.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  self,
  ...
}:
let
  given = shared.node.config;
  shared = import ../checks-machines.nix { inherit bareNixos self; };
  bare = shared.least.config;
  sshd = machine: machine.services.openssh;
  builder = given.users.users.builder;
  nix = "${given.nix.package}/bin/nix-daemon --stdio";
  keys = given.environment.etc."ssh/builder-keys";
  # What sshd reads before and after the one line the checks'
  # machine adds of its own.
  around = lib.splitString "LogLevel VERBOSE" (sshd given).extraConfig;
  asked = shared.node.options.jitsusama.gcp-node.builders;
  # Whether the builders' keys, given these, are refused as they are
  # read.
  refused =
    these:
    !(builtins.tryEval (
      builtins.deepSeq (asked.keys.type.merge
        [ "keys" ]
        [
          {
            file = "a-check";
            value = these;
          }
        ]
      ) true
    )).success;
in
onLinux {
  # The machine takes a certificate only where it names a signer, and
  # then only for worker and only one naming this machine: sshd trusts
  # the signer's key alone, every account's principals are read from a
  # file that isn't there, and worker's from the name root kept, in a
  # block after every line the machine's repository gives sshd, so
  # none of those is read as worker's alone. A machine that names no
  # signer trusts none.
  a-made-machine-takes-a-certificate-only-by-its-own-name =
    holds "a-made-machine-takes-a-certificate-only-by-its-own-name"
      "A machine given gcp-node and a signer no longer takes that signer's certificates for worker alone, by the machine's own name, or one given no signer trusts one, so a certificate for another machine or another account would open this one."
      (
        (sshd given).settings.TrustedUserCAKeys == "${../checks.nix}"
        && (sshd given).settings.AuthorizedPrincipalsFile == "/etc/ssh/no-principals"
        && lib.hasInfix "Match User worker\n  AuthorizedPrincipalsFile /var/lib/mycelium-said/name\n" (
          lib.last around
        )
        && lib.length around == 2
        && !lib.hasInfix "Match " (lib.head around)
        && !((sshd bare).settings ? TrustedUserCAKeys)
        && !lib.hasInfix "AuthorizedPrincipalsFile" (sshd bare).extraConfig
      );

  # The machine lets a builder in only where it names a builder's key:
  # as an account that owns nothing, by a file of the image's own that
  # holds each key to the Nix daemon alone and to the range named,
  # laid as a file sshd's StrictModes takes rather than a link into
  # the store, in a block after every line the machine's repository
  # gives sshd, with a shell for sshd to run the daemon by. A key of
  # two lines, or a range that would end its own quotes, is refused
  # as the machine is built. A machine that names no key has no such
  # account and no such file.
  a-made-machine-lets-a-builder-reach-its-nix-daemon-alone =
    holds "a-made-machine-lets-a-builder-reach-its-nix-daemon-alone"
      "A machine given gcp-node and a builder's key no longer holds that key to the Nix daemon alone, from the range named, as an account owning nothing, or one given no key has a builder all the same, so a builder's key would open a shell, or open from anywhere."
      (
        keys.text == ''
          restrict,command="${nix}",from="192.0.2.0/24" ssh-ed25519 AAAAmade first-builder
          restrict,command="${nix}",from="192.0.2.0/24" ssh-ed25519 AAAAalso second-builder
        ''
        && keys.mode == "0444"
        && lib.hasInfix "Match User builder\n  AuthorizedKeysFile /etc/ssh/builder-keys\n" (lib.last around)
        && refused [ "ssh-ed25519 AAAAmade one\nssh-ed25519 AAAAalso two" ]
        && !refused [ "ssh-ed25519 AAAAmade one" ]
        && asked.from.type.check "192.0.2.0/24"
        && asked.from.type.check "192.0.2.7,*.made.example,!198.51.100.?"
        && lib.all (wrong: !asked.from.type.check wrong) [
          "192.0.2.0/24\""
          "192.0.2.0/24 no-pty"
          "192.0.2.0/24\\"
        ]
        && lib.getExe builder.shell == lib.getExe shared.node.pkgs.bashInteractive
        && builder.isSystemUser
        && builder.home == "/var/empty"
        && !builder.createHome
        && builder.group == "builder"
        && builder.extraGroups == [ ]
        && !(bare.users.users ? builder)
        && !(bare.environment.etc ? "ssh/builder-keys")
        && !lib.hasInfix "Match User builder" (sshd bare).extraConfig
      );
}
