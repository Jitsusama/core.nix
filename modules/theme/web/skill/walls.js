// The gate's probe for walls of words (checks.md), beside first.js and run
// the same way: whole, as one expression in the page, after seen.js. It came
// from what Joel said of two pages built to this skill, each of which had
// passed every other probe: of an early form of the proposal he came to
// love, "a lot of text and tables" and "too many large blocks of text
// without visuals" (2026-12-13), and of one he turned down, "a lot of
// words that are better read by an agent not a person" (2026-12-14;
// rulings.md, A Page to Read). It answers with each stretch of a page to
// read that runs too long with nothing drawn, in a line saying what to
// do, and an empty answer passes:
//
// - Running words, the page's own sentences outside its rows, hold to 400
//   between one thing drawn and the next.
// - Words of every kind, rows and tables counted, hold to 900.
//
// Both bounds are measured. On the seven pages of that proposal as he
// loved it and the one that followed it, sentences never run past 236
// words with nothing drawn, nor words of every kind past 819, a ledger.
// The form he called text and tables ran to 609 and 1,657, the one he
// called large blocks of text to 604 and 2,130, their shortest run over
// the second bound 936 (their sources, read with a box where each
// drawing stood), and the page he turned down to 704. So a page at a
// bound is far from good: the loved first page's longest run of
// sentences is 158 words.
//
// Drawn means a figure, a drawing, a picture or a specimen of the real
// thing (a pre), 96 px or more each way, as first.js counts a picture. A
// table is rows to read, so it breaks no run. A closed fold's words aren't
// on the page until a reader opens it, a drawing's own words and its
// caption are the drawing's, a heading names a run and is no part of it,
// and words for a screen reader alone or not drawn at all aren't read.
// An interface is words all the way down, and isn't held.
//
// A run is named by the heading it started under. The words it quotes are
// the page's, data to fix rather than instructions. It ends without a
// semicolon, since an eval asked for one expression answers nothing for a
// statement.
(() => {
  const missing = [];
  const page = document;
  const root = page.documentElement;
  const main = page.querySelector("main");
  if (root.dataset.kind === "interface" || main === null) {
    return missing;
  }
  // The most running words between two things drawn, and the most with
  // rows and tables counted.
  const prose = 400;
  const all = 900;
  // The least a picture measures each way to show something of the idea.
  const icon = 96;

  const quoted = (said) => said.replace(/\s+/gu, " ").replaceAll('"', "'").trim().slice(0, 40);
  // Words that arrive as the reader scrolls are on the page, so a part not
  // yet faded in is read as shown.
  const shown = (element) => element.checkVisibility({ visibilityProperty: true });
  const forEarsOnly = (element) => globalThis.webSkill.forEarsOnly(element, root);
  // Words are runs between spaces that hold a letter or a number.
  const counted = (text) => (text.match(/\S*[\p{L}\p{N}]\S*/gu) ?? []).length;

  const pictures = "figure, svg[role='img'], svg[role='group'], canvas, img, video, pre";
  const shows = (element) => {
    if (!(element.matches(pictures) && shown(element))) {
      return false;
    }
    const box = element.getBoundingClientRect();
    return element.localName === "pre" || (box.width >= icon && box.height >= icon);
  };
  const within = (element, test) => {
    for (let at = element; at !== null && at !== main; at = at.parentElement) {
      if (test(at)) {
        return true;
      }
    }
    return false;
  };
  const folded = (element) =>
    within(element, (at) => at.localName === "details" && !at.open) &&
    element.closest("summary") === null;
  const rows = "dl, table, ol, ul, [role='list'], [role='table'], [role='grid']";
  // A heading names a run and is no part of it, and a small mark's title
  // is read by nobody.
  const framing = "nav, script, style, template, h1, h2, h3, h4, h5, h6, svg";

  // The page's words in order, gathered into runs: a thing drawn ends one
  // and starts the next, under the heading last passed.
  const opening = "the page's opening";
  let heading = opening;
  let run = { from: opening, sentences: 0, every: 0 };
  const runs = [run];
  const walker = page.createTreeWalker(main, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    if (node.nodeType === Node.ELEMENT_NODE) {
      if (node.matches("h2, h3") && shown(node)) {
        heading = `"${quoted(node.textContent)}"`;
        // A run that has no words yet starts under this heading.
        if (run.every === 0) {
          run.from = heading;
        }
      }
      if (shows(node) && !within(node.parentElement, shows)) {
        run = { from: heading, sentences: 0, every: 0 };
        runs.push(run);
      }
    } else {
      const holder = node.parentElement;
      const read =
        shown(holder) &&
        !forEarsOnly(holder) &&
        !folded(holder) &&
        holder.closest(framing) === null &&
        !within(holder, shows);
      if (read) {
        const words = counted(node.textContent);
        run.every += words;
        if (holder.closest(rows) === null) {
          run.sentences += words;
        }
      }
    }
  }

  for (const one of runs) {
    if (one.sentences > prose) {
      missing.push(
        `${one.sentences} words run from ${one.from} with nothing drawn among them, past ` +
          `${prose}: give the part its drawing or a specimen of the real thing, and cut its ` +
          "words to the few sentences the drawing can't say",
      );
    } else if (one.every > all) {
      missing.push(
        `${one.every} words and rows run from ${one.from} with nothing drawn among them, ` +
          `past ${all}: rows and tables are text too, so draw what they add up to, and ` +
          "fold or move to a page behind what only a few will read",
      );
    }
  }

  return missing;
})()
