# The acts a machine lets its node do as root, each under a name: one
# command with its words fixed, written here and nowhere else. A session
# on any machine of the realm asks for one by its name alone and passes
# nothing, the node runs the words this file hands the declaration
# (`declared`), and the machine does the act as root by its own road: a
# unit only the node's account may start on NixOS (nixos.nix beside
# this), and on a Mac one line of sudoers naming one program that takes
# no argument and drops what sudo kept of its caller. So root runs only
# what the machine's own configuration names, and a person no longer
# types a command as root to let a session go on.
#
#   jitsusama.mycelium = {
#     account = "someone";
#     acts.frees-the-builder = {
#       command = [ "${pkgs.some-tool}/bin/some-tool" "--once" ];
#       says = "starts the builder again";
#     };
#   };
#
# An act may be asked twice, and by any session the node answers, so each
# is a command that is harmless run again and whenever it is asked. One
# that costs something each time it runs names how far apart its runs
# are held (`apart`), the seconds its node leaves after one ends before
# it begins the next.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.mycelium;
  onMac = pkgs.stdenv.hostPlatform.isDarwin;
  # As mycelium takes an act's name: small letters, digits and dashes,
  # one to sixty-four of them, opening with a letter or digit.
  named = name: builtins.match "[a-z0-9][a-z0-9-]{0,63}" name != null;
  # An account's name as it may stand in a line of sudoers: no space,
  # comma or sign that would name more accounts or another rule. A dot
  # is none of those, and a Mac's accounts are often named with one.
  plain = name: builtins.match "[a-z_][a-z0-9_.-]*" name != null;
  unit = name: "mycelium-act-${name}.service";
  # Where the system links its programs, which root alone writes and a
  # switch moves at once. The words below name their program there and
  # not in the store: a new systemd or shell would otherwise move the
  # declared file and start the node again, though no act changed. The
  # rule and the sudoers line bound what root does, not this path.
  linked = "/run/current-system/sw/bin";
  # What the node's account runs, taking nothing from whoever asks: a
  # start of the act's unit that waits for its end and never asks for a
  # password, or on a Mac sudo, which never asks either, on the act's
  # one program.
  road =
    name:
    if onMac then
      [ "${linked}/mycelium-acts-${name}" ]
    else
      [
        "${linked}/systemctl"
        "start"
        "--wait"
        "--no-ask-password"
        (unit name)
      ];
in
{
  options.jitsusama.mycelium = {
    acts = lib.mkOption {
      type = lib.types.attrsOf (
        lib.types.submodule (
          { name, config, ... }:
          {
            options = {
              command = lib.mkOption {
                type = lib.types.nonEmptyListOf lib.types.str;
                example = lib.literalExpression ''[ "''${pkgs.some-tool}/bin/some-tool" "--once" ]'';
                description = ''
                  What root runs: a program in the store, then each word it
                  is given, as they are. No shell reads them and whoever
                  asks for the act adds none.
                '';
              };
              lasts = lib.mkOption {
                type = lib.types.ints.positive;
                default = 900;
                example = 60;
                description = ''
                  How many seconds the act may run on NixOS before the
                  machine ends it. The account may start an act and never
                  stop one, and each later ask joins one still running,
                  so an act that never ended would hold its name until
                  root came; fifteen minutes outlasts a build's restart
                  or a disk's check. A Mac's act runs until it ends.
                '';
              };
              apart = lib.mkOption {
                type = lib.types.nullOr (lib.types.ints.between 1 4294967295);
                default = null;
                example = 300;
                description = ''
                  How many seconds the node leaves between two runs of
                  the act, counted from the end of the last it began, or
                  from its own start where it has run none: one asked
                  sooner is refused, in words that say the second to ask
                  it again at. Left unset, the act runs whenever it is
                  asked and its declaration says no such seconds. The
                  node keeps them, not the machine: a node from before
                  them reads past the word, and anything else of the
                  account starts the act by its road as before.
                '';
              };
              says = lib.mkOption {
                type = lib.types.singleLineStr;
                example = "starts the builder again";
                description = "What the act does, in one line, as a session choosing it reads it.";
              };
              program = lib.mkOption {
                type = lib.types.package;
                internal = true;
                readOnly = true;
                description = "The command and its words as one program of the store that takes no argument.";
              };
              asRoot = lib.mkOption {
                type = lib.types.package;
                internal = true;
                readOnly = true;
                description = "What a Mac's node runs for the act, which its system links: sudo, never asking, on that one program.";
              };
            };
            config = {
              # A unit hands its program nothing of whoever started it.
              # A Mac's sudo keeps some of its caller's environment, its
              # folder and what it reads, so there the program drops all
              # three before the command runs.
              program =
                let
                  command = lib.escapeShellArgs config.command;
                in
                pkgs.writeShellScript "mycelium-act-${name}" (
                  if onMac then "cd /\nexec /usr/bin/env -i ${command} </dev/null" else "exec ${command}"
                );
              asRoot = pkgs.writeShellScriptBin "mycelium-acts-${name}" "exec /usr/bin/sudo -n ${config.program}";
            };
          }
        )
      );
      default = { };
      description = ''
        What this machine's node may do as root, by name: each a fixed
        command a session asks for by its name and passes nothing to. An
        act may be asked twice and by any session the node answers, so
        name only what is harmless run again.
      '';
    };

    actsDeclared = lib.mkOption {
      type = lib.types.attrsOf (lib.types.attrsOf lib.types.anything);
      internal = true;
      readOnly = true;
      description = "Each act as the machine's declaration says it to the node: the words to run, what it does, and how far apart its runs are held where it names that.";
    };
  };

  config = {
    assertions = [
      {
        assertion = cfg.acts == { } || cfg.account != null;
        message = "jitsusama.mycelium.acts needs the account whose node does them, in jitsusama.mycelium.account.";
      }
      {
        assertion = cfg.acts == { } || cfg.account == null || plain cfg.account;
        message = "jitsusama.mycelium.acts needs an account of a-z, 0-9, _, - and ., opening with a letter or _, as sudoers takes one.";
      }
      {
        assertion = lib.all named (lib.attrNames cfg.acts);
        message = "Each name in jitsusama.mycelium.acts is 1 to 64 of a-z, 0-9 and -, opening with a letter or digit.";
      }
      {
        assertion = lib.all (act: lib.hasPrefix "${builtins.storeDir}/" (lib.head act.command)) (
          lib.attrValues cfg.acts
        );
        message = "Each command in jitsusama.mycelium.acts opens with a program in the store, by its whole path.";
      }
    ];

    # The seconds between runs go to the node only where an act names
    # them: the node reads the key left out as none, and the key in any
    # other shape than whole seconds as no act at all.
    jitsusama.mycelium.actsDeclared = lib.mapAttrs (
      name: act:
      {
        runs = road name;
        does = act.says;
      }
      // lib.optionalAttrs (act.apart != null) { apart_s = act.apart; }
    ) cfg.acts;

    # A Mac links what its node runs for each act.
    environment.systemPackages = lib.mkIf onMac (lib.mapAttrsToList (_: act: act.asRoot) cfg.acts);

    # One line for each act, naming its one program with no argument
    # (`""`), so the account runs that as root and nothing beside it.
    security.sudo.extraConfig = lib.mkIf (onMac && cfg.acts != { }) (
      lib.concatStrings (
        lib.mapAttrsToList (_: act: "${cfg.account} ALL=(root) NOPASSWD: ${act.program} \"\"\n") cfg.acts
      )
    );
  };
}
