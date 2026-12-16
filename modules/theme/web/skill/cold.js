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
// So this one judges nothing. It reads from the page as drawn what the
// readers who know nothing of it are each given, so no builder chooses
// what a reader sees, and hands each back as a file the browser saves,
// since a page's words run past what an eval may answer. Each is named
// for the page, by its address's last step, the window's width and a
// stamp of the page's words, eight letters that change when a word
// does. So two pages read in one sitting don't save over each other, a
// second run on changed words doesn't save beside the first under its
// name, and a record of a pass names the words that passed. For a page
// at `/reviews/` read at a desk's window:
//
// - `cold-reviews-first-1440-<stamp>.txt`: the words drawn in the window
//   before any scroll, a line for each block, in order. Each of the
//   first screen's readers gets these at both windows, with each
//   window's picture, and nothing else.
// - `cold-reviews-headings-1440-<stamp>.txt`: the title and every heading
//   under it, in order. The headings' reader gets these alone.
// - `cold-reviews-whole-1440-<stamp>.txt`: every word drawn on the page,
//   in order, a heading marked as Markdown marks one and a drawing by
//   `[drawing]`. The whole page's reader gets these and the whole
//   page's pictures.
// - `cold-reviews-openers-1440-<stamp>.txt`: each part's heading with the
//   first sentence under it, for the builder to hold against "a part's
//   first sentence is its point". No reader is given it.
//
// It answers with the stamp, the files' names and what each holds, and
// leaves the same on the page as `webSkill.cold` for a browser that
// saves fewer than four.
//
// A closed fold's words aren't on the page until a reader opens it, and
// words for a screen reader alone, words not drawn at all and words
// waiting off the page's edge, as a skip link does until it's focused,
// aren't read. Nor are words a sheet draws with `content`, which are no
// part of the page's text: the pictures alone hold those. A drawing's
// own words are read, since a reader of the picture reads them, and its
// name for a screen reader isn't, since no reader of the picture sees
// it. On the first screen a word is in the window when the whole box of
// its letters is, so a line the window's foot cuts through is under it, and a
// paragraph the foot crosses gives the words above it and no more. An
// interface has no message for a stranger to take, so it answers that
// and saves nothing (cold-read.md, What It Reads). It
// ends without a semicolon, since an eval asked for one expression
// answers nothing for a statement.
(() => {
  const page = document;
  const root = page.documentElement;
  if (root.dataset.kind === "interface") {
    return ["an interface isn't read cold: it has no message for a stranger to take"];
  }

  const said = (text) => text.replace(/\s+/gu, " ").trim();
  const counted = (text) => (text.match(/\S*[\p{L}\p{N}]\S*/gu) ?? []).length;
  // A closed fold's words aren't drawn, so this leaves them out with the rest.
  const shown = (element) => element.checkVisibility({ visibilityProperty: true });
  const forEarsOnly = (element) => globalThis.webSkill.forEarsOnly(element, root);
  // What holds words nobody reads on the page: a script's, a sheet's, and
  // a drawing's name for a screen reader.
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
  // A box set in a line as one piece, a tag or a chip, which stands apart
  // from the words before it though no space is written between them.
  const apart = (element) => getComputedStyle(element).display.startsWith("inline-");

  // Where a stretch of a run of words is drawn, each line of it a box,
  // measured from the page's top left before any scroll.
  const boxes = (node, from, to) => {
    const range = page.createRange();
    range.setStart(node, from);
    range.setEnd(node, to);
    return [...range.getClientRects()].map((box) => ({
      top: box.top + scrollY,
      foot: box.bottom + scrollY,
      left: box.left + scrollX,
      right: box.right + scrollX,
    }));
  };
  // Whether a box is on the page at all: a skip link waits above its top.
  const onPage = (box) => box.foot > 0 && box.right > 0;
  // Whether the whole of a line is in the window before any scroll.
  const inWindow = (box) =>
    box.top >= 0 && box.foot <= innerHeight && box.left >= 0 && box.left < innerWidth;
  // The words of a run that stand in the window: all of them where each
  // of its lines does, and where the window's foot crosses it, those above.
  const seen = (node) => {
    const text = node.textContent;
    const lines = boxes(node, 0, text.length);
    if (lines.every(inWindow)) {
      return text;
    }
    if (!lines.some(inWindow)) {
      return "";
    }
    return text.replace(/\S+/gu, (word, at) =>
      boxes(node, at, at + word.length).every(inWindow) ? word : "",
    );
  };
  const marks = { h1: "# ", h2: "## ", h3: "### ", h4: "#### ", summary: "[fold] " };
  const drawings = "svg, img, canvas, video";

  // The page's words in order, gathered into lines by the block each is
  // in, as they are written and as much of each as the window holds.
  const lines = [];
  let line = null;
  const walker = page.createTreeWalker(page.body, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    if (node.nodeType === Node.ELEMENT_NODE) {
      // A break, and a box set apart, part the words either side of them.
      if (line !== null && (node.localName === "br" || apart(node))) {
        line.written += " ";
        line.seen += " ";
      }
      const outermost = node.matches(drawings) && node.parentElement.closest(drawings) === null;
      if (outermost && read(node)) {
        const { width, height, top, bottom } = node.getBoundingClientRect();
        // A mark beside a word is no drawing a reader is told of.
        if (width >= 96 && height >= 96) {
          line = null;
          lines.push({
            at: node,
            written: "[drawing]",
            seen: bottom + scrollY > 0 && top + scrollY < innerHeight ? "[drawing]" : "",
            mark: "",
            drawn: true,
          });
        }
      }
    } else if (said(node.textContent) === "") {
      // Space between two runs is the space between their words.
      if (line !== null) {
        line.written += " ";
        line.seen += " ";
      }
    } else if (read(node.parentElement)) {
      const drawn = boxes(node, 0, node.textContent.length);
      if (drawn.some(onPage)) {
        const holder = block(node.parentElement);
        if (line === null || line.at !== holder) {
          const heading = node.parentElement.closest("h1, h2, h3, h4, summary");
          line = {
            at: holder,
            written: "",
            seen: "",
            mark: heading === null ? "" : marks[heading.localName],
            heading,
          };
          lines.push(line);
        }
        line.written += node.textContent;
        line.seen += seen(node);
      }
    }
  }
  for (const one of lines) {
    one.words = said(one.written);
    one.inWindow = said(one.seen);
  }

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

  const whole = lines.map((one) => `${one.mark}${one.words}`);
  const given = {
    first: lines.filter((one) => one.inWindow !== "").map((one) => `${one.mark}${one.inWindow}`),
    headings: lines.filter((one) => headed(one, "h1, h2, h3")).map((one) => `${one.mark}${one.words}`),
    whole,
    openers: openers.map((one) => `${one.heading}\n    ${one.opens}`),
  };
  // A stamp of the page's words: eight letters that change when one does.
  let sum = 7;
  for (const letter of whole.join("\n")) {
    sum = (sum * 131 + letter.codePointAt(0)) % 4294967291;
  }
  const stamp = sum.toString(16).padStart(8, "0");
  globalThis.webSkill.cold = { ...given, stamp };

  // Each as a file the browser saves, a blank line between the whole
  // page's blocks so a reader sees where one ends.
  const steps = location.pathname.split("/").filter((step) => step !== "");
  const last = steps.filter((step) => !step.startsWith("index.")).pop() ?? "home";
  const [stem] = last.split(".");
  const here = stem.replace(/[^\w-]+/gu, "-");
  const saved = [];
  for (const [name, text] of Object.entries(given)) {
    const file = `cold-${here}-${name}-${innerWidth}-${stamp}.txt`;
    const link = page.createElement("a");
    link.href = URL.createObjectURL(
      new Blob([`${text.join(name === "whole" ? "\n\n" : "\n")}\n`], { type: "text/plain" }),
    );
    link.download = file;
    link.click();
    URL.revokeObjectURL(link.href);
    saved.push(`${file}: ${text.length} lines`);
  }
  const words = counted(whole.filter((text) => text !== "[drawing]").join(" "));
  return [
    `read at ${innerWidth} by ${innerHeight}, ${words} words on the page, stamped ${stamp}`,
    ...saved,
  ];
})()
