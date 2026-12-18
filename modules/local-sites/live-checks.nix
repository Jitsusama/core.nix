# The checks that read a live page in headless Chromium through the server,
# beside a stand-in for its daemon, and the one holding the budget each of
# them keeps a page to, which local-sites' checks.nix gathers beside its
# own. They're apart since each changes with its page's tests and
# tests/live_page.py rather than with the server or the kit, and the site
# itself is proved by its -site-holds check there. Chromium builds only on
# Linux.
{
  # An account on a machine in a realm, which checks.nix evaluates once
  # and hands here, since each call of bareNixos evaluates a whole system.
  inRealm,
  lib,
  onLinux,
  pkgs,
  # site.nix, as checks.nix imports it.
  sites,
  # The theme's own web kit, as a machine writes it.
  webKit,
  ...
}:
let
  # The Python the checks that drive a page in headless Chromium run in.
  python = pkgs.python3.withPackages (python: [
    python.playwright
    python.pytest
  ]);

  # What every live site shares, as a machine mounts it at /local-sites/:
  # the kit and the theme's own web kit, which each page reads.
  shared = sites.shared webKit;

  # A check that runs `test`, a page's live test, with what every one of
  # them reads: the server, the shared kit, the strip, the web-design
  # skill's checks, the browsers mycelium-map-check carries and live_page.
  # A font is at hand too, as on a person's machine: with none at all a
  # tab with scripts off loses every face the kit names, lays a title with
  # no height and dies balancing it, which no page a person opens does.
  # `env` adds what the page's own test reads, and may name other browsers.
  # Each is built here once, so a fix to how a live test runs reaches all.
  readsLive =
    name: env: test:
    runsLive name env "" test;

  # readsLive, with `flags` more said to pytest.
  runsLive =
    name: env: flags: test:
    pkgs.runCommandLocal name
      {
        env = {
          LOCAL_SITES = lib.getExe' (pkgs.callPackage ./package.nix { }) "local-sites";
          LOCAL_SITES_SHARED = "${shared}";
          STRIP = "${./home/strip.css}";
          WEB_SKILL = "${../theme/web/skill}";
          PLAYWRIGHT_BROWSERS_PATH = "${pkgs.callPackage ./headless-browsers.nix { }}";
          PYTHONPATH = "${./tests}";
          PYTHONDONTWRITEBYTECODE = "1";
          FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = [ pkgs.dejavu_fonts ]; };
        }
        // env;
      }
      ''
        HOME=$TMPDIR ${python}/bin/python -m pytest -p no:cacheprovider -p live_page \
          ${flags} --import-mode=importlib --basetemp="$TMPDIR/pytest" ${test}
        touch $out
      '';

  # readsLive for a test that runs long, which holds every road that builds
  # it: built as `count` parts side by side, each running every `count`th
  # case (tests/live_parts.py) and leaving the ids of those it ran. The
  # check passes only where the ids the parts ran are, one for one, those
  # the whole test holds (tests/parts-run-each-case-once.sh), so a part
  # adds no case and none is left out.
  readsLiveInParts =
    count: name: env: test:
    let
      told = "-p live_parts --kept \"$out\"";
      part =
        place:
        runsLive "${name}-part-${toString (place + 1)}-of-${toString count}" env
          "${told} --part ${toString place}/${toString count}"
          test;
      parts = lib.genList part count;
      whole = runsLive "${name}-cases" env "${told} --collect-only -q" test;
    in
    pkgs.runCommandLocal name { } ''
      ${lib.getExe pkgs.bash} ${./tests/parts-run-each-case-once.sh} ${name} ${whole} \
        ${lib.concatStringsSep " " parts}
      touch $out
    '';

  # The browsers pkgs carries, which the system, home and Code pages' live
  # tests have always launched rather than the map's.
  pkgsBrowsers = "${pkgs.playwright-driver.browsers}";
