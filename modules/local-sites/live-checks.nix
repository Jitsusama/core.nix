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
  # `env` adds what the page's own test reads, and may name other browsers.
  # Each is built here once, so a fix to how a live test runs reaches all.
  readsLive =
    name: env: test:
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
        }
        // env;
      }
      ''
        HOME=$TMPDIR ${python}/bin/python -m pytest -p no:cacheprovider -p live_page \
          --import-mode=importlib --basetemp="$TMPDIR/pytest" ${test}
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
  # widths in both looks, and nothing logged. Chromium builds only on Linux.
  system-site-reads-live =
    let
      page = sites.localSite {
        name = "system";
        src = ../system/site;
        inherit webKit;
        tint = "action";
      };
    in
    readsLive "system-site-reads-live" {
      SYSTEM_SITE = "${page}";
      SYSTEM_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.system.kinds;
      PLAYWRIGHT_BROWSERS_PATH = pkgsBrowsers;
    } "${../system/site/tests}/reads-live-test.py";
  # The home, built by its own builder from three recorded sites and served
  # with the kit, read in headless Chromium (tests/home-answers-its-keys-test.py):
  # j, k and the arrows step its cursor and hold at the ends, g twice but not
  # once and G reach the first and the last, Return opens the site under the
  # cursor, ? and F1 show its keys and Escape hides them, its head shows
  # one "?" and no key or switch, a key tapped in the list that "?" opens
  # closes it and steps, a press of the "?" opens the list by the kit's script
  # where the browser has no command for it, an arrow on the theme switch chooses a look and leaves the
  # cursor, the look holds to the next visit, its mark takes each look's tint, a
  # document under a hero answers a tap on its keys, and the web-design
  # skill's page checks pass at two widths in both looks with nothing logged.
  # Chromium builds only on Linux.
  home-answers-its-keys = readsLive "home-answers-its-keys" {
    WEB_KIT = "${webKit}";
    HOME_SOURCES = "${import ./home-source.nix}";
    PLAYWRIGHT_BROWSERS_PATH = pkgsBrowsers;
  } "${./tests}/home-answers-its-keys-test.py";
  # The map, built on the theme's own web kit as a machine builds it, read in
  # headless Chromium through the server beside a stand-in node
  # (modules/mycelium/site/tests/map-reads-live-test.py): live with the realm
  # drawn, a cell moving, two sharing a title moving and another going,
  # broken while the node is away
  # with the realm kept and live once it's back, stale once the server goes
  # with the realm kept, a cell's title drawn as words and never as markup,
  # what each spent today, what waits on a cell and what holds stand as the
  # drawer says them, every cell drawn until too small to read, every line
  # thinned as the map steps out past its own size, the talk between two
  # networks one line until it or a cell it touches opens, the builders
  # standing under the machines in a shape of their own, the
  # web-design skill's page checks and the map's own (site-checks.js)
  # passing at two widths in both looks, nothing logged but what a test
  # causes, and every cell reached (reach.ts) there and on a twin of 10,000.
  # Those read the layout by quest the map had first (?by=quests), the
  # twin, its reach and the count of elements among them: the layout a
  # visit gets is drawn here on the stand-in's eight cells and no more. Of the
  # layout by its cells it proves: a cell standing by the cell that made it
  # or the one it talks with most, one line for each making and one arc for
  # each two that talk, no cell moved when every quest is taken away or a
  # little more talk goes elsewhere, no line to a machine shown, the
  # drawer saying which cell a cell stands by and why, a node serving no
  # ties never read as cells that talk with none, an address naming a
  # network landing on its cells, every cell reached, and the same page
  # checks passing.
  # Chromium builds only on Linux.
  # The node's feed is the one home.nix declares for a machine in a realm, so
  # the server under test passes the page exactly what a machine's does.
  mycelium-site-reads-live =
    let
      map = sites.localSite {
        name = "mycelium";
        src = ../mycelium/site;
        inherit webKit;
        tint = "program";
      };
    in
    # It launches the browsers mycelium-map-check carries, readsLive's own,
    # so the map's tests launch what a machine runs it with.
    readsLive "mycelium-site-reads-live" {
      MYCELIUM_SITE = "${map}";
      NODE_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.node.kinds;
    } "${../mycelium/site/tests}/map-reads-live-test.py";
  # The murmurs page, built on the theme's own web kit as a machine builds it,
  # read in headless Chromium through the server beside a stand-in node
  # (modules/mycelium/murmurs/tests/murmurs-reads-live-test.py): live with
  # every murmur drawn newest first and counted, one said, settled or gone,
  # a quiet node said in a line with no empty list or bare sky,
  # one it can't read said, broken while the node is away with the murmurs
  # kept and live once it's back, stale once the server goes with them kept,
  # words drawn as words and never as markup, its keys and a tap on those the
  # list its head's "?" opens names stepping the cursor, a tab whose renderer dies before its first
  # reading opened once more, and the web-design skill's page checks
  # passing at two widths in both looks with nothing logged. Chromium builds
  # only on Linux. The node's feed is the one home.nix declares for a machine
  # in a realm, so the server under test passes the page what a machine's does.
  murmurs-site-reads-live =
    let
      murmurs = sites.localSite {
        name = "web";
        src = ../mycelium/murmurs;
        inherit webKit;
        tint = "program";
      };
    in
    readsLive "murmurs-site-reads-live" {
      MURMURS_SITE = "${murmurs}";
      NODE_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.node.kinds;
    } "${../mycelium/murmurs/tests}/murmurs-reads-live-test.py";
  # The forage page, built on the theme's own web kit as a machine builds it,
  # read in headless Chromium through the server beside a stand-in node
  # (modules/mycelium/forage/tests/forage-reads-live-test.py): live with
  # every cell drawn in order, a started or split cell under the one it grew
  # from, what waits on its person and the plan furthest to go in its lede,
  # plans, quest, needs and splits in its panel, its keys, on 60 cells the
  # floor following the cursor past its first 48 and a find matching nothing
  # keeping it, a cell opened by its link, a purpose written followed and
  # drawn as words, a wait answered, a cell going and the crest drawn again
  # once every cell has, broken while the node is away and live once it's
  # back, stale once the server goes with its cells kept, a first visit
  # holding still at a phone's width and a desk's and a long link never
  # widening the page, within its budget, and the web-design skill's page
  # checks passing at two widths in both looks with nothing logged. The
  # node's feed is the one home.nix declares for a machine in a realm, so
  # dropping a field the page draws (cell, machine, quest, purpose, status,
  # documents, lineage, waits, serves or relies) fails here. Chromium builds
  # only on Linux.
  forage-site-reads-live =
    let
      forage = sites.localSite {
        name = "forage";
        src = ../mycelium/forage;
        inherit webKit;
        tint = "program";
      };
    in
    readsLive "forage-site-reads-live" {
      FORAGE_SITE = "${forage}";
      NODE_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.node.kinds;
    } "${../mycelium/forage/tests}/forage-reads-live-test.py";
  # The disk's page, built on the theme's own web kit as a machine builds it,
  # read in headless Chromium through the server beside a stand-in
  # disk-account daemon (modules/disk-guard/site/tests/disk-reads-live-test.py):
  # live with the disk's sentence and every class listed the largest first,
  # the disk's use moving as the daemon reads it and a class as it's counted
  # while the reader's row keeps its place, its fold and the keys, through
  # a reading that draws it afresh too, what has gone since the count said
  # with the cargo kept under the water, its moments said again as the
  # clock moves with nothing told, the hold drawn again for the room a
  # narrowed window leaves, no disk drawn once its record goes,
  # broken while the daemon is away with the account kept and live once
  # it's back, stale once the server goes, a daemon never reached said
  # unheard with no disk drawn, as none running on this machine where its
  # socket isn't there and as not answering, with why and no path, where
  # its socket refuses, live and as it opens once a daemon answers there
  # with no disk yet, and drawn once it tells one, what it said
  # of a machine that runs none kept while the server is away, the server
  # back while the daemon is gone said over the account with why and no
  # path, a record it can't read said so, the disk
  # shown named wherever it might be taken for another, a line of the feed
  # the page couldn't take said until the records come whole again, a path
  # or a folder's name an older daemon tells drawn nowhere, a record's
  # words drawn as words, a record whose mount opens on no slash said
  # unread and offered as no place,
  # its keys, from either end, and a tap on j, k, a,
  # g or G in the list its head's "?" opens, a second disk as a place to go,
  # one told later moving nothing with the disks' row under the head and
  # over the hold's first ink, nine on that one line, which scrolls within
  # itself and brings in the place of the disk shown and no other, one
  # wider than the row to its start, as where Shift+Tab reaches one from
  # the place after it, with no scrollbar asked for and a
  # place the row cuts brought wholly in once Tab reaches it, its ring
  # inside its box, and nothing brought in under a press on such a place,
  # the row clear of the drawing's words however full the disk
  # shown, as where they stand highest, an address naming no disk by
  # words on no slash, by a name holding a control or a mark of format
  # or by one too long, a name from the root that no disk has said
  # back cut with the account off the page, which bounds what a link can
  # do and refuses it nothing, and forgotten once its address holds no
  # fragment, a told disk kept through Back to that address and
  # said by name once it goes under it,
  # a disk asked for and unread said as that and forgotten through Back,
  # one no longer told
  # said so, within its budget, and the web-design skill's page checks passing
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
    in
    readsLive "disk-site-reads-live" {
      DISK_SITE = "${page}";
      DISK_KINDS = kinds;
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
  # live with every device drawn in its tree and on its map, a name from
  # the Wi-Fi drawn as words, one going with its link, a machine mycelium
  # runs on following the node and linked to its place on the map, broken
  # while net is away and live once it's back, stale once the server goes,
  # every device within a phone's width as each floor stacks there,
  # within its budget, the web-design skill's page checks passing at two
  # widths in both looks, and nothing logged. Both feeds are the ones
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
}
