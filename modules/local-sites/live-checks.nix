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
    pkgs.runCommandLocal "system-site-reads-live"
      {
        env = {
          LOCAL_SITES = lib.getExe' (pkgs.callPackage ./package.nix { }) "local-sites";
          SYSTEM_SITE = "${page}";
          SYSTEM_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.system.kinds;
          LOCAL_SITES_SHARED = "${shared}";
          STRIP = "${./home/strip.css}";
          WEB_SKILL = "${../theme/web/skill}";
          PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers}";
          PYTHONPATH = "${./tests}";
          PYTHONDONTWRITEBYTECODE = "1";
        };
      }
      ''
        HOME=$TMPDIR ${python}/bin/python -m pytest -p no:cacheprovider -p live_page \
          --import-mode=importlib --basetemp="$TMPDIR/pytest" ${../system/site/tests}/reads-live-test.py
        touch $out
      '';
  # The home, built by its own builder from three recorded sites and served
  # with the kit, read in headless Chromium (tests/home-answers-its-keys-test.py):
  # j, k and the arrows step its cursor and hold at the ends, g twice but not
  # once and G reach the first and the last, Return opens the site under the
  # cursor, ? and F1 show its keys and Escape hides them, its shown keys
  # answer a tap, an arrow on the theme switch chooses a look and leaves the
  # cursor, the look holds to the next visit, its mark takes each look's tint, a
  # document under a hero answers a tap on its keys, and the web-design
  # skill's page checks pass at two widths in both looks with nothing logged.
  # Chromium builds only on Linux.
  home-answers-its-keys =
    pkgs.runCommandLocal "home-answers-its-keys"
      {
        env = {
          LOCAL_SITES = lib.getExe' (pkgs.callPackage ./package.nix { }) "local-sites";
          LOCAL_SITES_SHARED = "${shared}";
          STRIP = "${./home/strip.css}";
          WEB_SKILL = "${../theme/web/skill}";
          WEB_KIT = "${webKit}";
          HOME_SOURCES = "${import ./home-source.nix}";
          PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers}";
          PYTHONPATH = "${./tests}";
          PYTHONDONTWRITEBYTECODE = "1";
        };
      }
      ''
        HOME=$TMPDIR ${python}/bin/python -m pytest -p no:cacheprovider -p live_page \
          --import-mode=importlib --basetemp="$TMPDIR/pytest" ${./tests}/home-answers-its-keys-test.py
        touch $out
      '';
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
    pkgs.runCommandLocal "mycelium-site-reads-live"
      {
        env = {
          LOCAL_SITES = lib.getExe' (pkgs.callPackage ./package.nix { }) "local-sites";
          MYCELIUM_SITE = "${map}";
          NODE_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.node.kinds;
          LOCAL_SITES_SHARED = "${shared}";
          STRIP = "${./home/strip.css}";
          WEB_SKILL = "${../theme/web/skill}";
          # The browsers mycelium-map-check carries, so the map's tests
          # launch what a machine runs it with.
          PLAYWRIGHT_BROWSERS_PATH = "${pkgs.callPackage ./headless-browsers.nix { }}";
          PYTHONPATH = "${./tests}";
          PYTHONDONTWRITEBYTECODE = "1";
        };
      }
      ''
        HOME=$TMPDIR ${python}/bin/python -m pytest -p no:cacheprovider -p live_page \
          --import-mode=importlib --basetemp="$TMPDIR/pytest" \
          ${../mycelium/site/tests}/map-reads-live-test.py
        touch $out
      '';
  # The murmurs page, built on the theme's own web kit as a machine builds it,
  # read in headless Chromium through the server beside a stand-in node
  # (modules/mycelium/murmurs/tests/murmurs-reads-live-test.py): live with
  # every murmur drawn newest first and counted, one said, settled or gone,
  # a quiet node said in a line with no empty list or bare sky,
  # one it can't read said, broken while the node is away with the murmurs
  # kept and live once it's back, stale once the server goes with them kept,
  # words drawn as words and never as markup, its keys and a tap on those its
  # head shows stepping the cursor, a tab whose renderer dies before its first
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
    pkgs.runCommandLocal "murmurs-site-reads-live"
      {
        env = {
          LOCAL_SITES = lib.getExe' (pkgs.callPackage ./package.nix { }) "local-sites";
          MURMURS_SITE = "${murmurs}";
          NODE_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.node.kinds;
          LOCAL_SITES_SHARED = "${shared}";
          STRIP = "${./home/strip.css}";
          WEB_SKILL = "${../theme/web/skill}";
          PLAYWRIGHT_BROWSERS_PATH = "${pkgs.callPackage ./headless-browsers.nix { }}";
          PYTHONPATH = "${./tests}";
          PYTHONDONTWRITEBYTECODE = "1";
        };
      }
      ''
        HOME=$TMPDIR ${python}/bin/python -m pytest -p no:cacheprovider -p live_page \
          --import-mode=importlib --basetemp="$TMPDIR/pytest" \
          ${../mycelium/murmurs/tests}/murmurs-reads-live-test.py
        touch $out
      '';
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
    pkgs.runCommandLocal "forage-site-reads-live"
      {
        env = {
          LOCAL_SITES = lib.getExe' (pkgs.callPackage ./package.nix { }) "local-sites";
          FORAGE_SITE = "${forage}";
          NODE_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.node.kinds;
          LOCAL_SITES_SHARED = "${shared}";
          STRIP = "${./home/strip.css}";
          WEB_SKILL = "${../theme/web/skill}";
          PLAYWRIGHT_BROWSERS_PATH = "${pkgs.callPackage ./headless-browsers.nix { }}";
          PYTHONPATH = "${./tests}";
          PYTHONDONTWRITEBYTECODE = "1";
        };
      }
      ''
        HOME=$TMPDIR ${python}/bin/python -m pytest -p no:cacheprovider -p live_page \
          --import-mode=importlib --basetemp="$TMPDIR/pytest" \
          ${../mycelium/forage/tests}/forage-reads-live-test.py
        touch $out
      '';
  # Code, built on the theme's own web kit as a machine builds it, read in
  # headless Chromium through the server beside a stand-in repos daemon and a
  # stand-in node (modules/repos/site/tests/code-reads-live-test.py): live
  # with every repository drawn, one growing once a tree is written, one
  # going, a cell at work drawn and linked to its home on the map, broken
  # while the daemon is away and live once it's back, stale once the server
  # goes, the web-design skill's page checks passing at two widths in both
  # looks, and nothing logged. Chromium builds only on Linux.
  code-site-reads-live =
    let
      page = sites.localSite {
        name = "code";
        src = ../repos/site;
        inherit webKit;
        tint = "success";
      };
    in
    pkgs.runCommandLocal "code-site-reads-live"
      {
        env = {
          LOCAL_SITES = lib.getExe' (pkgs.callPackage ./package.nix { }) "local-sites";
          CODE_SITE = "${page}";
          LOCAL_SITES_SHARED = "${shared}";
          STRIP = "${./home/strip.css}";
          WEB_SKILL = "${../theme/web/skill}";
          PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers}";
          PYTHONPATH = "${./tests}";
          PYTHONDONTWRITEBYTECODE = "1";
        };
      }
      ''
        HOME=$TMPDIR ${python}/bin/python -m pytest -p no:cacheprovider -p live_page \
          --import-mode=importlib --basetemp="$TMPDIR/pytest" ${../repos/site/tests}/code-reads-live-test.py
        touch $out
      '';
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
    pkgs.runCommandLocal "network-site-reads-live"
      {
        env = {
          LOCAL_SITES = lib.getExe' (pkgs.callPackage ./package.nix { }) "local-sites";
          NETWORK_SITE = "${page}";
          NET_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.net.kinds;
          NODE_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.node.kinds;
          LOCAL_SITES_SHARED = "${shared}";
          STRIP = "${./home/strip.css}";
          WEB_SKILL = "${../theme/web/skill}";
          PLAYWRIGHT_BROWSERS_PATH = "${pkgs.callPackage ./headless-browsers.nix { }}";
          PYTHONPATH = "${./tests}";
          PYTHONDONTWRITEBYTECODE = "1";
        };
      }
      ''
        HOME=$TMPDIR ${python}/bin/python -m pytest -p no:cacheprovider -p live_page \
          --import-mode=importlib --basetemp="$TMPDIR/pytest" \
          ${../net/site/tests}/network-reads-live-test.py
        touch $out
      '';
}
