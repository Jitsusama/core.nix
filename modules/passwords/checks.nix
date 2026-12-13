# The checks of passwords, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  graphical,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  shellFolderLint,
  ...
}:
# Passwords serves the Linux desktop's shell, and builds only on Linux.
onLinux {
  # The passwords daemon's tests run as it builds, with stand-in password
  # managers in the shell, each asked over the daemon's own standard input
  # and output, as the shell asks it: a list holds every entry and no
  # secret, even one a manager gives with its secrets on; a held list or
  # get asks no manager anything; a secret goes only to the ask for it,
  # never to a watch, or to the clipboard marked sensitive, cleared when
  # its time is up, written once the copier says it's ready and answered
  # copied once it says it holds it, a refusal answered with its reason,
  # the copy held ending as the daemon ends, killed or not,
  # and copying is refused while no copier is named;
  # a password is typed on the typist's standard input alone, never its
  # arguments, into the window niri says has the keys once the launcher
  # has let go of them, and nothing is typed, nor any secret read, while
  # no typist is named, while the launcher keeps the keys, where another
  # window has them, into a window an agent is beneath, above or below,
  # or into a terminal running one or a multiplexer, or whose kitty can't
  # say what runs in it or doesn't hold its own address, each
  # type a journal line naming the entry and the window, never the secret;
  # a one-time code says its period, and its detail gives the code, never
  # its seed; a manager signed out is said so and
  # gives no secret; a watch hears entries arrive; an ask or kind it
  # doesn't know is refused; and an audit, asked by Joel alone and refused
  # otherwise or by a manager signed out, counts the entries sharing a
  # password and matches each hash's suffix against a stand-in Have I Been
  # Pwned's range, padding counting nothing, sending it five characters
  # alone and saying no secret in an answer or a log; what it found is kept
  # in the state folder for Joel alone, holding no secret nor any hash,
  # outlives the daemon, and holds since when trouble was found until a
  # check finds none, each told to a watch. A secret ask is drawn only for
  # a reference listed to release, none listed drawing none, and only
  # Joel's yes on its own key, for what was drawn and once it was shown
  # long enough, releases the value, into the asked command alone in a
  # stand-in bubblewrap, masked in what it prints. That command is kept
  # from the places a machine hides of its own (src/asks/own.rs), each
  # row walked an entry at a time, and an ask whose command could move
  # one from under its name, whose row holds its tree, or beside a row
  # that can't be read, is refused unseen with the row named. The stand-in
  # runs no namespace, so that the real one hides what is named is held
  # by no case here. The daemon can't be
  # read through /proc by the account's other processes, says nothing of
  # its own on the shell's pipe whether it ends well, fails or panics, and
  # ends as soon as whatever ran it closes its end. The command's tests
  # run too: no
  # command reaches an entry or a secret, each refused as asked wrongly
  # with nothing on stdout and nothing typed after it said back; each
  # mistyped one says what it needs; and a bare run and the help, which
  # fits 60 columns, say passwords are in the launcher. Its rows are said
  # in the account's own vocabulary, every
  # word of them its, as the shell says them.
  passwords-holds-no-secret = pkgs.callPackage ./package.nix {
    words =
      pkgs.writeText "words.json"
        (account graphical).xdg.configFile."quickshell/launcher/words.json".text;
  };
  # passwords keys lists what an SSH agent holds where 1Password's
  # listens, ~/.1password/agent.sock: a table under a head counting them,
  # a row a key, its type, size, fingerprint, comment and public half,
  # drawn whole into a pipe, and JSON naming passwords.keys/1, no row for
  # an agent holding nothing, and how to turn it on when none listens. Its
  # agent is a stand-in ssh-agent the tests start in a home of their own,
  # holding a key made for them, so 1Password's is never reached
  # (tests/keys.rs).
  passwords-lists-1passwords-ssh-keys = (pkgs.callPackage ./package.nix { }).overrideAttrs (old: {
    pname = "passwords-lists-1passwords-ssh-keys";
    doCheck = true;
    nativeCheckInputs = (old.nativeCheckInputs or [ ]) ++ [ pkgs.openssh ];
    cargoTestFlags = [
      "--test"
      "keys"
    ];
    checkFlags = [ "--ignored" ];
    installPhase = ''
      touch $out
    '';
  });
  # passwords completes in zsh, typed in a real line editor with the real
  # passwords and the completion home.nix installs, which is the terminal
  # kit's and asks passwords on each Tab: the commands its help lists,
  # their options and the words they spell out, a word cut short read on
  # the way, and none of the commands that reached an entry before the
  # daemon answered the launcher alone (tests/passwords-completion.zsh).
  passwords-completes-in-zsh =
    let
      passwords = pkgs.callPackage ./package.nix { };
    in
    pkgs.runCommandLocal "passwords-completes-in-zsh"
      {
        nativeBuildInputs = [
          passwords
          pkgs.bash
          pkgs.zsh
        ];
      }
      ''
        export HOME=$PWD
        zsh -f ${./tests/passwords-completion.zsh} \
          ${pkgs.callPackage ./completion.nix { }}/share/zsh/site-functions/_passwords
        touch $out
      '';
  # Passwords' copier, run as the daemon runs it on the account's niri
  # nested in the sandbox, keeps a secret it's given on its standard input
  # in its own memory, locked and unreadable through /proc: it pastes on
  # Joel's display, and nothing is made under TMPDIR, where any process of
  # the account's could read it, nor run from PATH. It says it's ready only
  # once it can't be read, and held only once Joel's display has the copy,
  # so one paste at once pastes it whole (case 10). One it can't read whole
  # is refused, never said held, and told to say held of a copy that isn't
  # sensitive, it ends saying so, never ready or held (case 14)
  # (tests/copier-keeps-a-secret-in-memory.py).
  passwords-copier-keeps-a-secret-in-memory-on-niri =
    let
      files = lib.filterAttrs (name: _: lib.hasPrefix "niri/" name) (account graphical).xdg.configFile;
      copier = pkgs.callPackage ./copier.nix { };
      inherit (pkgs) mesa;
    in
    pkgs.runCommandLocal "passwords-copier-keeps-a-secret-in-memory-on-niri"
      {
        nativeBuildInputs = [
          graphical.config.programs.niri.package
          pkgs.dbus
          pkgs.python3
          pkgs.sway-unwrapped
          pkgs.wl-clipboard
        ];
        __EGL_VENDOR_LIBRARY_FILENAMES = "${mesa}/share/glvnd/egl_vendor.d/50_mesa.json";
        LIBGL_DRIVERS_PATH = "${mesa}/lib/dri";
        GBM_BACKENDS_PATH = "${mesa}/lib/gbm";
        LIBGL_ALWAYS_SOFTWARE = 1;
      }
      ''
        export HOME=$PWD XDG_CONFIG_HOME=$PWD
        ${lib.concatLines (
          lib.mapAttrsToList (name: file: "install -D -m 644 ${file.source} ${lib.escapeShellArg name}") files
        )}
        ${lib.getExe pkgs.bash} ${../../tests/lib/nested-niri.sh} niri/config.kdl logs \
          python3 ${./tests/copier-keeps-a-secret-in-memory.py} \
          ${lib.getExe' copier "wl-copy"} ${lib.getExe pkgs.bash}
        touch $out
      '';
  # The copier check's reads of a copier are bounded, each answering within
  # its patience: a copier still running hasn't refused, one that ended is
  # said with its code and what it said, even with a child holding its
  # standard error open, one that never ends is killed with its group, its
  # child seen to die, a child it left outside the group, seen to have left
  # it, holding its pipes waited on no longer than the patience again, one
  # that moved out of its group killed by its pid, a reader that never reads
  # given up on without spinning, and a copier saying nothing says nothing.
  # No group is killed once its copier was waited for, as its pid may be
  # reused, so a copier that ended is seen to end unwaited, and refused or
  # cleaned up with what it left in its group killed, its child seen to die.
  # A line is read whole and exactly, as the daemon reads it: one
  # said in pieces is joined, two said at once are answered in turn,
  # 'ready ' is never 'ready', nor is 'ready' and a carriage return said
  # last, one with no end is cut off at a cap, never answered past it, the
  # next read reading on and never answering its rest as a word but the line
  # after it whole, and a half line is answered as said only once the copier
  # closed its standard output, the next read finishing one held open. What
  # was read past a line comes first in how the copier ended, and a refusal
  # keeps none of it. A copier with no pipe to read raises as the check's
  # own wiring fault, and a read or a case that raised fails by what it
  # raised and where, not as a hang, the cases after it still run. Its
  # copiers are bash scripts, so it needs no display
  # (tests/copier-check-reads-bounded-test.py).
  passwords-copier-check-reads-are-bounded =
    pkgs.runCommandLocal "passwords-copier-check-reads-are-bounded"
      { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        python3 ${./tests/copier-check-reads-bounded-test.py} ${lib.getExe pkgs.bash} \
          ${./tests/copier-keeps-a-secret-in-memory.py}
        touch $out
      '';
  # The passwords daemon a machine installs is built with no cargo feature:
  # none named for its build or its tests, and none on by default in its
  # Cargo.toml. Only passwords-holds-no-secret's build, handed words, lets
  # holding kitty's socket stand alone on a kernel before 6.5, and a
  # machine's daemon that did would type into a kitty it can't prove made
  # its own listener. It's read from the account's packages, and fails
  # too when it finds no passwords there, rather than proving nothing.
  a-machines-passwords-build-has-no-cargo-feature =
    let
      built =
        lib.filter (package: (package.pname or null) == "passwords")
          (account graphical).home.packages;
      cargo = builtins.fromTOML (builtins.readFile ./Cargo.toml);
      featureless = package: package.cargoBuildFeatures == [ ] && package.cargoCheckFeatures == [ ];
    in
    holds "a-machines-passwords-build-has-no-cargo-feature"
      "A machine's passwords daemon is built with a cargo feature, or none is installed to read."
      (lib.length built == 1 && lib.all featureless built && (cargo.features.default or [ ]) == [ ]);
  # clippy finds nothing in the passwords daemon, its tests included.
  passwords-passes-clippy = passesClippy "passwords-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
  # On a machine with 1Password, the launcher's Passwords provider runs the
  # daemon itself, with 1Password's manager, and nothing else can: there's
  # no unit and no socket for it, and no copier is named, so nothing is
  # copied until agents are fenced off the clipboard. The place stays off
  # meanwhile, its Return set to type through wtype and ask kitty's kitten
  # what a terminal runs once it's on, and the provider knows 1Password's
  # program.
  passwords-runs-each-password-manager =
    let
      home = account graphical;
      provider = home.jitsusama.quickshell.launcher.providers.passwords or { };
      daemon = lib.concatStringsSep " " (provider.daemon or [ ]);
    in
    holds "passwords-runs-each-password-manager"
      "The passwords daemon doesn't run 1Password's manager as it should."
      (
        lib.hasInfix "/bin/passwords daemon /nix/store/" daemon
        && !(home.systemd.user.services ? passwords)
        && !(home.systemd.user.sockets ? passwords)
        && !(provider ? copier)
        && (provider.off or false)
        && lib.hasSuffix "/bin/wtype" (provider.typist or "")
        && lib.hasSuffix "/bin/kitten" (provider.kitty or "")
        && home.jitsusama.passwords.managers ? "1password"
        && lib.any (lib.hasSuffix "/op") home.jitsusama.passwords.managers."1password".command
        && map (manager: manager.program) (provider.managers or [ ]) == [ "com.onepassword.OnePassword" ]
      );
  # A release listed while the Passwords place is off answers nothing:
  # the place runs no daemon, Asks isn't in the launcher to draw what it
  # would serve, and the machine is warned that releases need the place
  # on, rather than binding Asks to a place with no daemon. Once the place
  # is on, Asks is drawn over its daemon, with the clock its yes is timed
  # by beside it, and nothing warns: the half this wiring exists for, and
  # the one where the place's off is read as false.
  releases-wait-for-the-passwords-place =
    let
      releasing =
        place:
        account (bareNixos [
          self.nixosModules.graphical
          {
            home-manager.sharedModules = [
              { jitsusama.passwords.releases = [ "op://Private/Kiln/password" ]; }
              place
            ];
          }
        ]);
      off = releasing { };
      on = releasing {
        jitsusama.quickshell.launcher.providers.passwords.off = lib.mkForce false;
      };
      offProviders = off.jitsusama.quickshell.launcher.providers;
      onProviders = on.jitsusama.quickshell.launcher.providers;
    in
    holds "releases-wait-for-the-passwords-place"
      "A release draws Asks with the Passwords place off, warns of nothing, or isn't drawn over the place once it's on."
      (
        (offProviders.passwords.off or false)
        && !(offProviders.asks.enable or false)
        && lib.any (lib.hasInfix "jitsusama.passwords.releases") off.warnings
        && (onProviders.asks.enable or false)
        && (onProviders.asks.over or null) == "passwords"
        && (onProviders.passwords.answersAsks or false)
        && on.xdg.configFile ? "quickshell/launcher/Shown.js"
        && !lib.any (lib.hasInfix "jitsusama.passwords.releases") on.warnings
      );
  # The rows a machine hides of its own reach the daemon by one name, the
  # settings' key and the daemon's (src/main.rs's ManagersFile), and a key
  # the daemon doesn't find reads as no rows, the command running with
  # each place whole and nothing said. The daemon's tests hold its side of
  # the name with settings they write; this reads the settings an account
  # builds for the rows a machine set.
  the-passwords-settings-carry-a-machines-hidden-rows =
    let
      rows = [
        ".local/state/some-tool/"
        ".config/some-tool/token"
      ];
      home = account (bareNixos [
        self.nixosModules.graphical
        { home-manager.sharedModules = [ { jitsusama.passwords.alsoHidden = rows; } ]; }
      ]);
      settings = lib.elemAt home.jitsusama.quickshell.launcher.providers.passwords.daemon 2;
    in
    pkgs.runCommandLocal "the-passwords-settings-carry-a-machines-hidden-rows"
      {
        nativeBuildInputs = [ pkgs.jq ];
        inherit settings;
        wanted = builtins.toJSON rows;
      }
      ''
        if ! jq -e --argjson wanted "$wanted" '.alsoHidden == $wanted' "$settings" > /dev/null; then
          echo "FAIL the daemon's settings don't carry the machine's rows as alsoHidden:" >&2
          jq -c 'del(.managers)' "$settings" >&2
          exit 1
        fi
        touch $out
      '';
  # A row a machine hides of its own that the daemon refuses every ask
  # over was first seen at an ask after the switch that carried it
  # (HBZALA, 2026-12-13): one that is no path under home, and one whose
  # name lies under a cache every released command writes, where a
  # command could move it from under its name (src/asks/own.rs). The
  # build refuses each first, naming it under its own fault and naming no
  # row that is fine, a cache named whole among those. The rows are one
  # file's, which the daemon's own cases read too (tests/asks/walked.rs,
  # src/asks/own.rs), so the two are held to the same strings. A row led
  # into a cache by a link is the daemon's alone to find.
  a-hidden-row-that-refuses-every-ask-fails-the-build =
    let
      refusals =
        rows:
        map (check: check.message) (
          lib.filter (check: !check.assertion)
            (account (bareNixos [
              self.nixosModules.graphical
              { home-manager.sharedModules = [ { jitsusama.passwords.alsoHidden = rows; } ]; }
            ])).assertions
        );
      inherit (lib.importJSON ./tests/hidden-rows.json) fine wrong cached;
      said = refusals (fine ++ wrong ++ cached);
      # What the build said under one fault, found by words only it says.
      under = fault: lib.concatStrings (lib.filter (lib.hasInfix fault) said);
      noPath = under "names what is no path under home";
      inCache = under "names what lies under a cache";
      names = message: row: lib.hasInfix (builtins.toJSON row) message;
    in
    holds "a-hidden-row-that-refuses-every-ask-fails-the-build"
      "A hidden row the daemon refuses every ask over passed the build, or a fine one didn't."
      (
        !lib.any (lib.hasInfix "jitsusama.passwords.alsoHidden") (refusals fine)
        && lib.all (names noPath) wrong
        && lib.all (names inCache) cached
        && !lib.any (names (noPath + inCache)) fine
        && !lib.any (names noPath) cached
        && !lib.any (names inCache) wrong
      );
  # While the place is off, the shell's own config names no passwords
  # daemon, so an unfenced process that rewrites the off setting finds
  # nothing for the shell to run. It closes that one setting, not Joel's
  # session: such a process can still start the daemon itself, as it can
  # today, until the agent fence covers every session.
  the-passwords-place-off-gives-the-shell-no-daemon =
    let
      shellConfig = (account graphical).xdg.configFile."quickshell/Providers.qml".text;
    in
    holds "the-passwords-place-off-gives-the-shell-no-daemon"
      "The shell's config names the passwords daemon while the Passwords place is off."
      (!lib.hasInfix "/bin/passwords" shellConfig);
  # Nothing of the Passwords place, nor the daemon interface it asks its
  # daemon through, answers the shell's IPC, so no `qs ipc call` another
  # process makes reaches a secret or lets a manager in, now or once
  # something is added: only Joel's keys in the launcher do, typing a
  # password included, which the place refuses while a walk from outside
  # runs its act (Passwords.qml's typeSecret). Nor do Asks,
  # which draws this daemon's secret asks, how it says a line was shown,
  # or the ready rows it acts through, so no IPC says yes to an ask; the
  # launcher's own do and run, walked from outside, have the shell withhold
  # a yes and never send it (the-asks-say-how-long-each-was-shown-over-passwords).
  the-passwords-answer-no-ipc =
    let
      read = map builtins.readFile [
        ./Passwords.qml
        ./Copied.qml
        ./Clearing.qml
        ../quickshell/Daemon.qml
        ../quickshell/launcher/ReadyRows.qml
        ../secret-asks/Asks.qml
        ../secret-asks/Shown.js
      ];
    in
    holds "the-passwords-answer-no-ipc"
      "The Passwords place or its daemon's interface answers the shell's IPC."
      (!lib.any (text: lib.hasInfix "IpcHandler" text || lib.hasInfix "Ipc." text) read);
  # The passwords daemon listens nowhere: none of its sources binds a
  # socket of any kind, so only the shell that runs it, over the daemon's
  # own standard input and output, can ask it to copy, type or release a
  # secret, and no other process can reach it to.
  the-passwords-daemon-binds-no-socket =
    let
      read = map builtins.readFile [
        ./src/lib.rs
        ./src/main.rs
        ./src/asks.rs
        ./src/asks/apart.rs
        ./src/asks/emptied.rs
        ./src/asks/history.rs
        ./src/asks/npmrc.rs
        ./src/asks/own.rs
        ./src/asks/sweep.rs
        ./src/asks/words.rs
        ./src/audit.rs
        ./src/cli.rs
        ./src/cli/keys.rs
        ./src/rows.rs
        ./src/typing.rs
      ];
      binding = [
        "UnixListener"
        "UnixDatagram"
        "TcpListener"
        "UdpSocket"
        ".bind("
      ];
    in
    holds "the-passwords-daemon-binds-no-socket" "The passwords daemon binds a socket." (
      !lib.any (text: lib.any (bind: lib.hasInfix bind text) binding) read
    );
  # Each kind's mark, who's listed with nothing typed and in what order,
  # what a row says, an entry's acts and their order, opening it where its
  # manager fills only on a web page, its link in its manager's program, its drawer's eyebrow, and its facts saying every
  # figure and never a secret, its health and a weak strength warning,
  # its password reused and breached once every password is checked and
  # nothing before, those needing attention, the foot counting a copy
  # down and saying how a type stands are Passwords.js's, a manager's entries by vault and what its
  # drawer says it holds and what the place's one row opens while it's off
  # Managers.js's, and For You's one to-do for what
  # the last check found, whether it stands or is done, its side and its
  # weight, Checked.js's, run in Qt's own engine (tests/passwords.qml),
  # beside the launcher's own wording of how long ago (Ago.js) and of a
  # figure (Numbers.js).
  the-passwords-show-every-figure-but-the-secret =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "the-passwords-show-every-figure-but-the-secret" { } ''
      cp ${./tests/passwords.qml} passwords.qml
      cp ${./Passwords.js} Passwords.js
      cp ${./Managers.js} Managers.js
      cp ${./Checked.js} Checked.js
      cp ${../quickshell/launcher/Ago.js} Ago.js
      cp ${../quickshell/launcher/Numbers.js} Numbers.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml passwords.qml
      touch $out
    '';
}
