# The other end of mycelium's links, on a machine's system: the link keys of
# the machines that link to it, each pinned in its account's authorized keys
# to `mycelium ssh --from NAME`, so a key runs only its machine's end of a
# link or an attach, as that machine, and never a shell or a command of
# its choosing. An attach joins a session held here. The key filed under
# the name this machine's node keeps as the machine that made it, in a
# record laid as it was made, or in one kept on an end's own first word
# only once a hand has checked the name and taken that record's mark
# away, and no other, may also join, through this machine, a session held
# on another that the node links to: the node's own words for joining it
# run, as the account, and the key's words only pick which (where those
# words run SSH it is told to read no escape, so what the key's holder
# types passes through to the session joined). It is the name a key is
# filed under that is matched, so a key filed under that name has that
# reach whichever machine holds it. And it works both ways: where a
# machine's key is filed here, an attach that key makes may be carrying
# the machine that made that one. Read at mycelium 067520f6, the lock
# that brought the ask; checks.nix names it, `ask attach-on`, and says
# more. A machine names each key by realm and by the linking machine's
# name, as its links know it:
#
#   jitsusama.mycelium = {
#     account = "someone";
#     linkedFrom.personal.other-machine = "ecdsa-sha2-nistp256 AAAA...";
#   };
#
# Its own keys, a person's, are the machine's to authorize as they are, and
# a key named here should be no other key, since it is pinned (link-keys
# makes each realm's). NixOS and nix-darwin both keep authorized keys so.
# What the machine lets that node do as root, by name, is acts/system.nix's.
{ mycelium }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.mycelium;
  package = mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  # Never opening with a hyphen, which mycelium would read as a flag.
  name = lib.types.strMatching "[a-z0-9][a-z0-9-]*";
  # An attach joins a session, held here or reached through here, so the
  # key may have a terminal.
  pinned =
    realm: machine: key:
    ''restrict,pty,command="${lib.getExe package} --realm ${realm} ssh --from ${machine}" ${key}'';
in
{
  imports = [ ./acts/system.nix ];

  options.jitsusama.mycelium = {
    account = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      example = "someone";
      description = ''
        The account whose node the machines in `linkedFrom` link to, and on
        NixOS the account /run/mycelium is made for, the folder of the
        socket its node answers agents of another account through.
      '';
    };

    linkedFrom = lib.mkOption {
      # One line, so a key can't add an unpinned line of its own; a key
      # read from its file keeps its last newline, which this drops.
      type = lib.types.attrsOf (lib.types.attrsOf lib.types.singleLineStr);
      default = { };
      example = {
        personal.other-machine = "ecdsa-sha2-nistp256 AAAA...";
      };
      description = ''
        The link key of each machine that links to this one, by realm and
        by that machine's name, each pinned to its end of a link or an
        attach in that realm, as that machine. An attach joins a session
        held here. A key filed under the name this machine's node keeps as
        the machine that made it may also join, through this machine, a
        session held on another machine the node links to. So a name here
        is a grant to whatever key is filed under it, and a machine whose
        key is filed here may carry, in an attach, the machine that made
        it. This is mycelium as read at 067520f6, the lock that brought
        that second join.
      '';
    };
  };

  config = {
    assertions = [
      {
        assertion = cfg.linkedFrom == { } || cfg.account != null;
        message = "jitsusama.mycelium.linkedFrom needs the account they link to, in jitsusama.mycelium.account.";
      }
      # Both go into the key's command, so each is a plain name.
      {
        assertion = lib.all name.check (
          lib.concatLists (
            lib.mapAttrsToList (realm: machines: [ realm ] ++ lib.attrNames machines) cfg.linkedFrom
          )
        );
        message = "Each realm and machine in jitsusama.mycelium.linkedFrom is a name of a-z, 0-9 and -, opening with a letter or digit.";
      }
    ];

    users.users = lib.mkIf (cfg.linkedFrom != { } && cfg.account != null) {
      ${cfg.account}.openssh.authorizedKeys.keys = lib.concatLists (
        lib.mapAttrsToList (realm: lib.mapAttrsToList (pinned realm)) cfg.linkedFrom
      );
    };
  };
}
