# The machines a realm's node dials over SSH (../home.nix's `links`, for the
# home realm and each further one): what one may be written as, and what
# a node is given for those held to a host key. They change only when how
# a link is named or held does, apart from how the node is run.
#
# A bare destination is dialled as a word of the node's start, and its far
# end is proved by that word alone where it says the word as its name:
# SSH holds it to a host key only as far as the account's and the system's
# own configuration do. A link written with its host key is dialled as a
# line of a file the node reads, which names the machine the line reaches,
# with words that have SSH take the key from that link's own file and
# nowhere else. So the node holds its far end to the name before it says
# one, and SSH holds it to the key declared beside that name.
{ lib }:
let
  # A destination SSH takes, an account there before it or none. The host
  # is what names the link's key file, and what SSH writes for `%n`, so it
  # is a file's name in lowercase letters, digits, dots, dashes and
  # underscores, opening with none of the last three. Neither part can be
  # read as a flag, holds a space, or `%` or `$`, which systemd and SSH
  # expand.
  destination = lib.types.strMatching "([A-Za-z0-9_][A-Za-z0-9._-]*@)?[a-z0-9][a-z0-9._-]*";
  # A name a node says in its hello: mycelium takes letters, digits,
  # dashes, underscores and at signs, and reads the line that names a
  # machine word by word.
  named = lib.types.strMatching "[A-Za-z0-9_@][A-Za-z0-9_@-]*";
  # A host key as SSH writes its public half, the kind and the key and no
  # more: no marker before it, which could make it an authority's, and no
  # words after.
  hostKey = lib.types.strMatching "[a-z][a-z0-9@.-]* [A-Za-z0-9+/]+={0,2}";
  # A link held to its host key. Each of the three is said or the link
  # isn't: none has a default, so no line is named without the key that
  # holds it, and none is taken at a first dial.
  held = lib.types.submodule {
    options = {
      to = lib.mkOption {
        type = destination;
        example = "someone@other-machine.lan";
        description = ''
          The SSH destination the machine is dialled at, an account there
          before it or none. The account's SSH configuration still says
          how its host is reached, its address and port among it.
        '';
      };
      named = lib.mkOption {
        type = named;
        example = "other-machine";
        description = ''
          The name the machine's node says in its hello. The node holds
          the far end of this link to it before that end says one; one
          that says another is held to neither name.
        '';
      };
      hostKey = lib.mkOption {
        type = hostKey;
        example = "ssh-ed25519 AAAA...";
        description = ''
          The public key the machine's SSH host answers with, as its kind
          and the key, read on that machine itself. A far end answering
          with any other is refused, whatever the account's or the
          system's known hosts say.
        '';
      };
    };
  };
  # The host a destination names, past any account.
  host = to: lib.last (lib.splitString "@" to);
in
rec {
  # What an entry of `links` may be.
  link = lib.types.either lib.types.str held;

  # A realm's links that are bare destinations, and those held to a key.
  bareOf = lib.filter builtins.isString;
  heldOf = lib.filter builtins.isAttrs;

  # Whether a realm names both kinds, which no node can dial: the words
  # that hold a dial to its key (`holds`) are the node's for every dial
  # it makes over SSH, so a bare name beside a held link would find no
  # key file and be refused as it is dialled, with nothing said before.
  mixes = links: bareOf links != [ ] && heldOf links != [ ];

  # The hosts more than one of a realm's held links names: each host has
  # the one key file, so two links to it would share a key or lose one.
  twice =
    links:
    let
      hosts = map (one: host one.to) (heldOf links);
    in
    lib.unique (lib.filter (one: lib.count (other: other == one) hosts > 1) hosts);

  # The file a realm's node reads its held links from, as mycelium's
  # `--ssh-file` takes it: a destination a line, and under each the line
  # that names the machine it reaches.
  file =
    links:
    lib.concatMapStrings (one: ''
      ${one.to}
      # ${one.to} is named ${one.named}
    '') (heldOf links);

  # The key file of each held link, by the host its line dials: the one
  # key, for whatever name SSH comes to know that host by once the
  # account's configuration has said its address and port. The file is
  # found by the host as the line writes it, so the key is that line's.
  keys =
    links:
    let
      keyed = one: lib.nameValuePair (host one.to) "* ${one.hostKey}\n";
    in
    lib.listToAttrs (map keyed (heldOf links));

  # What a node whose realm holds links to their keys says to SSH before
  # any other option, so SSH takes the first it is told of each: the far
  # end's key is proved, by a key in the file named for the host dialled
  # in `folder` and by nothing else. A key found in DNS, by a command,
  # in the account's or the system's known hosts, or for this machine's
  # own name counts for nothing; SSH writes no key into the file; and
  # the dial rides no connection opened before it, which would prove no
  # key at all. They are the words mycelium's own dial of a file of keys
  # says (its src/link/dial.rs, `Held::options`). `token` is how the
  # node's service writes SSH's `%n`, the host as the line has it.
  holds =
    folder: token: links:
    lib.optionals (heldOf links != [ ]) [
      "StrictHostKeyChecking=yes"
      "VerifyHostKeyDNS=no"
      "KnownHostsCommand=none"
      "UserKnownHostsFile=${folder}/${token}"
      "GlobalKnownHostsFile=/dev/null"
      "UpdateHostKeys=no"
      "CheckHostIP=no"
      "NoHostAuthenticationForLocalhost=no"
      "ControlPath=none"
      "ControlMaster=no"
    ];
}
