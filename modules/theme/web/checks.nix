# The checks of the web-design skill's probes and of the kit's parts, which
# checks.nix gathers with every other folder's: each probe run in headless
# Chromium over small pages of its own, and the parts drawn from the skill's
# sample over the built kit, by a test beside it here. Chromium builds only
# on Linux.
{
  account,
  lib,
  onLinux,
  pkgs,
  workstation,
  ...
}:
let
  # The browser the probe tests share, a pytest plugin put on Python's path
  # alone, so an edit beside it rebuilds neither.
  probeBrowser = lib.fileset.toSource {
    root = ./.;
    fileset = ./probe_browser.py;
  };
  # The page the column probe's two tests open, put beside the browser on
  # Python's path for them alone, and the two tests, run as one.
  columnPage = lib.fileset.toSource {
    root = ./.;
    fileset = ./column_page.py;
  };
  columnTests = "${./column-test.py} ${./column-lines-test.py}";
  python = pkgs.python3.withPackages (python: [
    python.playwright
    python.pytest
  ]);
  # A check named `name` running `test` with the skill's probes beside it,
  # and `env` added to what every probe test is given. Playwright's
  # evaluate has no bound of its own, so a page that never answers would
  # hold a builder without a word. `longest` seconds ends the run, and
  # pytest is interrupted rather than killed and names each case as it
  # starts, so the log says which case never ended and what had failed
  # before it; one that hasn't left `grace` seconds on is killed. Ten
  # minutes is five times what the slowest of these, the first probe's
  # Escape test, took in a build on 14 December 2026: 120 s, most of it
  # the probe's own two-second waits, which a busy builder doesn't stretch.
  longest = 600;
  grace = 30;
  bounded = "timeout -s INT -k ${toString grace} ${toString longest}";
  # What a run ended 124 or 137 says, since a log's reader has no comment
  # to read: how long it had run and what each means, by the two figures
  # the run was bounded with. Its words go inside a shell's double quotes,
  # where `$status` and `$SECONDS` are the shell's to fill, so they hold
  # no other dollar, quote, backtick or backslash.
  stopped = lib.concatStringsSep " " [
    "ended $status after $SECONDS s."
    "124 is a run interrupted at its ${toString longest} s bound;"
    "137 at ${toString (longest + grace)} s or later is one killed"
    "for not leaving on the interrupt, and 137 sooner one that something else killed"
  ];
  probed =
    name: test: env:
    pkgs.runCommandLocal name
      {
        env = {
          WEB_SKILL = "${./skill}";
          PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers}";
          PYTHONPATH = "${probeBrowser}";
          PYTHONDONTWRITEBYTECODE = "1";
        }
        // env;
      }
      ''
        HOME=$TMPDIR ${bounded} ${python}/bin/python -m pytest -v \
          -p no:cacheprovider -p probe_browser --basetemp="$TMPDIR/pytest" ${test} || status=$?
        case "''${status:-0}" in 124 | 137) echo "${name}: ${stopped}" ;; esac
        [ "''${status:-0}" = 0 ] || exit "$status"
        touch $out
      '';
  # Without a fontconfig, the sandbox's Chromium fails a web face it fetched
  # as often as it draws it.
  noFonts = pkgs.makeFontsConf { fontDirectories = [ ]; };
  # The web kit as a machine's account builds it, which the parts are drawn
  # over.
  kit = (account workstation).xdg.dataFile."jitsusama/web".source;
