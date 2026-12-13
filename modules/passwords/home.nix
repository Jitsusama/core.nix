# Passwords: what Joel's password managers keep, in the launcher's
# Passwords place and on the command line, as People is for everyone he
# deals with. Each password manager is a program on Passwords' line
# protocol, named in jitsusama.passwords.managers by the module that
# brings the manager, as onepassword's does; this names none, so a manager
# plugs in from anywhere, a machine's own repository included, with no
# change here. A module with a manager imports this one, so Passwords is
# there only where some manager is.
#
# The passwords daemon (src/main.rs) runs each manager, holding every
# entry without its secrets, and answers the shell alone: the Passwords
# place runs it as its own child and asks it over its standard input and
# output, in the shell's daemon interface. There's no unit and no socket,
# since every agent runs as Joel, and a daemon any of them could reach
# would answer them with whatever 1Password let it read (2026-11-10, Joel:
# "we can't have a password backdoor here"); 1Password lets in each
# process tree apart, so a daemon an agent starts must ask Joel itself. A
# secret goes from its manager only to the ask for it; nothing is copied
# while no copier is named, which nothing names until agents are fenced
# off the clipboard. An audit, only when Joel asks, reads every password
# to find those reused and those breached, hashing each in the daemon's
# memory and sending Have I Been Pwned the first five characters of a
# hash alone. What the last check found, each troubled entry's two counts
# and when trouble was found and cleared, is kept in the account's state
# folder, so For You's to-do for it outlives a reboot; never a hash or a
# password.
#
# Secret asks are answered by the same daemon, for the references
# jitsusama.passwords.releases lists alone, each read by the manager whose
# `references` prefix it starts with: an agent's ask is a row among
# Passwords' own, and only Joel's yes from the shell, its one client,
# releases it, into one command run in bubblewrap (src/asks.rs). None
# listed, the default, is off: no folder is watched and no row drawn.
#
# `passwords` is left with `keys`, the public keys 1Password's SSH agent
# holds, and completes in zsh with the completion it writes itself
# (completion.nix). No command reaches the daemon.
{ quickshell }:
{
  config,
  lib,
  options,
  pkgs,
  ...
}:
let
  # The managers in the order they're consulted, lowest first, which is
  # the order their entries are listed in.
  managers = lib.sortOn (manager: manager.order) (
    lib.mapAttrsToList (name: manager: manager // { inherit name; }) config.jitsusama.passwords.managers
  );
  passwords = pkgs.callPackage ./package.nix { };
  managersFile = pkgs.writeText "password-managers.json" (
    builtins.toJSON {
      # Its name as Joel reads it and its own link to an entry, for the
      # rows the daemon serves the launcher (src/rows.rs).
      managers = map (
        manager:
        {
          inherit (manager) name command called;
          shows = if manager.shows == null then "" else manager.shows;
        }
        // lib.optionalAttrs (manager.references != null) { inherit (manager) references; }
      ) managers;
      # What a secret ask may release, and the programs asks are answered
      # with: git reads an ask's tree, bubblewrap runs its command, and
      # loginctl says whether the session is locked, when no yes counts.
      inherit (config.jitsusama.passwords) releases;
      git = lib.getExe pkgs.git;
      bwrap = lib.getExe pkgs.bubblewrap;
      # Whether it lays a throwaway layer over a folder (--tmp-overlay,
      # from 0.10), which the caches of tools that write in place take.
      overlays = lib.versionAtLeast pkgs.bubblewrap.version "0.10.0";
      loginctl = "${pkgs.systemd}/bin/loginctl";
      # The forge a yes may stand for: a clean tree whose origin is a
      # repository on it, at a commit its main holds, as GitHub says.
      forges = [ "https://github.com/" ];
      # The gh whose token GitHub is asked with, so a private repository's
      # main is said too: its store path, which no agent can repoint.
      gh = lib.getExe config.programs.gh.package;
      # The programs an ask may run, and its PATH: the system's and the
      # account's own, as home-manager puts them in /etc/profiles. Never
      # `~/.nix-profile`, a link the account owns, which an agent could
      # repoint (src/asks.rs's chosen_by_root).
      profiles = [
        "/run/current-system/sw/bin"
        "/etc/profiles/per-user/${config.home.username}/bin"
      ];
      # The agent fence's list of what it hides, which an ask's command is
      # kept from too, read from the harness's install at every ask so its
      # own update reaches it; where it isn't there, every ask is refused.
      hidden = "${config.jitsusama.pi-packages.harness.install}/current/data/fence-hidden.json";
      # What this machine hides of its own beside that list, held here in
      # the store, where no agent writes it, though any reads it: this
      # names the places, never what they hold.
      inherit (config.jitsusama.passwords) alsoHidden;
    }
  );
  # The launcher's vocabulary, which the daemon says its rows in.
  words = pkgs.writeText "words.json" (builtins.toJSON config.jitsusama.quickshell.launcher.words);
  # Whether secret asks are answered and drawn: once a release is listed,
  # and only while the place is on, since an off place's daemon never runs.
  # Read only outside the place's own settings, which Nix merges by reading
  # each, so one reading the place's off would wait on itself.
  answersAsks =
    config.jitsusama.passwords.releases != [ ]
    && !(config.jitsusama.quickshell.launcher.providers.passwords.off or false);
  # Whether a row this machine hides of its own is a path under home, by
  # the daemon's rule (src/asks/own.rs's under): parts between strokes,
  # none of them empty, `.` or `..`, a last stroke allowed, and no `~` or
  # `$` first, which nothing here reads as home.
  underHome =
    row:
    !lib.hasPrefix "~" row
    && !lib.hasPrefix "$" row
    && lib.all (
      part:
      !lib.elem part [
        ""
        "."
        ".."
      ]
    ) (lib.splitString "/" (lib.removeSuffix "/" row));
  misHidden = lib.filter (row: !underHome row) config.jitsusama.passwords.alsoHidden;
  # The caches every released command writes (src/asks.rs's caches and
  # TOOL_CACHES), where one could move a place from under its name, and
  # whether a row's name lies under one. A cache named whole lies under
  # none: it is read from the home. A row led into a cache by a link is
  # the daemon's to find, which walks what is there. The name is judged
  # whatever is there, so the build is the stricter of the two where a
  # cache is a link or isn't there, which the daemon binds nowhere and
  # hides a row under where it leads: the folder can come later, and
  # every ask would then be refused with no switch between (two
  # councils, 2026-12-13).
  writtenCaches = [
    ".cache"
    ".npm/_cacache"
    ".npm/_logs"
  ];
  underCache =
    row: lib.any (cache: lib.hasPrefix "${cache}/" (lib.removeSuffix "/" row)) writtenCaches;
  cacheHidden = lib.filter (
    row: underHome row && underCache row
  ) config.jitsusama.passwords.alsoHidden;
in
{
  imports = [
    quickshell
    ../pi-packages/home.nix
  ];

  options.jitsusama.passwords.releases = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    default = [ ];
    example = [ "op://Private/Release Test/password" ];
    description = ''
      The references a secret ask may have released, each matched whole,
      and read by the manager whose references start as it does. None, the
      default, turns asks off: the daemon watches no folder, and the
      launcher draws no ask. It holds references, never values.
    '';
  };

  options.jitsusama.passwords.alsoHidden = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    default = [ ];
    example = [
      ".local/state/some-tool/"
      ".config/some-tool/token"
    ];
    description = ''
      Paths from home an ask's command is kept from, beside those the agent
      fence's list names, for what only this machine holds and a list
      published for every machine can't name. A folder is made empty and
      anything else is read as empty, by what is there, and a row under
      another's folder adds nothing. One that is no path under home, as
      an absolute path, one with `..` or one opening `~/` isn't, fails
      the build, and refuses every ask where it reaches the daemon all
      the same. A row hides a place by its name, so it holds only where
      no released command can move the place from under it. One whose
      name lies under `~/.cache` or npm's caches, which every released
      command writes, fails the build too, by its name alone: where
      such a cache is a link or isn't there the daemon would hide the
      row where it leads, and the build refuses it all the same, since
      the folder can come later, so name the place by a path that
      doesn't pass through those caches, where it has one (a place
      outside home that only the linked cache leads to has none, and
      can't be kept hidden by a row); one led there by a link
      passes the build and refuses every ask made on this machine, as
      does one that can't be read; one in the tree an ask is made from
      or its repository's history, or a folder that holds that tree,
      refuses that ask. Each refusal names the row. An ask from another
      machine, whose command writes none of these, is refused for none
      of them, though where a row comes to for it is still read through
      this machine's caches where the row leads into one. One that
      names nothing there hides nothing, which the
      daemon's journal says as it starts and again as that changes. A
      row added is in force once the daemon next starts, its journal
      then naming the rows that name something. The rows are read by
      this daemon alone, and held against a released command alone: a
      session that itself writes a folder above a row, with no ask,
      can move the place and then ask from another tree, so a row
      under a folder sessions work in is not kept by this; whether an
      agent's own fence hides the same place is that fence's to say.
    '';
  };

  options.jitsusama.passwords.managers = lib.mkOption {
    type = lib.types.attrsOf (
      lib.types.submodule {
        options = {
          order = lib.mkOption {
            type = lib.types.int;
            description = "Where it's consulted, lowest first: its entries are listed in this order.";
          };
          command = lib.mkOption {
            type = lib.types.listOf lib.types.str;
            description = ''
              The program and its arguments the passwords daemon runs for it,
              speaking Passwords' line protocol: a JSON line in for each ask
              (`list`, `get`, `reveal`, `code`, `audit` or `let-in`, with its
              `id`), and a JSON line out answering it by that id, or saying
              how it stands (`state` and `reason`) unasked. It never gives a
              hidden detail's value but to `reveal`, and every password only
              to `audit`, asked by Joel alone.
            '';
          };
          program = lib.mkOption {
            type = lib.types.str;
            description = ''
              The desktop entry its program row in the launcher is made from,
              which holds what the manager gives it, such as Let the Launcher
              In while it can't read.
            '';
          };
          called = lib.mkOption {
            type = lib.types.str;
            description = "Its name as Joel reads it.";
          };
          windows = lib.mkOption {
            type = lib.types.listOf lib.types.str;
            default = [ ];
            description = ''
              The app ids its program's windows carry, so one that opens as
              it asks Joel something, such as to unlock, closes the launcher
              and takes the keys rather than coming up beneath it.
            '';
          };
          shows = lib.mkOption {
            type = lib.types.nullOr lib.types.str;
            default = null;
            description = ''
              The address that shows an entry in the manager's own program,
              with `{account}`, `{collection}` and `{id}` where the entry's
              own account, its collection's id and its id go, or none for a
              manager whose program can't be shown one.
            '';
          };
          references = lib.mkOption {
            type = lib.types.nullOr lib.types.str;
            default = null;
            example = "op://";
            description = ''
              What the references it releases to a secret ask start with, or
              none for a manager that releases nothing. It's asked `release`
              with the `reference` and `asked`, and answers its `value`.
            '';
          };
          fills = lib.mkOption {
            type = lib.types.nullOr lib.types.str;
            default = null;
            description = ''
              The desktop entry of the browser whose extension of the
              manager's own fills a sign-in, which an entry's Open the Website
              opens its web page in, or none for a manager with no such
              extension. The extension offers to fill it there itself, so no
              secret passes through the launcher or the daemon.
            '';
          };
        };
      }
    );
    default = { };
    description = ''
      The password managers, by name, each with its order, the program the
      daemon runs for it, its desktop entry and its name.
    '';
  };

  config = lib.mkIf (managers != [ ]) {
    # The experiment watches the same asks folder, and would answer what
    # this daemon serves, so the two never run together.
    assertions = [
      {
        assertion = config.jitsusama.passwords.releases == [ ] || !(options.jitsusama ? secret-asks);
        message = ''
          jitsusama.passwords.releases turns on the passwords daemon's own
          secret asks, so the secret-asks experiment, which watches the same
          folder, can't be imported beside it.
        '';
      }
      # The daemon refuses every ask while such a row stands, which would
      # first be seen at an ask after the switch that carried it.
      {
        assertion = misHidden == [ ];
        message = ''
          jitsusama.passwords.alsoHidden names what is no path under home:
          ${lib.concatMapStringsSep ", " builtins.toJSON misHidden}. A row is a path
          from home, as `.config/tool/` or `.config/tool/token`: no stroke first
          or doubled, no `.` or `..` part, no `~` or `$` first, and not empty.
        '';
      }
      # The daemon refuses every ask made on this machine while such a
      # row stands (src/asks/own.rs's places), which would as much first
      # be seen at an ask after the switch that carried it.
      {
        assertion = cacheHidden == [ ];
        message = ''
          jitsusama.passwords.alsoHidden names what lies under a cache every
          released command writes (~/.cache, ~/.npm/_cacache, ~/.npm/_logs):
          ${lib.concatMapStringsSep ", " builtins.toJSON cacheHidden}. A command
          could move such a place from under its name, so it can't be kept
          hidden there, and the daemon refuses every ask made on this machine
          wherever that cache is a folder. The build judges the name alone, a
          cache that is a link or isn't there yet included. Take the row out,
          or name the place by a path that doesn't pass through those caches
          where it has one; a place only a linked cache leads to has none.
        '';
      }
    ];

    home.packages = [
      passwords
      (pkgs.callPackage ./completion.nix { })
    ];

    # What the place works out apart from drawing it, and what For You's
    # to-do for the last check works out, beside it, and the copy it last
    # made, which the place and the margin's mark both read.
    xdg.configFile = {
      "quickshell/launcher/Passwords.js".source = ./Passwords.js;
      "quickshell/launcher/Managers.js".source = ./Managers.js;
      "quickshell/launcher/Checked.js".source = ./Checked.js;
      "quickshell/Clearing.qml".source = ./Clearing.qml;
    }
    # How long an ask's line was shown, which Asks reads beside it.
    // lib.optionalAttrs (config.jitsusama.passwords.releases != [ ]) {
      "quickshell/launcher/Shown.js".source = ../secret-asks/Shown.js;
    };

    # A password or a one-time code on the clipboard until it clears, in
    # the margin wearing the clipboard's mark, since the launcher goes as
    # it copies; after what Joel left on himself, before what's on air.
    jitsusama.quickshell.margin.pieces.clearing = {
      order = 66;
      source = ./Copied.qml;
      label = "clearing";
      tier = "when";
      mark = "clipboard";
    };

    # After Slack's program, before Search Slack, among the programs' own.
    jitsusama.quickshell.launcher.providers.passwords = {
      order = 48;
      source = ./Passwords.qml;
      # Off, reaching no daemon, until agents are fenced off Joel's runtime
      # folder and Wayland: any process of his can write to the daemon
      # through the shell's own pipes, and drive the launcher through its
      # IPC and a virtual keyboard, so a type or a read would need no act
      # of his (ISXEG8's R-type-password-spawned, 2026-11-25). The checks
      # that walk it turn it on, where no agent runs and no secret is real.
      # No copier is named either, so a Return never copies: Passwords'
      # own wl-copy (copier.nix), which offers a copy as sensitive and
      # holds it in memory alone, is named here when the place turns on.
      off = true;
      managers = map (manager: {
        inherit (manager)
          name
          program
          called
          windows
          ;
        shows = if manager.shows == null then "" else manager.shows;
        fills = if manager.fills == null then "" else manager.fills;
      }) managers;
      # Its daemon answers secret asks once one is listed, and serves them
      # on the place's own connection, which Asks draws them over; an off
      # place runs no daemon, so it needn't say the place is on.
      answersAsks = config.jitsusama.passwords.releases != [ ];
      # What types a password into the window the launcher opened over, as
      # an entry's Return does while copying is off: wtype, reading it on
      # its standard input, never its arguments; and kitten, which asks a
      # kitty what runs in its window, so nothing is typed into a terminal
      # running an agent (src/typing.rs).
      typist = lib.getExe pkgs.wtype;
      kitty = lib.getExe' pkgs.kitty "kitten";
      # The daemon the place runs as its own child, for the shell's life.
      daemon = [
        (lib.getExe passwords)
        "daemon"
        "${managersFile}"
        "${words}"
      ];
    };

    # Asks, inside Passwords, right after it, where any release is listed
    # and the place is on: each ask this daemon serves, drawn over the
    # place's own connection rather than a socket, and For You's thing to
    # do while one waits. Its enable, not its being, follows the place, so
    # reading the place's setting asks nothing of the providers' names.
    jitsusama.quickshell.launcher.providers.asks =
      lib.mkIf (config.jitsusama.passwords.releases != [ ])
        {
          enable = answersAsks;
          order = 49;
          source = ../secret-asks/Asks.qml;
          over = "passwords";
        };

    # A release listed while the place is off would wait on a daemon the
    # shell never runs, so the machine is told rather than left wondering.
    warnings = lib.optional (config.jitsusama.passwords.releases != [ ] && !answersAsks) ''
      jitsusama.passwords.releases lists releases, but the launcher's
      Passwords place is off, so no secret ask is answered or drawn until
      jitsusama.quickshell.launcher.providers.passwords.off is lib.mkForce false,
      since this module already sets it to true.
    '';
  };
}
