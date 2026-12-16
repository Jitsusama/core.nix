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
#
# An end of a link ends once the account's search path names another build
# than the one its key started, for its dialler to start that one. So the
# build a key runs and the one that path names first are one, or each link
# ends and begins again after 2 minutes, then 4, 8, 16 and 32, and then
# once an hour: a machine that puts another mycelium on the account's path
# names the same for its keys (`linkEndFrom`), and a system that holds the
# account's home refuses the two apart.
{ mycelium }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.mycelium;
  # What a link key runs: the mycelium the machine names for the ends of
  # links to it, or core's own.
  endFrom = if cfg.linkEndFrom == null then mycelium else cfg.linkEndFrom;
  package = endFrom.packages.${pkgs.stdenv.hostPlatform.system}.default;
  # The account's home, where this system holds it, and the packages of
  # it that say their program is mycelium, the one its search path names
  # first leading: the lowest priority wins a name two packages hold.
  # A package that holds the program and doesn't say so isn't seen.
  home =
    if cfg.account == null then null else (config.home-manager.users or { }).${cfg.account} or null;
  priority = build: build.meta.priority or lib.meta.defaultPriority;
  onPath = lib.sort (one: other: priority one < priority other) (
    lib.filter (build: (build.meta.mainProgram or null) == "mycelium") (home.home.packages or [ ])
  );
  # The build the path names first, where it isn't the one the keys run.
  ahead =
    if cfg.linkedFrom == { } || home == null || onPath == [ ] then
      null
    else if (lib.head onPath).outPath == package.outPath then
      null
    else
      lib.head onPath;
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

    linkEndFrom = lib.mkOption {
      type = lib.types.nullOr lib.types.raw;
      default = null;
      example = lib.literalExpression "inputs.core-for-nodes.lib.myceliumNamed";
      description = ''
        The mycelium each key in `linkedFrom` runs, a source with its
        builds as a flake's input is, or null for the one core holds. An
        end of a link ends once the account's search path names another
        build than the one its key started, for its dialler to start
        that one. So a machine that puts another mycelium first on the
        account's search path, as one that types its node's own build
        does, names that source here too, or each link to it ends and
        begins again after 2 minutes, then 4, 8, 16 and 32, and then
        once an hour. Where this system holds the account's home, a
        path whose first mycelium is another build than the keys run
        is refused. That reads the home's own packages alone, those
        that say their program is mycelium, and tells two builds apart
        by their store paths: a mycelium the system itself puts on the
        account's path, or one a home laid apart from its system puts
        there, is read by nothing here, and a wrapper of the keys' own
        build is refused though no link would end. The build named here
        is run by every key filed in `linkedFrom`, under the words core
        pins its own to; core's checks read core's build alone, so what
        a named one lets a key do is the naming machine's to read.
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
    # What an account's home lays under share/mycelium for its nodes, the
    # links to their kits (kits/given.nix) and to the programs they are handed,
    # is linked into /etc/profiles/per-user with the rest of its packages,
    # where only root writes: a node is told each by that path, which no
    # switch moves, and a home reads this list to know the path is laid.
    # NixOS and nix-darwin both lay an account's packages by it.
    environment.pathsToLink = [ "/share/mycelium" ];

    assertions = [
      {
        assertion = cfg.linkedFrom == { } || cfg.account != null;
        message = "jitsusama.mycelium.linkedFrom needs the account they link to, in jitsusama.mycelium.account.";
      }
      {
        assertion = ahead == null;
        message = "jitsusama.mycelium.linkedFrom: the search path of ${toString cfg.account} names the mycelium ${toString ahead} first, and the link keys run ${package}: an end of a link ends for the build the path names, so each link here would end and begin again every minute. Name in jitsusama.mycelium.linkEndFrom the source that path's mycelium is built from, leaving it unset where that is core's own, or put the build the keys run first on that path.";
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
