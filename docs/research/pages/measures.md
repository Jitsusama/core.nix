# Measures a Script Can Compute From a Page

First draft, 16 December 2026. Twenty-eight measures, M1 to M28, that a
script reads from a page's DOM in a real browser and from a screenshot
of it. `rubric.md` names each by its id. Each is written so another
session can code it today: what it takes, how it is computed, what it
answers, the threshold and where the threshold comes from.

A threshold has one of four standings:

- **standard**: a standards body sets it (WCAG 2.2).
- **study**: a published study or a reference data set gives it.
- **ruling**: the web-design skill already holds pages to it, from a
  verdict of the person's.
- **provisional**: a starting value chosen here from the evidence's
  direction. It is a guess until it is calibrated
  ([Calibrating](#calibrating)).

## What the Skill's Probes Already Measure

These stand as they are, and no measure here repeats them. Where a
measure below overlaps one, it says how it differs.

| Probe | What it already answers |
| --- | --- |
| `first.js` | the first thing that explains starts inside the first screen; no run of links between title and it; the widest row spans half a wide window |
| `walls.js` | no more than 400 words of sentences, or 900 with rows, between one thing drawn and the next |
| `column.js` | every block begins and ends on the column's edges or spans the window |
| `layout.js` | things side by side end level, none under 256 px; a fold moves nothing beside or above it |
| `pixels.js` | no sideways scroll; layout shift under 0.1 on arrival |
| `floor.js`, `gate.js` | no text under 12 px; prose 15 px or larger; drawing labels 12 px or larger; the page's parts present |
| `words.js`, `svgtext.js` | WCAG contrast of every word, 4.5 to 1 (3 to 1 large); 7 to 1 for words in a drawing |
| `orphans.js` | no block ending on a line of one word |
| `cold.js` | the first screen's words, the headings, the whole page's words and each part's opening sentence, saved for readers |
| `checks.md`, Layout | no line of prose over 75 characters; no block whose widest line is under 35 |

## Setting Up

- **Browser.** Chromium driven by Playwright, or the harness's browser
  tool. Device scale factor 1 for every screenshot a measure reads, so a
  CSS pixel is one picture pixel.
- **Windows.** Desk: 1440 by 900. Phone: 390 by 844, touch, no hover.
  "The first screen" is the window at `scrollY = 0`.
- **Looks.** Run each measure in the light look and the dark
  (`colorScheme`), and report both. Motion preference is unset except
  where M26 sets it.
- **Settled.** Before measuring, await `document.fonts.ready`, then wait
  until `document.getAnimations()` holds nothing running or 3 s have
  passed, whichever is first.
- **Visible.** A node counts when it has at least one client rect with
  width and height over 0, its computed `visibility` is `visible`, the
  product of `opacity` up its ancestors is at least 0.1, it is not
  inside a closed `details` (its `summary` aside), and it is not clipped
  to 1 px (text kept for screen readers).
- **Root.** `main` where the page has one, else `body`.
- **Chrome.** Anything inside `nav`, `[role=navigation]`, `footer`,
  a skip link, `button`, `input`, `select`, `textarea`, or the Keys
  list. **The page's own words** are visible text in the root that is
  not chrome.
- **Word.** A token of text split on white space that holds a letter or
  a digit.
- **Prose block.** A `p`, `li`, `dd` or `blockquote` in the root, not
  inside `nav`, `table`, `figure`, `pre`, `code` or chrome, holding at
  least 40 characters of visible text.
- **Body style.** Over all prose blocks, the tuple of first font
  family, `font-size`, `font-weight` and `font-style` that sets the most
  characters. **Body size**, **body weight** and **body colour** are
  that tuple's.
- **Lines of a block.** Split the block's text nodes into words with
  their offsets. For each word make a `Range` over it and take the first
  rect of `getClientRects()`. Walk the words in order; a word starts a
  new line when its rect's `top` differs from the current line's by more
  than 3 px. A line's length in characters is the sum of its words'
  lengths plus one for each gap between them.
- **Ground colour** (of a screenshot). Quantise each pixel to 5 bits a
  channel; the most frequent value is the ground. `ground_lab` is its
  CIE L\*a\*b\* under D65.

Each measure answers one JSON object for a page, a window and a look:

```json
{ "id": "M1", "window": "desk", "look": "dark",
  "values": { "median_cpl": 68 }, "pass": true,
  "threshold": "45..75", "standing": "study" }
```

`pass` is `null` where a measure only reports.

## Measures From the DOM

### M1. Measure, in Characters a Line

- **Takes.** The lines of every prose block set in the body style.
- **Computes.** Drop each block's last line, and blocks of fewer than
  three lines. Over the lines left: `median_cpl`, `p95_cpl`,
  `share_over_80` (lines longer than 80 characters over all lines), and
  `short_blocks` (blocks whose median line is under 45 at the desk, 30 at
  the phone).
- **Threshold.** Desk: `median_cpl` 45 to 80; `p95_cpl` at most 90.
  Phone: `median_cpl` 30 to 50. `share_over_80` is reported and not
  scored. (Changed 16 December: the first draft had 45 to 75 and
  `share_over_80` under 0.05, which the kit's own 36 em column, about 78
  characters in its serif, could not pass.)
- **Standing.** Study and standard for the top: speed rises with length
  to about 95 characters while comprehension and preference favour about
  55 to 70 ([Dyson 2001][dyson2001], [Dyson 2004][dyson2004]); 80 is
  WCAG 1.4.8's ceiling. The floor of 45 and the phone's range are
  provisional. The top is a ruling: `rulings.md` sets 45 to 80 at 36 em.
  The skill's `checks.md` says no line over 75, which disagrees with it
  (`audit.md`, Where the Skill Disagrees With Itself).

### M2. Body Type: Size, X-Height, Leading, Paragraph Gap

- **Takes.** The body style, and one prose block of three lines or more
  set in it.
- **Computes.**
  - `size_px`: the body size.
  - `xheight_px`: on a canvas, set `ctx.font` to the body style's
    `font-style font-weight font-size font-family` and read
    `ctx.measureText("x").actualBoundingBoxAscent`.
  - `xheight_deg`: `xheight_px` times 0.0213 at the desk (the CSS
    reference pixel, a 96 dpi pixel at 71 cm) and times 0.026 at the
    phone (a 0.166 mm pixel at 36 cm).
  - `leading`: the distance between the tops of the block's first two
    lines over `size_px`.
  - `para_gap`: over pairs of adjacent prose blocks that are `p`, the
    median of `next.top - prev.bottom`, over the line distance.
- **Threshold.** `size_px` at least 16; `xheight_px` at least 8 and
  9.4 as the target; `leading` 1.4 to 1.7; `para_gap` at least 0.5.
- **Standing.** Study for the x-height: reading is fluent from about
  0.2 to 2 degrees of x-height ([Legge 2011][legge2011]), and 9.4 px is
  0.2 degrees at the desk. Larger text read better up to 18 points in
  one eye-tracking study ([Rello 2016][rello2016]). 16 px as a floor is
  provisional (it is the browser's default, and about 0.17 degrees for
  a face whose x-height is half its size). Leading: 1.5 is WCAG 1.4.8;
  the range is provisional. `gate.js` holds 15 px by ruling.

### M3. Type Scale

- **Takes.** Every visible text run of the page's own words, with its
  computed `font-size` rounded to 0.5 px, weight, style and first
  family, and its character count.
- **Computes.** `sizes`: the sizes that set at least 0.5% of characters
  or any `h1` to `h4`, ascending. `steps`: the ratio of each size to the
  one below. `near_pairs`: adjacent sizes whose ratio is under 1.12 and
  whose runs do not differ in weight by 200 or more, in style or in
  family. `rank_breaks`: each pair of heading levels present (and the
  lowest heading against body) where the higher is not larger by a ratio
  of 1.12, nor equal in size and heavier by 100 or more, nor in another
  style or family.
- **Threshold.** `sizes` at most 6; `near_pairs` and `rank_breaks`
  empty.
- **Standing.** Provisional. No study sets a number of steps; the
  ratio is the smallest step of the common typographic scales (a major
  second, 1.125).

### M4. The First Screen's Budget

- **Takes.** The first screen at each window; the `h1`; the lede (the
  first `p` after the `h1`, or `.lede`); an optional selector for the
  ask or standing line (default `[data-ask]`).
- **Computes.** A word is on the first screen when its rect's top is at
  or above the window's height less 4 px and its bottom is below 0.
  - `words_first`, and of them `words_title`, `words_lede`,
    `words_chrome`, `words_figure` (inside `svg` or `figure`) and
    `words_own` (the rest).
  - `chrome_word_share`: `words_chrome` over `words_first`.
  - `chrome_area_share`: the area of the union of chrome elements'
    rects inside the window, over the window's area.
  - `title_top`, `title_bottom`: the `h1`'s edges as fractions of the
    window's height.
  - `ask_inside`: whether the ask's rect lies wholly inside the window;
    `"unmarked"` where the selector finds nothing.
  - `fold_cross`: whether any visible `p`, `h1` to `h4`, `li`, `figure`,
    `svg`, `img`, `table` or `pre` in the root has its top above the
    window's height less 8 px and its bottom below it plus 8 px.
  - `fold_band_ink` (from the screenshot): in the bottom 24 rows, the
    share of pixels more than 10 units of Lab distance from the ground.
- **Threshold.** Desk, a page to read: `words_own` at most 75;
  `chrome_word_share` under 0.15; `chrome_area_share` under 0.10;
  `ask_inside` true where the page asks something; `fold_cross` true or
  `fold_band_ink` over 0.02.
- **Standing.** Provisional, from the first-screen findings (57% of
  viewing time above the fold, [NN/g 2018][nng-scroll]) and the skill's
  ruling that what helps a reader move takes next to none of the first
  screen. `first.js` decides where the explanation starts.

### M5. Glance Words

- **Takes.** Every visible word on the first screen, chrome included,
  with its drawn `font-size` (for text in an SVG, its rect's height over
  1.15) and its rect.
- **Computes.** Sort by size rounded to a whole pixel, largest first;
  then by line top; then by left. `glance_20` is the first 20 words,
  `glance_40` the first 40, each written with " / " between runs of
  different size. `title_whole`: whether every word of the `h1` is in
  `glance_20`. `title_words`: the `h1`'s word count.
- **Threshold.** `title_whole` true; `title_words` 3 to 8.
- **Standing.** Twenty words is five seconds at 238 words a minute
  ([Brysbaert 2019][brysbaert2019]): study. That a reader takes the
  largest words first is provisional. The skill's ruling is a title of
  three to six words.

### M6. The Skim Layer

- **Takes.** The root, in document order, with folds closed.
- **Computes.** A list of items, each with a kind and its words:
  - `title`: the `h1`. `lede`: as M4.
  - `heading`: each `h2` to `h4`.
  - `opening`: for each stretch between two headings, the first
    sentence of its first prose block: the text up to the first full
    stop, question mark or exclamation mark that is followed by a space
    or the block's end and comes after at least 20 characters.
  - `marked`: each run inside a prose block set in `strong`, `b`, `em`,
    `i` or `mark` that is not the whole block.
  - `caption`: each `figcaption` and table `caption`.
  - `summary`: each `details > summary`.

  Then `core_words` (title, lede, headings), `layer_words` (all items),
  `heading_words` (a list), `topic_headings` (headings of one or two
  words), `twin_headings` (headings sharing their first two words),
  `long_openings` (openings over 30 words) and `max_between` (the most
  of the page's own words between two headings).
- **Threshold.** `core_words` 40 to 120; `layer_words` at most 350;
  every heading 3 to 12 words; `topic_headings`, `twin_headings` and
  `long_openings` empty; `max_between` at most 400.
- **Standing.** 120 words is thirty seconds at reading pace (study);
  350 is thirty seconds at the pace readers skim at, with less
  understood ([Rayner 2016][rayner2016]); both budgets, the heading
  lengths and the 30-word opening are provisional. 400 matches the
  skill's ruling in `walls.js`.

### M7. Emphasis Ratio

- **Takes.** Every prose block's words.
- **Computes.** A word is marked when it sits in `strong`, `b`, `em`,
  `i`, `mark` or `u`, or in a run whose weight is 200 or more over the
  body weight, or italic where the body is upright, or in a colour other
  than the body colour and not a link. `marked_share`: marked words over
  prose words. `link_share`: link words over prose words.
  `caps_runs`: runs of more than 4 consecutive words drawn in capitals
  (by `text-transform` or as typed) inside prose blocks. `italic_runs`:
  italic runs over 60 words outside the lede. `loud_blocks`: prose
  blocks more than half marked.
- **Threshold.** `marked_share` at most 0.10; `caps_runs`,
  `italic_runs` and `loud_blocks` empty.
- **Standing.** Provisional. One experiment found marking helped recall
  when 5% of a text was marked and not when half was
  ([Lorch 1995][lorch1995]); 10% sits near the working end of that
  range.

### M8. Proximity Ratio

- **Takes.** Every `h2` to `h4` in the root, with the nearest visible
  block that ends above it and the nearest that starts below it; every
  `figcaption` with its figure's drawing and the next block.
- **Computes.** For a heading, `above = h.top - prev.bottom` and
  `below = next.top - h.bottom`, from client rects;
  `ratio = above / below`. `tied_share`: headings whose ratio is at
  least 1.5, over all headings. `loose_captions`: captions farther from
  their drawing than from the next block. `part_gap_ratio`: the median
  `above` of `h2`s over the median gap between adjacent paragraphs.
- **Threshold.** `tied_share` at least 0.9; `loose_captions` empty;
  `part_gap_ratio` at least 1.5.
- **Standing.** The direction is replicated (grouping by proximity,
  [Wagemans 2012][wagemans2012]) and matches the skill's ruling that
  each gap above a thing is larger than the gap below it. 1.5 is
  provisional.

### M9. Alignment Edges

- **Takes.** At the desk, every visible `p`, `h1` to `h4`, `ul`, `ol`,
  `figure`, `table`, `pre`, `blockquote`, `details`, and each `svg` or
  `img` not inside a figure, in the root. Leave out blocks whose text is
  centred and whose box is centred on the root's axis within 2 px.
- **Computes.** Round each block's left edge to 2 px. `edges`: the
  distinct lefts that each hold at least 5% of the blocks.
- **Threshold.** `edges` at most 2.
- **Standing.** Fewer alignment points went with higher rated appeal
  ([Miniukovich 2015][miniukovich2015]): study for the direction, 2 is
  provisional. `column.js` is stricter and decides for a page to read.

### M10. Lightness Contrast of Body Text

- **Takes.** The body colour and the colour painted behind body text,
  as `words.js` finds it; the body weight.
- **Computes.** `wcag`: the WCAG 2 ratio. With each channel c in 0 to
  1, `lin(c) = c / 12.92` where c is at most 0.04045, else
  `((c + 0.055) / 1.055) ^ 2.4`; `L = 0.2126 R + 0.7152 G + 0.0722 B`
  over the linear channels; `ratio = (L_hi + 0.05) / (L_lo + 0.05)`.
  `apca`: the lightness contrast Lc of the APCA method, computed with
  the reference code (`apca-w3`), text against ground. `thin_on_dark`:
  whether the ground is darker than the text and the body weight is
  under 400.
- **Threshold.** `wcag` at least 4.5, and 7 where the skill asks AAA.
  `apca` is reported, with 75 as the method's own floor for body text;
  `thin_on_dark` is reported.
- **Standing.** The WCAG ratio is a standard. APCA is a draft method
  for a future WCAG, not a standard, and its makers and critics
  disagree; it is reported because the WCAG ratio is known to misjudge
  light text on dark grounds. That dark-on-light reads better than the
  reverse is a study finding ([Piepenbrock 2013][piepenbrock2013]).

### M11. Paragraph and Part Statistics

- **Takes.** The page's own words by paragraph and by part (the stretch
  under each `h2`), folds closed.
- **Computes.** `words_total`; `read_minutes`: `words_total / 238`;
  `para_median`, `para_max`; `part_words` (a list); `list_share` and
  `table_share`: the share of characters in `li` and in `td` or `th`.
- **Threshold.** `para_median` at most 80; `para_max` at most 150;
  every part at most 300 outside its folds.
- **Standing.** 300 a part is the skill's ruling. The paragraph limits
  are provisional.

### M19. Scent of Links and Folds

- **Takes.** Every `a` in the root that is not chrome, and every
  `details > summary`.
- **Computes.** `vague_links`: links whose whole name, lower-cased and
  trimmed of punctuation, is one of `here`, `click here`, `this`,
  `link`, `more`, `read more`, `learn more`, `see more`, `details`,
  `info`. `link_words_median`. `twin_links`: names shared by links to
  different addresses. `bare_summaries`: summaries under 3 or over 15
  words, or of one word such as `Notes`, `Details` or `More`.
- **Threshold.** `vague_links`, `twin_links` and `bare_summaries`
  empty; `link_words_median` 2 to 8.
- **Standing.** Provisional, from information foraging
  ([Pirolli 1999][pirolli1999]) and WCAG 2.4.4 (a link's purpose from
  its text), which is a standard at AA in context.

### M20. Setting of Running Text

- **Takes.** Every prose block's `text-align` and line count.
- **Computes.** `justified_share`: characters in blocks whose
  `text-align` is `justify`, over prose characters. `centred_long`:
  centred prose blocks of 4 lines or more.
- **Threshold.** `justified_share` 0; `centred_long` empty.
- **Standing.** No justified text is WCAG 1.4.8 (standard, at AAA).
  The limit on centred blocks is provisional.

### M21. Figure Census

- **Takes.** Every figure in the root: a `figure`, or an `svg`, `img`
  or `canvas` at least 96 px each way and not inside one.
- **Computes.** For each:
  - `caption`: its `figcaption`, or the nearest sibling within 24 px
    whose class holds `caption`; `caption_words`.
  - `label_min_px`: for an inline SVG, the smallest drawn size of its
    `text` (each text rect's height over 1.15).
  - `hues`: among the computed `fill` and `stroke` of its shapes, the
    colours whose saturation (max less min channel, over 255) is at
    least 0.25, counted in 30-degree bands of hue.
  - `legend_suspect`: three or more small marks (under 24 px each way)
    each followed by text, set apart from the drawing's other shapes.
  - `far_text`: take the figure's drawn words of four letters or more;
    find the first prose block that holds any of them; true when more
    than one block lies between it and the figure.
  - `bare_numbers`: runs at twice the body size or more that begin with
    a digit, whose nearest block holds no word saying where or when it
    was read (a date, a time, `read`, `measured`, `counted`, `as of`).
- **Threshold.** Every figure has a caption of 5 to 40 words;
  `label_min_px` at least 12; `hues` at most 7; `far_text` false.
  `legend_suspect` and `bare_numbers` are reported for a person or a
  viewer to look at.
- **Standing.** A caption that states the point: study
  ([Borkin 2016][borkin2016], [Stokes 2022][stokes2022]). 12 px is the
  skill's ruling. Seven hues is provisional, from the finding that only
  five to seven colours are told apart at a glance
  ([Healey 1996][healey1996]). Words beside their picture: replicated
  ([Mayer 2021][mayer2021]).

### M22. Wayfinding

- **Takes.** The page at each window, at its top and scrolled to half
  its height.
- **Computes.** `screens`: `scrollHeight / innerHeight`. `h1_count`.
  `skipped_levels`: headings more than one level below the heading
  before them. `h2_linkable`: the share of `h2`s with an `id` or inside
  a section with one. `outline`: whether a `nav` holds three or more
  links to ids on this page. `position_cue`: whether any fixed or
  sticky element's text differs between the two scroll positions, or
  any element carries `aria-current`. `pages_thread`: whether a run of
  links marks one with `aria-current="page"`.
- **Threshold.** `h1_count` 1; `skipped_levels` empty; `h2_linkable` 1.
  Where `screens` passes 6 at the desk, `outline` and `position_cue`
  are reported.
- **Standing.** The heading rules are standard practice under WCAG
  1.3.1 and 2.4.6. The 6 screens is provisional, and the cue is
  reported rather than failed because the skill rules that a page read
  in one scroll carries no row of stops; the evidence for an overview
  on long pages is in `rubric.md`, R8.

### M23. Disclosure

- **Takes.** Every `details` closed at load; the page's `message.md`
  where one is given.
- **Computes.** `fold_count`. `folded_share`: words inside closed
  folds, summaries aside, over all words with folds open.
  `message_terms_out`: of the words of five letters or more in the
  message's three lines, stop words aside, the share whose first five
  letters start some word outside every closed fold.
- **Threshold.** `message_terms_out` at least 0.9. `folded_share` is
  reported.
- **Standing.** Provisional.

### M24. Table Census

- **Takes.** Every `table` in the root.
- **Computes.** `rows`, `cols`. `headed`: it has `th` cells.
  `numeric_cols`: columns where at least 80% of body cells match a
  number with an optional unit. `ragged_numbers`: numeric columns not
  right-aligned, or set without tabular figures
  (`font-variant-numeric` lacks `tabular-nums` and the face is not
  monospaced). `prose_cells`: cells over 25 words.
- **Threshold.** `headed` true; `ragged_numbers` and `prose_cells`
  empty.
- **Standing.** Header cells are WCAG 1.3.1 (standard). Right-aligned
  numbers in tabular figures are long practice in table design; marked
  provisional because no study was found that tests it on screens.

### M26. Motion Census

- **Takes.** The page, loaded fresh, at 2 s and 5 s after its `load`
  event; then loaded again with `prefers-reduced-motion: reduce`.
- **Computes.** At each time, `running`: the count of
  `document.getAnimations()` whose `playState` is `running`; `endless`:
  those whose computed timing has infinite iterations; `autoplay`:
  `video[autoplay]`, `audio[autoplay]` and `marquee`. `still_frame`:
  whether two screenshots a second apart, at 5 s and 6 s, are equal
  pixel for pixel. `cls`: the sum of `layout-shift` entries without
  recent input. `sticky_share`: after scrolling one window down, the
  summed height of visible `fixed` and `sticky` elements over the
  window's height. With reduced motion, `running_reduced` at 0.5 s.
- **Threshold.** At 5 s `running`, `endless` and `autoplay` are 0 and
  `still_frame` is true; `cls` under 0.02; `running_reduced` 0;
  `sticky_share` under 0.10.
- **Standing.** Moving content that lasts over 5 s must be pausable
  (WCAG 2.2.2, standard); nothing moving at rest and the shift budget
  are the skill's rulings; the sticky limit is provisional.

### M27. One Kind, One Look

- **Takes.** In the root, the visible elements of each kind: `h2`,
  `h3`, `h4`, `figcaption`, `summary`, `th`, `blockquote`, `strong`,
  and `a` inside prose blocks.
- **Computes.** For each kind, the distinct signatures of first family,
  size, weight, style, colour, `text-transform` and
  `text-decoration-line`, leaving out signatures seen once among five
  or more. `kinds_split`: kinds with more than one signature (more than
  two for `a`).
- **Threshold.** `kinds_split` empty.
- **Standing.** Provisional, from the consistency heuristic and one
  study of inconsistent pages ([Ozok 2000][ozok2000]).

## Measures From a Screenshot

Each takes a PNG of the first screen at each window, and where it says
so of the whole page, at device scale 1. The code is Python with
`numpy`, `Pillow`, `scipy.ndimage` and `opencv`.

### M12. Blur Masses and Competing Emphases

- **Takes.** The first screen's picture; from the DOM, the rects of the
  `h1`, the lede, the main figure (the first figure of M21) and the
  union of chrome.
- **Computes.**
  1. Convert to CIE L\*a\*b\*. `d` is each pixel's Euclidean distance
     from `ground_lab`.
  2. Blur `d` with a Gaussian of sigma 12 px.
  3. A mass is a connected region (8-connected) where the blurred `d`
     is over 6, with an area of at least 0.3% of the picture.
  4. A mass's `loudness` is the 99th percentile of the blurred `d`
     inside it; its `box` is its bounding box.
  5. `masses`: their count. `leader`: the loudest. `competing`: the
     masses whose loudness is at least half the leader's, the leader
     included. `leader_is`: which of the four rects the leader's box
     overlaps most by area, or `other`.
- **Threshold.** `masses` 2 to 7; `competing` at most 3; `leader_is`
  is `h1` or `figure`.
- **Standing.** Provisional throughout. The grounds are that first
  impressions are carried by the blurred layout
  ([Thielsch 2012][thielsch2012]) and that a unique feature stops being
  found at a glance as more things share it ([Wolfe 2017][wolfe2017]).
  Sigma, the cut at 6 and the half-loudness rule are choices to
  calibrate.

```python
import numpy as np
from PIL import Image
from scipy import ndimage
from skimage.color import rgb2lab

def blur_masses(path, sigma=12.0, cut=6.0, min_share=0.003):
    rgb = np.asarray(Image.open(path).convert("RGB"))
    q = (rgb >> 3).reshape(-1, 3)
    keys, counts = np.unique(q, axis=0, return_counts=True)
    ground = (keys[counts.argmax()].astype(np.uint8) << 3) + 4
    lab = rgb2lab(rgb / 255.0)
    ground_lab = rgb2lab(ground.reshape(1, 1, 3) / 255.0)[0, 0]
    d = np.sqrt(((lab - ground_lab) ** 2).sum(axis=2))
    blurred = ndimage.gaussian_filter(d, sigma)
    labels, n = ndimage.label(blurred > cut, structure=np.ones((3, 3)))
    masses = []
    for i, box in enumerate(ndimage.find_objects(labels), start=1):
        inside = labels[box] == i
        if inside.sum() < min_share * d.size:
            continue
        loud = float(np.percentile(blurred[box][inside], 99))
        masses.append({"box": [box[1].start, box[0].start,
                               box[1].stop, box[0].stop],
                       "loudness": loud})
    masses.sort(key=lambda m: -m["loudness"])
    top = masses[0]["loudness"] if masses else 0.0
    return {"masses": len(masses),
            "competing": sum(m["loudness"] >= 0.5 * top for m in masses),
            "all": masses}
```

### M13. Saliency Share

- **Takes.** The first screen's picture and the four rects of M12.
- **Computes.** A predicted-attention map from a model trained on
  designs: UMSI (AIM's `m9`) or the multi-duration model at 0.5, 3 and 5
  seconds (AIM's `m30`), scaled to sum to 1. `share_title`,
  `share_lede`, `share_figure`, `share_chrome`: the map's sum inside
  each rect. `peak_in`: the rect holding the map's maximum, or `other`.
  Where no such model can be installed, OpenCV's spectral-residual
  static saliency stands in and the result is marked low confidence.
- **Threshold.** Title, lede and figure together at least 0.5;
  `share_chrome` at most 0.15; `peak_in` is `h1` or `figure`.
- **Standing.** Provisional, and reported beside M12, never alone.
  These models predict where people look on designs and interfaces
  moderately well ([Fosco 2020][fosco2020], [Jiang 2023][ueyes]); none
  was trained on pages like these.

### M14. Contour Density

- **Takes.** The first screen's picture, and the whole page's.
- **Computes.** As the Aalto Interface Metrics code does: convert to
  grey; `cv2.GaussianBlur` with a kernel size of `(0, 0)` and sigma 2;
  `cv2.Canny` with thresholds 28.05 and 68.85 at the desk (50 and 50 at
  the phone); `contour_density` is the count of non-zero pixels over all
  pixels.
- **Threshold.** Under 0.0297 is sparse, 0.0297 to 0.0494 fair, 0.0495
  and over dense. The first screen fails when dense.
- **Standing.** Study: the bands are AIM's, the thirds of its reference
  set of interfaces ([AIM][aim]); edge density tracks rated clutter
  ([Rosenholtz 2007][rosenholtz2007]) and appeal
  ([Miniukovich 2015][miniukovich2015]). Whether "dense" is the right
  line for a page to read is provisional.

### M15. Compressed Size a Pixel

- **Takes.** The first screen's picture.
- **Computes.** `png_bpp`: the bytes of the picture saved as a 24-bit
  PNG, over its pixels. `jpeg_bpp`: the same saved as JPEG at quality
  70.
- **Threshold.** None; reported.
- **Standing.** File size after compression tracks rated visual
  complexity ([Tuch 2009][tuch2009], [Miniukovich 2015][miniukovich2015]).
  AIM reports the raw sizes; dividing by pixels, so that windows of two
  sizes compare, is done here.

### M16. Items on the First Screen

- **Takes.** The first screen's DOM.
- **Computes.** `items`: visible elements on the first screen that
  hold a text node of their own with a word in it, plus each visible
  `img`, `svg`, `canvas` and `video`. `groups`: M12's `masses`.
  `items_per_group`.
- **Threshold.** `items` at most 25 on a page to read (provisional).
  An interface is reported, not failed.
- **Standing.** Search time on character displays rose with the number
  of groups and their size ([Tullis 1983][tullis1983]): study for the
  direction. Counts of page elements predicted rated complexity
  ([Reinecke 2013][reinecke2013]).

### M17. Colourfulness

- **Takes.** The first screen's picture as R, G, B in 0 to 255.
- **Computes.** `rg = R - G`; `yb = 0.5 (R + G) - B`;
  `M = sqrt(sd(rg)^2 + sd(yb)^2) + 0.3 sqrt(mean(rg)^2 + mean(yb)^2)`.
- **Threshold.** None; reported, with the authors' bands: about 15 is
  slightly colourful, 33 moderately, 45 averagely, 59 quite, 82 highly.
- **Standing.** Study: the measure matched people's ratings of
  colourfulness ([Hasler 2003][hasler2003]) and was the strongest term
  in a model of rated colourfulness of websites (r of 0.71,
  [Reinecke 2013][reinecke2013]). Preferred colourfulness varies by
  viewer, so no line is drawn.

### M18. Hue Clusters and the Accent's Share

- **Takes.** The first screen's picture.
- **Computes.** Drop pixels within 5 units of Lab distance of the
  ground. Of the rest, a pixel is chromatic when its HSV saturation is
  at least 0.25 and its value at least 0.2. Bin chromatic pixels by hue
  in 24 bands of 15 degrees; join adjacent non-empty bands (hue wraps
  round); a cluster counts when it holds at least 0.5% of all pixels.
  `hue_clusters`: their count. `chromatic_share`: chromatic pixels over
  all pixels. `accent_share`: the largest cluster's pixels over all
  pixels.
- **Threshold.** `hue_clusters` at most 3; `accent_share` under 0.10.
- **Standing.** Provisional. A tinted ground is left out so that a
  page's own ground colour is not counted as its accent.

### M25. State by Colour Alone

- **Takes.** State marks: visible elements at most 32 px each way with
  a fill other than the ground, and elements with `data-state` or a
  class holding `state`, `status` or `badge`. Their fill colours.
- **Computes.** Cluster the fills (Lab distance under 5 is one
  colour). Simulate protanopia and deuteranopia on each with the
  matrices of Machado and others at full severity, applied to linear
  RGB. `merged_pairs`: pairs of colours at least 20 apart in Lab as
  drawn and under 12 apart under either simulation. `wordless`: state
  marks with no word in the same line box or parent.

  ```text
  protanopia     0.152286  1.052583 -0.204868
                 0.114503  0.786281  0.099216
                -0.003882 -0.048116  1.051998
  deuteranopia   0.367322  0.860646 -0.227968
                 0.280085  0.672501  0.047413
                -0.011820  0.042940  0.968881
  ```

- **Threshold.** `merged_pairs` and `wordless` empty.
- **Standing.** Colour is never the only sign of a state: WCAG 1.4.1
  (standard) and the skill's ruling ("every state is a colour and always
  a word"). The simulation is a study's model
  ([Machado 2009][machado2009]); check the matrices against its table
  before use. The distances 20 and 12 are provisional.

### M28. The Viewers' Stimuli

- **Takes.** The first screen's picture at each window; the whole
  page's pictures, a window at a time, as `cold-read.md` shoots them;
  M5 and M6.
- **Computes.**
  - `glance.png`: the first screen reduced by 4 with area averaging
    (`Image.reduce(4)`), so 360 by 225 at the desk.
  - `glance.txt`: `glance_20`; and `glance_40` for the retry.
  - `skim-NN.png`: each window of the whole page reduced by 2.
  - `skim.txt`: M6's items in page order, each on a line with its kind,
    cut at 350 words, with the count cut.
- **Threshold.** None. Check on one page that body text cannot be read
  in `glance.png` and the title can; where the title cannot, reduce by
  3.
- **Standing.** Provisional: built for this rubric so that a model,
  which reads every word of a full picture, is given what a person
  could take in.

## Calibrating

A provisional threshold is a guess until it sorts pages the person has
already judged. The skill's files name them: the pages he loved (the
proposal, the tour, the site of several pages, the tracker, the
diagnosis, the proposal for buy-in) and the pages he turned down for
how they read or looked (the five of 15 November, the three of 13
December, the proposal of 15 December).

1. Run every measure on each, at both windows and both looks.
2. For each provisional threshold, list which loved pages fail and
   which turned-down pages pass.
3. Move a threshold only to stop failing a loved page. A measure that
   cannot tell the two sets apart at any value is reported as telling
   nothing, and dropped from scoring.
4. Keep the table of runs beside the measures, so the next change to a
   threshold is made against it.

Eleven or so pages is a small set, and one man's verdicts: enough to
catch a threshold that is plainly wrong, not enough to tune one finely.

[aim]: https://github.com/aalto-ui/aim
[borkin2016]: https://doi.org/10.1109/TVCG.2015.2467732
[brysbaert2019]: https://doi.org/10.1016/j.jml.2019.104047
[dyson2001]: https://doi.org/10.1006/ijhc.2001.0458
[dyson2004]: https://doi.org/10.1080/01449290410001715714
[fosco2020]: https://doi.org/10.1145/3379337.3415825
[hasler2003]: https://doi.org/10.1117/12.477378
[healey1996]: https://doi.org/10.1109/VISUAL.1996.568118
[legge2011]: https://doi.org/10.1167/11.5.8
[lorch1995]: https://doi.org/10.1006/ceps.1995.1003
[machado2009]: https://doi.org/10.1109/TVCG.2009.113
[mayer2021]: https://doi.org/10.1017/9781316941355
[miniukovich2015]: https://doi.org/10.1145/2702123.2702575
[nng-scroll]: https://www.nngroup.com/articles/scrolling-and-attention/
[ozok2000]: https://doi.org/10.1080/001401300184332
[piepenbrock2013]: https://doi.org/10.1080/00140139.2013.790485
[pirolli1999]: https://doi.org/10.1037/0033-295X.106.4.643
[rayner2016]: https://doi.org/10.1177/1529100615623267
[reinecke2013]: https://doi.org/10.1145/2470654.2481281
[rello2016]: https://doi.org/10.1145/2858036.2858204
[rosenholtz2007]: https://doi.org/10.1167/7.2.17
[stokes2022]: https://arxiv.org/abs/2208.01780
[thielsch2012]: https://doi.org/10.1080/00140139.2012.665496
[tuch2009]: https://doi.org/10.1016/j.ijhcs.2009.04.002
[tullis1983]: https://doi.org/10.1177/001872088302500604
[ueyes]: https://doi.org/10.1145/3544548.3581096
[wagemans2012]: https://doi.org/10.1037/a0029333
[wolfe2017]: https://doi.org/10.1038/s41562-017-0058