in
onLinux {
  # The first probe's masthead (gate-test.py): a mark in the head or the
  # one element just before it, as the live sites' head draws it, passes,
  # and one further up, only in a skip link just before the head, only the
  # switch's icons, or no head at all is asked for, each rule pinned from
  # both sides.
  gate-probe-finds-the-sites-mark = probed "gate-probe-finds-the-sites-mark" ./gate-test.py { };
  # The first probe's Keys list (gate-escape-test.py): focus kept by a list
  # closed in place, or handed back to the same control drawn again, at
  # once, a frame later, past a head the list hid or from markup spaced
  # otherwise, passes; focus left on the body, handed to a twin kept on the
  # page, or to a control apart by one field (tag, id, link, form name,
  # input type, value, label or words), is asked for, and the answer names
  # where focus went and that field. A list left to the browser, a popover
  # or a dialog, alone, one within another, slotted into one or with
  # another up beside it, at rest or shown after it, is first sent a real
  # Escape, and the probe must say it stays just where that key left it up,
  # with what keeps it, by the rule the keys probe shares (seen.js). Its
  # form fields need the fontconfig.
  gate-probe-finds-focus-come-back = probed "gate-probe-finds-focus-come-back" ./gate-escape-test.py {
    FONTCONFIG_FILE = noFonts;
  };
  # The keys probe (help-test.py), from the page turned down on 11 December
  # 2026 for the room its key line and switch took: a page of either kind passes
  # with one quiet "?" that opens a Keys list holding the switch, a dialog
  # or a popover card a real Escape would close, and is
  # asked for each of a line of key help, in its frame or among its own
  # words, a switch drawn on the page, a Keys list at rest or one that
  # won't close and a "?" that is missing, doubled or dead, and the first
  # probe asks no page for a key line. Neither waits on a frame a tab
  # that isn't drawn is never given. Its radios need the fontconfig.
  help-probe-keeps-the-keys-off-the-page =
    probed "help-probe-keeps-the-keys-off-the-page" ./help-test.py
      {
        FONTCONFIG_FILE = noFonts;
      };
  # The first-screen probe (first-test.py), at a desk's window and a
  # phone's, from the same page: the first thing that explains starts
  # inside the first screen with nothing that only helps a reader move
  # ahead of it, no key help or switch stands there, a page to read has
  # no row of stops there wherever it is put, a run of links holds to two
  # lines and one such run, the "?" stays a quiet mark, and a page to
  # read in a wide window is more than one narrow column, measured as
  # drawn and not by the boxes round it, and asked no wider past a desk's
  # window than at it.
  first-probe-measures-the-first-screen =
    probed "first-probe-measures-the-first-screen" ./first-test.py
      {
        FONTCONFIG_FILE = noFonts;
      };
  # The homes probe (homes-test.py): a pattern's names learned from the
  # page's links on the sites alone, each row and record the system reader
  # drops named, a kind's first claim kept, and a shortened name's tail read
  # as no mention.
  homes-probe-reads-as-the-reader = probed "homes-probe-reads-as-the-reader" ./homes-test.py { };
  # The looks probe (looks-test.py): what a page draws beyond its words,
  # measured before a deploy and after it, with the deploy of 18 November
  # 2026 that kept a guide's words and lost its masthead, art and
  # stylesheets as its first case.
  looks-probe-finds-what-a-deploy-lost =
    probed "looks-probe-finds-what-a-deploy-lost" ./looks-test.py
      {
        FACE = "${pkgs.fraunces}/share/fonts/truetype/Fraunces[SOFT,WONK,opsz,wght].ttf";
        FONTCONFIG_FILE = noFonts;
      };
  # The at-rest probe (rest-test.py), at a desk's window and a phone's: an
  # interface, before anything is pressed, stands no legend on its working
  # surface, says nothing twice within a window, shows its first row whole
  # in the first window and draws no word over another, with what five of
  # the eight live pages showed on 11 December 2026 as its cases.
  rest-probe-holds-an-interface-at-rest =
    probed "rest-probe-holds-an-interface-at-rest" ./rest-test.py
      {
        FONTCONFIG_FILE = noFonts;
      };
  # The layout probe's squeeze (layout-test.py): cells side by side under
  # 256 px are named only when what they show takes more than one line or
  # is cut or spills from its box, with a guide's wrapping row of one-line
  # links of 1 December 2026 as its first case. Its last cases hold its
  # folds: one under a tall fold slow to close is read once the page
  # lies still and answers nothing, in a tab given no frames as well;
  # one that widens or moves there is still named; and one still
  # closing a second on is named for that.
  layout-probe-names-a-squeeze-that-wraps =
    probed "layout-probe-names-a-squeeze-that-wraps" ./layout-test.py
      {
        FONTCONFIG_FILE = noFonts;
      };
  # The column probe (column-test.py, and column-lines-test.py for its
  # buttons and chips): each block of a page to read that
  # leaves the column its words are set on is named, and a last row left
  # part empty, with the page of 15 December 2026 whose words, cards and
  # lone last card stood at three widths as its first case, and what
  # each council's round on it found it let by or refused wrongly, that
  # day, after it.
  column-probe-holds-a-page-to-one-column =
    probed "column-probe-holds-a-page-to-one-column" columnTests
      {
        FONTCONFIG_FILE = noFonts;
        PYTHONPATH = "${probeBrowser}:${columnPage}";
      };
  # The orphans probe (orphans-test.py), at a phone's width: a run of
  # words wrapping onto one word is named, and two words, a short run, a
  # forced break, a broken word's tail, a flex box's piece and a keycap
  # beside its field pass, the last three from what a site's gate read on
  # 30 November 2026.
  orphans-probe-finds-a-word-alone = probed "orphans-probe-finds-a-word-alone" ./orphans-test.py {
    FONTCONFIG_FILE = noFonts;
  };
  # The pixels probe (pixels-test.py), over small pages at a phone's width:
  # a page wider than its window, a part arriving that shifts the words,
  # text under 12 px and a drawing's label under 9 px, faint text, and a
  # control named apart from what it shows, each from what the live sites
  # did on 22 November 2026, with the "?" that opens a Keys list as the
  # one mark that may stand alone, and a drawing's numbers that lead
  # nowhere from the page of 11 December, with links inside a drawing
  # marked an image, which a screen reader is never given.
  pixels-probe-holds-every-pixel = probed "pixels-probe-holds-every-pixel" ./pixels-test.py {
    FONTCONFIG_FILE = noFonts;
  };
  # The kit's five parts of a page to read (parts-test.py), drawn from the
  # markup the skill's sites.md shows over the kit as a machine builds it:
  # the kit holds parts.css without its comments and it reads no property
  # by a name no sheet sets; a count's number is cut as a title, its unit
  # as the voice, small, slanted and on a line of its own, and a long
  # count's column grows past a short one's to hold it; a pair sits level
  # at a desk, stacks on a phone and its label ends with its figure; the
  # thread's list has no numbers of its own and is level at a desk, its
  # pages numbered by its own counter, the numbers apart from their names
  # and no smaller than the floor, the names cut as the voice and slanted,
  # each a target tall, only the one being read underlined; a row's label
  # is set as the kit's label is, by each property the kit's rule sets,
  # beside its words at a desk and over them on a phone; a drawing in two
  # forms shows its wide one alone where its own line is wide and its
  # narrow one alone where that line is narrow, in a narrow column at a
  # desk too, and keeps its line where its page centres it; and the skill's
  # floor probe and the width half of its pixels probe answer nothing
  # there, and each speaks where there's something to say; a page of the
  # parts on the grid craft.md lays answers nothing to its column probe
  # at a desk, which names a table set narrower. A page is
  # shown only once the faces its words are set in have loaded, so no
  # shift is held here, and a case shows each way it is refused: a face
  # spoiled, a face that never arrives, the thread's numbers' face held
  # apart from its names', a file the kit isn't served, an address
  # elsewhere, words in no face of the kit's, and a wait of no length.
  # What eight council rounds found unheld in the sheet and in this
  # test, on 5 and 6 December 2026, and the fifth part of 14 December.
  the-kits-parts-draw-as-the-skill-shows =
    probed "the-kits-parts-draw-as-the-skill-shows" ./parts-test.py
      {
        WEB_KIT = "${kit}";
        FONTCONFIG_FILE = noFonts;
      };
  # The drawing words probe (svgtext-test.py): words inside an inline SVG
  # measured against the shapes and page behind them, with the forage
  # research page's diagram of 15 November 2026, light words on a block
  # that fell back to paper in the dark look, as its first case.
  svgtext-probe-measures-a-drawings-words =
    probed "svgtext-probe-measures-a-drawings-words" ./svgtext-test.py
      {
        FONTCONFIG_FILE = noFonts;
      };
  # The walls probe (walls-test.py), from two pages he said on 13 and 14
  # December 2026 were too much text with too little drawn: running words
  # past a bound with nothing drawn among them are named by the heading
  # they started under, and so are words with rows and tables counted past
  # a larger one; a specimen breaks a run as a drawing does and an icon
  # doesn't; a closed fold's words, a drawing's own and words not drawn
  # aren't counted; and an interface isn't held.
  walls-probe-names-words-with-nothing-drawn =
    probed "walls-probe-names-words-with-nothing-drawn" ./walls-test.py
      {
        FONTCONFIG_FILE = noFonts;
      };
  # The cold probe (cold-test.py), from the proposal he couldn't read on
  # 15 December 2026: what the cold read's readers are each given
  # comes from the page as drawn, never from its builder, so the test
  # holds the first screen's words at a desk's window and a phone's, to
  # the line its foot cuts through, the headings alone, the whole page
  # without a closed fold's words or words not drawn, a drawing by its
  # place, each part's opening sentence, the stamp of the page's words
  # and the four files it saves.
  cold-probe-gives-each-reader-what-the-page-draws =
    probed "cold-probe-gives-each-reader-what-the-page-draws" ./cold-test.py
      {
        FONTCONFIG_FILE = noFonts;
      };
}