in
onLinux {
  # What every live page's budget says, as a run of pytest shows it, on a
  # tab standing in for Chromium's (tests/live-page-test.py): a first visit
  # within its budget passes, one past it names each measure past it, one
  # asking a file twice is refused naming it, and the run's summary says
  # what each cost, in bytes beside its kilobytes, under the test it came
  # from. It loads live_page as each page's test does, so it builds beside
  # theirs.
  live-page-says-its-budget =
    pkgs.runCommandLocal "live-page-says-its-budget"
      {
        env = {
          PYTHONPATH = "${./tests}";
          PYTHONDONTWRITEBYTECODE = "1";
        };
      }
      ''
        HOME=$TMPDIR ${python}/bin/python -m pytest -p no:cacheprovider -p pytester \
          --import-mode=importlib --basetemp="$TMPDIR/pytest" ${./tests}/live-page-test.py
        touch $out
      '';
  # How a live page is held to what it shows at rest
  # (tests/live-page-rests-test.py), on what the skill's rest.js would
  # answer and with no browser: a page not listed keeps every rule, a
  # listed one shows exactly its entry at each width, so a new fault fails
  # and a mended rule comes off, a rule broken only at times may show and
  # isn't owed, and a page opened with nothing feeding it owes none.
  live-page-holds-what-rests =
    pkgs.runCommandLocal "live-page-holds-what-rests"
      {
        env = {
          PYTHONPATH = "${./tests}";
          PYTHONDONTWRITEBYTECODE = "1";
        };
      }
      ''
        HOME=$TMPDIR ${python}/bin/python -m pytest -p no:cacheprovider \
          --import-mode=importlib --basetemp="$TMPDIR/pytest" ${./tests}/live-page-rests-test.py
        touch $out
      '';
  # The system page, built on the theme's own web kit as a machine builds
  # it, read in headless Chromium through the server beside a stand-in
  # system daemon (modules/system/site/tests/reads-live-test.py): live with
  # every part drawn and the whole counted, a part turning and a machine
  # going, broken while the daemon is away and live once it's back, stale
  # once the server goes, the web-design skill's page checks passing at two
  # widths in both looks, and nothing logged. Beside it, the page's list of
  # keys held to the card the kit draws for every page
  # (keys-live-test.py), so one page's list measured is every page's: low
  # in the window and cloudy over the page, which is neither dimmed nor
  # laid out again, a small share of the window at each size it is read
  # in, focus left where it was and nothing ringed however it is shown, a
  # key and its meaning on one line, its groups side by side or stacked as
  # their words fit, the look its last line, its rows scrolling inside it
  # in a short window, each ink read on its ground, and what it does for a
  # reader who asks for less or reads by ear. And the same list in use
  # (keys-in-use-live-test.py): a key of the page's putting it away and
  # acting, a held "?" showing it once, Escape putting it away and doing
  # nothing else, a press beside it, and Tab reaching the look. Chromium
  # builds only on Linux.
  system-site-reads-live =
    let
      page = sites.localSite {
        name = "system";
        src = ../system/site;
        inherit webKit;
        tint = "person";
      };
      tests = ../system/site/tests;
    in
    readsLive "system-site-reads-live" {
      SYSTEM_SITE = "${page}";
      SYSTEM_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.system.kinds;
      PLAYWRIGHT_BROWSERS_PATH = pkgsBrowsers;
    } "${tests}/reads-live-test.py ${tests}/keys-live-test.py ${tests}/keys-in-use-live-test.py";
  # The home, built by its own builder from three recorded sites and served
  # with the kit, read in headless Chromium (tests/home-answers-its-keys-test.py):
  # j, k and the arrows step its cursor and hold at the ends, g twice but not
  # once and G reach the first and the last, Return opens the site under the
  # cursor, ? and F1 show its keys and Escape hides them, its head shows
  # one "?" and no key or switch, a key pressed with the list up puts it
  # away and steps, a press of the "?" shows the list and puts it away, the
  # list takes no focus as it comes, a document placed with a list written
  # by hand is shown the kit's card in its place, Tab reaches the look,
  # where an arrow chooses one and leaves the cursor, the look holds to the
  # next visit, its mark takes each look's tint, a
  # document under a hero answers a tap on its keys, and the web-design
  # skill's page checks pass at two widths in both looks with nothing logged,
  # measuring nothing while a face is still on its way, and with scripts
  # off the home still stands, its title in a face the kit brought.
  # Chromium builds only on Linux.
  home-answers-its-keys = readsLive "home-answers-its-keys" {
    WEB_KIT = "${webKit}";
    HOME_SOURCES = "${import ./home-source.nix}";
    PLAYWRIGHT_BROWSERS_PATH = pkgsBrowsers;
  } "${./tests}/home-answers-its-keys-test.py";
  # The map, built on the theme's own web kit as a machine builds it, read in
  # headless Chromium through the server beside a stand-in node
  # (modules/mycelium/site/tests/map-reads-live-test.py): reaching until the
  # node says who talks with whom, then the whole web at once, a mark for
  # each cell and a line for each pair, making and feeding, which the test
  # reads off the canvas's own pixels; no name over another or over a line
  # on a realm the size of a day; every mark kept where it is through a
  # reading, a tie heard again, a cell that comes or goes, a window resized
  # and a reload; the keys and the pointer, each doing what the list of keys
  # says, the arrows landing only on marks in sight; a cell opened where it
  # lies with what it is for, cut by the page at two lines, a row for each
  # plan it keeps, its steps a strip of bars, its rows, its facts and its
  # ways out, the ground cleared under its outline, which on a phone never
  # covers its own cell; the same cells as an outline, walked by the kit's walk as
  # Code's is, the balance and what was spent today its last two rows; the
  # addresses other pages link landing where they say; the foot naming a
  # machine or a builder in trouble and a realm out of balance only while it
  # is so, never losing the end of what it says at a desk, and kept inside
  # its room there and on a phone; broken while the node is away with the
  # web kept and live once it's back, stale once the server goes, a node too
  # old to tell its ties said so once in plain words; a record's words drawn
  # as words; a
  # day's keys drawn inside what a key may take and a thousand cells laid
  # out in slices within their bound, each cost said past pytest's capture;
  # a glide that ends where the cell is set, and none where less motion is
  # asked for; the web-design skill's page checks and the map's walk
  # (map.js) passing at two widths in both looks, at rest, with a cell open
  # and as an outline; the page opened as mycelium-map-check opens it
  # reaching every cell; its budget kept; and nothing logged but what a test
  # causes. It runs no accessibility audit beyond those probes, since the
  # harness carries none. Chromium builds only on Linux.
  # Beside it, the same page held to a fleet's size and shape
  # (fleet-reads-live-test.py), on the made-up fleet fleet.ts tells, which
  # Node says once here so its cases and the browser's read one fleet: 131
  # cells named in a long line, fifty machines named in 37 characters, 370
  # pairs with a dense middle. The map's own test holds its names and
  # going closer on that fleet; this one
  # a row opened low in the window scrolled into it whole, and an opened
  # cell in the order of the eye, its name whole at one size on the map and
  # in the list, what it asks and its ways out before what is said aside,
  # the ways wrapped as whole ways with none alone, a plan's bars and count
  # whole, each name said aside cut at a word's end and pressed where a
  # press lands, a target tall under a finger, the folder under its place
  # cut at its start, each fact whole and the dot between two said to a
  # screen reader, its outline with no part through another, nothing past
  # its side, clear of the foot and of every name, and the foot's line
  # never ending on a dot.
  # And the outline read as the map is, on that fleet
  # (list-reads-live-test.py), at those windows, his own 1260 px and a
  # phone's: every mark, first letter and age on one line, to a pixel, on
  # a measure of 46 rem from the title's edge; a cell that needs him one
  # entry read down, its name whole, what it asks under it, smaller,
  # lighter and in no colour, its mark's ring wearing that; no name cut
  # while it could wrap and none inside a word; one face for names and
  # sentences, the mono for figures and a machine's name; a group's name
  # in sentence case and a mark for each of its cells, the rest counted;
  # a mark named only while the pointer or the keys are on it, a press or
  # Return on it opening its cell under its group's line, Tab reaching the
  # marks from that line; a machine's name short, cut at its start; a
  # wider rhythm between the three things the list holds; and no chevron,
  # box or band.
  # And on that fleet gone quiet, as a real one stands most hours
  # (names-rest-live-test.py): a name starting by no mark but its own and a
  # line's room from every other, one mark in four named two steps closer;
  # and on the fleet as told, a step by key one glide, plus with a cell open
  # saying why it moved nothing, two names said aside read as a list, a
  # plan's title, what a cell is for and a row's name and ask cut at a
  # word's end, a phone's rows of an opened group among them, and a
  # phone's place broken only between its two parts.
  # And the view's steps (view-steps-live-test.py): no name going as he
  # comes closer by key, the names he left shown as a cell is stepped out
  # of, every cell that needs him said in words, the scale of the view's
  # steps at the map's edge and the foot's words for it, the foot's line
  # quiet whole, the list of keys clear of it, a window resized in a glide,
  # and a reading that lands in a step made by hand.
  # And what he holds of the map and what its balance draws
  # (lets-go-live-test.py): no cell held until a key or a press takes one,
  # Escape and a press on open ground letting it go, a mark named only
  # while the pointer is on it, m hiding every name and keeping the choice,
  # the balance opened to a figure at three sizes in both looks, and a
  # receptor's faint line to each cell that listens to it. And a
  # receptor's words (listens-live-test.py): who listens under its name,
  # and said aside once it is opened.
  # And a cell out of reach (out-of-reach-live-test.py), on node.json's
  # realm told that one of its machines no longer answers: its mark drawn
  # unlike every other mark's, in the pixels the browser drew, at a desk
  # and at a phone's smallest in both looks, its ring cut in two in the
  # soft ink while its machine's row wears the alert's, its place and its
  # tie kept, out of reach said under its name, to a screen reader and,
  # with since when, once it is opened, and the outline listing it in a
  # group of its own with every cell counted once.
  # And the map opened on one network (one-network-live-test.py), at the
  # address the launcher opens, on that fleet and on node.json's realm,
  # each telling its networks: every cell of the network inside the
  # window, clear of the head and the foot, at a desk and on a phone,
  # every other mark drawn at under half the strength of its own and a
  # tie off it painted at under half, the keys on its lead or on no cell,
  # the foot saying which network with no control added, Escape, a press
  # on open ground and minus letting go a layer a press, a name no
  # network bears said so over the whole map, the address followed as it
  # changes, a reading keeping the network, and the outline keeping it,
  # its cells leading each list and the rest standing back.
  # And the map's acts (acts-live-test.py), through a server that answers
  # the acting name: the map opened under a plain name gone there once
  # with its cell, none drawn or asked in a browser not proven, a key
  # pausing the open cell as a steer from him, a stop and a close each
  # asked at its second press, a press with the pointer, a line typed to
  # a cell at work said as a talk from him through the launcher's daemon
  # and shown back as that daemon tells it, Escape on that line saying
  # nothing, the node's refusal in its own words, a pick of a choice the
  # open cell offers asked of the launcher's daemon at a digit's second
  # press, and no act drawn or asked where none may be.
  # And his looks (looks-live-test.py), beside a stand-in to-do daemon:
  # the foot counting one that waits and leading to its cell, the cell
  # opening to it as words that lead nowhere, and it gone once opened.
  # And a question waiting between two cells (waits-live-test.py): one
  # ring painted for it and none for a hold, a screen reader told whom
  # the cell owes and that the asker waits, the opened cell saying aside
  # whom it owes and how long ago it was asked, what the question says
  # kept off the page, and the ring gone once the node lets it go.
  # And work a cell landed today (landed-live-test.py): the newest
  # landings asked, cut to when and by whom, one cap for a landing today
  # and none for an older one, a screen reader told how many, the opened
  # cell saying when the last landed, what and where kept off the page,
  # and the cap gone once the node lets the landing go.
  # And a cell just made (buds-live-test.py): one bud with its round tip
  # for a cell begun a minute ago and none for one begun long ago, a
  # screen reader told it was just made, and the opened cell saying when.
  # And a cell overloaded (strains-live-test.py): chevrons painted on the
  # ties into it once five cells sent it fifteen each this hour, a screen
  # reader and the opened cell told by how much, and none once it quietens.
  # And the day played back (day-plays-live-test.py), the page's clock
  # held just past noon: the node's `talked` read asked once, as the day
  # is first played, cut to the fields node-kinds.nix names; a bracket
  # going ten minutes and a brace an hour; the cells that were there
  # drawn, one ended since among them, with the pairs that had talked, a
  # ring, a bud and a cap as they stood; the moment said in the title
  # and the foot; no mark moved as the day plays or once it is now
  # again; the scale of the day one slider a drag and its keys move,
  # gone while a cell is open and in the outline; a cell opened at now
  # alone; a node that tells no day's talk said so; the outline listing
  # the moment shown, the cells that were there and nothing of now
  # alone, the brackets playing the day in it and Escape, minus and the
  # key to who needs him coming back to now; and a phone's scale lying
  # across its window over the foot, a finger's target tall in a band
  # no mark stands in, a press along it going to the moment under it.
  # The node's feed is the one home.nix declares for a machine in a realm, so
  # the server under test passes the page exactly what a machine's does, and
  # dropping a field of a forage the map draws (its cell, purpose, documents
  # or lineage), or of a network it is opened on (its name, title, cells or
  # lead), fails here.
  mycelium-site-reads-live =
    let
      map = sites.localSite {
        name = "mycelium";
        src = ../mycelium/site;
        inherit webKit;
        tint = "program";
      };
      tests = ../mycelium/site/tests;
      # The made-up fleet as the node would tell it, said by the same
      # TypeScript the site's own tests read it from.
      fleet = pkgs.runCommandLocal "mycelium-fleet.json" { } ''
        ${lib.getExe pkgs.nodejs} ${tests}/tell-fleet.ts > $out
      '';
    in
    # It launches the browsers mycelium-map-check carries, readsLive's own,
    # so the map's tests launch what a machine runs it with. In five parts,
    # since whole it ran a quarter of an hour and held every page's road.
    readsLiveInParts 5 "mycelium-site-reads-live"
      {
        MYCELIUM_SITE = "${map}";
        NODE_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.node.kinds;
        NODE_ACTS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.node.acts;
        TO_DO_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.to-do.kinds;
        AGENTS_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.agents.kinds;
        FLEET = "${fleet}";
        # What stands the page up, map_live.py, is beside the test, which
        # imports it by name and takes its fixtures from it as a plugin,
        # loaded after live_page, which it imports.
        PYTHONPATH = "${./tests}:${tests}";
        PYTEST_ADDOPTS = "-p live_page -p map_live";
      }
      "${tests}/map-reads-live-test.py ${tests}/fleet-reads-live-test.py ${tests}/list-reads-live-test.py ${tests}/names-rest-live-test.py ${tests}/view-steps-live-test.py ${tests}/lets-go-live-test.py ${tests}/listens-live-test.py ${tests}/out-of-reach-live-test.py ${tests}/one-network-live-test.py ${tests}/acts-live-test.py ${tests}/looks-live-test.py ${tests}/waits-live-test.py ${tests}/landed-live-test.py ${tests}/buds-live-test.py ${tests}/strains-live-test.py ${tests}/day-plays-live-test.py";
  # The disk's page, built on the theme's own web kit as a machine builds it,
  # read in headless Chromium through the server beside a stand-in
  # disk-account daemon (modules/disk-guard/site/tests/disk-reads-live-test.py):
  # live as one outline, the hold first, each class past its line, those
  # inside theirs behind one fold and the drive last, each of the
  # drawing's six states at three widths with its marks on one line and
  # its figures on one edge, the keys, the pointer and less motion as
  # Code has them, the disk's use moving as the daemon reads it and a
  # class as it's counted while the reader's row stays open under the
  # cursor, what has gone since the count said with the cargo kept under
  # the water, its moments said again as the clock moves with nothing
  # told, the crates named again for the room a narrowed window leaves,
  # no disk drawn once its record goes, broken while the daemon is away
  # with the account kept and live once it's back, stale once the server
  # goes, a daemon never reached said unheard with no disk drawn, as its
  # socket not being there where it isn't and as not
  # answering, with why and no path, where its socket refuses, a record
  # it can't read said so, the disk shown named wherever it might be
  # taken for another, a line of the feed the page couldn't take said
  # until the records come whole again, a path or a folder's name an
  # older daemon tells drawn nowhere, a record's words drawn as words
  # with each mount isolated, a second disk as a place to go, one told
  # later moving nothing with the disks' row between the head and the
  # outline, nine on that one line, which scrolls within itself and
  # brings in the place of the disk shown, the hull's rail clear of
  # words however full the disk, every address naming what it named
  # before the page was redrawn, a disk asked for and unread said as
  # that, one no longer told said so, within its budget, and the
  # web-design skill's page checks passing, fed, unfed and with a disk unread,
  # at two widths in both looks with nothing logged. The feed is the one
  # disk.nix declares,
  # so the server under test passes the page what a machine's does: each
  # field the feed declares and none it holds back (disk-fields.nix), of a
  # day that tells them all, which the test hears on the wire. That those
  # two lists are the fields at the top of the daemon's record and the
  # page's needs no browser, and is checks.nix's to hold. What is inside
  # a declared field is passed as told: only the daemon keeps a name out
  # of one, and the test holds the page to drawing none it is told.
  # Chromium builds only on Linux.
  disk-site-reads-live =
    let
      page = sites.localSite {
        name = "disk";
        src = ../disk-guard/site;
        inherit webKit;
        tint = "voice";
        # The page's own tests read the feed's fields as it builds.
        env.DISK_KINDS = kinds;
      };
      kinds = builtins.toJSON inRealm.jitsusama.local-sites.feeds.disk.kinds;
      # The unit an account's systemd holds the daemon's socket by, as the
      # daemon's module declares it: the one listening where this account's
      # feed asks, which is a path under the runtime folder, systemd's %t.
      # The page names it where the socket isn't there, so the test is
      # handed the module's name for it and never a copy of the page's words.
      asked = "%t/${inRealm.jitsusama.local-sites.feeds.disk.socket}";
      # A unit may listen at one place or at a list of them.
      listens = unit: lib.elem asked (lib.toList (unit.Socket.ListenStream or [ ]));
      holders = lib.attrNames (lib.filterAttrs (_: listens) inRealm.systemd.user.sockets);
      found = if holders == [ ] then "none does" else "these do: ${toString holders}";
      socketUnit =
        assert lib.assertMsg (lib.length holders == 1) (
          "the disk's feed asks at ${asked}, where one socket unit of an account should "
          + "listen, and ${found}"
        );
        "${lib.head holders}.socket";
    in
    readsLive "disk-site-reads-live" {
      DISK_SITE = "${page}";
      DISK_KINDS = kinds;
      DISK_SOCKET_UNIT = socketUnit;
      DISK_HELD_BACK = builtins.toJSON (import ./disk-fields.nix).heldBack;
    } "${../disk-guard/site/tests}/disk-reads-live-test.py";
  # Code, built on the theme's own web kit as a machine builds it, read in
  # headless Chromium through the server beside a stand-in repos daemon and a
  # stand-in node (modules/repos/site/tests/code-reads-live-test.py): live
  # with its outline drawn, a repository in leaf once a tree is written, one
  # going, each row opened in place and stepped out of by key and pointer,
  # the address following what is open, a cell at work drawn and linked to
  # its home on the map, broken while the daemon is away and live once it's
  # back, stale once the server goes, the look's measures kept, the
  # web-design skill's page checks passing at two widths in both looks, and
  # nothing logged. Chromium builds only on Linux.
  code-site-reads-live =
    let
      page = sites.localSite {
        name = "code";
        src = ../repos/site;
        inherit webKit;
        tint = "success";
      };
    in
    readsLive "code-site-reads-live" {
      CODE_SITE = "${page}";
      PLAYWRIGHT_BROWSERS_PATH = pkgsBrowsers;
    } "${../repos/site/tests}/code-reads-live-test.py";
  # The network page, built on the theme's own web kit as a machine builds
  # it, read in headless Chromium through the server beside a stand-in net
  # and a stand-in node (modules/net/site/tests/network-reads-live-test.py):
  # live with the house drawn as one outline, a storey a row, then the
  # line in, each row opened in place, a device to its trace out to the
  # internet, a source that stopped answering said where the reader looks,
  # what is open and an address kept through a round without eero, a round
  # that only read the same things again writing nothing,
  # Find turned into what is typed, a name from the Wi-Fi drawn as words,
  # a device going with its link, a machine mycelium runs on
  # following the node and linked to its place on the map, broken while net
  # is away and live once it's back, stale once the server goes, the
  # drawing's measures kept at a phone's window and a desk's, within its
  # budget, the web-design skill's page checks and pixels probes passing at
  # two widths in both looks, and nothing logged. Both feeds are the ones
  # home.nix declares for a machine in a realm, so the server under test
  # passes the page what a machine's does. Chromium builds only on Linux.
  network-site-reads-live =
    let
      page = sites.localSite {
        name = "network";
        src = ../net/site;
        inherit webKit;
        tint = "machine";
      };
    in
    readsLive "network-site-reads-live" {
      NETWORK_SITE = "${page}";
      NET_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.net.kinds;
      NODE_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.node.kinds;
    } "${../net/site/tests}/network-reads-live-test.py";
  # The home page, built on the theme's own web kit as a machine builds it,
  # read in headless Chromium through the server beside a stand-in net
  # (modules/net/home-site/tests/home-reads-live-test.py): live with a row
  # for each thermostat, TV, game console, printer, box and lock, one
  # opened in place to its controls and a control to its values' lines, a
  # line copied on a press, each device's way to the network page, an
  # address opening a device and following the one open, the skill's page
  # checks and probes at two widths in both looks, and nothing logged; and,
  # on a server that lets it act, a press asking net to set a value from a
  # proven browser on the acting name, an unlock only at a second press,
  # each spending a proving of its own, and net's refusal in its own words. Its feed is the one home.nix declares.
  home-site-reads-live =
    let
      page = sites.localSite {
        name = "home";
        src = ../net/home-site;
        inherit webKit;
        tint = "person";
      };
    in
    readsLive "home-site-reads-live" {
      HOME_SITE = "${page}";
      NET_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.net.kinds;
      NET_ACTS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.net.acts;
    } "${../net/home-site/tests}/home-reads-live-test.py";
}
