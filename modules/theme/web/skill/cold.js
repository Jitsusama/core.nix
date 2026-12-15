// The cold read's instrument (cold-read.md; checks.md, The Gate), beside
// walls.js and run the same way: whole, as one expression in the page, after
// seen.js, at a desk's window and again at a phone's. It came from what Joel
// said on 15 December 2026 of a proposal that had passed every probe here:
// "i have tried reading that site and it is written and presented so
// poorly, I have no clue what it is trying to say" (rulings.md, A Page to
// Read). Every other probe measures how a page is drawn. None could say
// what a reader would take from it, and the readers this skill then asked
// for were handed a page a part at a time by the session that wrote it.
//
// So this one judges nothing. It reads from the page as drawn what three
// readers who know nothing of it are each given, so no builder chooses
// what a reader sees, and hands each back as a file the browser saves,
// since a page's words run past what an eval may answer. Each is named
// for the page, by its address's last step, and the window's width, so
// two pages read in one sitting don't save over each other. For a page
// at `/reviews/` read at a desk's window:
//
// - `cold-reviews-first-1440.txt`: the words drawn in the window before
//   any scroll, a line for each block, in order. The first reader gets
//   these at both windows, with each window's picture, and nothing else.
// - `cold-reviews-headings-1440.txt`: the title and every heading under
//   it, in order. The second reader gets these alone.
// - `cold-reviews-whole-1440.txt`: every word drawn on the page, in
//   order, a heading marked as Markdown marks one and a drawing by its
//   name. The third reader gets these and the whole page's pictures.
// - `cold-reviews-openers-1440.txt`: each part's heading with the first
//   sentence under it, for the builder to hold against "a part's first
//   sentence is its point". No reader is given it.
//
// It answers with the files' names and what each holds, and leaves the
// same on the page as `webSkill.cold` for a browser that saves nothing.
//
// A closed fold's words aren't on the page until a reader opens it, and
// words for a screen reader alone or not drawn at all aren't read, as
// walls.js reads a page. A drawing's own words are read, since a reader
// of the picture reads them. A line whose first words stand in the window
// is given whole, though it may run on under it: the picture shows where
// it was cut. It ends without a semicolon, since an eval asked for one
// expression answers nothing for a statement.
(() => {
  const page = document;
  const root = page.documentElement;

  const said = (text) => text.replace(/\s+/gu, " ").trim();
  const counted = (text) => (text.match(/\S*[\p{L}\p{N}]\S*/gu) ?? []).length;
  // A closed fold's words aren't drawn, so this leaves them out with the rest.
  const shown = (element) => element.checkVisibility({ visibilityProperty: true });
  const forEarsOnly = (element) => globalThis.webSkill.forEarsOnly(element, root);
  // What holds words nobody reads on the page: a script's, a sheet's, and
  // a drawing's name for a screen reader, which names it below instead.
  const unread = "script, style, template, noscript, title, desc";
  const read = (holder) =>
    holder.closest(unread) === null && shown(holder) && !forEarsOnly(holder);

  // The box a run of words is a line of: the nearest thing laid out as a
  // block, a list's row, a table's cell or a drawing's own line of text.
  const inline = (laid) => ["inline", "contents", "ruby"].some((kind) => laid.startsWith(kind));
  const block = (holder) => {
    for (let at = holder; at !== null && at !== page.body; at = at.parentElement) {
      if (at.localName === "text" || !inline(getComputedStyle(at).display)) {
        return at;
      }
    }
    return page.body;
  };
  // Whether a run of words starts inside the window before any scroll.
  const starts = (node) => {
    const range = page.createRange();
    range.selectNodeContents(node);
    const [line] = range.getClientRects();
    if (line === undefined) {
      return false;
    }
    const top = line.top + scrollY;
    const left = line.left + scrollX;
    return top >= 0 && top + line.height <= innerHeight && left < innerWidth && left >= 0;
  };
  const marks = { h1: "# ", h2: "## ", h3: "### ", h4: "#### ", summary: "[fold] " };
  const drawings = "svg, img, canvas, video";
  const named = (drawing) =>
    said(
      drawing.getAttribute("aria-label") ??
        drawing.querySelector(":scope > title")?.textContent ??
        drawing.getAttribute("alt") ??
        "",
    );

  // The page's words in order, gathered into lines by the block each is in.
  const lines = [];
  let line = null;
  const walker = page.createTreeWalker(page.body, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    if (node.nodeType === Node.ELEMENT_NODE) {
      const outermost = node.matches(drawings) && node.parentElement.closest(drawings) === null;
      if (outermost && read(node)) {
        const { width, height, top } = node.getBoundingClientRect();
        // A mark beside a word is no drawing a reader is told of.
        if (width >= 96 && height >= 96) {
          line = null;
          lines.push({
            at: node,
            words: `[drawing${named(node) === "" ? "" : `: ${named(node)}`}]`,
            first: top + scrollY < innerHeight,
            drawn: true,
          });
        }
      }
    } else if (said(node.textContent) !== "" && read(node.parentElement)) {
      const holder = block(node.parentElement);
      if (line === null || line.at !== holder) {
        const heading = node.parentElement.closest("h1, h2, h3, h4, summary");
        line = {
          at: holder,
          words: "",
          first: starts(node),
          mark: heading === null ? "" : marks[heading.localName],
          heading,
        };
        lines.push(line);
      }
      line.words = said(`${line.words} ${node.textContent}`);
    }
  }

  const written = (one) => (one.drawn ? one.words : `${one.mark}${one.words}`);
  const headed = (one, names) => one.heading?.matches(names) ?? false;

  // Each part's heading and the first sentence a reader meets under it: the
  // first line of four words or more that is no heading, label or drawing.
  const openers = [];
  let part = null;
  for (const one of lines) {
    if (headed(one, "h2")) {
      part = { heading: one.words, opens: "" };
      openers.push(part);
    } else if (part !== null && part.opens === "" && !one.drawn && one.mark === "") {
      const within = one.at.closest("figure, svg, nav, dl, table, footer") !== null;
      if (!within && counted(one.words) >= 4) {
        [part.opens] = one.words.split(/(?<=[.!?])\s+(?=["'\p{Lu}\p{N}])/gu);
      }
    }
  }

  const whole = lines.map(written);
  const given = {
    first: lines.filter((one) => one.first).map(written),
    headings: lines.filter((one) => headed(one, "h1, h2, h3")).map(written),
    whole,
    openers: openers.map((one) => `${one.heading}\n    ${one.opens}`),
  };
  globalThis.webSkill.cold = given;

  // Each as a file the browser saves, a blank line between the whole
  // page's blocks so a reader sees where one ends.
  const steps = location.pathname.split("/").filter((step) => step !== "");
  const last = steps.filter((step) => !step.startsWith("index.")).at(-1) ?? "home";
  const [stem] = last.split(".");
  const here = stem.replace(/[^\w-]+/gu, "-");
  const saved = [];
  for (const [name, text] of Object.entries(given)) {
    const file = `cold-${here}-${name}-${innerWidth}.txt`;
    const link = page.createElement("a");
    link.href = URL.createObjectURL(
      new Blob([`${text.join(name === "whole" ? "\n\n" : "\n")}\n`], { type: "text/plain" }),
    );
    link.download = file;
    link.click();
    URL.revokeObjectURL(link.href);
    saved.push(`${file}: ${text.length} lines`);
  }
  const words = counted(whole.filter((text) => !text.startsWith("[drawing")).join(" "));
  return [`read at ${innerWidth} by ${innerHeight}, ${words} words on the page`, ...saved];
})()
