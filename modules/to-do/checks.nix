# The checks of the to-do daemon, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  shellFolderLint,
  workstation,
  ...
}:
# The daemon reads Linux's inotify, /proc and sysfs, and builds only there.
onLinux {
  # The daemon's tests run as it builds: each signal is read from its
  # words and a relative file is none; a to-do is keyed by its quest and
  # id and judged only where something here can see it, a signal only
  # where it names no other machine of the realm; a boot, a switch,
  # a switch to a commit or past it, a sign-in, a device and a file are
  # each heard, a boot or a switch only after the to-do was raised; a
  # failing check waits longer each time, to ten minutes; a check says its
  # exit and its last line, has the session's variables, and one that
  # hangs is stopped with all it started, and one in time leaves nothing it
  # started; the user manager's environment is read with its quoting; an
  # owner is open only where its sandbox is said to be none; a device name
  # of no letters matches none; the verdicts say every figure, read back what was done and
  # are the same text for the same verdicts; and run over a folder of
  # to-dos, a passing check is done and stays done though it fails after
  # and across a restart, a failing one waits, a hanging one holds up no
  # other, a file is done as it comes, a boot makes one ready, a to-do
  # gone takes its verdict, a check runs only for an owner outside every
  # sandbox, and a check finds what the session's PATH holds; an ask names
  # its kinds and leaves out another daemon's keys; each to-do is in the
  # list For You puts it in, by its verdict, its owner's word and Joel's,
  # put off only while it says what it said; each look is held whole and
  # counted by its state, read only from the file named for its id; the
  # journal is told once of each look that waited and waits no more,
  # with why in the daemon's own words and its id quoted, one past its
  # time by the clock with its file unchanged, one gone for a cause not
  # known, and none that was done with as it was first read; and
  # over its socket a watch is told each to-do,
  # look and word of Joel's as it changes, and a to-do gone as it goes;
  # each to-do is worded for For You from the launcher's words, its note's
  # parts, its drawer's facts in order and its acts asking the daemon; and
  # Joel's word, asked as an act, is kept beside what he said before, and
  # a file that can't be read is left as it is; his put-off is taken
  # back by an act of its own, the folder's leaving his file with all
  # else in it kept and a far one's the daemon's keeping by its own row
  # alone, what stood under it his word again, refused with why where
  # none stands and kept where its to-do is not told, the record of a
  # to-do it stands on giving that ask whole, and the journal told one
  # line of each taking and each refusal; and its verdicts are kept
  # in a folder of its own as well as beside the to-dos, what was done
  # read at a start from that folder alone, a done from before its to-do
  # was raised judged again, and nothing written through a folder that
  # is a link, which is kept again once it is a folder; each of the two
  # files written once for what was found, each one's failure said, and
  # nothing the daemon writes, in its own folder or beside the to-dos,
  # waking it to write, by whatever name either folder is reached and
  # whatever else it is heard for, while every other file there is
  # heard; and a folder moved aside and made again watched afresh; and
  # each thing a receptor keeps is a record worded from its file alone,
  # never its author, the newest first, one thirty days old or ahead of
  # the clock left out, a file unsound, a link or too large keeping what
  # was last read and said as failing, and over its socket a watch is
  # told a change as its file lands and gone once unnamed, with the
  # receptors' folder heard though made later or made again; and a
  # change the reviews receptor keeps is told apart from GitHub's of its
  # name, never with an author, with where it opens only where the
  # daemon was told a place, which it takes only as https and a host's
  # name, in a word of its own, read as mycelium writes its file and
  # never with a place of the file's own; and a repository's owner and
  # name are held as the node holds each; and following a stand-in node,
  # a to-do a session on another machine says in its presence is told
  # beside the folder's, laid and worded as one, only of the quest its
  # session has loaded and among its first sixteen, the journal told
  # once of a session saying more, a boot, a switch or a sign-in it
  # waits on judged as this machine gives it where it names this
  # machine, by the name the node's watch of machines gives the one
  # here, and a file, a device or a switch to a commit never looked
  # for here, its owner said with its machine, what is found
  # of one and Joel's word on one in no file, neither standing for the
  # folder's to-do that takes its key nor the file's word for one, his
  # word told only of the to-do of the session it was given on and of
  # that saying of it, an act on one that changed hands or says
  # something else by now refused, one whose session goes by no address
  # offered its put-off alone, each marked as said elsewhere, his done
  # on one handed to its session through the node by its address and
  # sent again by itself once refused, told no longer once a minute
  # unsent with its record saying it is owed, its check
  # worded as its session's with no command read whatever the item
  # says, a key the folder says left the folder's, one said twice heard
  # from the session that still runs, each kept in a file of this
  # account's alone while no session is heard saying it, its owner told
  # as ended, as unheard, or as it was where its session is heard in no
  # state to say it, gone only once its own session, running with its
  # hypha loaded, has twice said its to-dos without it, or said them
  # without it once and then ended, parked or was heard no more, its
  # first saying after a start counting for nothing, and judged by what
  # its session names as held wherever its presence names that, kept
  # whatever its session names or says once carried to another machine
  # until it says or names it there, told
  # still by a daemon started where its session is gone, his done on
  # it kept beside it and told from the first by a daemon started
  # after, resting only for a session that has ended and handed to one
  # that says that saying as its own, nothing read back from that file
  # naming a check or a file to look for, no more than 256 kept that no
  # session says, and the journal told of each that is listed, kept,
  # said again and gone by its id, its hypha's and its address alone;
  # and each to-do's record saying why it rose to wait on him while it
  # does, a rising a surface says it noticed spent, both kept through a
  # start in a file of the daemon's, and the journal told of each to-do
  # of the folder's as it is listed and as it leaves.
  to-do-clears-each-to-do-by-itself = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in the to-do daemon, its tests included.
  to-do-passes-clippy = passesClippy "to-do-passes-clippy" (pkgs.callPackage ./package.nix { });
  # The daemon runs in each account with its own git, journalctl and
  # systemctl named, its checks on the user manager's environment as it is
  # when each runs, its socket systemd's and the looks, Joel's word and
  # what the receptors keep read beside it, its verdicts kept in a folder
  # of its own, why each to-do rose kept in a file beside its clone, and
  # a switch restarts it; and it's told where the reviews
  # receptor's changes open only where the account says a place, which
  # the account may say only as the daemon takes one, https and a host's
  # name, since a place the daemon refused would stop it whole; and it
  # follows a mycelium node only in an account of a machine in a realm,
  # that realm's, at the very socket the agents daemon of that account
  # follows it at, and none in an account with no mycelium or with
  # mycelium and no realm.
  to-do-runs-in-each-account =
    let
      home = account (bareNixos [ { home-manager.sharedModules = [ self.homeModules.to-do ]; } ]);
      # What the daemon is started with in an account saying `place`.
      startedAt =
        place:
        let
          placed = account (bareNixos [
            {
              home-manager.sharedModules = [
                self.homeModules.to-do
                { jitsusama.to-do.reviewsAt = place; }
              ];
            }
          ]);
        in
        lib.concatStringsSep " " (lib.toList placed.systemd.user.services.to-do.Service.ExecStart);
      startedPlaced = startedAt "https://changes.example";
      # An account of a machine in a realm, graphical so that it holds the
      # agents daemon, whose socket for the node this one's is held to.
      inRealm = account (bareNixos [
        self.nixosModules.workstation
        self.nixosModules.graphical
        { home-manager.users.someone.jitsusama.mycelium.realm = "harbour"; }
      ]);
      # The node the unit `name` of the account `of` is started to follow,
      # the word after its --node, or null where it passes none. Of this
      # pair the agents daemon's check types the socket out, and this
      # one's is held equal to that unit's rather than typed again.
      nodeOf =
        of: name:
        let
          words = lib.splitString " " (
            lib.concatStringsSep " " (lib.toList of.systemd.user.services.${name}.Service.ExecStart)
          );
          at = lib.lists.findFirstIndex (word: word == "--node") null words;
          next = if at == null then null else at + 1;
        in
        if next == null || next >= builtins.length words then null else builtins.elemAt words next;
      # Whether the account may not say `place`, as the daemon wouldn't
      # take it (tests/caught.rs).
      refused = place: !(builtins.tryEval (startedAt place)).success;
      service = home.systemd.user.services.to-do;
      socket = home.systemd.user.sockets.to-do;
      # Home Manager keeps a unit's ExecStart as a list of its lines, and
      # gives every unit an Environment, empty unless something sets it.
      started = lib.concatStringsSep " " (lib.toList service.Service.ExecStart);
    in
    holds "to-do-runs-in-each-account"
      "The to-do daemon lacks a tool, its socket, a folder, a file, its node or where reviews open."
      (
        lib.hasInfix "--git /nix/store/" started
        && lib.hasInfix "--journalctl /nix/store/" started
        && lib.hasInfix "--systemctl /nix/store/" started
        && lib.hasInfix "--socket %t/daemons/to-do.sock" started
        && lib.hasInfix "/pi/agentic-harness.pi/looks" started
        && lib.hasInfix "/mission/settled.json" started
        && lib.hasInfix "--rose " started
        && lib.hasInfix "/to-do/rose.json" started
        && lib.hasInfix "--caught " started
        && lib.hasInfix "/mycelium/receptors" started
        && !lib.hasInfix "--reviews-at" started
        && lib.hasInfix "--reviews-at https://changes.example" startedPlaced
        && lib.all refused [
          "http://changes.example"
          "https://changes.example/pull"
          "https://changes.example:8443"
          "https://Changes.example"
        ]
        && nodeOf home "to-do" == null
        && nodeOf (account workstation) "to-do" == null
        && nodeOf inRealm "to-do" != null
        && nodeOf inRealm "agents" == nodeOf inRealm "to-do"
        && lib.hasInfix "--own " started
        && lib.hasInfix "/mission/verdicts " started
        && socket.Socket.ListenStream == "%t/daemons/to-do.sock"
        && service.Unit.Requires == [ "to-do.socket" ]
        && service.Service.Environment == [ ]
        && service.Unit.X-SwitchMethod == "restart"
      );

  # What the launcher's rows of what the receptors caught work out of the
  # daemon's caught records, Caught.js's, run in Qt's own engine
  # (tests/caught-rows.qml): each change once however it's spelt, the
  # longest waiting first, a call and anything the receptors couldn't name
  # left out, the page Return opens and what a row says; and a review
  # asked on the host the reviews receptor reads a row of its own, opened
  # at the place its record says and left out where that says none, as
  # is a record in another source's word or of a source not known.
  what-the-receptors-caught-shows-each-change-once =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "what-the-receptors-caught-shows-each-change-once" { } ''
      cp ${./tests/caught-rows.qml} caught-rows.qml
      cp ${./Caught.js} Caught.js
      cp ${../../tests/lib/Expect.js} Expect.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml caught-rows.qml
      touch $out
    '';
}
