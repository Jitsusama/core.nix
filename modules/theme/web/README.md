# The Theme on the Web

What the theme module gives a website, on every machine:

- `web.nix` writes the kit a site copies whole, to `~/.local/share/jitsusama/web/`:
  `theme.css`, generated from the theme; `base.css`, beside it, written by hand
  and sent without its comments, which stay here, in this folder's copy;
  `parts.css`, sent the same way, the five parts a page to read is most often
  built from (a pair of drawings, a count, the thread of pages, rows that
  label, a drawing in two forms), each read only under its own class; and
  the two faces, cut small by `fonts.py`, which renames the Monaspace cut
  Site Mono, since its licence reserves the name for the faces as released;
  `reserved-mono.nix` lists the six names it reserves, for the cut and its
  check alike.
- `bare-sheet.sh` writes a sheet again without its comments, for `base.css`
  and `parts.css` here and for every live site's sheets (modules/local-sites), failing on a
  sheet esbuild can't read or warns on, or one still holding a comment.
- `skill/`: the web-design skill, installed for every agent beside the
  aesthetic skill. `SKILL.md` is short: the five lines that settle a
  page's situation and so its form, how to think about a site and the
  process for designing one, drawn from the six sites Joel is proud of,
  with an index of the files beside it, each loaded when a step needs it:
  `situations.md` (each situation's form, with his words that made it),
  `examples/` (each loved site taken apart, and what went wrong on the
  four days he sent pages back), `language.md` (the design language), `rulings.md` (his
  verdicts), `interface.md`, `sites.md` (the local home and the kit) and
  `gates.md` (what must pass, at verification);
  `writing.md`, `craft.md` and `checks.md` are what it refers to, and
  `gate.js` is the probe `checks.md` runs in a page first, before it's
  published, naming each part it lacks and each fault in its words, and
  `layout.js` the one after it, naming each row and fold that doesn't hold;
  `column.js` names each block of a page to read that leaves its one
  column, or the column of the box it is in, and a last row left part
  empty;
  `map.js` walks a map or graph by its keys, naming each arrow that breaks
  the one rule and each drawn name over a line or another name; and
  `homes.js` reads every site's `homes.json`, naming each mention of a thing
  that doesn't link to its home; `looks.js`, run on a live page before
  a deploy and after it, names each look the deploy lost; `pixels.js`
  names a page wider than its window and a shift as it arrives; `floor.js`,
  beside it, text under its floor; `orphans.js` a block ending on a word
  alone; `words.js` faint text; `names.js` a control named apart from
  what it shows, a drawing's numbers that lead nowhere and links inside
  a drawing marked an image; `help.js` a
  page whose keys take room, beyond one quiet "?" that opens its
  Keys list; `first.js` a first screen that doesn't reach what
  explains the page, or spends room on a reader's way around it;
  `walls.js` each stretch of a page to read that runs past 400 words, or
  900 with its rows counted, with nothing drawn among them; `cold.js`
  judges nothing and reads from the page as drawn what each reader of
  the cold read is given, whose fixed words are `cold-read.md`; and
  `rest.js` what an interface shows at rest that it shouldn't: a legend
  on its working surface, which a foot that only wraps its status is
  not, a thing said twice in one window, a head past
  the window's first quarter, a row off the title's left edge, a cursor
  drawn as a band, a boxed control and a drawn word over another.
  `seen.js` is run in the page before any of them: it holds what the
  probes share, so none keeps a copy that drifts: whether words are kept
  for a screen reader alone, which seven ask, where a box is laid and
  what frames it, which `column.js` asks, and the Escape `gate.js`
  and `help.js` press on a Keys list, with the browser's part of it.
- `gate-test.py` holds `gate.js`'s masthead to the mark drawn in the head
  or just before it, as `gate-probe-finds-the-sites-mark` runs it, and
  `gate-escape-test.py` holds it to focus coming back after Escape, on a
  page that draws itself again too, and to saying a list left to the
  browser stays just where a real Escape, sent through the browser,
  leaves it up, as `gate-probe-finds-focus-come-back` does; that holds
  `seen.js`'s Escape, which `help.js` presses too.
- `help-test.py` holds `help.js` to a page's keys taking no room, over a
  dialog or a popover card, and
  `gate.js` to asking no page for a key line, as
  `help-probe-keeps-the-keys-off-the-page` runs it.
- `first-test.py` holds `first.js` to a first screen at a desk's window and
  a phone's, as `first-probe-measures-the-first-screen` runs it.
- `walls-test.py` holds `walls.js` to both sides of its two bounds, to
  what counts as drawn and to what is no word of a run, as
  `walls-probe-names-words-with-nothing-drawn` runs it.
- `cold-test.py` holds `cold.js` to a first screen's words at both
  windows and at its foot, the headings alone, what the whole page's
  reader is and isn't given, words joined as they're drawn, each part's
  opening sentence, the stamp of the page's words and the four files it
  saves, as
  `cold-probe-gives-each-reader-what-the-page-draws` runs it.
- `rest-test.py` holds `rest.js` to an interface at rest at the same two
  windows, as `rest-probe-holds-an-interface-at-rest` runs it. Both take
  those windows, and the page they open, from `probe_browser.py`.
- `layout-test.py` holds `layout.js`'s squeeze to cells whose words wrap,
  and its folds to a page read once it lies still, as
  `layout-probe-names-a-squeeze-that-wraps` runs it.
- `column-test.py` holds `column.js` to a page's one column, and to the
  column inside each frame, card and part that scrolls, with the page of
  15 December 2026 as its first case, and `column-lines-test.py` holds
  it to what one line draws, a button and a chip, and to leaving the
  page as it found it; `column-probe-holds-a-page-to-one-column` runs
  both, and both open their page through `column_page.py`. They are
  two files since one had reached the 800 lines no code file passes.
- `homes-test.py` holds `homes.js` to its cases in headless Chromium, as the
  `homes-probe-reads-as-the-reader` check runs it, and `looks-test.py`
  holds `looks.js` to its, as `looks-probe-finds-what-a-deploy-lost` does,
  and `pixels-test.py` holds `pixels.js`, `floor.js`, `words.js` and `names.js` to theirs, as
  `pixels-probe-holds-every-pixel` does, and `orphans-test.py` holds
  `orphans.js` to its, as `orphans-probe-finds-a-word-alone` does; every
  probe's test reads its pages in the one Chromium `probe_browser.py`
  opens, takes a probe's text from its `text_of`, `seen.js` before it, and
  `gate-test.py`, `layout-test.py` and `svgtext-test.py` read theirs in
  the tab it gives at a desk's width.
  `checks.nix` holds their checks, apart from the theme's own, since they
  change with the probes.
- `parts-test.py` draws the markup `skill/sites.md` shows for the five parts
  over the built kit and holds `parts.css` to what a reader would see, as
  `the-kits-parts-draw-as-the-skill-shows` runs it.

A rule every site would need goes in `base.css`; a part many pages to read
would draw alike goes in `parts.css`; a value every site would
need goes in `theme.css` through `web.nix`; a verdict of his on a site goes in
the skill, with his words and the date.
